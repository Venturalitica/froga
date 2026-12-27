"""Exercise the CLI, including its build-time package contract, without a service."""
from contextlib import chdir
from itertools import permutations
import importlib.util
import json
import os
import runpy
import shutil
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from jsonschema import Draft202012Validator

ROOT = REPOSITORY = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import build

DATA = (ROOT / "packages/base.json").read_bytes()
GUIDANCE = (ROOT / "packages/guidance.json").read_bytes()
VALIDATORS = {}
for command in ("status", "init", "propose", "record"):
    schema = json.loads((ROOT / f"schemas/{command}-1.1.json").read_bytes())
    Draft202012Validator.check_schema(schema)
    VALIDATORS[command] = Draft202012Validator(schema)
class Exchange(AssertionError):
    """froga asked the forge for something that the case does not have."""


IDENTITY = re.compile(r"\{id\d+\}")
REAL = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}")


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
            [*(program if isinstance(program, list) else [program]), *args], cwd=None if denied else root, env={}, timeout=10,
            stdout=device if full else subprocess.PIPE, stderr=subprocess.PIPE,
            stdin=subprocess.DEVNULL,
        )
    if result.returncode == 97:
        raise Exchange(result.stderr.decode())
    if before != inventory(root) or result.stderr:
        raise AssertionError("Unexpected write or diagnostic")
    if not full:
        data = json.loads(result.stdout.decode(), object_pairs_hook=build.unique)
        # The forge helper numbers the identities. Give the schema one with the real shape.
        whole = json.loads(IDENTITY.sub("01234567-89ab-7001-8000-0123456789ab", json.dumps(data)))
        VALIDATORS[args[0] if args[:1] in (["init"], ["propose"], ["record"]) else "status"].validate(whole)
        if type(data["protocol_version"]) is not int:
            raise AssertionError("Expected an integer protocol")
    return result.returncode, result.stdout or b""


