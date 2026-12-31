"""Build and check a single authenticated binary wheel, never upload it."""
import argparse
from email.parser import BytesParser
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import build

NUMBER = r"(?:0|[1-9][0-9]*)"
TAG = rf"v({NUMBER}\.{NUMBER}\.{NUMBER})-(alpha|rc)\.({NUMBER})"
PLATFORM = "manylinux_2_28_x86_64"


# [impl->feat~C-776~1]
def require(condition, reason):
    if not condition:
        raise ValueError(reason)


# [impl->feat~C-776~1]
def version(tag):
    match = re.fullmatch(TAG, tag)
    require(match, "expected vX.Y.Z-alpha.N or vX.Y.Z-rc.N")
    base, stage, number = match.groups()
    return base + ("a" if stage == "alpha" else "rc") + number


# [impl->feat~C-776~1]
def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=ROOT, text=True).strip()


# [impl->feat~C-776~1]
def identify(tag, sha, release):
    python_version = version(tag)
    require(re.fullmatch("[0-9a-f]{40}", sha) and git("rev-parse", "HEAD") == sha, "wrong revision")
    require(not git("status", "--porcelain", "--untracked-files=no"), "modified tracked files")
    if release:
        require(git("rev-parse", "refs/tags/" + tag + "^{commit}") == sha, "wrong tag")
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]
    require(cargo["name"] == "froga" and tag == "v" + cargo["version"], "Cargo version mismatch")
    return python_version


# [impl->feat~C-776~1]
def digest(raw):
    return hashlib.sha256(raw).hexdigest()


# [impl->feat~C-776~1]
def inspect_wheel(folder, ver):
    name = f"froga-{ver}-py3-none-{PLATFORM}.whl"
    path = folder / name
    require(not folder.is_symlink() and list(folder.iterdir()) == [path]
            and path.is_file() and not path.is_symlink(), "unexpected distribution inventory")
    info = f"froga-{ver}.dist-info/"
    exe = f"froga-{ver}.data/scripts/froga"
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        require(len(names) == len(set(names)) and all(n == exe or n.startswith(info) for n in names),
                "unexpected wheel contents")
        metadata = BytesParser().parsebytes(archive.read(info + "METADATA"))
        wheel = BytesParser().parsebytes(archive.read(info + "WHEEL"))
        require(metadata.get_all("Name") == ["froga"] and metadata.get_all("Version") == [ver]
                and not metadata.get_all("Requires-Dist")
                and wheel.get_all("Tag") == ["py3-none-" + PLATFORM], "wrong wheel metadata")
        mode = archive.getinfo(exe).external_attr >> 16
        binary = archive.read(exe)
        require(stat.S_ISREG(mode) and mode & 0o111 and binary.startswith(b"\x7fELF\x02\x01")
                and binary[18:20] == b"\x3e\x00", "expected executable x86-64 ELF")
    return dict(filename=name, version=ver, sha256=digest(path.read_bytes()), binary=digest(binary))


# [impl->feat~C-318~1]
def linked(stage):
    """The folder of each third-party crate that ends up in the executable."""
    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "--offline", "--target", "x86_64-unknown-linux-gnu", "--edges",
         "no-dev,no-build,no-proc-macro", "--prefix", "none", "--format", "{p}"], cwd=stage, text=True)
    names = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--offline"], cwd=stage))
    return {f"{p['name']} {p['version']}": Path(p["manifest_path"]).parent for p in data["packages"]
            if p["source"] and (p["name"], "v" + p["version"]) in names}


# [impl->feat~C-318~1]
def notices(crates):
    """Every license text those crates carry, which their licenses require to travel with the binary."""
    parts = []
    for name, folder in sorted(crates.items()):
        files = [f for f in sorted(folder.iterdir()) if re.match(r"(?i)(un)?licen[sc]e|copying|copyright|notice", f.name)]
        require(files, "no license text in " + name)
        parts += [f"==== {name}: {f.name}\n\n{f.read_text()}\n" for f in files]
    return "".join(parts)


# [impl->feat~C-776~1] [impl->feat~C-647~1] [impl->feat~C-643~1]
def assemble(folder, signature, signers):
    packages = build.released(signature, signers)
    folder.mkdir(exist_ok=False)
    with tempfile.TemporaryDirectory() as work:
        stage = Path(work)
        build.stage(stage, *packages)
        for file in ("pyproject.toml", "README.md", "LICENSE"):
            shutil.copyfile(ROOT / file, stage / file)
        env, crates = dict(os.environ), linked(stage)
        if crates:
            (stage / "THIRD-PARTY-LICENSES").write_text(notices(crates))
            project = (stage / "pyproject.toml").read_text()
            require(project.count('license-files = ["LICENSE"]') == 1, "unexpected license files")
            (stage / "pyproject.toml").write_text(project.replace(
                'license-files = ["LICENSE"]', 'license-files = ["LICENSE", "THIRD-PARTY-LICENSES"]'))
            # The binary must not depend on where this machine keeps the crates.
            env["RUSTFLAGS"] = " ".join(f"--remap-path-prefix={p}=/crates" for p in sorted({f.parent for f in crates.values()}))
        subprocess.run(["maturin", "build", "--release", "--locked", "--offline", "--bindings", "bin",
                        "--zig", "--compatibility", "manylinux_2_28", "--out", folder.resolve()],
                       cwd=stage, env=env, check=True)
        path, = folder.glob("*.whl")
        normalize_sbom(path, stage)


