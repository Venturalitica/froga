# froga record reference

<!-- api -->
`froga record NUMBER [--system FOLDER]` reads a merged pull request on GitHub and writes down who merged its act. Run it in the updated default branch of the repository. It never asks questions and does not write in the local folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `recorded` | The merge record is in the default branch. `pull_request` appears if this run added it. |
| 1 | `rejected` | froga cannot record that merge. `rejection` gives the reason. Nothing was written. |
| 2 | `unavailable` | The dossier could not be read, it fixes another engine version, or GitHub did not complete a request. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. The merge record can exist. |
| 4 | `requires_person` | A variable is missing, or a person has to merge the request in `pull_request`. |

`branch` appears whenever the branch of the merge record exists or can exist.

The JSON format is `1.1`. The experimental protocol is `1`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/record-1.1.json)

## The file it writes

One file for each merge, `.froga/merges/NUMBER.json`. It enters through the branch `froga/att/NUMBER` and its own pull request.

| Field | Value |
|---|---|
| `forge_account` | The account that merged: forge, server, permanent number and name at that moment |
| `merged_head` | The commit that was merged |
| `node_id` | The identity of the act |
| `request` | The number of the pull request |

froga compares accounts by their number, because a name can change hands.

## What froga checks before writing

- The pull request is merged into the default branch.
- Its branch belongs to this repository and has the name of an act.
- The pull request itself added the file of that act.
- It changed nothing else that the dossier already had, and brought no merge record.
- If a merge record with that number exists, it says the same as GitHub.

`packages` gives the packages that are active before the new record. If the act activates a package, `froga status` shows it when the record is merged.

## Who has to merge

The organisation owner merges the first act. The person with the `A` of its type merges each of the others.

## Environment

GitHub Actions sets the first two variables.

| Variable | Use |
|---|---|
| `GITHUB_REPOSITORY` | Required. `OWNER/NAME` of the repository. |
| `GITHUB_SERVER_URL` | Optional. By default, `https://github.com`. |
| `GITHUB_TOKEN` | Required. Needs to write contents and pull requests. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Optional. The same as in [froga init](../init/reference.md). |

---

[Record who merges](tutorial.md) · [Complete or correct a merge record](how-to.md) · [What a merge proves](explanation.md) · [Español](../../es/record/reference.md)

C-6 · C-278 · C-1422
