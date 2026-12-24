mod sessions;
mod mcp;
mod auth;

use anyhow::{anyhow, bail, Context, Result};
use aes_gcm::{aead::{Aead, Payload}, Aes256Gcm, KeyInit, Nonce};
use rand::{rngs::OsRng, RngCore};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{io::{self, BufRead, Write}, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};
use zeroize::Zeroizing;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Field { name: String, object: String }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { session: String, name: String, origin: String, fields: Vec<Field> }

fn random(n: usize) -> Vec<u8> { let mut v=vec![0;n]; OsRng.fill_bytes(&mut v); v }
fn now() -> Result<i64> { Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs().try_into()?) }
fn digest(s: &str) -> String { hex::encode(Sha256::digest(s.as_bytes())) }
fn origin(s: &str) -> Result<String> {
    let u=url::Url::parse(s)?;
    if u.scheme()!="https" || !u.username().is_empty() || u.password().is_some() || u.host_str().is_none() { bail!("HTTPS origin required"); }
    Ok(u.origin().ascii_serialization())
}
fn open() -> Result<(Connection, Zeroizing<Vec<u8>>)> {
    let dir=PathBuf::from(std::env::var("THALAMUS_HOME").context("set THALAMUS_HOME to private directory")?);
    let key=Zeroizing::new(std::fs::read(dir.join("vault.key"))?);
    if key.len()!=32 { bail!("invalid key length"); }
    let db=Connection::open(dir.join("vault.db"))?;
    db.pragma_update(None,"key",format!("x'{}'",hex::encode(&*key)))?;
    let version:String=db.query_row("PRAGMA cipher_version",[],|r|r.get(0))?;
    if version.is_empty() { bail!("SQLCipher required"); }
    db.execute_batch("PRAGMA secure_delete=ON; CREATE TABLE IF NOT EXISTS pending(code TEXT PRIMARY KEY, session TEXT NOT NULL, name TEXT NOT NULL, origin TEXT NOT NULL, fields TEXT NOT NULL, expires INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS credentials(id TEXT PRIMARY KEY, name TEXT NOT NULL, origin TEXT NOT NULL, fields TEXT NOT NULL, nonce BLOB NOT NULL, ciphertext BLOB NOT NULL);")?;
    Ok((db,key))
}
fn create(db:&Connection, req:Request)->Result<serde_json::Value>{
    if req.session.is_empty() || req.name.trim().is_empty() || req.fields.is_empty() || req.fields.len()>16 { bail!("invalid request"); }
    let mut names=std::collections::HashSet::new();
    for f in &req.fields { if f.name.is_empty() || f.object.is_empty() || f.name.len()>80 || f.name.chars().any(char::is_control) || !names.insert(&f.name) { bail!("invalid field"); } }
    let code=hex::encode(random(24));
    let expires=now()?+600;
    db.execute("INSERT INTO pending VALUES (?1,?2,?3,?4,?5,?6)",params![digest(&code),req.session,req.name,origin(&req.origin)?,serde_json::to_string(&req.fields)?,expires])?;
    Ok(serde_json::json!({"status":"pending","code":code,"expires_at":expires}))
}
fn register(db:&mut Connection,key:&[u8],code:&str)->Result<()>{
    let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let (name,site,fields):(String,String,String)=tx.query_row("SELECT name,origin,fields FROM pending WHERE code=?1 AND expires>=?2",params![digest(code),now()?],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
    eprintln!("Site: {:?}; credential: {:?}",site,name);
    let specs:Vec<Field>=serde_json::from_str(&fields)?;
    let mut values=Zeroizing::new(Vec::<u8>::new());
    for field in specs {
        let value=Zeroizing::new(rpassword::prompt_password(format!("{}: ",field.name))?);
        if value.len()>65536 { bail!("field too large"); }
        serde_json::to_writer(&mut *values,&(&field.name,&*value))?;
        values.push(b'\n');
    }
    let id=uuid::Uuid::now_v7().to_string();
    let nonce=random(12);
    let aad=serde_json::to_vec(&(&id,&name,&site,&fields))?;
    let cipher=Aes256Gcm::new_from_slice(key).map_err(|_|anyhow!("invalid key"))?;
    let encrypted=cipher.encrypt(Nonce::from_slice(&nonce),Payload{msg:&values,aad:&aad}).map_err(|_|anyhow!("encryption failed"))?;
    if tx.query_row("SELECT expires FROM pending WHERE code=?1",params![digest(code)],|r|r.get::<_,i64>(0))? < now()? { bail!("registration expired"); }
    tx.execute("INSERT INTO credentials VALUES (?1,?2,?3,?4,?5,?6)",params![id,name,site,fields,nonce,encrypted])?;
    tx.execute("DELETE FROM pending WHERE code=?1",params![digest(code)])?;
    tx.commit()?;
    println!("Credential registered: {}",id);
    Ok(())
}
fn list(db:&Connection,site:&str)->Result<serde_json::Value>{
    let mut stmt=db.prepare("SELECT id,name,fields FROM credentials WHERE origin=?1 ORDER BY name")?;
    let rows=stmt.query_map(params![origin(site)?],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?;
    let mut credentials=Vec::new();
    for row in rows { let (id,name,fields)=row?; let specs:Vec<Field>=serde_json::from_str(&fields)?; credentials.push(serde_json::json!({"id":id,"name":name,"fields":specs.into_iter().map(|f|f.name).collect::<Vec<_>>() })); }
    Ok(serde_json::json!({"credentials":credentials}))
}
fn main()->Result<()>{
    let args:Vec<String>=std::env::args().collect();
    if args.get(1).map(String::as_str)==Some("mcp") { return mcp::serve(); }
    if args.get(1).map(String::as_str)==Some("session") { return sessions::cli(&args[2..]); }
    let (mut db,key)=open()?;
    match args.get(1).map(String::as_str){
        Some("credential-register") => { let code=Zeroizing::new(rpassword::prompt_password("Registration code: ")?); register(&mut db,&key,&code)?; },
        Some("credential-request") => { let mut line=String::new(); for l in io::stdin().lock().lines(){line.push_str(&l?);line.push('\n');if line.len()>65536{bail!("request too large");}} let req:Request=serde_yaml::from_str(&line)?; print!("{}",serde_yaml::to_string(&create(&db,req)?)?); },
        Some("credential-list") => { print!("{}",serde_yaml::to_string(&list(&db,args.get(2).context("origin required")?)?)?); },
        _=>bail!("commands: credential-register, credential-request, credential-list"),
    }
    io::stdout().flush()?;
    Ok(())
}