# [impl->feat~C-755~1]
def normalize_sbom(path, stage):
    """Remove local Cargo build paths and volatile metadata before sealing RECORD."""
    import base64

    with zipfile.ZipFile(path) as wheel:
        entries = [(member, wheel.read(member)) for member in wheel.infolist()]
    sbom, = [name for name, _ in entries if name.filename.endswith("/sboms/froga.cyclonedx.json")]
    record, = [name for name, _ in entries if name.filename.endswith("/RECORD")]
    rows = []
    with zipfile.ZipFile(path.with_suffix(".tmp"), "x") as output:
        for member, raw in entries:
            if member is record:
                continue
            if member is sbom:
                doc = json.loads(raw)
                doc.pop("serialNumber", None)
                doc["metadata"].pop("timestamp", None)
                text = json.dumps(doc, sort_keys=True, indent=2)
                text = text.replace("path+" + stage.resolve().as_uri() + "#", "urn:cargo:")
                require("file:///" not in text and str(stage) not in text, "local path in SBOM")
                raw = (text + "\n").encode()
            output.writestr(member, raw)
            hashed = base64.urlsafe_b64encode(hashlib.sha256(raw).digest()).decode().rstrip("=")
            rows.append(f"{member.filename},sha256={hashed},{len(raw)}\n")
        output.writestr(record, "".join(rows) + record.filename + ",,\n")
    path.with_suffix(".tmp").replace(path)


# [stest->feat~C-776~1] [stest->feat~C-1347~1]
def smoke(folder, manifest):
    sys.path.insert(0, str(ROOT / "tests"))
    import product

    path = (folder / manifest["filename"]).resolve()
    require(digest(path.read_bytes()) == manifest["sha256"], "wheel changed before install")
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        tools = root / "tools"
        env = dict(PATH=os.environ["PATH"], HOME=work, UV_TOOL_DIR=str(tools),
                   UV_TOOL_BIN_DIR=str(root / "bin"), UV_PYTHON_DOWNLOADS="never")
        uv = ["uv", "--no-config", "--offline", "--no-cache", "tool"]
        project = root / "project"
        project.mkdir()
        before = product.inventory(project)
        subprocess.run([*uv, "install", "--no-index", "--python", sys.executable, path],
                       env=env, cwd=project, check=True)
        program = root / "bin/froga"
        require(program.resolve().is_relative_to(tools) and digest(program.read_bytes()) == manifest["binary"],
                "installed executable differs from the wheel")
        build.check(program)
        # The wheel carries every package of this revision.
        names = {path.stem for path in (ROOT / "packages").glob("*.json")} | {"base", "guidance", "ai-act"}
        for name in sorted(names):
            carried = build.validate((ROOT / f"packages/{name}.json").read_bytes())
            require(json.dumps(carried, ensure_ascii=False).encode() in program.read_bytes(), f"{name} package missing or changed")
        for method in ("test_cases", "test_tutorial", "test_filesystem", "test_schema_rejects_bad_output"):
            case = product.Product(method)
            case.program = program
            getattr(case, method)()
        tutorials = {}
        for lang in ("es", "en"):
            tutorial = (ROOT / f"docs/{lang}/status/tutorial.md").read_text()
            expected, = re.findall(r"^`{3}console\n\$ froga status\n([^\n]+\n)`{3}$", tutorial, re.M)
            require(product.run(program, project, ["status"]) == (0, expected.encode()), "tutorial mismatch")
            tutorials[lang] = dict(wheel=manifest["sha256"], stdout=digest(expected.encode()), exit=0)
        subprocess.run([*uv, "uninstall", "froga"], env=env, cwd=project, check=True)
        require(not program.exists() and product.inventory(project) == before, "uninstall modified the project")
        return tutorials


# [impl->feat~C-776~1]
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["build", "check"])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--release", action="store_true")
    parser.add_argument("--signers", type=Path)
    parser.add_argument("--signature", type=Path)
    parser.add_argument("--inventory", type=Path, required=True)
    args = parser.parse_args()
    ver = identify(args.tag, args.sha, args.release)
    if args.mode == "build":
        require(not git("ls-files", "--others", "--exclude-standard"), "unexpected build inputs")
        require(not args.inventory.exists(), "an inventory already exists")
        if args.release:
            require(args.signature and args.signers, "release signature required")
            assemble(args.folder, args.signature, args.signers)
        else:
            rehearsal(args.folder)
    manifest = inspect_wheel(args.folder, ver)
    manifest.update(revision=args.sha, tree=git("rev-parse", "HEAD^{tree}"), tag=args.tag)
    if args.mode == "check":
        recorded = json.loads(args.inventory.read_bytes())
        tutorials = recorded.pop("tutorials")
        require(recorded == manifest, "inventory mismatch")
    subprocess.run(["twine", "check", "--strict", args.folder / manifest["filename"]], check=True)
    manifest["tutorials"] = smoke(args.folder, manifest)
    if args.mode == "check":
        require(manifest["tutorials"] == tutorials, "tutorial evidence mismatch")
    if args.mode == "build":
        args.inventory.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    print(json.dumps(manifest))


# [stest->feat~C-647~1]
def rehearsal(folder):
    with tempfile.TemporaryDirectory() as work:
        key = Path(work) / "key"
        signers, signature = key.with_suffix(".allowed"), key.with_suffix(".sig")
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "local", "-f", key],
                       check=True)
        signers.write_text(build.IDENTITY + " " + key.with_suffix(".pub").read_text())
        packages = sorted((ROOT / "packages").glob("*.json"))
        signature.write_bytes(b"".join(subprocess.check_output(
            ["ssh-keygen", "-q", "-Y", "sign", "-n", build.NAMESPACE, "-f", key],
            input=package.read_bytes()) for package in packages))
        assemble(folder, signature, signers)


if __name__ == "__main__":
    main()
