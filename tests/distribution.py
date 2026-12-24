"""Distribution contract tests. No network access or publishing credentials."""
import json
import re
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import HTTPError

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
import index
import wheel

SHA = "1" * 40
NAME = "froga-0.5.0a1-py3-none-manylinux_2_28_x86_64.whl"
MANIFEST = dict(filename=NAME, version="0.5.0a1", sha256="2"*64, revision=SHA, tag="v0.5.0-alpha.1")
ENTRY = dict(filename=NAME, digests={"sha256": MANIFEST["sha256"]}, packagetype="bdist_wheel",
             url="https://test-files.pythonhosted.org/packages/" + NAME, yanked=False)
PAYLOAD = dict(info=dict(name="froga", version="0.5.0a1"), urls=[ENTRY])


class Distribution(unittest.TestCase):
    # [itest->feat~C-648~1] [itest->feat~C-755~1] [itest->feat~C-741~1]
    def test_supply_kit(self):
        import kit
        import zipfile
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            (folder / "dist").mkdir()
            tag = MANIFEST["tag"]
            with zipfile.ZipFile(folder / "dist" / NAME, "w") as whl:
                whl.writestr("froga-0.5.0a1.dist-info/sboms/froga.cyclonedx.json", json.dumps({
                    "bomFormat": "CycloneDX", "metadata": {"component": {"name": "froga", "version": tag[1:]}}}))
            raw = json.dumps(dict(MANIFEST, binary="3"*64, tree="4"*40)).encode()
            (folder / "inventory.json").write_bytes(raw)
            entries = dict.fromkeys(["README.md", "CHANGES.md", "matrix.csv", "contract.json", "validate.py"], b"x")
            entries.update({"inventory.json": raw, "results.json": raw, "source/LICENSE": (ROOT / "LICENSE").read_bytes()})
            archive = folder / "test.zip"
            with zipfile.ZipFile(archive, "w") as z:
                for key, value in entries.items():
                    z.writestr("validation/" + key, value)
                z.writestr("validation/SHA256SUMS", kit.sums(entries))
            root = b"example\n"
            with patch.object(kit, "ROOT_SHA", wheel.digest(root)), \
                    patch.object(wheel, "inspect_wheel", return_value=dict(MANIFEST, binary="3"*64)), \
                    patch.object(wheel, "git", side_effect=lambda cmd, *args: "LICENSE" if cmd == "ls-tree" else "4"*40):
                expected = wheel.digest(kit.material(folder, archive, root, SHA, tag)["kit.json"])
                with self.assertRaisesRegex(ValueError, "unapproved"):
                    kit.process(folder, SHA, tag, "0"*64, archive, root)
                with self.assertRaises(ValueError):
                    kit.process(folder, SHA, tag, expected, archive, b"wrong")
                kit.process(folder, SHA, tag, expected, archive, root)
                kit.process(folder, SHA, tag, expected)
                for path in (folder / "kit").iterdir():
                    original = path.read_bytes()
                    path.write_bytes(original + b"x")
                    with self.subTest(path=path.name), self.assertRaises(ValueError):
                        kit.process(folder, SHA, tag, expected)
                    path.write_bytes(original)
                (folder / "kit" / "extra").touch()
                with self.assertRaises(ValueError):
                    kit.process(folder, SHA, tag, expected)

    # [itest->feat~C-648~1]
    def test_release_subjects(self):
        flow = (ROOT / ".github/workflows/publish-froga-pypi.yml").read_text()
        subjects = "candidate/dist/*.whl candidate/inventory.json candidate/kit/kit.json"
        self.assertEqual(flow.count("subject-path:"), 3)
        for name in subjects.split():
            self.assertEqual(flow.count("subject-path: " + name + "\n"), 1)
        for job in ("validate", "verify-testpypi", "verify-pypi"):
            body = flow.split("\n  " + job + ":\n")[1]
            body = re.split(r"\n  \S", body)[0]
            self.assertIn("scripts/kit.py candidate", body)
            self.assertIn("for subject in " + subjects + "; do", body)
            self.assertIn("--custom-trusted-root candidate/kit/sigstore-public.jsonl", body)
            self.assertIn("--bundle", body)
            self.assertIn('--source-digest "$GITHUB_SHA"', body)

    # [utest->feat~C-776~1]
    def test_versions(self):
        self.assertEqual(wheel.version("v0.5.0-alpha.1"), "0.5.0a1")
        self.assertEqual(wheel.version("v1.2.3-rc.11"), "1.2.3rc11")
        for tag in ("v0.0.1", "v1.0.0-alpha.01", "v0.5.0a1", "v1.2.3-beta.1", "refs/heads/main"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                wheel.version(tag)

    # [utest->feat~C-776~1]
    def test_revision(self):
        with patch.object(wheel, "git", side_effect=[SHA, "", "b"*40]), self.assertRaises(ValueError):
            wheel.identify(MANIFEST["tag"], SHA, True)
        with patch.object(wheel, "git", side_effect=[SHA, "", SHA]), self.assertRaisesRegex(ValueError, "Cargo"):
            wheel.identify("v1.0.0-rc.9", SHA, True)
        with patch.object(wheel, "git", return_value="b"*40), self.assertRaises(ValueError):
            wheel.identify(MANIFEST["tag"], SHA, False)

    # [utest->feat~C-776~1]
    def test_inventory(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            (folder / NAME).touch()
            extra = folder / "second.whl"
            extra.touch()
            with self.assertRaisesRegex(ValueError, "inventory"):
                wheel.inspect_wheel(folder, "0.5.0a1")
            with self.assertRaisesRegex(ValueError, "inventory"):
                wheel.inspect_wheel(folder, "1.0.0rc1")
            with self.assertRaisesRegex(ValueError, "changed"):
                wheel.smoke(folder, MANIFEST)

    # [utest->feat~C-776~1]
    def test_index(self):
        self.assertEqual(index.metadata("testpypi", MANIFEST, PAYLOAD), ENTRY["url"])
        for update in ({"urls": []}, {"urls": [ENTRY, ENTRY]}, {"info": {"name": "other"}},
                       {"info": {"name": "froga", "version": "0.0.1"}}):
            with self.subTest(update=update), self.assertRaises(ValueError):
                index.metadata("testpypi", MANIFEST, dict(PAYLOAD, **update))
        for update in ({"digests": {"sha256": "a"*64}}, {"filename": NAME + ".sig"},
                       {"url": "https://example.org/" + NAME}, {"yanked": True}, {"packagetype": "sdist"}):
            with self.subTest(update=update), self.assertRaises(ValueError):
                index.metadata("testpypi", MANIFEST, dict(PAYLOAD, urls=[dict(ENTRY, **update)]))
        with self.assertRaises(ValueError):
            index.metadata("pypi", MANIFEST, PAYLOAD)

    # [utest->feat~C-776~1]
    def test_download(self):
        with patch.object(index, "fetch", side_effect=[json.dumps(PAYLOAD).encode(), b"different"]), \
                self.assertRaisesRegex(ValueError, "changed"):
            index.check("testpypi", MANIFEST, Path("unused"))
        with patch.object(index, "fetch", return_value=b"exists"), self.assertRaises(ValueError):
            index.available("pypi", MANIFEST["version"])
        for code in (403, 429, 503):
            with patch.object(index, "fetch", side_effect=HTTPError("", code, "", {}, None)), \
                    self.assertRaises(HTTPError):
                index.available("pypi", MANIFEST["version"])
        with patch.object(index, "fetch", side_effect=HTTPError("", 404, "", {}, None)):
            index.available("pypi", MANIFEST["version"])

    # [utest->feat~C-776~1]
    def test_trial_cannot_target_production(self):
        with tempfile.TemporaryDirectory() as work:
            inv = Path(work) / "inventory.json"
            inv.write_text(json.dumps(dict(MANIFEST, tag="v0.5.0-rc.1", version="0.5.0rc1",
                                           filename=NAME.replace("a1", "rc1"))))
            with patch.object(sys, "argv", ["index.py", "pypi", str(inv)]), \
                    patch.object(wheel, "identify", return_value="0.5.0rc1"), \
                    self.assertRaisesRegex(ValueError, "trial-only"):
                index.main()

    # [utest->feat~C-319~1]
    def test_provenance(self):
        pub = dict(kind="GitHub", repository=index.REPO, workflow=index.WORKFLOW, environment="testpypi")
        for update in ({"environment": "pypi"}, {"workflow": "other.yml"}, {"repository": "example/other"}):
            proof = dict(version=1, attestation_bundles=[dict(publisher=dict(pub, **update), attestations=[])])
            with self.subTest(update=update), self.assertRaisesRegex(ValueError, "unapproved publisher"):
                index.verify_provenance("testpypi", MANIFEST, Path(NAME), json.dumps(proof))
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / NAME
            path.touch()
            proof = dict(version=1, attestation_bundles=[dict(publisher=pub, attestations=[])])
            with self.assertRaisesRegex(ValueError, "missing publication"):
                index.verify_provenance("testpypi", MANIFEST, path, json.dumps(proof))


if __name__ == "__main__":
    unittest.main()
