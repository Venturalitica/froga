"""Run one CLI case with its files and, when it has one, a forge that answers on this machine only."""
import atexit
import base64
import calendar
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import re
import select
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import time
import zlib

IDENTITY = r"[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}"


# [stest->feat~C-1427~1]
def certificate(folder, name):
    # A complete configuration, so the result does not depend on the machine.
    key, crt, conf = folder / f"{name}.key", folder / f"{name}.pem", folder / f"{name}.cnf"
    conf.write_text("[req]\ndistinguished_name=name\nx509_extensions=ext\nprompt=no\n[name]\nCN=forge\n"
                    "[ext]\nsubjectAltName=IP:127.0.0.1,DNS:forge.example\nbasicConstraints=critical,CA:FALSE\n")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1",
                    "-nodes", "-days", "2", "-config", conf, "-keyout", key, "-out", crt],
                   check=True, capture_output=True)
    return key, crt


# [stest->feat~C-619~1]
def payload(body):
    """The commit that GitHub makes with a request, without its signature."""
    # [stest->feat~C-619~1]
    def who(one):
        return f"{one['name']} <{one['email']}> {calendar.timegm(time.strptime(one['date'], '%Y-%m-%dT%H:%M:%SZ'))} +0000"
    parents = "".join(f"parent {one}\n" for one in body["parents"])
    return f"tree {body['tree']}\n{parents}author {who(body['author'])}\ncommitter {who(body['committer'])}\n\n{body['message']}"


# [stest->feat~C-619~1]
def repository(folder, given):
    """A repository of git with exactly these objects."""
    for name, (kind, data) in given["objects"].items():
        data = base64.b64decode(data)
        path = folder / ".git/objects" / name[:2] / name[2:]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(zlib.compress(f"{kind} {len(data)}\0".encode() + data))
    (folder / ".git/objects").mkdir(parents=True, exist_ok=True)
    (folder / ".git/refs").mkdir()
    (folder / ".git/HEAD").write_text(given["head"] + "\n")
    if len(given["head"]) == 64:
        (folder / ".git/config").write_text("[core]\n\trepositoryformatversion = 1\n[extensions]\n\tobjectformat = sha256\n")
    if "grafts" in given:
        (folder / ".git/info").mkdir()
        (folder / ".git/info/grafts").write_text(given["grafts"] + "\n")
    if "shallow" in given:
        (folder / ".git/shallow").write_text(given["shallow"] + "\n")
    # A copy has an index. Git cannot make one from a history that lacks something.
    for words in (["read-tree", "HEAD"], ["update-index", "-q", "--refresh"]):
        subprocess.run(["git", *words], cwd=folder, capture_output=True)


