# Solve a check that fails

If froga does not say `verified`, the check does not prove that the person approved the act. The reason tells you what to ask for.

## The check is rejected

| Code | What to do |
|---|---|
| `fingerprint_does_not_match` | Check first that you typed it well. If you did, another key signed the approval. Ask for the fingerprint again, in a way that does not go through whoever gave you the copy. If it is the same, do not accept the approval. Do not take the fingerprint from the dossier itself: it always matches. |
| `approval_not_signed` | The person who merged did not sign. The approval has the merge on GitHub and nothing more. It also happens if another person signed, if somebody added a commit after the signature, or if that person had no key in the dossier yet. The first act is always like that. |
| `act_not_approved` | The act is in the dossier, and its merge record is not. Ask for a more recent copy. |
| `act_not_in_the_record` | No act has that identity. Look for it in `froga status`. Check that you are at the root of the copy. If the system is in a folder, give `--system`. |
| Another code, such as `act_changed_after_its_merge` | froga does not admit the dossier. Tell the organisation the code and ask them to correct it. These guides explain the codes: [status](../status/how-to.md), [record](../record/how-to.md) and [propose](../propose/how-to.md). |

## The copy cannot be read

- **`history_altered`.** What an object of the history holds does not match its name. The copy is damaged, or somebody changed it. Ask for another one, and do not accept this one.
- **`history_incomplete`.** The copy does not have all the commits. Ask for a complete one.
- **`history_not_read`.** `git` is not installed, the folder is not a repository of git, or something is missing in it. Git also refuses a folder that belongs to another user. Do not copy it, and do not tell git to trust it: ask for the address of the repository or for a file made with `git bundle`, and use `git clone`.
- **`configuration_not_read`.** A file of the dossier is damaged or missing. Ask for another copy.
- **`engine_version_mismatch`.** Install the version of froga in `engine_version`.
- **`usage`.** Look at the order: the act, `--fingerprint` with the whole fingerprint, and then `--system`.

## Prepare the copy for somebody else

If your organisation gives the dossier, do this:

1. Make a file with the whole history: `git bundle create kiosk.bundle HEAD main`. If your default branch has another name, write it in the place of `main`.
2. Look for the act in `approvals`, in the answer of `froga status`, and give its identity.
3. Get the fingerprint from the key of the person, and not from the dossier: `ssh-keygen -l -f KEY.pub`.
4. Send the fingerprint through another channel, not with the file.

---

[Check who signed an approval](tutorial.md) · [froga verify reference](reference.md) · [What the check proves](explanation.md) · [Español](../../es/verify/how-to.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
