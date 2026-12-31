# froga propose reference

<!-- api -->
`froga propose FILE [--key KEY] [--system FOLDER]` reads an act from a JSON file, checks it and opens the pull request that proposes it. Run it at the root of the repository, in the updated default branch. If the system is in a folder, give it with `--system`. `--key` goes only with the act that links a key, and before `--system`. It never asks questions and does not write in the local folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `proposed` | The pull request is open. `revision` is the proposed revision: the commit that contains the act. |
| 1 | `rejected` | froga does not propose that act. `rejection` gives the reason. Nothing was written. |
| 2 | `unavailable` | The file or the dossier could not be read, the dossier fixes another engine version and the act does not change it, the key cannot be used, or GitHub did not complete a request. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. The pull request can exist. |
| 4 | `requires_person` | A person has to supply the data in `missing`. |

`branch` appears whenever the branch of the act exists or can exist. `packages` gives the packages that are active before the act. If froga did not read the dossier, it does not list them all.

The JSON format is `1.2`. The experimental protocol is `2`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/propose-1.2.json)

## The file

A JSON object with the `type` of the act and the fields of that type. `froga status --catalog` gives the types and fields that the active packages declare.

| `type` | Fields |
|---|---|
| `froga/base:product_description` | `froga/base:contains_ai_system`, always. The rest come from the active packages, like [the froga guidance package](../status/reference.md). |
| `froga/base:package_activation` | `package` and `version`. With `active` set to `false`, the act [deactivates the package](how-to.md#deactivate-a-package). |
| `froga/base:activation_dismissal` | `package` and `reason`: why the product does not need that package. [How to dismiss an activation](how-to.md#dismiss-a-pending-activation). |
| `froga/base:raci_assignment` | `raci`: for each act type, the letters `R`, `A`, `C` and `I` with their lists of GitHub accounts. [How to change the letters](how-to.md#change-the-letters). |
| `froga/base:version_change` | None. froga writes `approvals_without_time` itself, if there are any. The dossier goes on with the version of this executable. [How to change the version](how-to.md#change-the-engine-version). |
| `froga/base:person_key` | None. froga writes `person`, `key` and `account` itself, from the key in `--key` and the account of the token. [How to link your key](how-to.md#link-your-key). |
| The `type` that a classification package declares | `regulatory_class`: the `id` of one of its classes. The rest come from the active packages. [How to classify the product](how-to.md#classify-the-product). |

If a field appears twice, the last one counts. Another package can add types of its own. `froga init` proposes the first letters.

## What froga checks before writing

- The dossier in the folder is admitted, and each of its acts has its merge record.
- The act has each field that an active package asks for, with the right shape, and no unknown field. A requirement rule with a condition counts only if the product description meets it: the one that you propose, or the last approved one if you propose another act.
- An activation names a package that this executable contains, and each package in its chain of dependencies is active. The last approved product description has the fact that makes each of those packages applicable, and its own.
- A deactivation names an active package in its version, and no other active package builds on it.
- A dismissal has a reason, with at least one letter or number, and names a package that is in `pending_activations`.
- A classification names a class that its package declares. That package is active, and the last approved product description has the fact that makes it applicable.
- The account of the token belongs to a person with the `R` for that act type, and somebody has the `A`. If the organisation keeps the two duties apart, the `A` is of another person.
- A key is one of the signing keys that GitHub shows for the account of the token, and that account belongs to a person in the dossier. No letter is necessary. Each person proposes their own key.
- New letters name accounts of people that exist on GitHub, at most one `A` for each act type, and the `R` and `A` of the assignment of letters.
- The folder and the default branch on GitHub have the same letters, accounts and engine version, and acts and merge records with the same names.
- A version change goes to a later one, from a version that this executable can judge. It judges each earlier act with the rules of the version that wrote it.
- No other act of this system waits in an open pull request.
- The repository allows merge commits, if GitHub shows that to the account of the token.

## What froga writes

One file, `.froga/acts/IDENTITY.json`, in the branch `froga/act/IDENTITY`. A version change also rewrites `.froga/engine.json`. froga adds `form_version` and `engine_version` to your data. In an assignment of letters it writes identities instead of account names, and adds `accounts` with the account of each new person. In an act that links a key, it adds the identity of the person, the public key, and the number and the name of the account that has it. That key signs the commit, through `ssh-keygen`. froga never reads the private key. `froga propose` signs no other commit. The commit names no person. The account of the token opens the pull request, and its text shows the act. If the act deactivates a package or dismisses an activation, the text says so first. If the act and its table of letters have more than 30,000 characters together, the text gives the path of the file instead of the act. A table that is longer than that on its own is left out too.

Signs that nobody can see, like those that turn the text around, appear with their number: `\u202e`.

## Environment

| Variable | Use |
|---|---|
| `GITHUB_TOKEN` | Required. The token of the person who proposes. It needs to write contents and pull requests. |
| `GITHUB_REPOSITORY` | Optional. `OWNER/NAME`, if the repository has moved. By default, the address in the first act. |
| `GITHUB_SERVER_URL` | Optional. By default, `https://github.com`. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Optional. The same as in [froga init](../init/reference.md). |

---

[Describe the product](tutorial.md) · [Correct or repeat a proposal](how-to.md) · [Why the product is described first](explanation.md) · [Español](../../es/propose/reference.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