# [stest->feat~C-619~1]
def branches(folder, keys, given):
    """The branch of each act, made, signed and merged with git. Its merge record gets the name of its last commit."""
    # [stest->feat~C-619~1]
    def git(*words, key=None):
        options = ["user.name=Somebody", "user.email=somebody@example.com", "init.defaultBranch=main", "gpg.format=ssh"]
        options += [f"user.signingkey={keys / key}.pub", "commit.gpgsign=true"] if key else []
        command = ["git", *(part for one in options for part in ("-c", one)), *words]
        env = {"PATH": os.environ.get("PATH", os.defpath), "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
        return subprocess.run(command, cwd=folder, env=env, check=True, capture_output=True, text=True).stdout.strip()
    git("init", "-q")
    git("add", "-A", "--", ".", *(f":!*/{act}.json" for act in given))
    git("commit", "-q", "-m", "Begin")
    for act, signers in given.items():
        git("switch", "-q", "-c", act)
        place = next(folder.rglob(f"{act}.json")).relative_to(folder)
        git("add", "--", f"*/{act}.json")
        git("commit", "-q", "-m", "Propose", key=signers[0])
        for key in signers[1:]:
            git("commit", "-q", "--allow-empty", "-m", f"Approve {place}", key=key)
        head = git("rev-parse", "HEAD")
        git("switch", "-q", "main")
        git("merge", "-q", "--no-ff", "-m", "Merge", act)
        for path in folder.rglob("merges/*.json"):
            path.write_text(path.read_text().replace(f"{{head:{act}}}", head))
    git("add", "-A")
    git("commit", "-q", "-m", "Record")


# [stest->feat~C-1427~1]
def serve(exchange, seen, context, token, keys):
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
            if "signed" in step:
                # GitHub gives back the text that it took as signed. It does not say yet whether it knows the key.
                step = {**step, "answer": {**step["answer"], "verification": {"payload": payload(body) + step["signed"]}}}
            raw = step["raw"].encode() if "raw" in step else json.dumps(step.get("answer")).encode()
            raw = raw.replace(b"{forge}", b"https://127.0.0.1:%d" % self.server.server_port)
            for name, line in keys.items():
                raw = raw.replace(b"{key:%s}" % name.encode(), line.encode())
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
def proxy(asked, port=None):
    """A proxy that notes where froga wants to go. With a port, it takes froga to the test forge there instead."""
    class Proxy(BaseHTTPRequestHandler):
        # [stest->feat~C-1427~1]
        def do_CONNECT(self):
            if not port:
                asked.append(self.path)
                return self.send_error(502)
            self.send_response(200)
            self.end_headers()
            with socket.create_connection(("127.0.0.1", port)) as far:
                ends = {self.connection: far, far: self.connection}
                while ends:
                    for end in select.select(list(ends), [], [])[0]:
                        data = end.recv(65536)
                        if not data:
                            ends = {}
                            break
                        ends[end].sendall(data)
            self.close_connection = True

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
    given = [case.get("files", {}), [step.get("answer") for step in exchange]]
    known = set(re.findall(IDENTITY, json.dumps(given)))
    keys, prints = {}, {}
    names, seen, asked, url, begin = {}, [], [], "https://127.0.0.1:1", time.time()
    clean = {k: v for k, v in os.environ.items() if not k.lower().endswith("_proxy")}

    # New identities change in every run. Number them in the order they appear, and leave those of the case.
    # [stest->feat~C-191~1]
    def stable(text):
        for name, line in keys.items():
            text = text.replace(line, f"{{key:{name}}}").replace(prints[name], f"{{print:{name}}}")
        text = re.sub(r"-----BEGIN SSH SIGNATURE-----.*?-----END SSH SIGNATURE-----", "{signature}", text, flags=re.S)
        if keys:
            text = re.sub(r'("date": )"[^"]+"', r'\1"{date}"', text)
        return re.sub(IDENTITY, lambda m: m[0] if m[0] in known else names.setdefault(m[0], f"{{id{len(names) + 1}}}"),
                      text).replace(url, "{forge}")

    with tempfile.TemporaryDirectory() as work:
        folder = Path(work) / "project"
        folder.mkdir()
        # A key of this run only: nobody can use it later.
        for name, kind in case.get("keys", {}).items():
            file = Path(work) / "keys" / name
            file.parent.mkdir(exist_ok=True)
            subprocess.run(["ssh-keygen", "-q", *kind, "-N", "", "-C", "", "-f", file], check=True)
            keys[name] = " ".join(file.with_name(name + ".pub").read_text().split()[:2])
            prints[name] = subprocess.run(["ssh-keygen", "-l", "-f", file], check=True, capture_output=True, text=True).stdout.split()[1]
        if "forge" in case:
            key, crt = certificate(Path(work), "forge")
            other, stranger = certificate(Path(work), "other")
            bundle = Path(work) / "bundle.pem"
            pieces = {"key": other, "other": stranger, "forge": crt}
            bundle.write_text("".join(pieces[name].read_text() for name in case.get("trust", ["key", "other", "forge"])))
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(crt, key)
            server = serve(exchange, seen, context, env.get("GITHUB_TOKEN", ""), keys)
            url = f"https://127.0.0.1:{server.server_port}"
            env = {"GITHUB_SERVER_URL": url, **env, "SSL_CERT_FILE": str(bundle)}
        if case.get("named"):
            # The forge has a name that is always the same, as the acts in git have.
            far = proxy(asked, server.server_port).server_port
            env = {**env, "GITHUB_SERVER_URL": case["named"], "HTTPS_PROXY": f"http://127.0.0.1:{far}"}
        if "proxy" in case:
            env = {**env, "HTTPS_PROXY": f"http://127.0.0.1:{proxy(asked).server_port}"}
        for name, text in case.get("files", {}).items():
            path = folder / name
            path.parent.mkdir(parents=True, exist_ok=True)
            for one, line in keys.items():
                text = text.replace(f"{{key:{one}}}", line)
            path.write_bytes(text.replace("{forge}", url).encode("utf-8", "surrogateescape"))
        for name, target in case.get("links", {}).items():
            (folder / name).symlink_to(target)
        if "agent" in case:
            # The program of OpenSSH that holds the keys in memory. It ends when this one does.
            env = {**env, "SSH_AUTH_SOCK": f"{work}/agent"}
            quiet = subprocess.DEVNULL
            agent = subprocess.Popen(["ssh-agent", "-D", "-a", env["SSH_AUTH_SOCK"]], stdin=quiet, stdout=quiet, stderr=quiet)
            atexit.register(agent.kill)
            while not Path(env["SSH_AUTH_SOCK"]).exists():
                time.sleep(0.01)
            for name in keys:
                subprocess.run(["ssh-add", "-q", Path(work) / "keys" / name], env={**clean, **env}, check=True)
        if "git" in case:
            repository(folder, case["git"])
        if "branches" in case:
            branches(folder, Path(work) / "keys", case["branches"])
        if "hide" in case:
            (Path(work) / "keys" / case["hide"]).unlink()
        if "phrase" in case:
            # OpenSSH asks for the words that protect a key, and this program answers for the person.
            person = Path(work) / "person"
            person.write_text(f"#!/bin/sh\necho '{case['phrase']}'\n")
            person.chmod(0o700)
            env = {**env, "SSH_ASKPASS": str(person), "SSH_ASKPASS_REQUIRE": "force"}
            for name in keys:
                protect = ["ssh-keygen", "-q", "-p", "-P", "", "-N", "right words", "-f", Path(work) / "keys" / name]
                subprocess.run(protect, check=True, capture_output=True)
        before = tree(folder)
        program = [arg.replace("{forge}", url).replace("{keys}", f"{work}/keys") for arg in program]
        result = subprocess.run(program, cwd=folder / case.get("within", ""), env={**clean, **env}, capture_output=True, timeout=8)
        if tree(folder) != before:
            sys.stderr.write("unexpected change in the folder\n")
            return 96
    expected = [{k: step.get(k) for k in ("method", "path", "body")} for step in exchange]
    seen = json.loads(stable(json.dumps(seen)))
    sys.stdout.write(stable(result.stdout.decode()))
    # What another program says to the person is not part of the answer.
    said = [line for line in result.stderr.splitlines(True) if case.get("said", "\n\n").encode() in line]
    sys.stderr.buffer.write(b"".join(line for line in result.stderr.splitlines(True) if line not in said))
    if "said" in case and not said:
        sys.stderr.write(f"nobody said: {case['said']}\n")
    if seen != expected:
        sys.stderr.write(f"unexpected exchange: {json.dumps(seen)}\n")
        return 97
    if asked != case.get("proxy", []) or not in_order(names, begin, known):
        sys.stderr.write(f"unexpected address or identity: {asked} {list(names)}\n")
        return 98
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
