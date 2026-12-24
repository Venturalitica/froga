"""Build the offline CLI from an authenticated, built-in base package."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
IDENTITY = "froga-package"
NAMESPACE = "froga-base-v1"


# [impl->feat~C-1383~1]
def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"froga/base: duplicate {key}")
        result[key] = value
    return result


# [impl->feat~C-1274~1] [impl->feat~C-1383~1] [impl->feat~C-1407~1]
def validate(data):
    package = json.loads(data.decode("utf-8"), object_pairs_hook=unique)
    fields = {"id", "version", "license", "requires",
              "requires_usage_license", "requires_attested_approval"}
    if not isinstance(package, dict):
        raise ValueError("froga/base: expected an object")
    if set(package) != fields:
        raise ValueError(f"froga/base: unexpected or missing fields {sorted(set(package) ^ fields)}")
    if package["id"] != "froga/base":
        raise ValueError("froga/base: invalid id")
    if package["license"] != "EUPL-1.2":
        raise ValueError("froga/base: invalid license")
    for field in ("requires_usage_license", "requires_attested_approval"):
        if type(package[field]) is not bool:
            raise ValueError(f"froga/base: invalid {field}")
    version = package["version"]
    if not isinstance(version, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-dev)?", version):
        raise ValueError("froga/base: invalid version")
    rules = package["requires"]
    if (not isinstance(rules, list) or not rules
            or any(rule not in ("acts", "signatures", "raci") for rule in rules)
            or len(set(rules)) != len(rules)):
        raise ValueError("froga/base: invalid requires")
    return package


# [impl->feat~C-647~1]
def load(data, signature, signers):
    checked = subprocess.run(
        ["ssh-keygen", "-Y", "verify", "-f", signers, "-I", IDENTITY,
         "-n", NAMESPACE, "-s", signature],
        input=data, capture_output=True, timeout=10,
    )
    if checked.returncode:
        raise ValueError("froga/base: invalid signature or signer")
    return validate(data)


# [impl->feat~C-1275~1] [impl->feat~C-493~1] [impl->feat~C-1407~1]
def embed(package):
    missing = ["froga.yaml"]
    if "raci" in package["requires"]:
        missing.append("initial_raci")
    # Only validated strings from the restricted format reach the Rust compiler.
    return f"""
const BASE: Package = Package {{
    name: {json.dumps(package["id"])},
    version: {json.dumps(package["version"])},
    requirements: &{json.dumps(package["requires"])},
    missing: &{json.dumps(missing)},
    license: {json.dumps(package["license"])},
    requires_usage_license: {json.dumps(package["requires_usage_license"])},
    requires_attested_approval: {json.dumps(package["requires_attested_approval"])},
}};
""".encode()


# [impl->feat~C-647~1] [impl->feat~C-1275~1]
def compile_cli(data, signature, signers, output):
    package = load(data, signature, signers)
    with tempfile.TemporaryDirectory() as work:
        source = Path(work)
        for name in ("main.rs", "base.rs"):
            content = (ROOT / "src" / name).read_bytes()
            if name == "base.rs":
                content += embed(package)
            (source / name).write_bytes(content)
        subprocess.run(["rustc", "--edition=2024", "-O", "main.rs", "-o",
                        output.resolve()], cwd=source, check=True)


# [impl->feat~C-647~1]
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--signers", type=Path, required=True)
    parser.add_argument("--signature", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=Path("froga"))
    args = parser.parse_args()
    compile_cli((ROOT / "packages/base.json").read_bytes(),
                args.signature, args.signers, args.output)


if __name__ == "__main__":
    main()
