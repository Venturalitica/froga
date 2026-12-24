"""Exercise the CLI, including its build-time package contract, without a service."""
from contextlib import chdir
import json
import os
import runpy
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import build

DATA = (ROOT / "packages/base.json").read_bytes()
SCHEMA = json.loads((ROOT / "schemas/status-1.0.json").read_bytes())
Draft202012Validator.check_schema(SCHEMA)
VALIDATOR = Draft202012Validator(SCHEMA)


# [stest->feat~C-493~1]
def inventory(root):
    if not os.access(root, os.R_OK):
        return root.stat().st_ctime_ns
    return {p.relative_to(root): p.lstat().st_ctime_ns for p in (root, *root.rglob("*"))}


# [stest->feat~C-541~1] [stest->feat~C-1427~1]
def run(program, root, args, full=False, denied=False):
    before = inventory(root)
    with open("/dev/full", "wb") as device:
        result = subprocess.run(
            [program, *args], cwd=None if denied else root, env={}, timeout=10,
            stdout=device if full else subprocess.PIPE, stderr=subprocess.PIPE,
            stdin=subprocess.DEVNULL,
        )
    if before != inventory(root) or result.stderr:
        raise AssertionError("Unexpected write or diagnostic")
    if not full:
        data = json.loads(result.stdout.decode(), object_pairs_hook=build.unique)
        VALIDATOR.validate(data)
        if type(data["protocol_version"]) is not int:
            raise AssertionError("Expected an integer protocol")
    return result.returncode, result.stdout or b""


class Product(unittest.TestCase):
    # [utest->feat~C-647~1]
    @classmethod
    def setUpClass(cls):
        temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(temp.cleanup)
        cls.work = Path(temp.name)
        cls.key = cls.work / "key"
        cls.signers = cls.work / "allowed"
        cls.program = cls.work / "froga"
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "local",
                        "-f", cls.key], check=True)
        cls.signers.write_text("froga-package " + cls.key.with_suffix(".pub").read_text())
        cls.signature = cls.sign(DATA, "base")
        args = ["build.py", "--signers", str(cls.signers), "--signature", str(cls.signature),
                "--output", str(cls.program)]
        with patch.object(sys, "argv", args):
            runpy.run_path(str(ROOT / "build.py"), run_name="__main__")

    # [utest->feat~C-647~1]
    @classmethod
    def sign(cls, data, name):
        signature = cls.work / (name + ".sig")
        signature.write_bytes(subprocess.check_output(
            ["ssh-keygen", "-q", "-Y", "sign", "-n", "froga-base-v1", "-f", cls.key], input=data))
        return signature

    # [utest->feat~C-1383~1] [utest->feat~C-1407~1] [utest->feat~C-1274~1]
    def test_fields(self):
        with self.assertRaisesRegex(ValueError, "object"):
            build.validate(b"[]")
        base = build.load(DATA, self.signature, self.signers)
        for key in ("requires_usage_license", "requires_attested_approval"):
            self.assertIs(base[key], False)
            self.assertIs(build.validate(json.dumps({**base, key: True}).encode())[key], True)
            for value in (None, 0, "false"):
                with self.subTest(key=key, value=value), self.assertRaisesRegex(ValueError, key):
                    build.validate(json.dumps({**base, key: value}).encode())
        for key in base:
            with self.subTest(missing=key), self.assertRaisesRegex(ValueError, key):
                build.validate(json.dumps({k: v for k, v in base.items() if k != key}).encode())
        for field in ("anchors", "covers"):
            with self.subTest(extra=field), self.assertRaisesRegex(ValueError, field):
                build.validate(json.dumps({**base, field: ["a"]}).encode())
        for key, value in (("id", "other"), ("license", ""), ("version", "bad"),
                           ("requires", []), ("requires", ["acts", "acts"]), ("requires", ["bad"])):
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, key):
                build.validate(json.dumps({**base, key: value}).encode())
        with self.assertRaisesRegex(ValueError, "duplicate"):
            build.validate(b'{"id":"other",' + DATA[1:])

    # [utest->feat~C-541~1]
    def test_schema_rejects_bad_output(self):
        valid = json.loads(json.loads((ROOT / "tests/empty.case").read_text().split("\n", 1)[1])["stdout"])
        for update in ({"packages": valid["packages"] * 2}, {"extra": True},
                       {"protocol_version": False}, {"format_version": "2.0"}):
            self.assertFalse(VALIDATOR.is_valid({**valid, **update}))

    # [itest->feat~C-647~1]
    def test_identity(self):
        other = self.work / "other"
        other.write_text(self.signers.read_text().replace("froga-package ", "other "))
        for data, signature, signers in ((DATA, self.work / "absent", self.signers),
                                         (DATA, self.signature, other),
                                         (DATA + b" ", self.signature, self.signers)):
            with self.subTest(signature=signature), self.assertRaisesRegex(ValueError, "signature"):
                build.load(data, signature, signers)

    # [itest->feat~C-1275~1] [itest->feat~C-493~1]
    def test_catalog_follows_definition(self):
        changed = dict(json.loads(DATA), version="0.2.0-dev", requires=["acts", "signatures"])
        raw = json.dumps(changed).encode()
        exe = self.work / "changed"
        build.compile_cli(raw, self.sign(raw, "changed"), self.signers, exe)
        with tempfile.TemporaryDirectory() as work:
            code, out = run(exe, Path(work), ["status"])
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(out)["packages"], [{k: changed[k] for k in ("id", "version", "requires")}])
        self.assertEqual(json.loads(out)["missing"], ["froga.yaml"])

    # [stest->feat~C-1427~1] [stest->feat~C-779~1] [stest->feat~C-541~1]
    def test_cases(self):
        cases = sorted((ROOT / "tests").glob("*.case"))
        self.assertTrue({"empty", "existing", "extra", "full", "no-command", "unknown"}
                        <= {path.stem for path in cases})
        for path in cases:
            with self.subTest(case=path.stem), tempfile.TemporaryDirectory() as work:
                marker, payload = path.read_text().split("\n", 1)
                self.assertRegex(marker, r"^#( \[utest->feat~C-\d+~1\])+$")
                case = json.loads(payload)
                root = Path(work)
                if "config" in case:
                    (root / "froga.yaml").write_text(case["config"])
                actual = run(self.program, root, case["args"], case.get("stdout_device") == "full")
                self.assertEqual(actual, (case["exit"], case["stdout"].encode()))

    # [stest->feat~C-541~1] [stest->feat~C-1292~1]
    def test_filesystem(self):
        for kind in ("git", "directory", "broken", "link", "denied"):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as work:
                root = Path(work)
                config = root / "froga.yaml"
                if kind == "git":
                    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
                elif kind == "directory":
                    config.mkdir()
                elif kind in ("broken", "link"):
                    config.symlink_to("absent" if kind == "broken" else "/dev/zero")
                if kind == "denied":
                    if os.geteuid() == 0:
                        self.skipTest("An unprivileged user is required for the access check")
                    with chdir(root):
                        root.chmod(0)
                        try:
                            code, out = run(self.program, root, ["status"], denied=True)
                        finally:
                            root.chmod(0o700)
                else:
                    code, out = run(self.program, root, ["status"])
                self.assertEqual(code, 0 if kind == "git" else 2)
                self.assertEqual(json.loads(out)["state"], "unconfigured" if kind == "git" else "unavailable")


if __name__ == "__main__":
    unittest.main()
