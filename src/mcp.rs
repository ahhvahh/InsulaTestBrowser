//! Local stdio MCP development server. No browser or vault access.
use anyhow::Result;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write, Read};

const LIMIT: usize = 65536;
const VERSION: &str = "2025-06-18";
#[derive(Default)]
struct Server { initialized: bool, ready: bool }
fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn result(id: Value, value: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":value})
}
fn tool(value: Value, failed: bool) -> Value {
    let text=serde_yaml::to_string(&value).unwrap_or_else(|_| "status: error".into());
    json!({"content":[{"type":"text","text":text}],"isError":failed})
}
impl Server {
    fn handle(&mut self, req: Value) -> Option<Value> {
        let id=req.get("id").cloned().unwrap_or(Value::Null);
        let notification=req.get("id").is_none();
        if req.get("jsonrpc").and_then(Value::as_str)!=Some("2.0") || req.get("method").and_then(Value::as_str).is_none() {
            return Some(error(id,-32600,"Invalid Request"));
        }
        let method=req["method"].as_str().unwrap_or("");
        let p=&req["params"];
        if notification {
            if method=="notifications/initialized" && self.initialized { self.ready=true; }
            return None;
        }
        let response=match method {
            "initialize" if !self.initialized => {
                if p["protocolVersion"].as_str().is_none() || !p["capabilities"].is_object() || !p["clientInfo"].is_object() {
                    return Some(error(id,-32602,"Invalid initialize parameters"));
                }
                self.initialized=true;
                result(id,json!({"protocolVersion":VERSION,"capabilities":{"tools":{}},"serverInfo":{"name":"thalamus","version":env!("CARGO_PKG_VERSION")}}))
            }
            "ping" => result(id,json!({})),
            _ if !self.ready => error(id,-32002,"Server not initialized"),
            "tools/list" => result(id,json!({"tools":[{"name":"diagnostic_echo","description":"Test YAML communication using non-sensitive text only. No browser or vault access.","inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}},{"name":"diagnostic_status","description":"Report development capabilities.","inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}}]})),
            "tools/call" => {
                let name=p["name"].as_str().unwrap_or("");
                let args=&p["arguments"];
                let query=match args.as_object().filter(|a|a.len()==1).and_then(|a|a.get("query")).and_then(Value::as_str) {
                    Some(q) if q.len()<=4096=>q,
                    _=>return Some(error(id,-32602,"Expected query string, maximum 4096 bytes")),
                };
                let output=match name {
                    "diagnostic_echo" => {
                        #[derive(serde::Deserialize)]
                        #[serde(deny_unknown_fields)]
                        struct Echo { message: String }
                        match serde_yaml::from_str::<Echo>(query) {
                            Ok(e)=>tool(json!({"status":"ok","message":e.message}),false),
                            Err(_)=>tool(json!({"status":"error","code":"INVALID_YAML"}),true),
                        }
                    }
                    "diagnostic_status" => {
                        match serde_yaml::from_str::<std::collections::BTreeMap<String,String>>(query) {
                            Ok(m) if m.is_empty()=>tool(json!({"status":"ok","transport":"stdio","browser":false,"vault_tools":false,"post_quantum":false}),false),
                            _=>tool(json!({"status":"error","code":"INVALID_YAML"}),true),
                        }
                    }
                    _=>return Some(error(id,-32602,"Unknown tool")),
                };
                result(id,output)
            }
            _=>error(id,-32601,"Method not found"),
        };
        Some(response)
    }
}
pub(crate) fn serve()->Result<()> {
    let mut server=Server::default();
    let mut input=io::stdin().lock();
    let mut out=io::stdout().lock();
    loop {
        let mut line=Vec::new();
        let n=(&mut input).take((LIMIT+1) as u64).read_until(b'\n',&mut line)?;
        if n==0 { break; }
        if n>LIMIT { anyhow::bail!("MCP message exceeds limit"); }
        let response=match serde_json::from_slice::<Value>(&line) {
            Ok(v)=>server.handle(v),
            Err(_)=>Some(error(Value::Null,-32700,"Parse error")),
        };
        if let Some(v)=response { serde_json::to_writer(&mut out,&v)?; out.write_all(b"\n")?; out.flush()?; }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handshake_and_echo() {
        let mut s=Server::default();
        assert_eq!(s.handle(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})).unwrap()["error"]["code"],-32002);
        let init=s.handle(json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"test","version":"1"}}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"],VERSION);
        assert!(s.handle(json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        let reply=s.handle(json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"diagnostic_echo","arguments":{"query":"message: hello"}}})).unwrap();
        assert_eq!(reply["result"]["isError"],false);
        assert!(reply["result"]["content"][0]["text"].as_str().unwrap().contains("hello"));
    }
}
