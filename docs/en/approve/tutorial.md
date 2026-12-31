# Classify the product and sign the class

In this tutorial you will write down which class the museum kiosk has under the AI Act, the European law on artificial intelligence. `Luis` proposes the class. `Ana` reads it, signs it with her own key and merges it. At the end, the dossier says which class the product has, why, and that the key of `Ana` signed exactly that.

**The class on this page is only an example.** It is not legal advice, and your product can have another one. froga keeps the class that the team decides, and does not check whether it is the right one.

Start from the repository of [the previous tutorial](../propose/tutorial.md), when `froga status` says `recorded`. You need two terminals, each with its own copy of the repository and with the token of one person in `GITHUB_TOKEN`: one for `Luis` and one for `Ana`. Do not use the token of another person.

After each proposal, `Ana` merges it with **Create a merge commit**. Wait for the merge record, and both run `git pull` on the default branch before the next step.

## 1. Luis gives the letters for the classification

Classification is an act type that has no letters yet: nobody can propose it or approve it. Save this file as `act.json`, outside the repository. It has all the letters, because it replaces the previous ones. Change the names to your GitHub accounts.

```json
{
  "type": "froga/base:raci_assignment",
  "raci": {
    "froga/base:raci_assignment": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:package_activation": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:product_description": { "R": ["luis-gh"], "A": ["ana-gh"], "C": ["ana-gh"] },
    "froga/ai-act:classification": { "R": ["luis-gh"], "A": ["ana-gh"] }
  }
}
```

Propose the change:

```sh
froga propose act.json
```

## 2. Ana links her key

Follow the steps in [Link your key](../propose/how-to.md#link-your-key), with your account and your token. In the example, `Ana` is the organisation owner, so her first key does not need the signature of anybody else.

## 3. Check that the AI Act applies

Do it before you activate the package of the AI Act, because this version of froga cannot take it out completely afterwards. Read the first two steps of [Choose a class](../propose/how-to.md#choose-a-class-of-the-ai-act):

- **Scope.** If the AI Act does not apply to the product, stop.
- **Prohibited practices.** If Article 5 prohibits the system, stop. No class makes it lawful.

## 4. Luis writes the class

Save this file as `class.json`, outside the repository. It says the class, how the prohibited practices were checked, whether the system deals with people or generates content, and why this class was chosen:

```json
{
  "type": "froga/ai-act:classification",
  "regulatory_class": "froga/ai-act:not_high_risk",
  "froga/ai-act:prohibited_practices_check": "We read each point of Article 5. The kiosk does none of those things.",
  "froga/ai-act:interacts_with_people": true,
  "froga/ai-act:generates_synthetic_content": false,
  "froga/ai-act:reasoning": "The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use."
}
```

Propose it now, before you activate the package, to see what happens when a step is missing:

```console
$ froga propose class.json
{"format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"rejection":{"code":"act_type_not_active","missing":[],"needs":[{"act":null,"lacks":"approval","package":"froga/ai-act","type":"froga/base:package_activation"}],"type":"froga/ai-act:classification"},"state":"rejected"}
```

`needs` names what is missing: the approved activation of the package `froga/ai-act`. froga has written nothing on GitHub. If somebody opened the pull request by hand, `froga approve` would not sign it either, for the same reason.

## 5. Luis activates the package

Change the content of `act.json`:

```json
{
  "type": "froga/base:package_activation",
  "package": "froga/ai-act",
  "version": "0.1.0-dev"
}
```

```console
$ froga propose act.json
{"act":"019b5e10-5d38-7001-8af3-1c62d97e04b5","branch":"froga/act/019b5e10-5d38-7001-8af3-1c62d97e04b5","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/17","revision":"26f1b0fbf37adc788ed8090a7568caded44c261b","state":"proposed"}
```

`Ana` merges the pull request. Wait for its merge record and run `git pull`.

## 6. Luis proposes the class

```console
$ froga propose class.json
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","branch":"froga/act/019b5e47-2c10-7001-b3a9-61f0d84e72c5","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/19","revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","state":"proposed"}
```

## 7. Ana reads the class and signs it

Open the pull request on GitHub. Under **Commits**, open the last one and read the file of the act. Its address ends with the full name of the commit, which has 40 signs. Copy it: that is the revision that you will sign. If you do not agree with the class, do not sign it, and close the pull request.

In your copy of the default branch, write that revision and the path of your private key:

```console
$ froga approve 46d05f0fdab4e83d7c7464af0bb54642cec39713 --key ~/.ssh/id_ed25519
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","approved_revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","branch":"froga/act/019b5e47-2c10-7001-b3a9-61f0d84e72c5","content":{"engine_version":"0.5.0-alpha.4","form_version":"1.0","froga/ai-act:generates_synthetic_content":false,"froga/ai-act:interacts_with_people":true,"froga/ai-act:prohibited_practices_check":"We read each point of Article 5. The kiosk does none of those things.","froga/ai-act:reasoning":"The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use.","regulatory_class":"froga/ai-act:not_high_risk","type":"froga/ai-act:classification"},"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","protocol_version":2,"proves":"possession","pull_request":"https://github.com/acme/kiosk/pull/19","revision":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","state":"signed"}
```

If your key has a passphrase, OpenSSH asks you for it. froga does not see it. `content` shows what you signed. Check that it is what you read. froga added one empty commit to the branch of the act: `revision`, with your signature. It has not merged anything.

If somebody changes the proposal while you read it, froga says `revision_not_proposed` and signs nothing. Read the new revision.

## 8. Ana merges the class

Open the address in `pull_request`. Check that the last commit is the one in `revision`, and merge with **Create a merge commit**. Your signature has to be the last commit. If there is another one after it, sign again. GitHub shows it as **Unverified**. That is expected, and [the explanation](explanation.md#why-github-says-unverified) says why.

## 9. See the signed class

Wait for the merge record, and run `git pull` and `froga status`. The answer contains this, among other things:

```json
{
  "approvals": [
    {
      "account": {
        "id": 11,
        "login": "ana-gh"
      },
      "act": "019b5e47-2c10-7001-b3a9-61f0d84e72c5",
      "attested": false,
      "merged_head": "cb4efe99d7267747e13ac13d126f71d8bc4bbce4",
      "opened_by": {
        "id": 12,
        "login": "luis-gh",
        "person": "019b5c1e-7a40-7003-b126-90fae3d8472c"
      },
      "person": "019b5c1e-7a40-7002-8e51-c4d7903ab2f8",
      "personal_signature": {
        "fingerprint": "SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY",
        "proves": "possession",
        "state": "signed"
      },
      "request": "19",
      "self_approved": false
    }
  ],
  "classifications": [
    {
      "act": "019b5e47-2c10-7001-b3a9-61f0d84e72c5",
      "package": "froga/ai-act",
      "regulated_product_legislation": true,
      "regulatory_class": "froga/ai-act:not_high_risk"
    }
  ]
}
```

- **`classifications`** gives the class in force and the act that approved it.
- **`personal_signature`** says that the key with that fingerprint signed the approval.
- **`attested`** is false: no separate service has checked who approved. This version cannot do that yet. [Read what each one proves](explanation.md).

If a system is not high risk, it can still have duties. For example, this kiosk deals with people, and Article 50 can require you to tell them. froga does not list those duties yet.

In [the next tutorial](../verify/tutorial.md), somebody from outside checks the signature without asking GitHub for anything.

---

[Correct or repeat an approval](how-to.md) · [froga approve reference](reference.md) · [What your signature proves](explanation.md) · [Español](../../es/approve/tutorial.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
