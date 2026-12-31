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
| `act_changes_the_record` | The pull request also changes or adds other files of the dossier, or of the dossier of another system. Do not record it. Revert it and propose the act again. |
| `act_commits_not_merged` | The act was merged with squash or rebase, and its commits are not in the default branch. Do not record it. Revert it, propose the act again and merge it with a merge commit. [Allow only those](../approve/how-to.md#allow-merge-commits). |
| `merge_record_differs` | The default branch already has a merge record with that number, and your copy does not have it or says something else than GitHub. Update your copy and repeat. If it still differs, someone wrote that file by hand: find out who. |
| `account_does_not_match` | The act, of letters or of a key, links the name of an account to another number on GitHub, or the account no longer exists. If nobody changed the name of their account, someone changed the act by hand: find out who. Undo the act and propose it again. If you were writing an older record again and the account only changed its name, restore the file that you deleted. |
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
| `merged_act_missing` | A merge record names an act that is no longer there. If you undid the act, revert its merge record too. If nobody wanted to undo it, [put the act back](../status/how-to.md#somebody-changed-the-dossier-by-hand). |
| `merge_record_not_valid` | A file under `.froga/merges` is incomplete. Restore it from the history of the repository. |
| `merged_by_agent_account` | GitHub says that a program uses the account that merged. Undo the act and propose it again. The person with the `A` has to merge it, or the organisation owner if it is the first act. |
| `merged_by_its_proposer` | The organisation keeps the two duties apart, and one person opened and merged the pull request. Undo the act. Another person with the `R` has to propose it. |
| `proposer_not_recorded` | The organisation keeps the two duties apart, and the merge record does not say who opened the pull request. [Write the record again](#write-an-older-record-again). |
| `proposer_not_a_known_person` | The organisation keeps the two duties apart, and the pull request was opened by a program or by an account that the dossier links to nobody. Undo the act. A person with the `R` has to propose it. |
| `merge_time_not_recorded` | froga needs the order of some acts, and a merge record does not say when its act was merged. It needs it if the letters or the engine version changed, or somebody linked a key. It also does after two product descriptions, two classifications of one legislation, a deactivation or a dismissal. [Write the record again](#write-an-older-record-again). |
| `nobody_can_change_the_letters` | The organisation keeps the two duties apart, and only the person with the `A` of `froga/base:raci_assignment` has its `R`. If a later act assigned those letters, undo it. If they are the first letters, no later act can correct them: undo every act, and repeat [froga init](../init/tutorial.md) with the `R` for another person too. |
| `act_without_type`, `first_act_is_not_a_raci_assignment` | Somebody wrote or deleted a file of `.froga/acts` by hand. Restore it from the history. |
| `raci_not_valid`, `more_than_one_accountable`, `letter_without_forge_account` | Some letters lack something, give two people the `A` of one act type, or name a person without an account. If a later act assigned them, undo it. If they are the first letters, someone changed `.froga` by hand: restore it from the history. |
| `accounts_not_valid` | A change of letters takes an identity or an account that belongs to somebody already, or does not give one account with its name to each new person. Undo it. |

The reasons that start with `engine_version` are in [the version change](../propose/how-to.md#change-the-engine-version).

To undo an act, revert two pull requests: the one with the act and the one with its merge record. If later acts need it, undo them first, starting with the last one: an act needs the letters and the people that were there when it was merged. Then propose the act again and ask the right person to merge it. The history keeps both attempts.

Do this only with an act that froga does not admit. froga notices if an approved activation, deactivation, classification or dismissal disappears, and [stops admitting the dossier](../status/how-to.md#somebody-changed-the-dossier-by-hand). To change one of those, propose another act.

## Write an older record again

froga 0.5.0a3 did not write down who opened the pull request, nor when it was merged. For the acts of that version it is enough, unless a later version change does not name them. A later act needs the time in the cases of `merge_time_not_recorded`. It needs who opened the request if the organisation keeps the two duties apart.

1. Delete `.froga/merges/NUMBER.json` with a pull request and merge it.
2. On GitHub, delete the branch `froga/att/NUMBER` if it is still there.
3. Update your copy and run `froga record NUMBER` again. froga asks GitHub and writes the complete record.

If `froga status` still says `proposer_not_recorded`, GitHub no longer knows who opened it. Undo the act and propose it again.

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

With `engine_version_mismatch`, use the version in `engine_version`. The workflow and your terminal have to use the same one. To go on with a newer version, [change the version](../propose/how-to.md#change-the-engine-version).

---

[Record who merges](tutorial.md) · [froga record reference](reference.md) · [What a merge proves](explanation.md) · [Español](../../es/record/how-to.md)

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
