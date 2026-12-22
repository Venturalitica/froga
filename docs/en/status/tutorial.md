# Get started

In this tutorial you will check what froga needs before you start collecting decisions and tests for a release. If you are new to froga, read [what an evidence record is](explanation.md).

Inspect a fresh directory. Build the executable using the [README](../../../README.md), then start at the source root.

```sh
export PATH="$PWD:$PATH"
mkdir -p empty-example
cd empty-example
```

```console
$ froga status
{"format_version":"1.0","protocol_version":0,"state":"unconfigured","packages":[{"id":"froga/base","version":"0.1.0-dev","requires":["acts","signatures","raci"]}],"missing":["froga.yaml","initial_raci"]}
```

Find `froga/base` in the package list. It is available without an activation step. The `missing` field lists the configuration and initial assignment of responsibilities. Run `ls -a` to check that the command created no files.

Check that `froga/base` appears once. Its version identifies the rules embedded at build time.

---

[Detect an unconfigured directory](how-to.md) · [Command reference](reference.md) · [What an evidence record is and why responsibilities come first](explanation.md) · [Español](../../es/status/tutorial.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
