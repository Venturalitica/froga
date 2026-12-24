# Command reference

This reference covers the initial check in the local alpha. For the full workflow, see [what froga is and how a release is approved](explanation.md).

<!-- api -->
`froga status` reads the current directory. It accepts no options or extra arguments.

| Exit | State | Meaning |
|---|---|---|
| 0 | `unconfigured` | No `froga.yaml` entry exists. The result lists the base package and setup requirements. |
| 2 | `unavailable` | A configuration entry exists or its absence could not be established. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. Discard any partial output. |

The JSON format is `1.0`. The experimental protocol is `0`. The base package is `froga/base`, version `0.1.0-dev`.
This command does not return codes 1, 3, 4 or 5.
<!-- api -->

## Base package and output

The [example definition](../../../packages/base.json) is licensed under EUPL-1.2. All six fields are required. Additional fields, anchors and coverage maps are not allowed.

| Field | Value |
|---|---|
| `id` | `froga/base` |
| `version` | Three dot-separated numbers with an optional `-dev` suffix |
| `license` | `EUPL-1.2` |
| `requires_usage_license` | Boolean. A usage license is required when true. |
| `requires_attested_approval` | Boolean. Attested approval is required when true. |
| `requires` | A nonempty list of distinct entries from `acts`, `signatures` and `raci`. The latter requires `initial_raci`. |

The build verifies an SSH signature over the exact file bytes for identity `froga-package` and namespace `froga-base-v1`. The trusted OpenSSH allowed signers file must authorize that identity with the release workflow's key. The command uses the embedded package.

[JSON response schema](../../../schemas/status-1.0.json)

## Local alpha installation

| Item | Value |
|---|---|
| Executable | `0.5.0a1` |
| Platform | Linux x86-64 with glibc 2.28 or later |
| Installation | Python 3.11 or later and uv |
| Source tests | Rust 1.95.0, Git, OpenSSH and jsonschema 4.x |

The wheel contains the executable. The ZIP contains source, instructions, the requirements matrix and results. SHA256SUMS identifies both files. The CLI and the base package have separate versions.

---

[Get started](tutorial.md) · [Remove froga](how-to.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
