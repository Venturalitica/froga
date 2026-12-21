# Command reference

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

---

[Get started](tutorial.md) · [Detect an unconfigured directory](how-to.md) · [What an evidence record is and why responsibilities come first](explanation.md) · [Español](../../es/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427