class Product(unittest.TestCase):
    # The CLI with the trial packages. There is none when the installed wheel is checked.
    trial = None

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
        cls.signatures = cls.work / "all.sig"
        cls.signatures.write_text(cls.signature.read_text() + cls.sign(GUIDANCE, "guidance").read_text())
        args = ["build.py", "--signers", str(cls.signers), "--signature", str(cls.signatures),
                "--output", str(cls.program)]
        with patch.object(sys, "argv", args):
            runpy.run_path(str(ROOT / "build.py"), run_name="__main__")
        cls.trial = cls.build("trial", *sorted((ROOT / "tests/packages").glob("*.json")), checked=False)

    # [utest->feat~C-647~1]
    @classmethod
    def build(cls, name, *files, checked=True):
        """The CLI with the released packages and these ones, each with its signature."""
        exe = cls.work / name
        signed = [build.load(path.read_bytes(), cls.sign(path.read_bytes(), path.stem), cls.signers) for path in files]
        build.compile_cli([*build.released(cls.signatures, cls.signers), *signed], exe, cls.work / "target", checked)
        return exe

    # [utest->feat~C-647~1]
    @classmethod
    def sign(cls, data, name):
        signature = cls.work / (name + ".sig")
        signature.write_bytes(subprocess.check_output(
            ["ssh-keygen", "-q", "-Y", "sign", "-n", "froga-base-v1", "-f", cls.key], input=data))
        return signature

    # [itest->feat~C-647~1]
    def test_rehearsal(self):
        """The wheel that CI builds without the release key signs every package, as the release does."""
        spec = importlib.util.spec_from_file_location("wheel", ROOT / "scripts/wheel.py")
        wheel = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(wheel)
        with patch.object(wheel, "assemble") as assemble:
            assemble.side_effect = lambda folder, signature, signers: build.released(signature, signers)
            wheel.rehearsal(self.work)
        assemble.assert_called_once()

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
        for key, value in (("id", "other"), ("license", ""), ("license", "MIT"), ("version", "bad"),
                           ("requires", []), ("requires", ["acts", "acts"]), ("requires", ["bad"])):
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, key):
                build.validate(json.dumps({**base, key: value}).encode())
        with self.assertRaisesRegex(ValueError, "duplicate"):
            build.validate(b'{"id":"other",' + DATA[1:])
        other = json.loads((ROOT / "tests/packages/guide.json").read_bytes())
        for key, value in (("id", 1), ("id", "guide"), ("license", None), ("license", " "), ("version", None),
                           ("requires_usage_license", None), ("requires_attested_approval", 0)):
            with self.subTest(other=key, value=value), self.assertRaisesRegex(ValueError, key):
                build.validate(json.dumps({**other, key: value}).encode())
        for wrong in ([other], [base, other, other]):
            with self.subTest(packages=len(wrong)), self.assertRaisesRegex(ValueError, "repeated"):
                build.embed(*wrong)

    # [utest->feat~C-541~1]
    def test_schema_rejects_bad_output(self):
        valid = json.loads(json.loads((ROOT / "tests/empty.case").read_text().split("\n", 1)[1])["stdout"])
        for update in ({"packages": valid["packages"] * 2}, {"extra": True},
                       {"protocol_version": False}, {"format_version": "2.0"}):
            self.assertFalse(VALIDATORS["status"].is_valid({**valid, **update}))

    # [itest->feat~C-647~1]
    def test_identity(self):
        other = self.work / "other"
        other.write_text(self.signers.read_text().replace("froga-package ", "other "))
        for data, signature, signers in ((DATA, self.work / "absent", self.signers),
                                         (DATA, self.signature, other),
                                         (DATA + b" ", self.signature, self.signers)):
            with self.subTest(signature=signature), self.assertRaisesRegex(ValueError, "signature"):
                build.load(data, signature, signers)
        # Any package, not only the base.
        base, guidance = self.signature.read_text(), self.sign(GUIDANCE, "guidance").read_text()
        given = self.work / "given.sig"
        for text, signers in ((base, self.signers), (base + base, self.signers), (guidance + base, self.signers),
                              (base + guidance * 2, self.signers), (base + guidance, other)):
            given.write_text(text)
            args = ["build.py", "--signers", str(signers), "--signature", str(given), "--output", str(self.work / "unsigned")]
            with self.subTest(signatures=text.count("BEGIN")), patch.object(sys, "argv", args), \
                    self.assertRaisesRegex(ValueError, "signature"):
                build.main()
            self.assertFalse((self.work / "unsigned").exists())

    # [utest->feat~C-1393~1] [utest->feat~C-1438~1] [itest->feat~C-1383~1] [itest->feat~C-1407~1]
    def test_guidance(self):
        """The guidance from froga is free, does not need the control plane, and says so."""
        package = build.validate(GUIDANCE)
        self.assertEqual(package["license"], "EUPL-1.2")
        for key in ("license", "requires_usage_license", "requires_attested_approval"):
            left = {name: value for name, value in package.items() if name != key}
            for changed in (left, {**package, key: "MIT" if key == "license" else True}):
                with self.subTest(key=key, value=changed.get(key)), self.assertRaisesRegex(ValueError, key):
                    build.validate(json.dumps(changed).encode())

    # [itest->feat~C-1288~1] [itest->feat~C-1332~1] [itest->feat~C-1299~1]
    def test_package_that_is_not_loaded(self):
        """A package that lost one piece of data before the build does not reach anybody."""
        guide = json.loads((ROOT / "tests/packages/guide.json").read_bytes())
        self.build("whole", ROOT / "tests/packages/guide.json")
        for lost, defect in (("legal_force", "rule_without_legal_force"), ("citation", "rule_without_citation"),
                             ("origin", "rule_without_origin"), ("reason", "rule_without_reason")):
            changed = json.loads(json.dumps(guide))
            del changed["requirement_rules"][-1][lost]
            path = self.work / f"{lost}.json"
            path.write_text(json.dumps(changed))
            with self.subTest(lost=lost), self.assertRaisesRegex(ValueError, defect):
                self.build(f"without-{lost}", path)
            self.assertFalse((self.work / f"without-{lost}").exists())

    # [itest->feat~C-1283~1] [itest->feat~C-1288~1] [itest->feat~C-1292~1]
    def test_order_of_the_packages(self):
        """The order in which the packages are given changes nothing, and new types keep the protocol."""
        case = json.loads((ROOT / "tests/status-packages-order.case").read_text().split("\n", 1)[1])
        expected = json.loads(case["stdout"])
        expected["catalog"]["not_loaded"] = []
        expected["catalog"]["activations"] = [one for one in expected["catalog"]["activations"] if one["package"] not in ("trial/both", "trial/site")]
        files = [ROOT / f"tests/packages/{name}.json" for name in ("addition", "guide", "other")]
        for number, order in enumerate(permutations(files)):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": case["files"]}),
                       self.build(f"order-{number}", *order)]
            with self.subTest(order=[path.stem for path in order]), tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), case["args"])
                self.assertEqual((code, json.loads(out)), (0, expected))
        with tempfile.TemporaryDirectory() as work:
            before = json.loads(run(self.program, Path(work), ["status"])[1])
        self.assertEqual(before["protocol_version"], expected["protocol_version"])

    # [itest->feat~C-1275~1] [itest->feat~C-493~1]
    def test_catalog_follows_definition(self):
        changed = dict(json.loads(DATA), version="0.3.0-dev", requires=["acts", "signatures"])
        raw = json.dumps(changed).encode()
        exe = self.work / "changed"
        build.compile_cli([build.load(raw, self.sign(raw, "changed"), self.signers)], exe, self.work / "target")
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
                given = {k: case[k] for k in ("forge", "files", "env", "links", "trust", "proxy") if k in case}
                # A case for one of the two executables says so, and the other one has to answer something else.
                own = {"trial": [self.trial], "product": [self.program]}.get(case.get("build"), [self.program, self.trial])
                for exe in filter(None, [self.program, self.trial]):
                    program = exe
                    if given:
                        program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps(given), program]
                    try:
                        actual = run(program, root, case["args"], case.get("stdout_device") == "full")
                    except Exchange:
                        if exe in own:
                            raise
                        continue
                    self.assertEqual(actual == (case["exit"], case["stdout"].encode()), exe in own, (exe.name, actual))

    # [atest->feat~C-277~1] [atest->feat~C-191~1] [atest->feat~C-1422~1] [atest->feat~C-1424~1]
    def test_tutorial(self):
        """The file and the answers that the tutorial shows are the ones that the cases run."""
        # [atest->feat~C-277~1]
        def case(name):
            return json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
        # [atest->feat~C-277~1]
        def number(text):
            seen = {}
            text = IDENTITY.sub(lambda found: f"01234567-89ab-7001-8000-00000000000{found[0][3:-1]}", text)
            return REAL.sub(lambda found: seen.setdefault(found[0], f"{{id{len(seen) + 1}}}"), text)
        # [atest->feat~C-277~1]
        def names(entries):
            return sorted(name.split("/")[-1] for name in entries if "/acts/" not in name and "/merges/" not in name)
        proposed, awaiting, recorded = case("init-proposed"), case("status-awaiting"), case("status-recorded")
        given = json.loads(proposed["files"]["init.json"])
        written = next(step["body"]["tree"] for step in proposed["forge"] if step["path"].endswith("/git/trees"))
        # What init writes is what status reads, before and after the merge is recorded.
        for later in (awaiting, recorded):
            self.assertEqual(names(entry["path"] for entry in written), names(later["files"]))
        # What record writes is what status reads.
        merged = case("record-merged")
        entry = next(step["body"]["tree"] for step in merged["forge"] if step["path"].endswith("/git/trees"))[0]
        kept = json.loads(recorded["files"][entry["path"]])
        content = json.loads(entry["content"])
        content["forge_account"]["instance"] = kept["forge_account"]["instance"]
        self.assertEqual(content, kept)
        activation, described, final = case("propose-activation"), case("propose-described"), case("status-described")
        for lang in ("en", "es"):
            text = (ROOT / f"docs/{lang}/init/tutorial.md").read_text()
            shown = json.loads(re.search(r"^`{3}json\n(.*?)^`{3}$", text, re.M | re.S)[1])
            self.assertEqual({**shown, "repository": given["repository"]}, given)
            text += (ROOT / f"docs/{lang}/record/tutorial.md").read_text()
            last = (ROOT / f"docs/{lang}/propose/tutorial.md").read_text()
            acts = [json.loads(block) for block in re.findall(r"^`{3}json\n(.*?)^`{3}$", last, re.M | re.S)]
            self.assertEqual(acts, [json.loads(one["files"]["act.json"]) for one in (activation, described)])
            text += last
            answers = [(command.split(), number(line)) for command, line in re.findall(r"^\$ froga (.*)\n(.*)$", text, re.M)]
            shown = (proposed, awaiting, recorded, activation, described, final)
            self.assertEqual(answers, [(one["args"], number(one["stdout"].strip())) for one in shown])
            # The workflow of the page runs record on the merged act, and can write what record writes.
            flow, = re.findall(r"^`{3}yaml\n(.*?)^`{3}$", text, re.M | re.S)
            for line in ("  contents: write", "  pull-requests: write", "    types: [closed]",
                         '      - run: uvx --from froga==VERSION froga record "$NUMBER"',
                         "          GITHUB_TOKEN: ${{ github.token }}", "          NUMBER: ${{ github.event.pull_request.number }}"):
                self.assertIn(line, flow.splitlines())
            self.assertIn("github.event.pull_request.merged && startsWith(github.head_ref, 'froga/act/')", flow)
            # The page says which forge this version works with.
            self.assertIn({"en": "This version works with GitHub, and not with other forges.",
                           "es": "Esta versión funciona con GitHub, y no con otras forjas."}[lang], last)
            # The same act has the same name, commit and number wherever the pages show it.
            pages = [json.loads(line) for line in re.findall(r"^\$ froga .*\n(.*)$", text, re.M)]
            merges = pages[-1]["approvals"]
            self.assertEqual(pages[0]["pull_request"].split("/")[-1], merges[0]["request"])
            self.assertEqual(pages[2]["approvals"], merges[:1])
            self.assertEqual([(one["act"], one["revision"], one["pull_request"].split("/")[-1]) for one in pages[3:5]],
                             [(one["act"], one["merged_head"], one["request"]) for one in merges[1:]])
            self.assertEqual(pages[-1]["product_description"]["act"], pages[4]["act"])

    # [stest->feat~C-1347~1] [stest->feat~C-1387~1]
    def test_altered_tutorial(self):
        """A tutorial that no longer says what froga answers stops the release, in either language."""
        with tempfile.TemporaryDirectory() as work, patch.dict(globals(), ROOT=Path(work)):
            for folder in ("docs", "tests"):
                shutil.copytree(REPOSITORY / folder, ROOT / folder)
            self.test_tutorial()
            changes = (("propose", '"state":"proposed"', '"state":"ready"'), ("propose", "way in a museum", "way in a hospital"),
                       ("propose", '"state":"recorded"', '"state":"ready"'), ("propose", "$ froga propose act.json", "$ froga propose"),
                       ("propose", "GitHub, ", "any forge, "), ("init", "$ froga init", "$ froga start"),
                       ("init", "/pull/7", "/pull/8"), ("record", "contents: write", "contents: read"),
                       ("record", 'froga record "$NUMBER"', "froga record"), ("propose", None, None))
            for lang in ("en", "es"):
                for command, said, changed in changes:
                    page = ROOT / f"docs/{lang}/{command}/tutorial.md"
                    text = page.read_text()
                    if said:
                        self.assertIn(said, text)
                        page.write_text(text.replace(said, changed, 1))
                    else:
                        page.unlink()
                    with self.subTest(lang=lang, altered=said), self.assertRaises((AssertionError, FileNotFoundError)):
                        self.test_tutorial()
                    page.write_text(text)

    # [itest->feat~C-1422~1] [itest->feat~C-278~1] [itest->feat~C-6~1] [itest->feat~C-493~1] [itest->feat~C-1400~1]
    # [itest->feat~C-1399~1] [itest->feat~C-518~1] [itest->feat~C-718~1]
    def test_first_act(self):
        """Each command starts from what the previous one sent to the forge."""
        # [itest->feat~C-1422~1]
        def case(name):
            return json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
        # [itest->feat~C-1422~1]
        def ask(args, **given):
            with tempfile.TemporaryDirectory() as work:
                program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps(given), self.program]
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        # [itest->feat~C-1422~1]
        def send(name, **changes):
            """Run a case. The helper fails if froga sends anything but the tree that this returns."""
            one = {**case(name), **changes}
            code, _ = ask(one["args"], **{key: one[key] for key in ("files", "env", "forge")})
            self.assertEqual(code, 0)
            tree = next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))
            fill = lambda text: re.sub(r"\{id(\d)\}", r"0194a000-0000-700\1-8000-00000000000\1", text)
            return {fill(entry["path"]): fill(entry["content"]) for entry in tree}
        # [itest->feat~C-1422~1]
        def status(files):
            return ask(["status"], files={name: text.replace("{forge}", "https://forge.example") for name, text in files.items()})

        files = send("init-proposed")
        act = next(Path(name).stem for name in files if "/acts/" in name)
        code, before = status(files)
        self.assertEqual((code, before["state"], before["awaiting"], before["approvals"], before["control_plane"]),
                         (0, "awaiting_approval", [act], [], False))
        record = send("record-merged", files=files)
        self.assertEqual(list(record), [".froga/merges/7.json"])
        code, after = status({**files, **record})
        keyring = json.loads(files[".froga/keyring.json"])
        owner = json.loads(files[".froga/organization.json"])["owner"]
        account = keyring[owner]["accounts"][0]
        self.assertEqual((code, after["state"], after["awaiting"]), (0, "recorded", []))
        self.assertEqual(after["approvals"], [{"act": act, "request": "7", "merged_head": "f7", "person": owner, "attested": False,
                                               "account": {"id": account["id"], "login": account["login"]}}])
        for name, reason in (("record-other-person", "merged_without_accountable"), ("record-unlinked", "merged_by_unlinked_account")):
            with self.subTest(merged=name):
                code, refused = status({**files, **send(name, files=files)})
                self.assertEqual((code, refused["rejection"]["code"]), (1, reason))
        declared = {**files, **record, "froga.yaml": files["froga.yaml"] + "control_plane: true\n"}
        self.assertIs(status(declared)[1]["control_plane"], True)
        other = {**files, ".froga/engine.json": json.dumps({"engine_version": "0.6.0"})}
        for code, answer in (status(other), ask(["record", "7"], files=other)):
            self.assertEqual((code, answer["reason"], answer["engine_version"]), (2, "engine_version_mismatch", "0.6.0"))

    # [itest->feat~C-1424~1] [itest->feat~C-1425~1] [itest->feat~C-1427~1] [itest->feat~C-1098~1] [itest->feat~C-541~1]
    def test_proposals(self):
        """What propose sends to the forge is what status reads, before and after each merge."""
        # [itest->feat~C-1424~1]
        def case(name):
            return json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
        # [itest->feat~C-1424~1]
        def ask(files, args, **given):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": files, **given}), self.program]
            with tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        files = {name: text for name, text in case("propose-activation")["files"].items() if name != "act.json"}
        for number, name in (("9", "propose-activation"), ("11", "propose-described")):
            one = case(name)
            self.assertEqual({path for path in one["files"] if path.startswith(".froga/merges/")},
                             {path for path in files if path.startswith(".froga/merges/")})
            code, answer = ask(one["files"], one["args"], env=one["env"], forge=one["forge"])
            self.assertEqual(code, 0)
            # The account of the token is the one that opens the pull request.
            user = next(step["answer"] for step in one["forge"] if step["path"].endswith("/user"))
            branch, request = (next(step["body"] for step in one["forge"] if step["method"] == "POST" and step["path"].endswith(end))
                               for end in ("/git/refs", "/pulls"))
            self.assertIn(f"`{user['login']}` proposes", request["body"])
            self.assertEqual((answer["revision"], answer["branch"]), (branch["sha"], request["head"]))
            entry = next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))[0]
            act = f"0194a000-0000-7{int(number):03}-8000-0000000000ff"
            files[entry["path"].replace("{id1}", act)] = entry["content"]
            code, before = ask(files, ["status"])
            self.assertEqual((code, before["state"], before["awaiting"]), (0, "awaiting_approval", [act]))
            owner = json.loads(files[".froga/raci.json"])[json.loads(entry["content"])["type"]]["A"][0]
            account = json.loads(files[".froga/keyring.json"])[owner]["accounts"][0]
            merge = {"forge_account": account, "merged_head": answer["revision"], "node_id": act, "request": number}
            self.assertNotIn(f".froga/merges/{number}.json", files)
            files[f".froga/merges/{number}.json"] = json.dumps(merge)
            code, after = ask(files, ["status"])
            self.assertEqual((code, after["state"], after["awaiting"]), (0, "recorded", []))
        self.assertIn("froga/guidance", [package["id"] for package in after["packages"]])
        self.assertEqual(after["product_description"]["act"], act)

    # [itest->feat~C-1267~1] [itest->feat~C-1408~1] [itest->feat~C-779~1] [itest->feat~C-517~1] [itest->feat~C-541~1]
    def test_rejected_proposals(self):
        """An incomplete description is rejected before anything is asked or written on the forge."""
        for name, field in (("propose-without-ai-answer", "froga/base:contains_ai_system"),
                            ("propose-no-purpose", "froga/guidance:intended_purpose")):
            case = json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
            self.assertEqual(case["forge"], [])
            program = [sys.executable, "-I", ROOT / "tests/forge.py",
                       json.dumps({key: case[key] for key in ("files", "env", "forge")}), self.program]
            with self.subTest(case=name), tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), case["args"])
                self.assertEqual((code, json.loads(out)["rejection"]["defects"]), (1, [{"code": "field_missing", "field": field}]))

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
