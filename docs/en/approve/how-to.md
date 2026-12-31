# Correct or repeat an approval

`froga approve` answers with one line of JSON. Look at `state` first, and then at the reason. If the answer has no `branch`, the branch of the act has not changed.

## The command is rejected

| Reason | What to do |
|---|---|
| `revision_not_proposed` | No open pull request of this system proposes that revision now. Somebody may have added a commit. Read the last commit again, and give its name. |
| `revision_proposed_more_than_once` | Two open pull requests propose that same revision, and froga cannot know which one you read. Close one of them. |
| `approver_not_accountable` | You do not have the `A` for this act type. Ask the person who has it. |
| `approver_without_identity` | The dossier does not link the account of the token to any person. Use your own token. |
| `key_not_linked` | The dossier does not have that key. [Link it](../propose/how-to.md#link-your-key), or give the one that you linked. |
| `signer_is_not_the_key_holder` | The key belongs to another person than the account of the token. Use the key and the token of the same person. |
| `key_not_authorized` | The act links a key, and your signature is not the one that it needs. [See who has to sign](../propose/how-to.md#link-your-key). |
| `proposer_is_the_approver` | The organisation keeps the two duties apart, and you opened this pull request. Another person with the `R` has to propose the act. |
| `proposer_not_a_known_person` | The organisation keeps the two duties apart, and the pull request was opened by a program or by an account that the dossier links to nobody. A person with the `R` has to propose the act. |
| `copy_out_of_date` | Your copy and the default branch do not say the same. Go to the default branch, run `git pull` and repeat. |
| `merge_commits_not_allowed` | The repository does not allow merge commits. [Allow them](#allow-merge-commits). |
| `not_an_act_of_this_system` | The pull request does not add the file of its act, or goes to another branch. Do not approve it. |
| `act_changes_the_record` | The pull request also changes or adds other files of the dossier, or of the dossier of another system. Do not approve it. |
| `act_not_after_the_others` | The name of the act comes before the last one of the dossier, or is the same. Somebody made it by hand. Propose it again with `froga propose`. |
| `acts_awaiting_approval` | An act in your copy has no merge record yet. Wait for the workflow to finish, run `git pull` and repeat. |
| `key_not_attributable`, `signature_not_valid`, `signature_algorithm_not_admitted`, `presence_not_proven`, `key_not_proven` | A commit that is already in the pull request has a signature that froga does not admit, or lacks one that it needs. The act has to be proposed again. [See what each reason means](../status/how-to.md#froga-does-not-admit-a-signature). |
| `engine_version_not_known`, `engine_version_not_later` | In a version change, install the version of froga that the pull request names, and repeat. In any other act, do not approve it. |
| `initial_raci_not_recorded` | The folder has no acts. Check that you are in the default branch, and `--system`. The first act cannot have a personal signature, because the dossier has no key yet. |
| `record_not_admitted` | Your copy of the dossier has a problem. Run `froga status` and correct what it says. |

With any other reason, froga would not admit the act after the merge. Do not approve it. The guide to [correct a proposal](../propose/how-to.md) says what each reason means to the person who proposed it.

## Allow merge commits

A squash or a rebase makes new commits and leaves the signed ones out of the default branch. froga does not record an act that was merged in that way.

On GitHub, open **Settings**, **General**. Under **Pull requests**, select **Allow merge commits**. To avoid mistakes, clear the other two. If a rule of the branch asks for a linear history, GitHub cannot make merge commits there. An administrator has to remove that rule.

If a rule of the branch has **Require signed commits**, GitHub only accepts commits that it can verify itself. The ones that froga makes [appear as Unverified](explanation.md#why-github-says-unverified), so GitHub can block the merge. An administrator has to remove that rule.

## Use a security key

A security key asks you to touch it each time, so its signature proves more. `proves` says `presence`. With a key in a file, it says `possession`.

1. Make the key with `ssh-keygen -t ed25519-sk`. If your device does not support it, use `ecdsa-sk`.
2. [Link it](../propose/how-to.md#link-your-key) like any other key.
3. Give its file in `--key`, and touch the device when it blinks.

Do not make the key with the option `no-touch-required`. froga does not sign without a touch, and answers `key_not_usable`. If you sign with git, `froga status` answers `presence_not_proven`, and the act has to be proposed again.

## The approval does not appear as signed

If `personal_signature` says `unsigned` after the merge, one of these things happened:

- **A commit after the signature.** It does not cover what came later.
- **Another person merged.** The signature has to be of the person who merged.
- **The signed commit changes files.** Only an empty commit is an approval.
- **The commit has another message.** With git, it has to be exactly the one in [the reference](reference.md#what-froga-writes).
- **The first act, or one from before your key.** The dossier did not have your key yet.

The approval is still valid, because this version does not ask for a signature. If you need it signed, [undo the act](../record/how-to.md) and propose it again.

## The key or GitHub does not answer as expected

- **`key_file_not_read`.** There is no file with that name and `.pub`. `--key` takes the name without `.pub`.
- **`key_not_valid` or `key_algorithm_not_admitted`.** That file does not hold a public key that froga takes. `signature_algorithms`, in `froga status --catalog`, lists the types.
- **`key_not_usable`.** OpenSSH did not sign, or nobody touched the security key. If OpenSSH failed, its own message says why.
- **`commit_not_as_signed`.** GitHub kept a commit that is not the one that you signed. froga did not put it in the branch. Repeat, and if it happens again, tell the froga project.
- **`forge_refused` with 422.** Somebody added a commit while you were signing. Read the last commit again.
- **`forge_refused` with 403 or 404.** The account of the token cannot write in the repository.
- **`forge_unreachable` or `forge_answer_not_valid`.** Look at the branch of the act before you repeat: your signature can be there.

The other reasons are the same as in [froga propose](../propose/how-to.md).

---

[Classify the product and sign the class](tutorial.md) · [froga approve reference](reference.md) · [What your signature proves](explanation.md) · [Español](../../es/approve/how-to.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
