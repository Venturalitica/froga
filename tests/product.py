"""Exercise the CLI, including its build-time package contract, without a service."""
from contextlib import chdir
from datetime import date, timedelta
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
import zlib
from unittest.mock import patch

from jsonschema import Draft202012Validator

ROOT = REPOSITORY = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import build

DATA = (ROOT / "packages/base.json").read_bytes()
GUIDANCE = (ROOT / "packages/guidance.json").read_bytes()
AI_ACT = (ROOT / "packages/ai-act.json").read_bytes()
VALIDATORS = {}
for command in ("status", "init", "propose", "approve", "record", "verify"):
    schema = json.loads((ROOT / f"schemas/{command}-1.2.json").read_bytes())
    Draft202012Validator.check_schema(schema)
    VALIDATORS[command] = Draft202012Validator(schema)
class Exchange(AssertionError):
    """froga asked the forge for something that the case does not have."""


IDENTITY = re.compile(r"\{id\d+\}")
PRINT = re.compile(r"\{print:\w+\}")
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
        whole = json.loads(PRINT.sub(f"SHA256:{'A' * 43}", IDENTITY.sub("01234567-89ab-7001-8000-0123456789ab", json.dumps(data))))
        VALIDATORS[args[0] if args and args[0] in VALIDATORS else "status"].validate(whole)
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
        cls.signatures.write_text(cls.sign(AI_ACT, "ai-act").read_text() + cls.signature.read_text() + cls.sign(GUIDANCE, "guidance").read_text())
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
        law = self.sign(AI_ACT, "ai-act").read_text()
        given = self.work / "given.sig"
        for text, signers in ((base + guidance, self.signers), (law + base + base, self.signers), (base + law + guidance, self.signers),
                              (law + base + guidance * 2, self.signers), (law + base + guidance, other)):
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

    # [itest->feat~C-1455~1] [utest->feat~C-1393~1] [utest->feat~C-1383~1] [utest->feat~C-1407~1]
    def test_ai_act(self):
        """The classes of the AI Act are free, and froga says that this legislation is one on regulated products."""
        package = build.validate(AI_ACT)
        wrong = {"license": "MIT", "requires_usage_license": True, "requires_attested_approval": True, "regulated_product_legislation": False}
        for key, value in wrong.items():
            left = {name: held for name, held in package.items() if name != key}
            for changed in (left, {**package, key: value}):
                with self.subTest(key=key, value=changed.get(key)), self.assertRaisesRegex(ValueError, key):
                    build.validate(json.dumps(changed).encode())
        with tempfile.TemporaryDirectory() as work:
            catalog = json.loads(run(self.program, Path(work), ["status", "--catalog"])[1])["catalog"]
        declared, = catalog["classifications"]
        self.assertIs(declared["regulated_product_legislation"], True)
        self.assertEqual(declared["regulatory_classes"], package["regulatory_classes"])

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

    # [itest->feat~C-1454~1] [itest->feat~C-361~1] [itest->feat~C-1457~1]
    def test_classification_that_is_not_loaded(self):
        """A classification package without one of its declarations stops the build."""
        law = json.loads((ROOT / "tests/packages/law.json").read_bytes())
        self.build("law", ROOT / "tests/packages/law.json")
        for lost, defect in (("regulated_product_legislation", "regulated_legislation_not_declared"),
                             ("regulatory_classes", "regulatory_class_not_valid"),
                             ("applicability", "applicability_not_declared")):
            path = self.work / f"law-{lost}.json"
            path.write_text(json.dumps({name: value for name, value in law.items() if name != lost}))
            with self.subTest(lost=lost), self.assertRaisesRegex(ValueError, defect):
                self.build(f"law-without-{lost}", path)
            self.assertFalse((self.work / f"law-without-{lost}").exists())

    # [itest->feat~C-1283~1] [itest->feat~C-1288~1] [itest->feat~C-1292~1]
    def test_order_of_the_packages(self):
        """The order in which the packages are given changes nothing, and new types keep the protocol."""
        case = json.loads((ROOT / "tests/status-packages-order.case").read_text().split("\n", 1)[1])
        expected = json.loads(case["stdout"])
        expected["catalog"]["not_loaded"] = []
        expected["catalog"]["classifications"] = [one for one in expected["catalog"]["classifications"] if one["package"] == "froga/ai-act"]
        expected["catalog"]["activations"] = [one for one in expected["catalog"]["activations"] if one["package"] not in ("trial/both", "trial/chained", "trial/duty", "trial/farther", "trial/law", "trial/market", "trial/rule", "trial/site")]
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
                given = {k: case[k] for k in ("forge", "files", "env", "links", "trust", "proxy", "git", "keys", "hide", "said", "named", "within", "branches",
                                               "phrase", "agent") if k in case}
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
        for account in ("forge_account", "opened_by"):
            content[account]["instance"] = kept[account]["instance"]
        self.assertEqual(content, kept)
        activation, described, final = case("propose-activation"), case("propose-described"), case("status-described")
        letters, early, active = case("propose-letters-for-the-class"), case("propose-classification-too-early"), case("propose-activation-ai-act")
        classified, approved = case("propose-classification"), case("approve-classification")
        signed, checked = json.loads(case("status-classified")["stdout"]), case("verify-classified")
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
            # The page about the class shows each file, the answer to it and, at the end, a part of what status says.
            page = (ROOT / f"docs/{lang}/approve/tutorial.md").read_text()
            *files, part = [json.loads(block) for block in re.findall(r"^`{3}json\n(.*?)^`{3}$", page, re.M | re.S)]
            self.assertEqual(files, [json.loads(one["files"][one["args"][1]]) for one in (letters, classified, active)])
            self.assertEqual(early["files"]["class.json"], classified["files"]["class.json"])
            answers = [(command.split(), number(re.sub(r"SHA256:[A-Za-z0-9+/]{43}", "{print:desk}", line)))
                       for command, line in re.findall(r"^\$ froga (.*)\n(.*)$", page, re.M)]
            self.assertEqual(answers, [([arg.replace("{keys}/desk", "~/.ssh/id_ed25519") for arg in one["args"]], number(one["stdout"].strip()))
                                       for one in (early, active, classified, approved)])
            self.assertEqual(part, {"approvals": signed["approvals"][-1:], "classifications": signed["classifications"]})
            # From the proposal to the check, the class has one name, one revision, one signature and one key.
            sent, sealed = [json.loads(line) for line in re.findall(r"^\$ froga .*\n(.*)$", page, re.M)][2:]
            seen = json.loads(checked["stdout"])
            self.assertEqual([(one["act"], one["approved_revision"], one["revision"], one["fingerprint"]) for one in (sealed, seen)],
                             [(sent["act"], sent["revision"], part["approvals"][0]["merged_head"], checked["args"][3])] * 2)
            self.assertEqual((sealed["content"], sealed["person"], sealed["pull_request"]),
                             (seen["content"], seen["signer"]["person"], sent["pull_request"]))
            self.assertEqual(part["approvals"], [seen["approval"]])
            self.assertEqual(sent["pull_request"].split("/")[-1], seen["approval"]["request"])
            # The page for whoever checks from outside has the act and the fingerprint of its case.
            page = (ROOT / f"docs/{lang}/verify/tutorial.md").read_text()
            (command, line), = re.findall(r"^\$ froga (.*)\n(.*)$", page, re.M)
            self.assertEqual((command.split(), line), (checked["args"], checked["stdout"].strip()))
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
                       ("approve", "--key ~", "~"), ("approve", '"proves":"possession"', '"proves":"presence"'),
                       ("approve", '"code":"act_type_not_active"', '"code":"not_active"'), ("approve", '"R": ["luis-gh"]', '"R": ["ana-gh"]'),
                       ("approve", 'way. No law', 'way. A law'), ("approve", "class.json\n{", "act.json\n{"),
                       ("approve", '"state": "signed"', '"state": "unsigned"'), ("approve", "/pull/19", "/pull/20"),
                       ("approve", "act\":\"019b5e47", "act\":\"019b5e48"),
                       ("verify", '"attested":false', '"attested":true'), ("verify", "froga verify", "froga status"),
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
    # [itest->feat~C-1399~1] [itest->feat~C-518~1] [itest->feat~C-718~1] [itest->feat~C-579~1] [itest->feat~C-1430~1]
    # [itest->feat~C-1431~1] [itest->feat~C-1432~1] [itest->feat~C-1433~1] [itest->feat~C-1460~1] [itest->feat~C-1461~1]
    # [itest->feat~C-22~1] [itest->feat~C-676~1]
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
        responsible = next(name for name, entry in keyring.items() if entry["accounts"][0]["login"] == "luis-gh")
        self.assertEqual((code, after["state"], after["awaiting"]), (0, "recorded", []))
        self.assertEqual(after["approvals"], [{"act": act, "request": "7", "merged_head": "f7", "person": owner, "attested": False,
                                               "account": {"id": account["id"], "login": account["login"]},
                                               "opened_by": {"id": 12, "login": "luis-gh", "person": responsible},
                                               "self_approved": False, "personal_signature": {"state": "unsigned"}}])
        for name, reason in (("record-other-person", "merged_without_accountable"), ("record-unlinked", "merged_by_unlinked_account"),
                             ("record-app", "merged_by_agent_account"), ("record-bot", "merged_by_agent_account")):
            with self.subTest(merged=name):
                code, refused = status({**files, **send(name, files=files)})
                self.assertEqual((code, refused["rejection"]["code"]), (1, reason))
        # One person opened it and merged it: that is written down, and only an organization that keeps the two apart refuses it.
        alone = {**files, **send("record-opened-by-owner", files=files)}
        self.assertIs(status(alone)[1]["approvals"][0]["self_approved"], True)
        apart = {".froga/organization.json": json.dumps({**json.loads(files[".froga/organization.json"]), "segregation_of_duties": True})}
        self.assertEqual(status({**alone, **apart})[1]["rejection"], {"code": "merged_by_its_proposer"})
        self.assertEqual(status({**files, **record, **apart})[0], 0)
        # What GitHub required travels with the record, and what the token could not read is not in it.
        for name, found in (("record-protected-both", ["review_by_another_account", "second_factor"]), ("record-protected-hidden", [])):
            protected = send(name, files=files)
            self.assertEqual(json.loads(protected[".froga/merges/7.json"])["protections"], found)
            self.assertEqual(status({**files, **protected})[1]["state"], "recorded")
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

    # [stest->feat~C-1467~1] [stest->feat~C-1468~1] [stest->feat~C-1469~1] [stest->feat~C-1470~1]
    # [stest->feat~C-2~1] [itest->feat~C-619~1] [itest->feat~C-622~1] [itest->feat~C-621~1] [itest->feat~C-11~1]
    def test_linked_keys(self):
        """The keys that the account has on the forge reach the dossier, and git keeps the signatures that froga checks."""
        with tempfile.TemporaryDirectory() as work:
            project, keys = Path(work) / "project", Path(work) / "keys"
            project.mkdir()
            keys.mkdir()
            given = json.loads((ROOT / "tests/propose-key-linked.case").read_text().split("\n", 1)[1])
            files = {name: text for name, text in given["files"].items() if name != "act.json"}
            place = "https://forge.example"
            for name, text in files.items():
                (project / name).parent.mkdir(parents=True, exist_ok=True)
                (project / name).write_text(text.replace("{forge}", place))
            keyring = json.loads((project / ".froga/keyring.json").read_text())
            people = {one["accounts"][0]["login"]: (person, one["accounts"][0]) for person, one in keyring.items()}
            # [stest->feat~C-2~1]
            def git(*words, key=None):
                options = [f"user.signingkey={keys / key}.pub", "gpg.format=ssh"] if key else ["commit.gpgsign=false"]
                options += ["user.name=Somebody", "user.email=somebody@example.com", "init.defaultBranch=main"]
                command = ["git", *(part for one in options for part in ("-c", one)), *words]
                env = {"PATH": os.environ["PATH"], "HOME": work, "GIT_CONFIG_NOSYSTEM": "1"}
                return subprocess.run(command, cwd=project, env=env, check=True, capture_output=True, text=True).stdout.strip()
            # [stest->feat~C-2~1]
            def status():
                code, out = run(self.program, project, ["status"])
                return code, json.loads(out)
            # [stest->feat~C-2~1]
            def link(number, login, key, *others):
                """The steps of the guide: propose the act with a signature, sign it with the other keys and merge it."""
                subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", login, "-f", keys / key], check=True)
                public = " ".join((keys / f"{key}.pub").read_text().split()[:2])
                person, account = people[login]
                account = {name: account[name] for name in ("forge", "instance", "id", "login")}
                return enter(number, login, {"type": "froga/base:person_key", "person": person, "key": public, "account": account}, key, *others)
            # [stest->feat~C-2~1] [stest->feat~C-279~1] [stest->feat~C-1462~1]
            def enter(number, login, content, key, *others, way=lambda branch: ("merge", "-q", "--no-ff", "-m", "Merge", branch)):
                account, act = people[login][1], f"0194a000-0000-7{number:03}-8000-0000000000ff"
                content = {**content, "form_version": "1.0", "engine_version": engine}
                git("switch", "-q", "-c", f"froga/act/{act}")
                (project / f".froga/acts/{act}.json").write_text(json.dumps(content))
                git("add", "-A")
                git("commit", "-q", *(["-S"] if key else []), "-m", "Propose", key=key)
                for other in others:
                    git("commit", "-q", "--allow-empty", "-S", "-m", f"Approve .froga/acts/{act}.json", key=other)
                before, head = status(), git("rev-parse", "HEAD")
                git("switch", "-q", "main")
                # Something else enters first, so that git cannot keep the same commits.
                (project / "other").write_text(str(number))
                git("add", "-A")
                git("commit", "-q", "-m", "Other")
                git(*way(f"froga/act/{act}"))
                merge = {"forge_account": {**people["ana-gh"][1], "agent": False}, "opened_by": {**account, "agent": False},
                         "merged_at": f"2026-12-02T10:00:{number:02}Z", "protections": [], "merged_head": head,
                         "node_id": act, "request": str(number)}
                (project / f".froga/merges/{number}.json").write_text(json.dumps(merge))
                git("add", "-A")
                git("commit", "-q", "-m", "Record")
                return before, status()
            engine = json.loads((project / ".froga/engine.json").read_text())["engine_version"]
            git("init", "-q")
            git("add", "-A")
            git("commit", "-q", "-m", "Begin")
            # The first act came with that commit.
            first = project / ".froga/merges/7.json"
            first.write_text(json.dumps({**json.loads(first.read_text()), "merged_head": git("rev-parse", "HEAD")}))
            git("add", "-A")
            git("commit", "-q", "-m", "Record")
            before, after = link(20, "ana-gh", "ana")
            self.assertEqual((before[1]["state"], after[1]["state"]), ("awaiting_approval", "recorded"))
            before, after = link(21, "luis-gh", "luis", "ana")
            self.assertEqual((before[1]["state"], after[1]["state"]), ("awaiting_approval", "recorded"))
            before, after = link(22, "luis-gh", "luis2", "luis")
            self.assertEqual((after[1]["state"], [one["person"] for one in after[1]["keys"]]),
                             ("recorded", [people[login][0] for login in ("ana-gh", "luis-gh", "luis-gh")]))
            for name, one in zip(("ana", "luis", "luis2"), after[1]["keys"]):
                shown = subprocess.run(["ssh-keygen", "-l", "-f", keys / name], check=True, capture_output=True, text=True).stdout
                self.assertEqual(one["fingerprint"], shown.split()[1])
            # The person who merges signs what somebody else proposes, and the default branch keeps the signature.
            described = {"type": "froga/base:product_description", "froga/base:contains_ai_system": False}
            before, after = enter(24, "luis-gh", described, None, "ana")
            self.assertEqual((before[1]["state"], after[1]["state"]), ("awaiting_approval", "recorded"))
            signed = {"state": "signed", "fingerprint": after[1]["keys"][0]["fingerprint"], "proves": "possession"}
            self.assertEqual(after[1]["approvals"][-1]["personal_signature"], signed)
            self.assertIs(after[1]["approvals"][-1]["attested"], False)
            # Somebody else checks it with a copy, without a token or a private key. The fingerprint comes from OpenSSH.
            act = after[1]["approvals"][-1]["act"]
            prints = {name: subprocess.run(["ssh-keygen", "-l", "-f", keys / f"{name}.pub"], check=True, capture_output=True,
                                           text=True).stdout.split()[1] for name in ("ana", "luis")}
            # [stest->feat~C-1467~1] [stest->feat~C-1468~1] [stest->feat~C-1469~1] [stest->feat~C-1470~1]
            def verify(copy, name):
                code, out = run(self.program, copy, ["verify", act, "--fingerprint", prints[name]])
                return code, json.loads(out)
            bundle = Path(work, "kiosk.bundle")
            git("bundle", "create", "-q", bundle, "HEAD", "main")
            copy = Path(work, "copy")
            subprocess.run(["git", "clone", "-q", bundle, copy], check=True, capture_output=True)
            code, answer = verify(copy, "ana")
            self.assertEqual((code, answer["state"], answer["approval"]), (0, "verified", after[1]["approvals"][-1]))
            self.assertEqual((answer["revision"], answer["approved_revision"]), (git("rev-parse", "main~1^2"), git("rev-parse", "main~1^2~1")))
            self.assertEqual((answer["signer"]["person"], answer["signer"]["account"]["login"]), (people["ana-gh"][0], "ana-gh"))
            code, answer = verify(copy, "luis")
            self.assertEqual((code, answer["rejection"]["code"]), (1, "fingerprint_does_not_match"))
            # The act changes inside the history, and its object keeps the name.
            loose = Path(work, "loose")
            subprocess.run(["git", "init", "-q", loose], check=True)
            for pack in (copy / ".git/objects/pack").glob("*.pack"):
                with pack.open("rb") as packed:
                    subprocess.run(["git", "unpack-objects", "-q"], cwd=loose, stdin=packed, check=True)
            subprocess.run(["git", "reset", "-q", "--hard", git("rev-parse", "main")], cwd=loose, check=True)
            name = git("rev-parse", f"main:.froga/acts/{act}.json")
            place = loose / ".git/objects" / name[:2] / name[2:]
            held = zlib.decompress(place.read_bytes())
            place.chmod(0o600)
            place.write_bytes(zlib.compress(held.replace(b"false", b"true ")))
            code, answer = verify(loose, "ana")
            self.assertEqual((code, answer["reason"]), (2, "history_altered"))
            # Nobody signed this one, and it counts too.
            before, after = enter(25, "luis-gh", described, None)
            self.assertEqual((after[1]["state"], after[1]["approvals"][-1]["personal_signature"]), ("recorded", {"state": "unsigned"}))
            # A squash and a rebase leave the signature out.
            place = git("rev-parse", "HEAD")
            ways = (lambda branch: ("merge", "-q", "--squash", branch), lambda branch: ("cherry-pick", "--allow-empty", f"main..{branch}"))
            for number, way in enumerate(ways, 26):
                before, after = enter(number, "luis-gh", described, None, "ana", way=way)
                self.assertEqual((after[0], after[1]["rejection"]["code"]), (1, "act_commits_not_found"))
                git("reset", "-q", "--hard", place)
            # To undo an activation that froga did not admit is not a change by hand.
            package = {"type": "froga/base:package_activation", "package": "froga/guidance", "version": json.loads(GUIDANCE)["version"]}
            before, after = enter(28, "luis-gh", package, None, "ana", way=ways[0])
            self.assertEqual((after[0], after[1]["rejection"]["code"]), (1, "act_commits_not_found"))
            for path in ("acts/0194a000-0000-7028-8000-0000000000ff.json", "merges/28.json"):
                (project / ".froga" / path).unlink()
            git("add", "-A")
            git("commit", "-q", "-m", "Undo")
            self.assertEqual(status()[1]["state"], "recorded")
            git("reset", "-q", "--hard", place)
            # Nobody else signed this one: froga says it before the merge, and after it.
            for code, answer in link(23, "ana-gh", "ana2"):
                self.assertEqual((code, answer["rejection"]["code"]), (1, "key_not_authorized"))

    # [stest->feat~C-154~1] [stest->feat~C-343~1] [itest->feat~C-709~1] [itest->feat~C-711~1]
    def test_earlier_step(self):
        """A standard is not activated until the product description that it needs is approved."""
        if self.trial is None:
            self.skipTest("the released CLI has no standard")
        # [stest->feat~C-154~1]
        def case(name):
            return json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
        # [stest->feat~C-154~1]
        def ask(files, args, **given):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": files, **given}), self.trial]
            with tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        # [stest->feat~C-154~1]
        def tree(one):
            return next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))[0]["content"]
        early, first, ready = (case(name) for name in ("propose-activation-without-description", "propose-fact-before-package",
                                                       "propose-activation-described"))
        # The forge of this case expects no request at all, so nothing was written.
        self.assertEqual(early["forge"], [])
        code, answer = ask(early["files"], early["args"], env=early["env"], forge=[])
        step = {"type": "froga/base:product_description", "act": None, "fact": "trial/other:indoors", "equals": True, "lacks": "approval"}
        self.assertEqual((code, answer["rejection"]["code"], answer["rejection"]["needs"]), (1, "earlier_step_missing", [step]))
        base = {name: text for name, text in early["files"].items() if name != "act.json"}
        described = next(name for name in ready["files"] if name.startswith(".froga/acts/") and name not in base)
        merged = {name: ready["files"][name] for name in ready["files"] if name.startswith(".froga/merges/") and name not in base}
        code, _ = ask(first["files"], first["args"], env=first["env"], forge=first["forge"])
        self.assertEqual(code, 0)
        self.assertEqual({name: text for name, text in first["files"].items() if name != "act.json"}, base)
        active = "0194a000-0000-7030-8000-0000000000ff"
        activation = {f".froga/acts/{active}.json": tree(ready), ".froga/merges/13.json": json.dumps({
            **json.loads(next(iter(merged.values()))), "node_id": active, "request": "13", "merged_head": "c1"})}
        # Merged on GitHub without the description, or with one that is not approved: the engine does not count it.
        proposed = {**base, described: tree(first)}
        for files, act in ((base, None), (proposed, Path(described).stem)):
            code, answer = ask({**files, **activation}, ["status"])
            self.assertEqual((code, answer["state"], answer["rejection"]), (1, "not_admitted", {
                "code": "earlier_step_missing", "act": active, "package": "trial/other", "needs": [{**step, "act": act}]}))
            self.assertEqual([one["id"] for one in answer["packages"]], ["froga/base"])
        # In order, both steps count.
        code, answer = ask(ready["files"], ready["args"], env=ready["env"], forge=ready["forge"])
        self.assertEqual((code, answer["state"]), (0, "proposed"))
        code, answer = ask({**proposed, **merged, **activation}, ["status"])
        self.assertEqual((code, answer["state"], [one["id"] for one in answer["packages"]]), (0, "recorded", ["froga/base", "trial/other"]))
        # The same through a chain of packages, when the description in force has another result.
        for name in ("status-chain-other-result", "status-chain-two-facts"):
            one = case(name)
            code, answer = ask(one["files"], one["args"])
            self.assertEqual((code, answer["packages"]), (1, json.loads(one["stdout"])["packages"]))
            self.assertEqual({(step["type"], step["lacks"]) for step in answer["rejection"]["needs"]},
                             {("froga/base:product_description", "result")})

    # [itest->feat~C-17~1] [itest->feat~C-6~1] [itest->feat~C-15~1] [itest->feat~C-1424~1]
    def test_new_letters(self):
        """A system gets new letters and a new person, and the later acts are judged with them."""
        # [itest->feat~C-17~1]
        def ask(files, args, **given):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": files, **given}), self.program]
            with tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        one = json.loads((ROOT / "tests/propose-letters-changed.case").read_text().split("\n", 1)[1])
        files = {name: text for name, text in one["files"].items() if name != "act.json"}
        # A record can say neither who opened the request nor when it was merged. Before the first change that is enough.
        first = json.loads(files[".froga/merges/7.json"])
        files[".froga/merges/7.json"] = json.dumps({name: first[name] for name in ("forge_account", "merged_head", "node_id", "request")})
        code, answer = ask({**files, "act.json": one["files"]["act.json"]}, one["args"], env=one["env"], forge=one["forge"])
        self.assertEqual((code, answer["state"]), (0, "proposed"))
        entry = next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))[0]
        eva, letters, described = (f"0194a000-0000-70{number}-8000-0000000000ff" for number in (20, 21, 22))
        files[f".froga/acts/{letters}.json"] = entry["content"].replace("{id1}", eva)
        # [itest->feat~C-1460~1]
        def account(number, login):
            return {"forge": "github", "instance": "{forge}", "id": number, "login": login, "agent": False}
        # [itest->feat~C-1460~1]
        def merged(act, request, minute, by):
            return {f".froga/merges/{request}.json": json.dumps({
                "forge_account": by, "opened_by": account(12, "luis-gh"), "merged_at": f"2026-12-28T10:{minute}:00Z", "protections": [],
                "merged_head": "f0", "node_id": act, "request": request})}
        self.assertEqual(ask(files, ["status"])[1]["awaiting"], [letters])
        files.update(merged(letters, "9", "00", account(11, "ana-gh")))
        code, after = ask(files, ["status"])
        self.assertEqual((code, after["state"]), (0, "recorded"))
        version = json.loads(files[".froga/engine.json"])["engine_version"]
        content = json.dumps({"type": "froga/base:product_description", "froga/base:contains_ai_system": False, "engine_version": version})
        files[f".froga/acts/{described}.json"] = content
        code, after = ask({**files, **merged(described, "11", "05", account(21, "eva-gh"))}, ["status"])
        self.assertEqual((code, after["approvals"][-1]["person"]), (0, eva))
        # The person who approved descriptions before no longer does, whatever the name of the act says.
        code, refused = ask({**files, **merged(described, "11", "05", account(11, "ana-gh"))}, ["status"])
        self.assertEqual((code, refused["rejection"]["code"]), (1, "merged_without_accountable"))
        earlier = described.replace("7022", "7019")
        backdated = {**files, f".froga/acts/{earlier}.json": files.pop(f".froga/acts/{described}.json")}
        del backdated[f".froga/acts/{described}.json"]
        code, refused = ask({**backdated, **merged(earlier, "11", "05", account(11, "ana-gh"))}, ["status"])
        self.assertEqual((code, refused["rejection"]["code"]), (1, "merged_without_accountable"))

    # [stest->feat~C-529~1] [itest->feat~C-518~1] [itest->feat~C-678~1] [itest->feat~C-1477~1] [itest->feat~C-530~1]
    # [itest->feat~C-527~1] [itest->feat~C-665~1]
    def test_another_version(self):
        """A system prepared with 0.5.0a3 goes on with this version, and keeps what was approved."""
        # [stest->feat~C-529~1]
        def case(name):
            return json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
        # [stest->feat~C-529~1]
        def ask(files, args, **given):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": files, **given}), self.program]
            with tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        # Every act of that version asks for a change first. Its letters say nothing about that act.
        one = case("propose-version")
        files = {name: text for name, text in one["files"].items() if name != "act.json"}
        self.assertNotIn("version_change", files[".froga/raci.json"])
        earlier = "0.5.0-alpha.3"
        for args in (["status"], ["status", "--catalog"], ["record", "7"]):
            code, answer = ask(files, args)
            self.assertEqual((code, answer["reason"], answer["engine_version"]), (2, "engine_version_mismatch", earlier))
        code, answer = ask(one["files"], one["args"], env=one["env"], forge=one["forge"])
        self.assertEqual((code, answer["state"]), (0, "proposed"))
        change = "0194a000-0000-7020-8000-0000000000ff"
        tree = next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))
        old = dict(files)
        files.update({entry["path"].replace("{id1}", change): entry["content"] for entry in tree})
        self.assertEqual({name for name in files if files[name] != old.get(name)},
                         {f".froga/acts/{change}.json", ".froga/engine.json"})
        code, answer = ask(files, ["status"])
        self.assertEqual((code, answer["state"], answer["awaiting"]), (0, "awaiting_approval", [change]))
        # The same command that records any act records this one.
        merging = case("record-version-merged")
        code, answer = ask(merging["files"], merging["args"], env=merging["env"], forge=merging["forge"])
        self.assertEqual((code, answer["state"]), (0, "recorded"))
        record = next(step["body"]["tree"] for step in merging["forge"] if step["path"].endswith("/git/trees"))[0]["content"]
        held = {**json.loads(record), "node_id": change, "request": "9"}
        # [itest->feat~C-1477~1]
        def merged(by, opener):
            people = json.loads(files[".froga/keyring.json"])
            account = {login: next(one for entry in people.values() for one in entry["accounts"] if one["login"] == login) for login in (by, opener)}
            return {".froga/merges/9.json": json.dumps({**held, "forge_account": account[by], "opened_by": account[opener]})}
        code, answer = ask({**files, **merged("luis-gh", "ana-gh")}, ["status"])
        self.assertEqual((code, answer["rejection"]), (1, {"code": "merged_without_accountable"}))
        files.update(merged("ana-gh", "luis-gh"))
        code, answer = ask(files, ["status"])
        self.assertEqual((code, answer["state"], [one["request"] for one in answer["approvals"]]), (0, "recorded", ["7", "9"]))
        # From here on, an act of the version before does not count, and neither does a file changed by hand.
        late = "0194a000-0000-7030-8000-0000000000ff"
        act = {"type": "froga/base:product_description", "froga/base:contains_ai_system": False, "engine_version": earlier}
        code, answer = ask({**files, f".froga/acts/{late}.json": json.dumps(act)}, ["status"])
        self.assertEqual((code, answer["rejection"]), (1, {"code": "engine_version_not_in_force", "act": late}))
        # That version still writes records without a time. Only the ones that the change names count.
        first = json.loads(old[".froga/merges/7.json"])
        self.assertEqual(json.loads(files[f".froga/acts/{change}.json"])["approvals_without_time"], [first["node_id"]])
        hidden = "0194a000-0000-7010-8000-0000000000ff"
        given = {f".froga/acts/{hidden}.json": json.dumps(act), ".froga/merges/8.json": json.dumps({**first, "node_id": hidden, "request": "8"})}
        code, answer = ask({**files, **given}, ["status"])
        self.assertEqual((code, answer["rejection"]), (1, {"code": "merge_time_not_recorded"}))
        code, answer = ask({**old, ".froga/engine.json": files[".froga/engine.json"]}, ["status"])
        self.assertEqual((code, answer["rejection"]), (1, {"code": "engine_version_changed_without_an_act"}))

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

    # [itest->feat~C-357~1] [itest->feat~C-360~1]
    def test_rejected_classifications(self):
        """A classification without a class of its legislation is rejected before anything is asked on the forge."""
        if self.trial is None:
            self.skipTest("The installed wheel has no trial packages.")
        for name, defect in (("propose-class-absent", "field_missing"), ("propose-class-of-another-law", "regulatory_class_not_declared")):
            case = json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
            self.assertEqual(case["forge"], [])
            program = [sys.executable, "-I", ROOT / "tests/forge.py",
                       json.dumps({key: case[key] for key in ("files", "env", "forge")}), self.trial]
            with self.subTest(case=name), tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), case["args"])
                self.assertEqual((code, json.loads(out)["rejection"]["defects"]), (1, [{"code": defect, "field": "regulatory_class"}]))

    # [stest->feat~C-354~1]
    def test_changes_by_hand(self):
        """Only a merged act changes the active packages. Without one, git shows what somebody did to the files."""
        with tempfile.TemporaryDirectory() as work:
            project = Path(work) / "project"
            given = json.loads((ROOT / "tests/propose-activation.case").read_text().split("\n", 1)[1])
            for name, text in given["files"].items():
                if name != "act.json":
                    (project / name).parent.mkdir(parents=True, exist_ok=True)
                    (project / name).write_text(text.replace("{forge}", "https://forge.example"))
            account = json.loads((project / ".froga/merges/7.json").read_text())["forge_account"]
            engine = json.loads((project / ".froga/engine.json").read_text())["engine_version"]
            # [stest->feat~C-354~1]
            def git(*words):
                options = ("commit.gpgsign=false", "user.name=Somebody", "user.email=somebody@example.com", "init.defaultBranch=main")
                command = ["git", *(part for one in options for part in ("-c", one)), *words]
                env = {"PATH": os.environ["PATH"], "HOME": work, "GIT_CONFIG_NOSYSTEM": "1"}
                return subprocess.run(command, cwd=project, env=env, check=True, capture_output=True, text=True).stdout.strip()
            # [stest->feat~C-354~1]
            def save(message):
                git("add", "-A")
                git("commit", "-q", "-m", message)
            # [stest->feat~C-354~1]
            def status():
                code, out = run(self.program, project, ["status"])
                answer = json.loads(out)
                return code, answer.get("rejection", answer["state"]), [one["id"] for one in answer["packages"]]
            # [stest->feat~C-354~1]
            def enter(number, content, way=("merge", "-q", "--no-ff", "-m", "Merge"), change=False):
                """The act arrives with a merge, and its merge record with the next one."""
                act = f"0194a000-0000-7{number:03}-8000-0000000000ff"
                git("switch", "-q", "-c", act)
                (project / f".froga/acts/{act}.json").write_text(json.dumps({**content, "form_version": "1.0", "engine_version": engine}))
                save("Propose")
                head = git("rev-parse", "HEAD")
                git("switch", "-q", "main")
                git(*way, act)
                if change:
                    path = project / f".froga/acts/{act}.json"
                    path.write_text(json.dumps({**json.loads(path.read_text()), "active": True}))
                    git("add", "-A")
                    git("commit", "-q", "--amend", "--no-edit")
                (project / f".froga/merges/{number}.json").write_text(json.dumps({
                    "forge_account": account, "opened_by": account, "merged_at": f"2026-12-29T10:00:{number}Z", "protections": [],
                    "merged_head": head, "node_id": act, "request": str(number)}))
                save("Record")
                return act
            git("init", "-q")
            save("Begin")
            first = project / ".froga/merges/7.json"
            first.write_text(json.dumps({**json.loads(first.read_text()), "merged_head": git("rev-parse", "HEAD"),
                                         "merged_at": "2026-12-29T10:00:00Z"}))
            save("Record")
            package = {"type": "froga/base:package_activation", "package": "froga/guidance", "version": json.loads(GUIDANCE)["version"]}
            act = enter(20, package)
            both, only = ["froga/base", "froga/guidance"], ["froga/base"]
            self.assertEqual(status(), (0, "recorded", both))
            held = [project / f".froga/acts/{act}.json", project / ".froga/merges/20.json"]
            # Git writes its index again when a file has a new date, and froga does not let it.
            os.utime(held[0], (0, 0))
            index = (project / ".git/index").read_bytes()
            self.assertEqual(status(), (0, "recorded", both))
            self.assertEqual((project / ".git/index").read_bytes(), index)
            # The settings of a copy can name programs. froga starts none of them.
            seen, settings = Path(work) / "seen", (project / ".git/config").read_text()
            (project / ".git/info/attributes").write_text("*.json filter=other diff=other\n")
            for name in ("filter.other.clean", "filter.other.smudge", "filter.other.process", "diff.other.command", "diff.other.textconv",
                         "diff.external", "core.fsmonitor", "core.pager", "gpg.program", "gpg.ssh.program"):
                git("config", name, f"touch {seen};cat")
            git("config", "log.showSignature", "true")
            os.utime(held[0], (1, 1))
            self.assertEqual(status(), (0, "recorded", both))
            run(self.program, project, ["verify", act, "--fingerprint", "SHA256:" + "A" * 43])
            self.assertFalse(seen.exists())
            (project / ".git/config").write_text(settings)
            (project / ".git/info/attributes").unlink()
            gone = (1, {"code": "approved_act_removed", "act": act}, only)
            # Each change begins again from here. An older one in the history would hide that froga does not see the new one.
            place = git("rev-parse", "HEAD")
            # Somebody deletes the activation, or only the record of its approval, in this copy or in the default branch.
            for files in (held, held[1:]):
                for path in files:
                    path.unlink()
                self.assertEqual(status(), gone)
                save("Take out")
                self.assertEqual(status(), gone)
                git("revert", "--no-edit", "HEAD")
                self.assertEqual(status(), (0, "recorded", both))
                git("reset", "-q", "--hard", place)
            # Somebody deletes them with git, and has not saved it yet.
            git("rm", "-q", *(path.relative_to(project) for path in held))
            self.assertEqual(status(), gone)
            # What the environment says about the names of files does not hide it.
            for name in ("GIT_GLOB_PATHSPECS", "GIT_NOGLOB_PATHSPECS", "GIT_ICASE_PATHSPECS"):
                answer = json.loads(run(["/usr/bin/env", f"{name}=1", self.program], project, ["status"])[1])
                self.assertEqual(answer.get("rejection"), gone[1])
            git("reset", "-q", "--hard")
            # The same through a merge, when the configuration of git hides what a merge changes.
            git("config", "log.diffMerges", "off")
            git("switch", "-q", "-c", "other")
            for path in held:
                path.unlink()
            save("Take out")
            git("switch", "-q", "main")
            (project / "work").write_text("Something else enters first.")
            save("Work")
            git("merge", "-q", "--no-ff", "-m", "Merge", "other")
            self.assertEqual(status(), gone)
            git("reset", "-q", "--hard", place)
            # The merge itself takes the files out.
            git("switch", "-q", "-c", "another", "HEAD~1")
            (project / "work").write_text("Work.")
            save("Work")
            git("switch", "-q", "main")
            git("merge", "-q", "--no-ff", "--no-commit", "another")
            for path in held:
                path.unlink()
            save("Merge")
            self.assertEqual(status(), gone)
            git("reset", "-q", "--hard", place)
            # Files that are not part of the dossier do not hide it.
            (project / ".froga/README.txt").write_text("words")
            (project / ".froga/acts/.gitkeep").touch()
            save("Notes")
            self.assertEqual(status(), (0, "recorded", both))
            for path in held:
                path.unlink()
            save("Take out")
            self.assertEqual(status(), gone)
            git("reset", "-q", "--hard", place)
            # Another act that looks the same takes the place of the approved one.
            twin = act.replace("7020", "7021")
            held[0].rename(held[0].with_name(f"{twin}.json"))
            record = json.loads(held[1].read_text())
            held[1].unlink()
            held[1].with_name("21.json").write_text(json.dumps({**record, "node_id": twin, "request": "21"}))
            save("Replace")
            self.assertEqual(status(), gone)
            git("reset", "-q", "--hard", place)
            # A copy without its history whose files have another date, and another place for the system, are not changes.
            short, copied = Path(work) / "short", Path(work) / "copied"
            git("clone", "-q", "--depth", "1", project.as_uri(), short)
            shutil.copytree(short, copied, copy_function=shutil.copyfile)
            self.assertEqual(json.loads(run(self.program, copied, ["status"])[1])["state"], "recorded")
            (project / "moved").mkdir()
            git("mv", ".froga", "froga.yaml", "moved")
            git("commit", "-q", "-m", "Move")
            described = project / "moved/.froga/acts" / held[0].name
            described.write_text(json.dumps({**json.loads(described.read_text()), "active": False}))
            save("Change")
            moved = json.loads(run(self.program, project, ["status", "--system", "moved"])[1])
            self.assertEqual(moved["rejection"], {"code": "act_changed_after_its_merge", "act": act})
            inside = json.loads(run(self.program, project / "moved", ["status"])[1])
            self.assertEqual(inside["rejection"], moved["rejection"])
            git("revert", "--no-edit", "HEAD")
            self.assertEqual(json.loads(run(self.program, project, ["status", "--system", "moved"])[1])["state"], "recorded")
            git("reset", "-q", "--hard", place)
            # A repository that begins with the whole dossier, when the configuration of git hides its first commit.
            fresh = Path(work) / "fresh"
            shutil.copytree(project, fresh, ignore=shutil.ignore_patterns(".git"))
            git("-C", fresh, "init", "-q")
            git("-C", fresh, "config", "log.showRoot", "false")
            for change, expected in (({}, None), ({"active": False}, {"code": "act_changed_after_its_merge", "act": act})):
                path = fresh / f".froga/acts/{act}.json"
                path.write_text(json.dumps({**json.loads(path.read_text()), **change}))
                git("-C", fresh, "add", "-A")
                git("-C", fresh, "commit", "-q", "-m", "Save")
                self.assertEqual(json.loads(run(self.program, fresh, ["status"])[1]).get("rejection"), expected)
            # Somebody turns the approved activation into the opposite.
            changed = (1, {"code": "act_changed_after_its_merge", "act": act}, only)
            held[0].write_text(json.dumps({**json.loads(held[0].read_text()), "active": False}))
            self.assertEqual(status(), changed)
            save("Change")
            self.assertEqual(status(), changed)
            git("revert", "--no-edit", "HEAD")
            # The same change with an act counts.
            enter(21, {**package, "active": False})
            self.assertEqual(status(), (0, "recorded", only))
            place = git("rev-parse", "HEAD")
            # Somebody can change the act in the merge itself.
            act = enter(22, package, change=True)
            self.assertEqual(status(), (1, {"code": "act_changed_after_its_merge", "act": act}, only))
            git("reset", "-q", "--hard", place)
            # A squash leaves the branch out, and git still has what arrived. Repairing the act is enough.
            act = enter(23, package, way=("merge", "-q", "--squash"))
            git("branch", "-q", "-D", act)
            git("reflog", "expire", "--expire=now", "--all")
            git("gc", "-q", "--prune=now")
            self.assertEqual(status(), (0, "recorded", both))
            path = project / f".froga/acts/{act}.json"
            path.write_text(json.dumps({**json.loads(path.read_text()), "active": False}))
            save("Change")
            self.assertEqual(status(), (1, {"code": "act_changed_after_its_merge", "act": act}, only))
            git("revert", "--no-edit", "HEAD")
            self.assertEqual(status(), (0, "recorded", both))

    # [itest->feat~C-1450~1] [itest->feat~C-1451~1] [itest->feat~C-1475~1] [itest->feat~C-1476~1]
    def test_what_waits_for_an_attested_approval(self):
        """What propose sends to take a duty away reaches status, which keeps the duty and says what is missing."""
        if self.trial is None:
            self.skipTest("The installed wheel has no trial packages.")
        # [itest->feat~C-1450~1]
        def ask(files, args, **given):
            program = [sys.executable, "-I", ROOT / "tests/forge.py", json.dumps({"files": files, **given}), self.trial]
            with tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), args)
            return code, json.loads(out)
        # [itest->feat~C-1450~1]
        def enter(files, number, content):
            """The act with its merge record, as froga writes both."""
            act = f"0194a000-0000-7{number}-8000-0000000000ff"
            first = json.loads(next(text for name, text in files.items() if name.startswith(".froga/merges/")))
            record = {**first, "node_id": act, "request": str(number), "merged_at": f"2026-12-29T12:00:{number - 100:02}Z"}
            return act, {**files, f".froga/acts/{act}.json": json.dumps(content), f".froga/merges/{number}.json": json.dumps(record)}
        # [itest->feat~C-1450~1]
        def pending(answer):
            return {one["package"]: one["withheld_acts"] for one in answer.get("pending_activations", [])}
        product, law, duty = "froga/base:product_description", "trial/law:classification", "trial/guide"
        for name in ("propose-dismissal", "propose-deactivation"):
            one = json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
            code, answer = ask(one["files"], one["args"], env=one["env"], forge=one["forge"])
            self.assertEqual((code, answer["state"]), (0, "proposed"))
            files = {path: text for path, text in one["files"].items() if path != "act.json"}
            tree = next(step["body"]["tree"] for step in one["forge"] if step["path"].endswith("/git/trees"))
            act, files = enter(files, 120, json.loads(tree[0]["content"]))
            code, answer = ask(files, ["status"])
            with self.subTest(case=name):
                self.assertEqual((code, answer["state"], pending(answer)[duty]), (0, "recorded", [act]))
                apart = [one["act"] for one in answer.get("insufficient_approvals", [])]
                self.assertEqual(apart, [act] if name == "propose-dismissal" else [])
                self.assertEqual(act in [one["act"] for one in answer["approvals"]], not apart)
        # From the first description on: each review needs the approval, and no change takes the duty away.
        letters = json.loads((ROOT / "tests/propose-dismissal.case").read_text().split("\n", 1)[1])["files"]
        first = min(name for name in letters if name.startswith(".froga/acts/"))
        merge = next(name for name, text in letters.items() if "/merges/" in name and json.loads(text)["node_id"] in first)
        files = {name: text for name, text in letters.items()
                 if name in (first, merge) or not name.startswith((".froga/acts/", ".froga/merges/", "act.json"))}
        common = {"engine_version": json.loads(letters[first])["engine_version"]}
        described = {**common, "type": product, "froga/base:contains_ai_system": True}
        without = {**described, "froga/base:contains_ai_system": False}
        active = {**common, "type": "froga/base:package_activation", "package": "trial/law", "version": "1.0.0"}
        low, high = ({**common, "type": law, "regulatory_class": f"trial/law:{name}"} for name in ("low", "high"))
        first, files = enter(files, 110, described)
        code, answer = ask(files, ["status"])
        self.assertEqual((code, answer["attestation_required"]), (0, [{"act": first, "type": product}]))
        _, files = enter(files, 111, active)
        least, minor = enter(files, 112, low)
        code, answer = ask(minor, ["status"])
        self.assertEqual((code, answer["attestation_required"]), (0, [{"act": first, "type": product}, {"act": least, "type": law}]))
        self.assertEqual(pending(answer), {})
        _, files = enter(files, 113, high)
        for content in (low, without, {**active, "active": False}):
            act, changed = enter(files, 114, content)
            code, answer = ask(changed, ["status"])
            with self.subTest(content=content):
                self.assertEqual(code, 0)
                self.assertEqual(pending(answer)[duty], [act] if content is not without else [])
                review = {one["type"]: one["act"] for one in answer["attestation_required"]}
                self.assertEqual(set(review), {product, law})
                self.assertEqual(act in review.values(), content is low or content is without)

    # [itest->feat~C-1370~1]
    def test_dismissal_without_a_reason(self):
        """A dismissal that does not say why is rejected before anything is asked on the forge."""
        if self.trial is None:
            self.skipTest("The installed wheel has no trial packages.")
        for name in ("propose-dismissal-no-reason", "propose-dismissal-blank-reason"):
            case = json.loads((ROOT / f"tests/{name}.case").read_text().split("\n", 1)[1])
            self.assertEqual(case["forge"], [])
            program = [sys.executable, "-I", ROOT / "tests/forge.py",
                       json.dumps({key: case[key] for key in ("files", "env", "forge")}), self.trial]
            with self.subTest(case=name), tempfile.TemporaryDirectory() as work:
                code, out = run(program, Path(work), case["args"])
                self.assertEqual((code, json.loads(out)["rejection"]["defects"]), (1, [{"code": "field_missing", "field": "reason"}]))

    # [utest->feat~C-619~1]
    def test_dates(self):
        """The date that a person signs with their key, for every day of six centuries."""
        source = (ROOT / "src/sign.rs").read_text()
        function = re.search(r"^fn date\(.*?^}\n", source, re.M | re.S)[0]
        code, exe = self.work / "date.rs", self.work / "date"
        code.write_text(function + "fn main() { for day in 0..220_000 { println!(\"{}\", date(day * 86_400 + 86_399)); } }\n")
        subprocess.run(["rustc", "--edition=2024", "-o", exe, code], check=True)
        begin = date(1970, 1, 1)
        expected = [f"{begin + timedelta(day)}T23:59:59Z" for day in range(220_000)]
        self.assertEqual(subprocess.check_output([exe], text=True).splitlines(), expected)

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
