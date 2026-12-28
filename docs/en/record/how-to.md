# Complete or correct a merge record

`froga record` answers with one line of JSON, which you will find in the log of the workflow. Look at `state` first, and then at the reason.

## The workflow did not run

You can record a merge later, from an updated copy of the default branch. Use a token like the one in [the first act](../init/tutorial.md) and the number of the pull request:

```sh
export GITHUB_REPOSITORY=acme/kiosk
froga record 7
```

If the merge was already recorded, froga says `recorded` and writes nothing.

## A person has to merge the pull request of the record

With `merge_of_the_record`, the rules of your default branch do not let the workflow merge. Open the address in `pull_request`, check that it only adds one file under `.froga/merges`, and merge it.

If `missing` lists `GITHUB_REPOSITORY` or `GITHUB_TOKEN`, that variable is empty or is not valid.

## The command is rejected

| Reason | What to do |
|---|---|
| `pull_request_not_merged` | The number does not exist or the pull request is not merged. Check the number. |
| `not_an_act_of_this_system` | The pull request did not add an act to this folder. Update your copy, and check the number and `--system`. It also happens if the act was merged into another branch. |
| `act_changes_the_record` | The pull request also changes files that the dossier already had, or brings a merge record of its own. Do not record it. Revert it and propose the act again. |
| `merge_record_differs` | The default branch already has a merge record with that number, and your copy does not have it or says something else than GitHub. Update your copy and repeat. If it still differs, someone wrote that file by hand: find out who. |
| `record_branch_exists` | An earlier attempt left its branch. If its pull request is open, check it and merge it. If there is none, delete the branch and repeat. |
| `control_plane_records_merges` | `froga.yaml` says that the system uses the control plane, which writes this record itself. |

## GitHub does not answer as expected

With `forge_refused`, look at `http_status`. 403 usually means that the workflow has no permission to write or to open pull requests. 409 means that someone changed the branch of the record: do not merge it, and find out who. If the answer includes `branch`, look on GitHub for that branch and its pull request before you repeat.

The other reasons are the same as in [froga init](../init/how-to.md).

## froga status does not admit the merge

| Reason | What it means and what to do |
|---|---|
| `merged_by_unlinked_account` | The dossier does not link the account that merged to any person. Undo the act. |
| `merged_without_accountable` | The person who merged is not the one who had to approve that act. Undo the act. |
| `act_merged_more_than_once` | Two merge records name the same act. Undo the act and both records. |
| `merged_act_missing` | A merge record names an act that is no longer there. If you undid the act, revert its merge record too. |
| `merge_record_not_valid` | A file under `.froga/merges` is incomplete. Restore it from the history of the repository. |
| `raci_change_not_supported` | This version admits only the initial assignment of letters. Undo the later one. |

To undo an act, revert two pull requests: the one with the act and the one with its merge record. Then propose the act again and ask the right person to merge it. The history keeps both attempts.

## Several products in one repository

Make a copy of the workflow for each product, with its own file name. Limit each copy to the acts of its folder, and give the same folder to the command:

```yaml
on:
  pull_request:
    types: [closed]
    paths: ['products/kiosk/.froga/acts/**']
```

```yaml
      - run: uvx --from froga==VERSION froga record "$NUMBER" --system products/kiosk
```

## The dossier fixes another engine version

With `engine_version_mismatch`, install the version in `engine_version`. The workflow and your terminal have to use the same one.

---

[Record who merges](tutorial.md) · [froga record reference](reference.md) · [What a merge proves](explanation.md) · [Español](../../es/record/how-to.md)

C-6 · C-278 · C-1422
