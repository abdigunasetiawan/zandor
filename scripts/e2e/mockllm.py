"""Server model tiruan (OpenAI chat completions, streaming) untuk uji e2e engine opencode v2
(`cargo test --offline e2e_engine_v2 -- --ignored`, lihat apps/desktop-gpui/src/core/v2_e2e.rs).
Jalankan: python -I scripts/e2e/mockllm.py 47900 <folder-log>/mock.log"""
import json, sys, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

LOG = sys.argv[2] if len(sys.argv) > 2 else None


def plan(body):
    tools = [t["function"]["name"] for t in body.get("tools", [])]
    if LOG and body.get("tools"):
        open(LOG + ".tools.json", "w", encoding="utf-8").write(json.dumps(body["tools"], ensure_ascii=False, indent=1))
        open(LOG + ".sys.json", "w", encoding="utf-8").write(json.dumps([m for m in body.get("messages", []) if m.get("role") == "system"], ensure_ascii=False, indent=1))
    if LOG:
        import os
        n = len([f for f in os.listdir(os.path.dirname(os.path.abspath(LOG))) if f.startswith(os.path.basename(LOG) + ".body")])
        open(LOG + f".body{n}.json", "w", encoding="utf-8").write(json.dumps(body, ensure_ascii=False, indent=1))
    n_tool = sum(1 for m in body.get("messages", []) if m.get("role") == "tool")
    if LOG:
        with open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps({"n_tool": n_tool, "tools": tools, "sys": [m.get("content") if isinstance(m.get("content"), str) else m.get("content") for m in body.get("messages", []) if m.get("role") == "system"][:3], "last": body.get("messages", [])[-1:]}, ensure_ascii=False)[:20000] + "\n")
    def pick(*names):
        for n in names:
            if n in tools:
                return n
        for t in tools:
            if any(n in t for n in names):
                return t
        return None
    steps = []
    last = body.get("messages", [])[-1:] or [{}]
    lt = last[0].get("content") if isinstance(last[0].get("content"), str) else json.dumps(last[0].get("content"))
    if "Beri judul" in (lt or ""):
        return ("text", "Judul Uji")
    todo = pick("todowrite", "todo")
    if todo: steps.append((todo, {"todos": [{"content": "Langkah satu", "status": "in_progress", "priority": "high"}, {"content": "Langkah dua", "status": "pending", "priority": "low"}]}))
    sh = pick("bash", "shell")
    if sh: steps.append((sh, {"command": "echo halo-zandor", "description": "Cetak salam"}))
    wr = pick("write")
    if wr: steps.append((wr, {"path": "catatan.txt", "content": "hai"}))
    zt = pick("zandor_memory_search", "memory_search")
    if zt: steps.append((zt, {"query": "uji"}))
    if n_tool < len(steps):
        return ("tool", steps[n_tool])
    return ("text", "Selesai. Semua langkah sudah dikerjakan.")


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.end_headers()
        self.wfile.write(json.dumps({"object": "list", "data": [{"id": "m", "object": "model"}]}).encode())

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        kind, val = plan(body)
        self.send_response(200); self.send_header("Content-Type", "text/event-stream"); self.end_headers()
        def ev(delta, finish=None):
            c = {"id": "c1", "object": "chat.completion.chunk", "created": int(time.time()), "model": "m", "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}
            self.wfile.write(f"data: {json.dumps(c)}\n\n".encode()); self.wfile.flush()
        ev({"role": "assistant", "reasoning_content": "Saya pikirkan dulu."})
        if kind == "tool":
            name, args = val
            ev({"tool_calls": [{"index": 0, "id": f"call_{int(time.time()*1000)}", "type": "function", "function": {"name": name, "arguments": json.dumps(args)}}]})
            ev({}, "tool_calls")
        else:
            for w in val.split(" "):
                ev({"content": w + " "}); time.sleep(0.02)
            ev({}, "stop")
        u = {"id": "c1", "object": "chat.completion.chunk", "created": 0, "model": "m", "choices": [], "usage": {"prompt_tokens": 120, "completion_tokens": 15, "total_tokens": 135}}
        self.wfile.write(f"data: {json.dumps(u)}\n\ndata: [DONE]\n\n".encode()); self.wfile.flush()


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
