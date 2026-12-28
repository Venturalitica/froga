# froga propose reference

<!-- api -->
`froga propose FILE [--system FOLDER]` reads an act from a JSON file, checks it and opens the pull request that proposes it. Run it at the root of the repository, in the updated default branch. If the system is in a folder, give it with `--system`. It never asks questions and does not write in the local folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `proposed` | The pull request is open. `revision` is the proposed revision: the commit that contains the act. |
| 1 | `rejected` | froga does not propose that act. `rejection` gives the reason. Nothing was written. |
| 2 | `unavailable` | The file or the dossier could not be read, the dossier fixes another engine version, or GitHub did not complete a request. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. The pull request can exist. |
| 4 | `requires_person` | A person has to supply the data in `missing`. |

`branch` appears whenever the branch of the act exists or can exist. `packages` gives the packages that are active before the act. If froga did not read the dossier, it does not list them all.

The JSON format is `1.1`. The experimental protocol is `1`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/propose-1.1.json)

## The file

A JSON object with the `type` of the act and the fields of that type. `froga status --catalog` gives the types and fields that the active packages declare.

| `type` | Fields |
|---|---|
| `froga/base:product_description` | `froga/base:contains_ai_system`, always. The rest come from the active packages, like [the froga guidance package](../status/reference.md). |
| `froga/base:package_activation` | `package` and `version` |

If a field appears twice, the last one counts. Another package can add types of its own. `froga init` proposes the assignment of letters.

## What froga checks before writing

- The dossier in the folder is admitted, and each of its acts has its merge record.
- The act has each field that an active package always asks for, with the right shape, and no unknown field. froga does not check yet a requirement rule that only applies under a condition.
- An activation names a package that this executable contains, and each package that it depends on is active.
- The account of the token belongs to a person with the `R` for that act type, and somebody has the `A`.
- The folder and the default branch on GitHub have the same letters, accounts and engine version, and acts and merge records with the same names.
- No other act of this system waits in an open pull request.

## What froga writes

One file, `.froga/acts/IDENTITY.json`, in the branch `froga/act/IDENTITY`. froga adds `form_version` and `engine_version` to your data. The commit names no person. The account of the token opens the pull request, and its text shows the act. If the act has more than 30,000 characters, the text gives the path of the file instead.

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

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
