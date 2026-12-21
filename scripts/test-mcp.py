import json
import subprocess
import sys

p = subprocess.Popen([sys.argv[1], "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def send(method, params=None, id=None):
    msg = {"jsonrpc": "2.0", "method": method}
    if params is not None:
        msg["params"] = params
    if id is not None:
        msg["id"] = id
    p.stdin.write(json.dumps(msg) + "\n")
    p.stdin.flush()
    if id is not None:
        reply = json.loads(p.stdout.readline())
        assert reply["id"] == id and "error" not in reply, reply
        print(json.dumps(reply, indent=2, ensure_ascii=False))
        return reply["result"]
try:
    init = send("initialize", {"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"terminal-test","version":"1"}}, 1)
    assert init["protocolVersion"] == "2025-06-18"
    send("notifications/initialized")
    tools = send("tools/list", {}, 2)
    assert any(t["name"] == "diagnostic_echo" for t in tools["tools"])
    echo = send("tools/call", {"name":"diagnostic_echo","arguments":{"query":"message: teste terminal"}}, 3)
    assert not echo["isError"] and "teste terminal" in echo["content"][0]["text"]
    status = send("tools/call", {"name":"diagnostic_status","arguments":{"query":"{}"}}, 4)
    assert not status["isError"]
    bad = send("tools/call", {"name":"diagnostic_echo","arguments":{"query":"unexpected: true"}}, 5)
    assert bad["isError"]
    print("MCP smoke test OK")
finally:
    p.stdin.close()
    try:
        p.wait(timeout=5)
    except subprocess.TimeoutExpired:
        p.kill()
        p.wait()
assert p.returncode == 0
