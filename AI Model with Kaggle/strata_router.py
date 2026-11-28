"""Automatic task-type router for the Strata Kaggle Launcher.

Additive: the existing Strata server (127.0.0.1:8080) and its tunnel are untouched.
The router listens locally, inspects each OpenAI-style request, picks a backend,
rewrites "model", and streams the response back. The Authorization header is
forwarded as-is, so Strata's own API-key check stays the only auth boundary.
"""
import json, re, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import requests

AUTO_IDS = {None, "", "auto", "strata-auto"}


def parse_ctx(ctx):
    """'32k' -> 32768, '128000' -> 128000."""
    m = re.fullmatch(r"(\d+)\s*([kK]?)", str(ctx).strip())
    if not m:
        return 32768
    n = int(m.group(1))
    return n * 1024 if m.group(2) else n


def has_images(body):
    for msg in body.get("messages", []) or []:
        content = msg.get("content")
        if isinstance(content, list):
            for part in content:
                if isinstance(part, dict) and part.get("type") in ("image_url", "image", "input_image"):
                    return True
    return False


def estimate_tokens(body):
    text = json.dumps(body.get("messages", []), ensure_ascii=False)
    text = re.sub(r"data:image/[^\"]+", "", text)  # base64 images don't count as text
    return len(text) // 4 + int(body.get("max_tokens") or body.get("max_completion_tokens") or 1024)


CODE_RE = re.compile(
    r"```|\bdef \w+\(|\bclass \w+|\bfunction\b|=>|#include|import \w+|Traceback|stack ?trace|"
    r"\b(refactor|debug|compile|unit test|regex|sql query|bug|exception|segfault|git|docker|npm|pip)\b|"
    r"\.(py|js|ts|tsx|java|cpp|c|rs|go|php|sql|html|css|ipynb)\b", re.I)


def _last_user_text(body):
    for msg in reversed(body.get("messages", []) or []):
        if msg.get("role") == "user":
            c = msg.get("content")
            if isinstance(c, str):
                return c
            if isinstance(c, list):
                return " ".join(p.get("text", "") for p in c if isinstance(p, dict))
    return ""


def classify(body, long_tokens=24000):
    """Task type: vision | code | long | chat."""
    if has_images(body):
        return "vision"
    if body.get("tools") or CODE_RE.search(_last_user_text(body)[:20000]):
        return "code"
    if estimate_tokens(body) >= long_tokens:
        return "long"
    return "chat"


def choose(body, backends):
    """Return (task, ordered candidate backends, error_or_None).

    Backend keys: name,url,model_id,vision(bool),max_ctx, optional tasks (set, default all),
    optional params ({task: {field: value}} applied only if the client did not set the field).
    """
    task = classify(body)
    requested = body.get("model")
    if requested not in AUTO_IDS:
        exact = [b for b in backends if b["model_id"] == requested or b["name"] == requested]
        if exact:
            return task, exact + [b for b in backends if b not in exact], None
    pool = [b for b in backends if b["vision"]] if task == "vision" else list(backends)
    if task == "vision" and not pool:
        return task, [], "Request contains images but no vision-enabled backend is running (relaunch with VISION on)."
    need_ctx = estimate_tokens(body)
    pref = [b for b in pool if task in b.get("tasks", {task}) and b["max_ctx"] >= need_ctx]
    other = [b for b in pool if b not in pref]
    other.sort(key=lambda b: (b["max_ctx"] < need_ctx, -b["max_ctx"]))
    return task, pref + other, None


def make_handler(backends):
    primary = backends[0]

    class H(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"  # close-delimited body => SSE streams pass through

        def log_message(self, *a):
            pass

        def _send_json(self, code, obj):
            data = json.dumps(obj).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def _fwd_headers(self):
            h = {"Content-Type": "application/json"}
            if self.headers.get("Authorization"):
                h["Authorization"] = self.headers["Authorization"]
            return h

        def do_GET(self):
            if self.path == "/router/health":
                return self._send_json(200, {"status": "ok", "backends": [b["name"] for b in backends]})
            try:
                r = requests.get(primary["url"] + self.path, headers=self._fwd_headers(), timeout=30)
            except Exception as e:
                return self._send_json(502, {"error": {"message": f"backend unreachable: {e}"}})
            if self.path.rstrip("/") == "/v1/models" and r.ok:
                try:
                    j = r.json()
                    j.setdefault("data", []).insert(0, {"id": "auto", "object": "model", "owned_by": "strata-router"})
                    return self._send_json(200, j)
                except Exception:
                    pass
            self.send_response(r.status_code)
            self.send_header("Content-Type", r.headers.get("Content-Type", "application/json"))
            self.send_header("Content-Length", str(len(r.content)))
            self.end_headers()
            self.wfile.write(r.content)

        def do_POST(self):
            raw = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            try:
                body = json.loads(raw or b"{}")
            except Exception:
                return self._send_json(400, {"error": {"message": "invalid JSON"}})
            task, candidates, err = choose(body, backends)
            if err:
                return self._send_json(400, {"error": {"message": err}})
            last = None
            for b in candidates:
                body["model"] = b["model_id"]
                for k, v in (b.get("params", {}).get(task, {}) or {}).items():
                    body.setdefault(k, v)
                try:
                    r = requests.post(b["url"] + self.path, data=json.dumps(body),
                                      headers=self._fwd_headers(), stream=True, timeout=(10, 600))
                except Exception as e:  # backend down -> try next
                    last = e
                    continue
                if r.status_code >= 500 and b is not candidates[-1]:
                    last = RuntimeError(f"{b['name']} returned {r.status_code}")
                    r.close()
                    continue
                self.send_response(r.status_code)
                self.send_header("Content-Type", r.headers.get("Content-Type", "application/json"))
                self.send_header("X-Strata-Route", b["name"])
                self.send_header("X-Strata-Task", task)
                self.end_headers()
                try:
                    for chunk in r.iter_content(chunk_size=None):
                        if chunk:
                            self.wfile.write(chunk)
                            self.wfile.flush()
                except (BrokenPipeError, ConnectionResetError):
                    pass
                finally:
                    r.close()
                return
            self._send_json(502, {"error": {"message": f"all backends failed: {last}"}})

    return H


def start_router(backends, port=8090, host="127.0.0.1"):
    """backends: list of dicts {name,url,model_id,vision,max_ctx}; first = primary/default."""
    srv = ThreadingHTTPServer((host, port), make_handler(backends))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv
