"""Reproduce the reviewed supply kit without executing its contents."""
import argparse
import json
from pathlib import Path
import sys
import zipfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import wheel

ROOT_FILE = "sigstore-public.jsonl"
ROOT_SHA = "3c2cc7f357dc064ec527fdcd78da6e9245c21a381e1abaa0f2b62b186bcac1a1"


# [impl->feat~C-648~1]
def sums(files):
    return "".join(f"{wheel.digest(files[k])}  {k}\n" for k in sorted(files)).encode()


# [impl->feat~C-648~1] [impl->feat~C-755~1]
def material(folder, archive, roots, sha, tag):
    ver = wheel.version(tag)
    raw = (folder / "inventory.json").read_bytes()
    inv = json.loads(raw)
    actual = wheel.inspect_wheel(folder / "dist", ver)
    actual.update(revision=sha, tree=wheel.git("rev-parse", sha + "^{tree}"), tag=tag)
    wheel.require(all(inv[k] == v for k, v in actual.items()), "inventory mismatch")
    root, = [line for line in roots.splitlines(keepends=True) if wheel.digest(line) == ROOT_SHA]
    name = actual["filename"]
    path = folder / "dist" / name
    files = {name: path.read_bytes(), f"froga-{ver}-validation.zip": archive.read_bytes()}
    files["SHA256SUMS"] = sums(files)
    files.update({ROOT_FILE: root, "inventory.json": raw})
    with zipfile.ZipFile(path) as z:
        sbom = z.read(f"froga-{ver}.dist-info/sboms/froga.cyclonedx.json")
        data = json.loads(sbom)
        component = data["metadata"]["component"]
        wheel.require(data["bomFormat"] == "CycloneDX" and component["name"] == "froga"
                      and "v" + component["version"] == tag, "wrong SBOM")
        files["sbom.cdx.json"] = sbom
    with zipfile.ZipFile(archive) as z:
        source = wheel.git("ls-tree", "-r", "--name-only", sha).splitlines()
        names = ["README.md", "CHANGES.md", "results.json", "matrix.csv"]
        entries = names + ["inventory.json", "contract.json", "validate.py"] + ["source/" + n for n in source]
        wheel.require(sorted(z.namelist()) == sorted("validation/" + n for n in entries + ["SHA256SUMS"]),
                      "unexpected validation files")
        contents = {n: z.read("validation/" + n) for n in entries}
        wheel.require(z.read("validation/SHA256SUMS") == sums(contents)
                      and contents["inventory.json"] == raw, "wrong validation data")
        for n in source:
            wheel.require(contents["source/" + n] == (wheel.ROOT / n).read_bytes(), "source mismatch")
        results = json.loads(contents["results.json"])
        wheel.require(all(results[k] == actual[k] for k in ("revision", "version", "sha256", "binary")),
                      "results mismatch")
        files.update({n: contents[n] for n in names})
    manifest = dict(version=ver, revision=sha, binary=actual["binary"],
                    files={k: wheel.digest(v) for k, v in files.items()})
    files["kit.json"] = (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode()
    return files


# [impl->feat~C-648~1] [impl->feat~C-741~1]
def process(folder, sha, tag, expected, archive=None, roots=None):
    kit = folder / "kit"
    if archive is None:
        archive = kit / f"froga-{wheel.version(tag)}-validation.zip"
        roots = (kit / ROOT_FILE).read_bytes()
    files = material(folder, archive, roots, sha, tag)
    wheel.require(wheel.digest(files["kit.json"]) == expected, "unapproved manifest")
    if not kit.exists():
        kit.mkdir()
        for name, value in files.items():
            (kit / name).write_bytes(value)
    wheel.require(not kit.is_symlink() and {p.name for p in kit.iterdir()} == set(files)
                  and all(not p.is_symlink() and p.is_file() and p.read_bytes() == files[p.name]
                          for p in kit.iterdir()), "altered supply kit")


# [impl->feat~C-648~1]
def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("sha")
    parser.add_argument("tag")
    parser.add_argument("expected")
    parser.add_argument("--inputs", nargs=2, type=Path)
    args = parser.parse_args()
    wheel.identify(args.tag, args.sha, True)
    if args.inputs:
        archive, roots = args.inputs
        wheel.require(not (args.folder / "kit").exists(), "existing kit")
        process(args.folder, args.sha, args.tag, args.expected, archive, roots.read_bytes())
    else:
        process(args.folder, args.sha, args.tag, args.expected)


if __name__ == "__main__":
    main()
