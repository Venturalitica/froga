# Install froga and inspect an empty directory

froga is a quality assurance tool for teams developing regulated products that use high-risk artificial intelligence.

In this tutorial you will check the alpha files, install the tool and see what is missing from the project setup. You do not need a Rust compiler. Read [how a release is approved](explanation.md) to see where this first check fits in.

## 1. Collect the files

Use Linux x86-64 with glibc 2.28 or later, Python 3.11 or later, uv, Bash, unzip, sha256sum, Git, OpenSSH 8.9 or later and OpenSSL. Download the wheel from [PyPI](https://pypi.org/project/froga/0.5.0a4/#files). Download the validation ZIP and SHA256SUMS from the [GitHub release](https://github.com/Venturalitica/froga/releases/tag/v0.5.0-alpha.4). Save all three files in a new directory. Digests detect changes but cannot identify the author on their own.

## 2. Check and install

Open a terminal in that directory and run the entire block in Bash. Stop if a check fails. Stay in the same shell for the next steps.

```sh
set -eu
sha256sum --check SHA256SUMS
unzip -q froga-0.5.0a4-validation.zip
bundle="$PWD/validation"
wheel="$PWD/froga-0.5.0a4-py3-none-manylinux_2_28_x86_64.whl"
python3 -I "$bundle/validate.py" --wheel "$wheel"
export UV_TOOL_DIR="$(mktemp -d)"
export UV_TOOL_BIN_DIR="$(mktemp -d)"
export PATH="$UV_TOOL_BIN_DIR:$PATH"
uv --offline --no-cache tool install --no-index "$wheel"
python3 -I "$bundle/validate.py" --binary "$UV_TOOL_BIN_DIR/froga"
cd "$(mktemp -d)"
set +eu
```

## 3. Check the status

```console
$ froga status
{"format_version":"1.2","missing":["froga.yaml","initial_raci"],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"state":"unconfigured"}
```

Find `froga/base` in the package list. It is available without an activation step. The `missing` field lists the configuration and initial assignment of responsibilities. Run `ls -a` to check that the command created no files.

Exit code 0 means the query succeeded. Your project still needs configuration. [Remove the temporary installation](how-to.md) when you finish.

Next, [set up the repository of a product and say who answers for it](../init/tutorial.md). Two tutorials later you will propose its description.

---

[Remove froga](how-to.md) · [Command reference](reference.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/tutorial.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
