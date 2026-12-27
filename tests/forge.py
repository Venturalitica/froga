"""Run one CLI case with its files and, when it has one, a forge that answers on this machine only."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import re
import ssl
import subprocess
import sys
import tempfile
import threading
import time

IDENTITY = r"[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}"


# [stest->feat~C-1427~1]
def certificate(folder, name):
    # A complete configuration, so the result does not depend on the machine.
    key, crt, conf = folder / f"{name}.key", folder / f"{name}.pem", folder / f"{name}.cnf"
    conf.write_text("[req]\ndistinguished_name=name\nx509_extensions=ext\nprompt=no\n[name]\nCN=forge\n"
                    "[ext]\nsubjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\n")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1",
                    "-nodes", "-days", "2", "-config", conf, "-keyout", key, "-out", crt],
                   check=True, capture_output=True)
    return key, crt


# [stest->feat~C-1427~1]
def serve(exchange, seen, context, token):
    class Forge(BaseHTTPRequestHandler):
        # [stest->feat~C-1427~1]
        def answer(self):
            size = int(self.headers.get("Content-Length", 0))
            body = json.loads(self.rfile.read(size)) if size else None
            step = exchange[len(seen)] if len(seen) < len(exchange) else {}
            seen.append({"method": self.command, "path": self.path, "body": body})
            if token and self.headers["Authorization"] != "Bearer " + token:
                step = {"status": 599}
            if self.headers["Accept"] != step.get("accept", "application/vnd.github+json"):
                step = {"status": 599}
            raw = step["raw"].encode() if "raw" in step else json.dumps(step.get("answer")).encode()
            raw = raw.replace(b"{forge}", b"https://127.0.0.1:%d" % self.server.server_port)
            self.send_response(step.get("status", 599))
            self.send_header("Content-Type", "application/json")
            # A cut answer promises more than it sends.
            self.send_header("Content-Length", str(len(raw) + step.get("cut", 0)))
            if step.get("status") == 301:
                self.send_header("Location", "/moved")
            self.end_headers()
            self.wfile.write(raw)

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = answer

        # [stest->feat~C-1427~1]
        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Forge)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


# [stest->feat~C-1427~1]
def proxy(asked):
    """A proxy that notes where froga wants to go and does not take it there."""
    class Proxy(BaseHTTPRequestHandler):
        # [stest->feat~C-1427~1]
        def do_CONNECT(self):
            asked.append(self.path)
            self.send_error(502)

        # [stest->feat~C-1427~1]
        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Proxy)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


# [stest->feat~C-1458~1]
def tree(root):
    return {p.relative_to(root): p.readlink() if p.is_symlink() else p.read_bytes() if p.is_file() else None
            for p in root.rglob("*")}


# [stest->feat~C-191~1]
def moment(name):
    return int(name.replace("-", "")[:12], 16) / 1000


# [stest->feat~C-191~1] [stest->feat~C-1424~1]
def in_order(names, begin, known):
    """Identities carry the time they were made, and sort in that order. A new act sorts after the ones in the folder."""
    last = max(map(moment, known), default=0)
    if last > begin:
        return all(last < moment(name) < last + 1 for name in names)
    return list(names) == sorted(names) and all(begin - 2 <= moment(name) <= time.time() + 2 for name in names)


# [stest->feat~C-1427~1]
def main():
    case, program = json.loads(sys.argv[1]), sys.argv[2:]
    exchange, env = case.get("forge", []), case.get("env", {})
    known = set(re.findall(IDENTITY, json.dumps(case.get("files", {}))))
    names, seen, asked, url, begin = {}, [], [], "https://127.0.0.1:1", time.time()
    clean = {k: v for k, v in os.environ.items() if not k.lower().endswith("_proxy")}

    # New identities change in every run. Number them in the order they appear, and leave those of the case.
    # [stest->feat~C-191~1]
    def stable(text):
        return re.sub(IDENTITY, lambda m: m[0] if m[0] in known else names.setdefault(m[0], f"{{id{len(names) + 1}}}"),
                      text).replace(url, "{forge}")

    with tempfile.TemporaryDirectory() as work:
        folder = Path(work) / "project"
        folder.mkdir()
        if "forge" in case:
            key, crt = certificate(Path(work), "forge")
            other, stranger = certificate(Path(work), "other")
            bundle = Path(work) / "bundle.pem"
            pieces = {"key": other, "other": stranger, "forge": crt}
            bundle.write_text("".join(pieces[name].read_text() for name in case.get("trust", ["key", "other", "forge"])))
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(crt, key)
            server = serve(exchange, seen, context, env.get("GITHUB_TOKEN", ""))
            url = f"https://127.0.0.1:{server.server_port}"
            env = {"GITHUB_SERVER_URL": url, **env, "SSL_CERT_FILE": str(bundle)}
        if "proxy" in case:
            env = {**env, "HTTPS_PROXY": f"http://127.0.0.1:{proxy(asked).server_port}"}
        for name, text in case.get("files", {}).items():
            path = folder / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.replace("{forge}", url).encode("utf-8", "surrogateescape"))
        for name, target in case.get("links", {}).items():
            (folder / name).symlink_to(target)
        before = tree(folder)
        program = [arg.replace("{forge}", url) for arg in program]
        result = subprocess.run(program, cwd=folder, env={**clean, **env}, capture_output=True, timeout=8)
        if tree(folder) != before:
            sys.stderr.write("unexpected change in the folder\n")
            return 96
    expected = [{k: step.get(k) for k in ("method", "path", "body")} for step in exchange]
    seen = json.loads(stable(json.dumps(seen)))
    sys.stdout.write(stable(result.stdout.decode()))
    sys.stderr.buffer.write(result.stderr)
    if seen != expected:
        sys.stderr.write(f"unexpected exchange: {json.dumps(seen)}\n")
        return 97
    if asked != case.get("proxy", []) or not in_order(names, begin, known):
        sys.stderr.write(f"unexpected address or identity: {asked} {list(names)}\n")
        return 98
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
