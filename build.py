"""Build the offline CLI from authenticated, built-in packages."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
IDENTITY = "froga-package"
NAMESPACE = "froga-base-v1"
BASE = "froga/base"
GUIDANCE = "froga/guidance"
AI_ACT = "froga/ai-act"


# [impl->feat~C-1383~1]
def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"froga/base: duplicate {key}")
        result[key] = value
    return result


# [impl->feat~C-1274~1] [impl->feat~C-1383~1] [impl->feat~C-1407~1] [impl->feat~C-1455~1]
def validate(data):
    """Check what every package declares about itself. The engine checks the rest when it loads the package."""
    package = json.loads(data.decode("utf-8"), object_pairs_hook=unique)
    if not isinstance(package, dict):
        raise ValueError("package: expected an object")
    name = package.get("id")
    if not isinstance(name, str) or not re.fullmatch(r"[a-z0-9-]+/[a-z0-9-]+", name):
        raise ValueError("package: invalid id")
    if not isinstance(package.get("license"), str) or not package["license"].strip():
        raise ValueError(f"{name}: invalid license")
    for field in ("requires_usage_license", "requires_attested_approval"):
        if type(package.get(field)) is not bool:
            raise ValueError(f"{name}: invalid {field}")
    version = package.get("version")
    if not isinstance(version, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-dev)?", version):
        raise ValueError(f"{name}: invalid version")
    if name == BASE:
        governance(package)
    if name in (GUIDANCE, AI_ACT):
        free(package)
    if name == AI_ACT and package.get("regulated_product_legislation") is not True:
        raise ValueError(f"{AI_ACT}: regulated_product_legislation must be true")
    return package


# [impl->feat~C-1274~1] [impl->feat~C-1383~1]
def governance(package):
    """The base package asks for governance, and for the facts that every product description states."""
    fields = {"id", "version", "license", "requires", "types", "fields",
              "requires_usage_license", "requires_attested_approval"}
    if set(package) != fields:
        raise ValueError(f"{BASE}: unexpected or missing fields {sorted(set(package) ^ fields)}")
    if package["license"] != "EUPL-1.2":
        raise ValueError(f"{BASE}: invalid license")
    rules = package["requires"]
    if (not isinstance(rules, list) or not rules
            or any(rule not in ("acts", "signatures", "raci") for rule in rules)
            or len(set(rules)) != len(rules)):
        raise ValueError(f"{BASE}: invalid requires")


# [impl->feat~C-1393~1] [impl->feat~C-1438~1]
def free(package):
    """Anybody can use the guidance from froga and the classes of a legislation, and without a control plane."""
    if package["license"] != "EUPL-1.2":
        raise ValueError(f"{package['id']}: invalid license")
    for field in ("requires_usage_license", "requires_attested_approval"):
        if package[field]:
            raise ValueError(f"{package['id']}: {field} must be false")


# [impl->feat~C-647~1]
def released(signatures, signers):
    """Every package that froga publishes, each with its own signature, in the order of the names of the files."""
    paths = sorted((ROOT / "packages").glob("*.json"))
    blocks = re.findall(r"-----BEGIN SSH SIGNATURE-----\n.*?-----END SSH SIGNATURE-----\n?", signatures.read_text(), re.S)
    if len(blocks) != len(paths):
        raise ValueError(f"package: expected {len(paths)} signatures, found {len(blocks)}")
    with tempfile.TemporaryDirectory() as work:
        signed = []
        for path, block in zip(paths, blocks):
            signature = Path(work) / (path.stem + ".sig")
            signature.write_text(block.rstrip("\n") + "\n")
            signed.append(load(path.read_bytes(), signature, signers))
    return signed


# [impl->feat~C-647~1]
def load(data, signature, signers):
    checked = subprocess.run(
        ["ssh-keygen", "-Y", "verify", "-f", signers, "-I", IDENTITY,
         "-n", NAMESPACE, "-s", signature],
        input=data, capture_output=True, timeout=10,
    )
    if checked.returncode:
        raise ValueError("package: invalid signature or signer")
    return validate(data)


# [impl->feat~C-1275~1] [impl->feat~C-1284~1] [impl->feat~C-1407~1]
def embed(*packages):
    names = [package["id"] for package in packages]
    if BASE not in names or len(set(names)) != len(names):
        raise ValueError(f"package: expected {BASE} and no repeated package")
    # JSON inside a JSON string is also a Rust string: no control character is left to escape.
    sources = [json.dumps(json.dumps(package, ensure_ascii=False), ensure_ascii=False) for package in packages]
    return f"\npub const SOURCES: &[&str] = &[{', '.join(sources)}];\n".encode()


# [impl->feat~C-1275~1] [impl->feat~C-643~1]
def stage(folder, *packages):
    """Copy what Cargo compiles, with the authenticated packages embedded."""
    for name in ("Cargo.toml", "Cargo.lock"):
        shutil.copyfile(ROOT / name, folder / name)
    shutil.copytree(ROOT / "src", folder / "src")
    with (folder / "src/base.rs").open("ab") as stream:
        stream.write(embed(*packages))


# [impl->feat~C-647~1] [impl->feat~C-1275~1] [impl->feat~C-643~1]
def compile_cli(packages, output, target=None, checked=True):
    """Build with these packages, whose signatures are already checked.

    Only the tests use an executable that carries packages that the engine does not load.
    """
    with tempfile.TemporaryDirectory() as work:
        folder = Path(work)
        stage(folder, *packages)
        target = target or folder / "target"
        subprocess.run(["cargo", "build", "--release", "--locked", "--quiet",
                        "--target-dir", target], cwd=folder, check=True)
        if checked:
            check(target / "release/froga")
        shutil.copy(target / "release/froga", output.resolve())


# [impl->feat~C-1288~1] [impl->feat~C-1275~1]
def check(program):
    """Ask the engine itself: a package that it does not load must not reach anybody."""
    with tempfile.TemporaryDirectory() as work:
        out = subprocess.check_output([program.resolve(), "status", "--catalog"], cwd=work, timeout=10)
    answer = json.loads(out)
    if answer["catalog"]["not_loaded"]:
        raise ValueError(f"package: not loaded {answer['catalog']['not_loaded']}")


# [impl->feat~C-647~1]
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--signers", type=Path, required=True)
    parser.add_argument("--signature", type=Path, required=True, help="the signatures of the packages, one after another")
    parser.add_argument("--output", type=Path, default=Path("froga"))
    args = parser.parse_args()
    compile_cli(released(args.signature, args.signers), args.output)


if __name__ == "__main__":
    main()
