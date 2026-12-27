"""Read-only checks on the two distribution indexes. Never uploads or replaces a file."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import build_opener, HTTPRedirectHandler

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import wheel

REPO = "Venturalitica/froga"
# Twenty minutes. On 2026-12-25 the resolver took up to thirteen to list a new version.
ATTEMPTS = 61
WORKFLOW = "publish-froga-pypi.yml"
HOSTS = {"testpypi": ("test.pypi.org", "test-files.pythonhosted.org"),
         "pypi": ("pypi.org", "files.pythonhosted.org")}


class Direct(HTTPRedirectHandler):
    # [impl->feat~C-776~1]
    def redirect_request(self, *args):
        raise ValueError("unexpected redirect")


# [impl->feat~C-776~1]
def fetch(url):
    with build_opener(Direct()).open(url, timeout=30) as response:
        wheel.require(response.status == 200, "unexpected response")
        data = response.read((64 << 20) + 1)
        wheel.require(len(data) <= 64 << 20, "oversized response")
        return data


# [impl->feat~C-776~1]
def metadata(index, manifest, payload):
    item, = payload["urls"]
    url = urlsplit(item["url"])
    wheel.require(payload["info"]["name"] == "froga" and payload["info"]["version"] == manifest["version"]
                  and item["filename"] == manifest["filename"] and item["packagetype"] == "bdist_wheel"
                  and item["yanked"] is False and item["digests"]["sha256"] == manifest["sha256"]
                  and url.scheme == "https" and url.netloc == HOSTS[index][1]
                  and url.path.endswith("/" + item["filename"]) and not url.query and not url.fragment,
                  "index identity or file mismatch")
    return item["url"]


# [impl->feat~C-319~1]
def verify_provenance(index, manifest, path, raw):
    from pypi_attestations import AttestationType, Distribution, Provenance
    from sigstore.verify import policy

    bundle, = Provenance.model_validate_json(raw).attestation_bundles
    publisher = bundle.publisher
    wheel.require(publisher.kind == "GitHub" and publisher.workflow == WORKFLOW
                  and publisher.repository == REPO and publisher.environment == index,
                  "unapproved publisher")
    ref = "refs/tags/" + manifest["tag"]
    repo = "https://github.com/" + REPO
    rules = policy.AllOf([
        policy.OIDCIssuerV2("https://token.actions.githubusercontent.com"),
        policy.OIDCSourceRepositoryURI(repo), policy.OIDCSourceRepositoryRef(ref),
        policy.OIDCSourceRepositoryDigest(manifest["revision"]),
        policy.OIDCBuildConfigURI(f"{repo}/.github/workflows/{WORKFLOW}@{ref}"),
    ])
    dist = Distribution.from_file(path)
    kinds = [attestation.verify(rules, dist)[0] for attestation in bundle.attestations]
    wheel.require(AttestationType.PYPI_PUBLISH_V1 in kinds, "missing publication attestation")


# [impl->feat~C-776~1]
def check(index, manifest, folder):
    host = HOSTS[index][0]
    ver = manifest["version"]
    base = f"https://{host}"
    data = json.loads(fetch(f"{base}/pypi/froga/{ver}/json"))
    url = metadata(index, manifest, data)
    raw = fetch(url)
    wheel.require(wheel.digest(raw) == manifest["sha256"], "download changed")
    name = manifest["filename"]
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        path = root / name
        path.write_bytes(raw)
        proof = fetch(f"{base}/integrity/froga/{ver}/{name}/provenance")
        verify_provenance(index, manifest, path, proof)
        # Resolve against just this index. Do not execute anything from the resolver.
        lock = root / "exact.txt"
        lock.write_text(f"froga=={ver} --hash=sha256:{manifest['sha256']}\n")
        try:
            subprocess.run(["uv", "--no-config", "--no-cache", "pip", "install", "--no-deps",
                            "--only-binary", ":all:", "--require-hashes", "--default-index", base + "/simple/",
                            "--python", sys.executable, "--target", root / "resolved", "-r", lock],
                           env=dict(PATH=os.environ["PATH"], HOME=work, UV_PYTHON_DOWNLOADS="never"),
                           cwd=root, check=True)
        except subprocess.CalledProcessError as error:
            # The index can serve the file minutes before its resolver lists the version. main() repeats.
            raise TimeoutError("uv cannot install this version from the index: its own message says why") from error
        wheel.require(wheel.digest((root / "resolved/bin/froga").read_bytes()) == manifest["binary"],
                      "resolver returned a different executable")
        wheel.require(wheel.smoke(root, manifest) == manifest["tutorials"], "tutorial evidence mismatch")
        folder.mkdir(exist_ok=False)
        (folder / name).write_bytes(raw)
        (folder / "provenance.json").write_bytes(proof)


# [impl->feat~C-776~1]
def available(index, ver):
    try:
        fetch(f"https://{HOSTS[index][0]}/pypi/froga/{ver}/json")
    except HTTPError as exc:
        if exc.code == 404:
            return
        raise
    raise ValueError("version already exists; reconcile the original inventory before continuing")


# [impl->feat~C-776~1]
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("index", choices=HOSTS)
    parser.add_argument("inventory", type=Path)
    parser.add_argument("--available", action="store_true")
    args = parser.parse_args()
    manifest = json.loads(args.inventory.read_bytes())
    version = wheel.identify(manifest["tag"], manifest["revision"], True)
    wheel.require(version == manifest["version"] and manifest["filename"] ==
                  f"froga-{version}-py3-none-{wheel.PLATFORM}.whl", "unexpected filename")
    wheel.require(args.index != "pypi" or "rc" not in version, "RC is trial-only")
    if args.available:
        return available(args.index, version)
    for attempt in range(ATTEMPTS):
        try:
            return check(args.index, manifest, Path("verified"))
        except (URLError, TimeoutError) as error:
            if isinstance(error, HTTPError) and error.code not in (404, 429) and error.code < 500:
                raise
            if attempt == ATTEMPTS - 1:
                raise
            time.sleep(20)


if __name__ == "__main__":
    main()
