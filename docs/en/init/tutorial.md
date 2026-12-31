# Set up a repository and say who answers for it

`froga init` prepares the repository of a product. It proposes the first act: who prepares each decision, who approves it, who is consulted and who is informed. In this tutorial you will write that assignment in a file, propose it and check the proposal.

## 1. Prepare the repository

Install froga as shown in [the first tutorial](../status/tutorial.md). On GitHub, create a repository with a README, so that it has a first commit. This tutorial calls it `acme/kiosk`. Clone it and open a terminal in it.

## 2. Create a token

`Luis` proposes this first act, and `Ana` will approve it. With the account of `Luis` on GitHub, create a fine-grained personal access token for that repository only. Give it read and write access to **Contents** and **Pull requests**. That account needs write access to the repository. If the repository belongs to the personal account of another person, create a classic token with the `repo` scope. Save it in the terminal without leaving it in the history:

```sh
read -rs GITHUB_TOKEN && export GITHUB_TOKEN
```

## 3. Say who does what

Save this file as `init.json` outside the repository, or do not commit it. Replace the address, the names and the GitHub accounts with yours. `Ana` and `Luis` can be the same account if you work alone.

```json
{
  "repository": "https://github.com/acme/kiosk",
  "system": "kiosk",
  "organization": { "owner": "Ana", "segregation_of_duties": false },
  "people": {
    "Ana": { "account": "ana-gh" },
    "Luis": { "account": "luis-gh" }
  },
  "raci": {
    "froga/base:raci_assignment": { "R": ["Luis"], "A": ["Ana"] },
    "froga/base:package_activation": { "R": ["Luis"], "A": ["Ana"] },
    "froga/base:product_description": { "R": ["Luis"], "A": ["Ana"], "C": ["Ana"] }
  }
}
```

`R` prepares the act and `A` approves it. Each act has a single `A`. `C` is consulted and `I` is informed.

## 4. Propose the first act

```console
$ froga init init.json
{"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","branch":"froga/act/019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/7","state":"proposed"}
```

Your identities, commits and numbers will be different. froga wrote one branch and opened one pull request. Your folder and the default branch have not changed.

## 5. Check the proposal

Open the address in `pull_request` and read the table of letters and the seven files. Do not merge it yet. Look at the proposal with froga, using the `branch` that it gave you:

```sh
git fetch
git switch froga/act/019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16
```

```console
$ froga status
{"approvals":[],"awaiting":["019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16"],"control_plane":false,"format_version":"1.2","keys":[],"missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"signatures":[],"state":"awaiting_approval","system":"kiosk"}
```

`awaiting_approval` means that the content of the dossier is right and that its act has no approval yet. Go back to your branch with `git switch -`. In [the next tutorial](../record/tutorial.md), the organisation owner merges the act and the repository keeps a record of it.

---

[Correct or repeat froga init](how-to.md) · [froga init reference](reference.md) · [Why the first act assigns responsibilities](explanation.md) · [Español](../../es/init/tutorial.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
