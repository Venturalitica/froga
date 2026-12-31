# froga approve reference

<!-- api -->
`froga approve REVISION --key KEY [--system FOLDER]` signs an open proposal with a key of the person who approves it. Run it at the root of the repository, in the updated default branch. `REVISION` is the full name of the last commit of the proposal. `--key` is the path of the private key, and goes before `--system`. froga does not merge, never asks questions and does not write in the local folder. OpenSSH can ask for the passphrase or for a touch.

| Exit | State | Meaning |
|---|---|---|
| 0 | `signed` | The branch of the act ends with a commit that has your signature. |
| 1 | `rejected` | froga does not sign. `rejection` gives the reason. Nothing was written. |
| 2 | `unavailable` | The dossier could not be read, it fixes another engine version, the key cannot be used, or GitHub did not complete a request. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. A revision that is not a full name is one. |
| 2 | No reliable JSON | Writing to standard output failed. The signature can be in the branch. |
| 4 | `requires_person` | `missing` lists the data to supply: `repository` or `GITHUB_TOKEN`. |

With `signed`, the answer has these fields:

| Field | Value |
|---|---|
| `act`, `content` | The act that you signed, and what it says |
| `approved_revision` | The commit that you gave |
| `revision` | The commit with your signature. It is the last one of `branch`. |
| `person` | Your identity in the dossier |
| `fingerprint` | The fingerprint of your key |
| `proves` | `presence` if the key is in a device that you had to touch. `possession` if it is in a file. |
| `pull_request` | Where to merge |

If the answer has `branch` without `signed`, froga asked GitHub to add the signature and did not get a good answer. Look at that branch.

The JSON format is `1.2`. The experimental protocol is `2`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/approve-1.2.json)

## What froga checks before signing

- The dossier in the folder is admitted, each of its acts has its merge record, and it says the same as the default branch on GitHub.
- The revision is the last commit of one open pull request of this repository, and only one, with the name of an act that comes after the others.
- The pull request adds that act, and changes and adds nothing else in this dossier or in the one of another system. A version change also changes `.froga/engine.json`. Look at any other file yourself.
- froga admits what the act says, and the signatures that the pull request already has.
- The account of the token belongs to a person in the dossier with the `A` for that act type. An act that links a key needs a person who can authorise that key instead.
- The key is in the dossier, and belongs to that same person.
- If the organisation keeps the two duties apart, another person in the dossier opened the pull request. This does not count for an act that links a key.
- The repository allows merge commits, if GitHub shows that to the account of the token.

## What froga writes

One commit without changes, after the revision that you gave, in the branch of the act. Its message is `Approve ` and the path of the act in the repository. `ssh-keygen` signs it. froga never reads the private key. The commit that froga makes names no person. froga moves the branch only if nobody added a commit meanwhile.

You can also make that commit with git:

```sh
git fetch origin
git switch froga/act/IDENTITY
git -c gpg.format=ssh -c user.signingkey="$HOME/.ssh/id_ed25519.pub" commit --allow-empty -S -m "Approve .froga/acts/IDENTITY.json"
git push
```

If the system is in a folder, the path begins with it: `Approve products/kiosk/.froga/acts/IDENTITY.json`. `froga status` counts this commit in the same way. But git does none of the checks above, and writes your name and your email in the history.

## Environment

| Variable | Use |
|---|---|
| `GITHUB_TOKEN` | Required. The token of the person who approves. It needs to write contents and to read pull requests. |
| `GITHUB_REPOSITORY` | Optional. `OWNER/NAME`, if the repository has moved. By default, the address in the first act. |
| `GITHUB_SERVER_URL` | Optional. By default, `https://github.com`. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Optional. The same as in [froga init](../init/reference.md). |

---

[Classify the product and sign the class](tutorial.md) · [Correct or repeat an approval](how-to.md) · [What your signature proves](explanation.md) · [Español](../../es/approve/reference.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
