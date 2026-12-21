//! Internal credential application boundary. Not an MCP endpoint or CDP adapter.
//! A trusted adapter must hold the exclusive authorized browser/session lease,
//! disable competing inspection/execution, validate all destinations and clean
//! up protected fields on failure. Never implement this trait for untrusted data.
use super::{origin, Field};
use aes_gcm::{aead::{Aead, Payload}, Aes256Gcm, KeyInit, Nonce};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use zeroize::Zeroizing;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ApplyRequest {
    pub session: String,
    pub credential: String,
    pub submit: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Failure {
    InvalidRequest,
    AccessDenied,
    CredentialNotFound,
    OriginMismatch,
    FieldNotFound,
    FieldAmbiguous,
    ButtonNotFound,
    UnsafeTarget,
    VaultError,
    SubmitFailed,
    AuthChallenge,
}

pub(crate) struct Input {
    pub object: String,
    pub name: String,
    pub writable: bool,
}

// All values come from the trusted adapter, never the LLM.
// Only inputs of the same selected form are included.
pub(crate) struct FormSnapshot {
    pub page_origin: String,
    pub frame_origin: String,
    pub action_origin: String,
    pub submit_object: String,
    pub submit_ready: bool,
    pub inputs: Vec<Input>,
    // True only after the adapter has verified same-origin frame,
    // button/form binding, actual submit destination and protection policy.
    pub protected: bool,
}

// No Debug or Serialize for a secret input.
pub(crate) struct SecretInput {
    pub object: String,
    pub value: Zeroizing<String>,
}

pub(crate) trait ProtectedBrowser {
    // Authorization and locking precede snapshot creation. The implementation
    // retains the exclusive lease until the operation and cleanup finish.
    fn prepare(&mut self, session: &str, submit: &str) -> Result<FormSnapshot, Failure>;
    // Revalidate the document, frame, form, destination and object identities
    // immediately before filling and clicking. Fail closed on mutation.
    // Do not log or expose values; clear residual inputs on any failure.
    // A successful return means dispatch only, never confirmed login.
    fn fill_and_submit(&mut self, submit: &str, inputs: &[SecretInput]) -> Result<(), Failure>;
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct ApplyResponse {
    pub status: &'static str,
    pub filled: bool,
    pub submitted: bool,
    pub authentication: &'static str,
}

pub(crate) fn apply(
    db: &Connection,
    key: &[u8],
    browser: &mut impl ProtectedBrowser,
    req: &ApplyRequest,
) -> Result<ApplyResponse, Failure> {
    if req.session.is_empty() || req.submit.is_empty() || req.credential.is_empty() {
        return Err(Failure::InvalidRequest);
    }
    let page = browser.prepare(&req.session, &req.submit)?;
    if page.submit_object != req.submit || !page.submit_ready {
        return Err(Failure::ButtonNotFound);
    }
    if !page.protected {
        return Err(Failure::UnsafeTarget);
    }
    let site = origin(&page.page_origin).map_err(|_| Failure::OriginMismatch)?;
    for target in [&page.frame_origin, &page.action_origin] {
        if origin(target).map_err(|_| Failure::OriginMismatch)? != site {
            return Err(Failure::OriginMismatch);
        }
    }
    // Read metadata first: no record decryption before targets are validated.
    let (name, fields): (String, String) = db
        .query_row(
            "SELECT name,fields FROM credentials WHERE id=?1 AND origin=?2",
            params![req.credential, site],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| Failure::VaultError)?
        .ok_or(Failure::CredentialNotFound)?;
    let specs: Vec<Field> = serde_json::from_str(&fields).map_err(|_| Failure::VaultError)?;
    if specs.is_empty() || specs.len() > 16 {
        return Err(Failure::VaultError);
    }
    let mut targets = HashMap::new();
    let mut used = HashSet::new();
    for spec in &specs {
        let mut matches = page.inputs.iter().filter(|f| f.name == spec.name);
        let input = matches.next().ok_or(Failure::FieldNotFound)?;
        if matches.next().is_some() || !used.insert(input.object.as_str()) {
            return Err(Failure::FieldAmbiguous);
        }
        if !input.writable || input.object.is_empty() {
            return Err(Failure::UnsafeTarget);
        }
        if targets.insert(spec.name.as_str(), input.object.as_str()).is_some() {
            return Err(Failure::FieldAmbiguous);
        }
    }
    // Match all metadata as well as origin to reject concurrent replacements.
    let (nonce, ciphertext): (Vec<u8>, Vec<u8>) = db
        .query_row(
            "SELECT nonce,ciphertext FROM credentials WHERE id=?1 AND origin=?2 AND name=?3 AND fields=?4",
            params![req.credential, site, name, fields],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| Failure::VaultError)?
        .ok_or(Failure::CredentialNotFound)?;
    if nonce.len() != 12 {
        return Err(Failure::VaultError);
    }
    let aad = serde_json::to_vec(&(&req.credential, &name, &site, &fields))
        .map_err(|_| Failure::VaultError)?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| Failure::VaultError)?;
    let plain = Zeroizing::new(
        cipher.decrypt(Nonce::from_slice(&nonce), Payload { msg: &ciphertext, aad: &aad })
            .map_err(|_| Failure::VaultError)?,
    );
    let mut inputs = Vec::new();
    let mut seen = HashSet::new();
    for line in plain.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        let (field, value): (String, Zeroizing<String>) =
            serde_json::from_slice(line).map_err(|_| Failure::VaultError)?;
        let object = targets.get(field.as_str()).ok_or(Failure::VaultError)?;
        if !seen.insert(field) {
            return Err(Failure::VaultError);
        }
        inputs.push(SecretInput { object: (*object).to_owned(), value });
    }
    if inputs.len() != targets.len() {
        return Err(Failure::VaultError);
    }
    browser.fill_and_submit(&req.submit, &inputs)?;
    drop(inputs);
    drop(plain);
    Ok(ApplyResponse { status: "ok", filled: true, submitted: true, authentication: "unverified" })
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: [u8; 32] = [7; 32];
    const SITE: &str = "https://example.com";
    struct Mock { site: String, ambiguous: bool, ready: bool, protected: bool, calls: usize }
    impl ProtectedBrowser for Mock {
        fn prepare(&mut self, _: &str, submit: &str) -> Result<FormSnapshot, Failure> {
            let mut inputs = vec![
                Input { object: "new-user".into(), name: "username".into(), writable: true },
                Input { object: "new-pass".into(), name: "password".into(), writable: true },
            ];
            if self.ambiguous { inputs.push(Input { object: "duplicate".into(), name: "username".into(), writable: true }); }
            Ok(FormSnapshot {
                page_origin: SITE.into(), frame_origin: SITE.into(), action_origin: self.site.clone(),
                submit_object: submit.into(), submit_ready: self.ready, inputs, protected: self.protected,
            })
        }
        fn fill_and_submit(&mut self, submit: &str, inputs: &[SecretInput]) -> Result<(), Failure> {
            assert_eq!(submit, "button");
            assert_eq!(inputs.len(), 2);
            assert_eq!(inputs[0].object, "new-user");
            assert_eq!(inputs[0].value.as_str(), "test-user");
            assert_eq!(inputs[1].object, "new-pass");
            assert_eq!(inputs[1].value.as_str(), "test-password");
            self.calls += 1;
            Ok(())
        }
    }
    fn fixture() -> (Connection, ApplyRequest, Mock) {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE credentials(id TEXT PRIMARY KEY,name TEXT,origin TEXT,fields TEXT,nonce BLOB,ciphertext BLOB)").unwrap();
        let req = ApplyRequest { session: "s1".into(), credential: uuid::Uuid::now_v7().to_string(), submit: "button".into() };
        let fields = r#"[{"name":"username","object":"old-user"},{"name":"password","object":"old-pass"}]"#;
        let aad = serde_json::to_vec(&(&req.credential, "Test", SITE, fields)).unwrap();
        let nonce = [2u8; 12];
        let cipher = Aes256Gcm::new_from_slice(&KEY).unwrap();
        let plain = b"[\"username\",\"test-user\"]\n[\"password\",\"test-password\"]\n";
        let encrypted = cipher.encrypt(Nonce::from_slice(&nonce), Payload { msg: plain, aad: &aad }).unwrap();
        db.execute("INSERT INTO credentials VALUES (?1,?2,?3,?4,?5,?6)",params![req.credential,"Test",SITE,fields,nonce.as_slice(),encrypted]).unwrap();
        (db,req,Mock{site:SITE.into(),ambiguous:false,ready:true,protected:true,calls:0})
    }
    #[test]
    fn resolves_current_objects_and_returns_no_secrets() {
        let (db, req, mut mock) = fixture();
        assert_eq!(uuid::Uuid::parse_str(&req.credential).unwrap().get_version_num(), 7);
        let result = apply(&db,&KEY,&mut mock,&req).unwrap();
        assert_eq!(mock.calls,1);
        let response = serde_json::to_string(&result).unwrap();
        assert!(!response.contains("test-user") && !response.contains("test-password"));
        assert_eq!(result.authentication,"unverified");
    }
    #[test]
    fn blocks_wrong_destination_before_decryption() {
        let (db,req,mut mock)=fixture();
        mock.site="https://other.example".into();
        assert_eq!(apply(&db,&[0;32],&mut mock,&req),Err(Failure::OriginMismatch));
        assert_eq!(mock.calls,0);
    }
    #[test]
    fn blocks_ambiguous_fields_before_decryption() {
        let (db,req,mut mock)=fixture();
        mock.ambiguous=true;
        assert_eq!(apply(&db,&[0;32],&mut mock,&req),Err(Failure::FieldAmbiguous));
        assert_eq!(mock.calls,0);
    }
    #[test]
    fn blocks_missing_button_before_decryption() {
        let (db,req,mut mock)=fixture();
        mock.ready=false;
        assert_eq!(apply(&db,&[0;32],&mut mock,&req),Err(Failure::ButtonNotFound));
        assert_eq!(mock.calls,0);
    }
    #[test]
    fn blocks_unprotected_context() {
        let (db,req,mut mock)=fixture();
        mock.protected=false;
        assert_eq!(apply(&db,&KEY,&mut mock,&req),Err(Failure::UnsafeTarget));
        assert_eq!(mock.calls,0);
    }
    #[test]
    fn rejects_bad_key() {
        let (db,req,mut mock)=fixture();
        assert_eq!(apply(&db,&[0;32],&mut mock,&req),Err(Failure::VaultError));
        assert_eq!(mock.calls,0);
    }
}
