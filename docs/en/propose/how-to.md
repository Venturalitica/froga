# Correct or repeat a proposal

`froga propose` answers with one line of JSON. Look at `state` first, and then at the reason.

## The content of the act is not valid

With `act_content_not_valid`, `defects` has one entry for each field. Correct them all and repeat. Nothing was written.

| `code` of the defect | What to do |
|---|---|
| `field_missing` | An active package asks for that field, and it is absent or empty. Write it. |
| `field_not_valid` | The value does not have the shape of the field. `froga status --catalog` gives its `shape`. |
| `field_not_known` | No active package declares that field for this act type. Check the name, or activate its package first. froga writes `form_version` and `engine_version` itself. |

The shapes are `text`, `boolean` and `items`. A `text` cannot be empty. A `boolean` is `true` or `false`, without quotes. `items` is a list, and each entry has exactly an `id` and a `text`. Two entries cannot have the same `id`. If you do not have an optional fact, leave its field out.

`froga/base:contains_ai_system` is always necessary. Say `false` if the product contains no AI system.

## The command is rejected for another reason

| Reason | What to do |
|---|---|
| `initial_raci_not_recorded` | The folder has no acts. Check that you are in the default branch, and `--system`. If it is a new system, start with [froga init](../init/tutorial.md). |
| `record_not_admitted` | Run `froga status` and correct what it says. |
| `acts_awaiting_approval` | An act in your copy has no merge record. If you are in the branch of a proposal, go back to the default branch. Otherwise, wait for the workflow to finish, run `git pull` and repeat. If the merge record is still missing, [complete it](../record/how-to.md). |
| `copy_out_of_date` | Your copy and the default branch do not say the same: an act, a merge record, the letters, the accounts or the engine version. Go to the default branch, run `git pull` and repeat. If it still happens, check that you are at the root of the repository, that `--system` gives the folder of the system, and that `GITHUB_REPOSITORY` does not name another repository. |
| `act_already_proposed` | Another act of this system waits in an open pull request, and it could change what yours has to say. Merge it and wait for its merge record, or close it. Then repeat. |
| `proposer_without_identity` | The dossier does not link the account of the token to any person. Use the token of a person in the dossier. |
| `proposer_not_responsible` | That person does not have the `R` for this act type. Ask a person who has it to propose the act. If nobody has it, do what the next row says. |
| `act_without_accountable` | Nobody has the `A` for this act type, so nobody could approve it. This version cannot add letters. Close the open pull requests of other acts, [undo every act](../record/how-to.md), and repeat `froga init` with the letters of that type. |
| `raci_change_not_supported` | This version admits only the initial assignment of letters. |
| `act_type_not_active`, `package_not_carried`, `package_not_loaded`, `dependency_not_active` | [See what to do](../status/how-to.md) when froga does not admit a package or a type. |

## Data is missing

With `requires_person`, `missing` lists what to supply.

- `act.json` means that you did not name a file.
- `type` means that the file does not say the act type.
- `froga.yaml` means that the file is absent, or that the name of the system cannot be shown. A name has at most 100 characters, and no backtick, vertical bar, line break or invisible sign.
- `repository` means that the repository is not on the server in `GITHUB_SERVER_URL`, or that `GITHUB_REPOSITORY` is not valid.
- `GITHUB_TOKEN` is a variable of the terminal.

## The repository has changed its name

Give the new name. It must be the same repository:

```sh
export GITHUB_REPOSITORY=acme/new-name
froga propose act.json
```

## Prepare a standard

This version contains no standard yet. When one arrives, this is how it works.

A standard says which fact makes it applicable to a product. `activations`, in `froga status --catalog`, gives that fact in `needs`. You can state it in the product description before you activate the standard. froga does not accept other fields of a package that is not active.

## Change a description

Propose a complete description again. `froga status` shows the last approved one, and the history keeps the earlier ones.

## GitHub does not answer as expected

With `forge_refused`, look at `http_status`. If the answer includes `branch`, look on GitHub for that branch and its pull request. If there is no pull request, delete the branch before you repeat.

- 301 means that the repository has a new name. [Give it](#the-repository-has-changed-its-name).
- With `act_file_not_read`, check the path of the file. With `act_file_not_valid`, check that it is JSON.
- With `forge_answer_not_valid`, the answer lacks something. It also happens if a folder of the dossier has 1,000 files or more, because GitHub cuts the list.
- `configuration_not_read` is explained in [froga status](../status/how-to.md), and `engine_version_mismatch` in [froga record](../record/how-to.md).

The other reasons are the same as in [froga init](../init/how-to.md).

---

[Describe the product](tutorial.md) · [froga propose reference](reference.md) · [Why the product is described first](explanation.md) · [Español](../../es/propose/how-to.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
