# Describe the product and propose it

In this tutorial you will say what a product is for and which misuses you expect. froga checks that nothing is missing and opens the pull request that somebody else will review. The product of the example is a kiosk that guides visitors in a museum.

Start with the repository of [the previous tutorial](../record/tutorial.md), when `froga status` says `recorded`. You also need a token like the one in [the first act](../init/tutorial.md), in `GITHUB_TOKEN`. This time its account must belong to a person with the `R`: `Luis` in the example. This version works with GitHub, and not with other forges. That account needs write access to the repository.

If the repository belongs to an organisation on GitHub, `Luis` has to be a member of it, and the organisation may have to approve the token. If it belongs to the personal account of another person, GitHub does not accept a fine-grained token: create a classic token with the `repo` scope.

## 1. Propose to activate the froga guidance package

The froga guidance package says what a good description contains. Save this file as `act.json` outside the repository, or do not commit it:

```json
{
  "type": "froga/base:package_activation",
  "package": "froga/guidance",
  "version": "0.1.0-dev"
}
```

Run the command in the updated default branch:

```console
$ froga propose act.json
{"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","branch":"froga/act/019b5c8a-1f20-7001-a46c-7d1e90b3f258","format_version":"1.1","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"}],"protocol_version":1,"pull_request":"https://github.com/acme/kiosk/pull/9","revision":"b2","state":"proposed"}
```

If you saved the file outside the repository, write its path instead of `act.json`.

Ask the person with the `A`, `Ana` in the example, to open the address in `pull_request` and merge it. The workflow adds the merge record in a few minutes. Then update your copy with `git pull`.

## 2. Describe the product

Replace the content of `act.json` with the description:

```json
{
  "type": "froga/base:product_description",
  "froga/base:contains_ai_system": true,
  "froga/guidance:intended_purpose": "Show visitors the way in a museum.",
  "froga/guidance:foreseeable_misuses": [
    {
      "id": "emergency_exit",
      "text": "A visitor follows it to leave the building in an emergency."
    },
    {
      "id": "step_free_route",
      "text": "Somebody trusts it to find a route without steps."
    }
  ]
}
```

Give each misuse a short name in `id`. The risks that you will write later can point at it.

## 3. Propose the description

```console
$ froga propose act.json
{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","branch":"froga/act/019b5d02-6b80-7001-8c97-2ea4f05d613b","format_version":"1.1","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":1,"pull_request":"https://github.com/acme/kiosk/pull/11","revision":"d2","state":"proposed"}
```

If something is missing, froga says `rejected`, names each field and writes nothing on GitHub.

`revision` is the commit that contains your description. Open the address in `pull_request`: the text of the pull request shows what you wrote. Your account opened it.

## 4. See the approved description

Ask the person with the `A` to merge it, wait for the merge record and run `git pull`. Then:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"7"},{"account":{"id":11,"login":"ana-gh"},"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","attested":false,"merged_head":"b2","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"9"},{"account":{"id":11,"login":"ana-gh"},"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","attested":false,"merged_head":"d2","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"11"}],"awaiting":[],"control_plane":false,"format_version":"1.1","missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"product_description":{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","facts":[{"id":"froga/base:contains_ai_system","state":"gathered","value":true},{"id":"froga/guidance:intended_purpose","state":"gathered","value":"Show visitors the way in a museum."},{"id":"froga/guidance:foreseeable_misuses","state":"gathered","value":[{"id":"emergency_exit","text":"A visitor follows it to leave the building in an emergency."},{"id":"step_free_route","text":"Somebody trusts it to find a route without steps."}]},{"id":"froga/guidance:intended_input","state":"not_gathered"},{"id":"froga/guidance:intended_user","state":"not_gathered"},{"id":"froga/guidance:population","state":"not_gathered"}]},"protocol_version":1,"state":"recorded","system":"kiosk"}
```

`product_description` gives the approved description. `not_gathered` marks the facts that nobody has given: the input, the user and the population are optional.

---

[Correct or repeat a proposal](how-to.md) · [froga propose reference](reference.md) · [Why the product is described first](explanation.md) · [Español](../../es/propose/tutorial.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
