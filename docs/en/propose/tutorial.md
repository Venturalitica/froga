# Describe the product and propose it

In this tutorial you will say what a product is for and which misuses you expect. froga checks that nothing is missing and opens the pull request that somebody else will review. The product of the example is a kiosk that guides visitors in a museum.

Start with the repository of [the previous tutorial](../record/tutorial.md), when `froga status` says `recorded`. You also need a token like the one in [the first act](../init/tutorial.md), in `GITHUB_TOKEN`. Its account must belong to a person with the `R`: `Luis` in the example. This version works with GitHub, and not with other forges. That account needs write access to the repository.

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
{"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","branch":"froga/act/019b5c8a-1f20-7001-a46c-7d1e90b3f258","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/9","revision":"b2","state":"proposed"}
```

If you saved the file outside the repository, write its path instead of `act.json`.

Ask the person with the `A`, `Ana` in the example, to open the address in `pull_request` and merge it with **Create a merge commit**. The workflow adds the merge record in a few minutes. Then update your copy with `git pull`.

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
{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","branch":"froga/act/019b5d02-6b80-7001-8c97-2ea4f05d613b","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/11","revision":"d2","state":"proposed"}
```

If something is missing, froga says `rejected`, names each field and writes nothing on GitHub.

`revision` is the commit that contains your description. Open the address in `pull_request`: the text of the pull request shows what you wrote. Your account opened it.

## 4. See the approved description

Ask the person with the `A` to merge it in the same way, wait for the merge record and run `git pull`. Then:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"7","self_approved":false},{"account":{"id":11,"login":"ana-gh"},"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","attested":false,"merged_head":"b2","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"9","self_approved":false},{"account":{"id":11,"login":"ana-gh"},"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","attested":false,"merged_head":"d2","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"11","self_approved":false}],"attestation_required":[{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","type":"froga/base:product_description"}],"awaiting":[],"control_plane":false,"format_version":"1.2","keys":[],"missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"product_description":{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","facts":[{"id":"froga/base:contains_ai_system","state":"gathered","value":true},{"id":"froga/guidance:intended_purpose","state":"gathered","value":"Show visitors the way in a museum."},{"id":"froga/guidance:foreseeable_misuses","state":"gathered","value":[{"id":"emergency_exit","text":"A visitor follows it to leave the building in an emergency."},{"id":"step_free_route","text":"Somebody trusts it to find a route without steps."}]},{"id":"froga/guidance:intended_input","state":"not_gathered"},{"id":"froga/guidance:intended_user","state":"not_gathered"},{"id":"froga/guidance:population","state":"not_gathered"}]},"protocol_version":2,"signatures":[],"state":"recorded","system":"kiosk"}
```

`product_description` gives the approved description. `not_gathered` marks the facts that nobody has given: the input, the user and the population are optional. `attestation_required` says that the approval of this description is not attested. This version cannot attest it yet, and nothing stops you from going on. In [the next tutorial](../approve/tutorial.md) you will classify the product and sign the class.

---

[Correct or repeat a proposal](how-to.md) · [froga propose reference](reference.md) · [Why the product is described first](explanation.md) · [Español](../../es/propose/tutorial.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
