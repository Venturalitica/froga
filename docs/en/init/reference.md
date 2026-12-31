# froga init reference

<!-- api -->
`froga init FILE [--system FOLDER]` reads the file, checks the repository on GitHub and proposes the first act in one pull request. It never asks questions and does not write in the local folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `proposed` | The branch and the pull request exist. |
| 1 | `rejected` | The repository or the letters do not allow it. `rejection` gives the reason and what is missing. Nothing was written. |
| 2 | `unavailable` | The file could not be read or GitHub did not complete a request. `branch` appears if the branch can exist. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. The pull request can exist. |
| 4 | `requires_person` | A person has to supply the data listed in `missing`. Nothing was written. |

The JSON format is `1.2`. The experimental protocol is `2`.
This command does not return codes 3 or 5.
<!-- api -->

[JSON response schema](../../../schemas/init-1.2.json)

## The file

| Field | Value |
|---|---|
| `repository` | `https://HOST/OWNER/NAME`. The host is `github.com` or the one in `GITHUB_SERVER_URL`. |
| `system` | Name of the product |
| `organization.owner` | Name of the organisation owner in froga |
| `organization.segregation_of_duties` | Boolean. True if the organisation requires one person to propose each act and another to approve it. froga then admits an act only if its merge record names two different people of the dossier. The letters need somebody with the `R` of `froga/base:raci_assignment` who does not have its `A`. |
| `people` | For each name, the GitHub account in `account` |
| `raci` | For each act type, the letters `R`, `A`, `C` and `I` with their lists of names |

`froga/base:raci_assignment` is required, with `R` and `A`. It governs later changes to the letters. Include `froga/base:package_activation` and `froga/base:product_description` too, each with its `R` and its `A`. Without them, nobody can propose or approve those acts until [the letters change](../propose/how-to.md#change-the-letters). `froga/base:version_change` is optional: without its letters, froga looks at the ones of `froga/base:raci_assignment`. The command does not check the names of the other types.

The pull request shows the names and the accounts. The commit names neither of them, and froga appears as its author. The files of the dossier identify each person by an opaque identity and the GitHub account.

## What the pull request contains

One commit with one act, in the branch `froga/act/IDENTITY`. All paths start at the folder of the system.

| Path | Content |
|---|---|
| `froga.yaml` | Name of the system |
| `.froga/acts/IDENTITY.json` | The act, with its form version and its engine version |
| `.froga/engine.json` | Version of the engine |
| `.froga/keyring.json` | Each identity and its GitHub accounts, with their permanent numbers |
| `.froga/organization.json` | Owner and segregation of duties |
| `.froga/raci.json` | First letters of each act type |
| `.froga/repository.json` | The forge |

## Environment

| Variable | Use |
|---|---|
| `GITHUB_TOKEN` | Required. froga only sends it to the server of `GITHUB_SERVER_URL`. |
| `GITHUB_SERVER_URL` | Optional. Address of your GitHub Enterprise Server. By default, `https://github.com`. The API must answer at `https://HOST/api/v3`. |
| `HTTPS_PROXY` | Optional. Proxy for the requests |
| `SSL_CERT_FILE` | Optional. PEM file with the certificate authorities to trust, instead of the built-in ones |

---

[Set up a repository](tutorial.md) · [Correct or repeat froga init](how-to.md) · [Why the first act assigns responsibilities](explanation.md) · [Español](../../es/init/reference.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
