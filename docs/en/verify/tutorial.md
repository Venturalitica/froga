# Check who signed an approval

In this tutorial you are somebody from outside, for example an auditor. You will check, on your own computer, that `Ana` signed the class of the kiosk in [the previous tutorial](../approve/tutorial.md). You will not need an account on GitHub, a token, a private key or the network. You do not have to trust whoever gives you the dossier about the signature. The accounts on GitHub and who opened the request are only what the dossier says.

These words appear on this page:

- **Dossier**: the files where froga keeps the decisions about a product, inside a repository of git.
- **Act**: one of those decisions, for example the class of the product under a law.
- **Merge**: the step on GitHub that accepts an act. The **merge record** is the file that says who did it.
- **Commit**: one saved change in the history of the repository. Its name comes from what it holds.

Ask the organisation for three things:

- **A complete copy of the repository**, with its history. A copy of the files alone is not enough.
- **The identity of the act** that you want to check. `froga status` lists them all in `approvals`.
- **The fingerprint of the key** of the person who had to approve. Ask for it through another channel: in a signed letter, in a meeting or in a call to a number that you already had. [Read why](explanation.md#why-the-fingerprint-has-to-come-from-outside).

You also need `git`, and froga in the version that `.froga/engine.json` gives. [Install it](../status/tutorial.md) from its public address, and not from the copy that you are checking.

## 1. Go to the copy

Always make the copy with `git clone`. If you have the address of the repository, clone it. If they gave you a file made with `git bundle`, clone that file:

```sh
git clone kiosk.bundle kiosk
cd kiosk
```

Do not use a folder that somebody sends you ready to use, for example in a ZIP file. It can bring settings of git that start programs on your computer. `git clone` does not copy those settings. Ask for the address, or for a file made with `git bundle`.

## 2. Check the signature

Write the identity of the act and the fingerprint that you received:

```console
$ froga verify 019b5e47-2c10-7001-b3a9-61f0d84e72c5 --fingerprint SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","approval":{"account":{"id":11,"login":"ana-gh"},"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","attested":false,"merged_head":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","proves":"possession","state":"signed"},"request":"19","self_approved":false},"approved_revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","content":{"engine_version":"0.5.0-alpha.4","form_version":"1.0","froga/ai-act:generates_synthetic_content":false,"froga/ai-act:interacts_with_people":true,"froga/ai-act:prohibited_practices_check":"We read each point of Article 5. The kiosk does none of those things.","froga/ai-act:reasoning":"The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use.","regulatory_class":"froga/ai-act:not_high_risk","type":"froga/ai-act:classification"},"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"revision":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","signer":{"account":{"id":11,"login":"ana-gh"},"act":"019b5da1-88f2-7001-b0d6-43a97be5120c","fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8"},"state":"verified"}
```

`verified` says that the key with that fingerprint signed this approval, and that nobody has changed the act since then. froga changes nothing in the copy.

## 3. Read what was approved

- **`content`** is what the act says: here, the class and its reasons. Read it: this is what the person signed. froga does not say whether the class is the right one.
- **`revision`** is the commit with the signature. **`approved_revision`** is the one before it, with the same files.
- **`signer`** is the person who has that key in the dossier, and the account that the key came from.
- **`approval`** keeps three things apart: the signature in `personal_signature`, the account that merged in `account`, and the seal in `attested`. In this version, `attested` is always false.

## 4. See it fail

Change one character of the fingerprint and repeat. froga answers `rejected`, with the code `fingerprint_does_not_match`. It is the same answer that you would get if somebody had written the whole dossier again with a key of their own.

---

[Solve a check that fails](how-to.md) · [froga verify reference](reference.md) · [What the check proves](explanation.md) · [Español](../../es/verify/tutorial.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
