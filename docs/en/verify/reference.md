# froga verify reference

<!-- api -->
`froga verify ACT --fingerprint FINGERPRINT [--system FOLDER]` checks that the key with that fingerprint signed the approval of an act. Run it at the root of the copy of the repository. `ACT` is the identity of the act. `FINGERPRINT` begins with `SHA256:` and has 43 more characters, as `ssh-keygen -l` shows it. It goes before `--system`. froga does not use the network or any credential, never asks questions and writes nothing.

| Exit | State | Meaning |
|---|---|---|
| 0 | `verified` | That key signed the approval, and it is a key of the person who merged. |
| 1 | `rejected` | The check does not prove it. `rejection` gives the reason. |
| 2 | `unavailable` | The dossier or its history could not be read, the history was altered, or the dossier fixes another engine version. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. Without a fingerprint there is no check. |
| 2 | No reliable JSON | Writing to standard output failed. |

With `verified`, the answer has these fields:

| Field | Value |
|---|---|
| `act`, `content` | The act, and what it says |
| `fingerprint` | The fingerprint that you gave, which is the one of the key that signed |
| `signer` | The person who has that key in the dossier, the account that the key came from and the act that linked it |
| `revision` | The signed commit |
| `approved_revision` | The commit before it, with the same files |
| `approval` | The approval, as [`froga status`](../status/reference.md) gives it: `personal_signature` for the signature, `account` for the account that merged and `attested` for the seal. The accounts, `opened_by` and `self_approved` are what the dossier says. |

The JSON format is `1.2`. The experimental protocol is `2`.
This command does not return codes 3, 4 or 5.
<!-- api -->

[JSON response schema](../../../schemas/verify-1.2.json)

## What froga checks

- The engine admits the dossier, as in `froga status`.
- The name of each object of the history that it reads corresponds to what the object holds. froga reads every commit and, in the branch of each act, the act and the folders that it needs to compare. Git alone does not notice such a change.
- The last commit of the branch of the act has a valid signature, changes no file and says that it approves that act.
- The key was in the dossier before the approval, and belongs to the person who merged.
- What the act says now is what it said in the signed commit.
- The fingerprint of the key is the one that you gave.

---

[Check who signed an approval](tutorial.md) · [Solve a check that fails](how-to.md) · [What the check proves](explanation.md) · [Español](../../es/verify/reference.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
