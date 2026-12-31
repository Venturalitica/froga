# froga record reference

<!-- api -->
`froga record NUMBER [--system FOLDER]` reads a pull request that is already merged on GitHub and writes down who opened it, who merged it, when, and what GitHub required. Run it in the updated default branch of the repository. It never asks questions and does not write in the local folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `recorded` | The merge record is in the default branch. `pull_request` appears if this run added it. |
| 1 | `rejected` | froga cannot record that merge. `rejection` gives the reason. Nothing was written. |
| 2 | `unavailable` | The dossier could not be read, it fixes another engine version, or GitHub did not complete a request. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. The merge record can exist. |
| 4 | `requires_person` | A variable is missing, or a person has to merge the request in `pull_request`. |

`branch` appears whenever the branch of the merge record exists or can exist.

The JSON format is `1.2`. The experimental protocol is `2`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/record-1.2.json)

## The file it writes

One file for each merge, `.froga/merges/NUMBER.json`. It enters through the branch `froga/att/NUMBER` and its own pull request.

| Field | Value |
|---|---|
| `forge_account` | The account that merged: forge, server, permanent number, name at that moment, and `agent`: whether GitHub says that a program uses it |
| `opened_by` | The same about the account that opened the pull request. It is absent if GitHub no longer knows it. |
| `merged_at` | When GitHub says that it was merged |
| `protections` | What GitHub said that the default branch required when froga wrote the record: `review_by_another_account`, `second_factor`, both or none |
| `merged_head` | The commit that was merged |
| `node_id` | The identity of the act |
| `request` | The number of the pull request |

froga compares accounts by their number, because a name can change hands.

`review_by_another_account` means that the branch needs at least one approving review. `second_factor` means that the GitHub organisation requires two-factor authentication from its members. A protection that froga could not read is absent, so an empty list does not prove that there was none. The token of the workflow can read the rules of a ruleset. It cannot read an older branch protection, nor whether the organisation requires a second factor. To have the review in the record, use a ruleset. An administrator can be allowed to skip a protection, and the record does not say so.

## What froga checks before writing

- The pull request is merged into the default branch.
- Its branch belongs to this repository and has the name of an act.
- The pull request itself added the file of that act.
- The commits of the pull request are in the default branch, as they were. This does not apply to an act of 0.5.0a3.
- If the act assigns letters, each account that it brings has on GitHub the number that the act says. The approver read the name, and froga goes by the number.
- It changed or added nothing else in the dossier, or in the one of another system. There are two exceptions: the first act brings the other files of its own dossier, and a version change changes `.froga/engine.json`.
- If a merge record with that number exists, it says the same as GitHub. froga does not compare the protections, because they can change, or data that an earlier version did not write.

`packages` gives the packages that are active before the new record. If the act activates a package, `froga status` shows it when the record is merged.

## Who has to merge

The organisation owner merges the first act. The person with the `A` of its type merges each of the others, with the letters that were in force when it was merged. A program cannot approve. If GitHub says that a program uses the account that merged, `froga record` writes that down, and `froga status` does not admit it.

The time of the merge decides which letters were in force. If two merges have the same second, the order of the identities decides.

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

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
