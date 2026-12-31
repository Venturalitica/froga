# What the check proves, and what it does not

The check of the signature depends on two things: the signature, which nobody can make without the key, and the fingerprint, which arrives through another channel. For the signature, an auditor does not have to believe the organisation or GitHub. The rest of the answer is what the dossier says.

## Why the fingerprint has to come from outside

The dossier says which key belongs to each person. But whoever can write the repository can write it all again: other keys, other signatures and the same names. That copy agrees with itself, and `froga status` admits it. Only something that is not in the copy shows the change. That is why froga does not check anything without a fingerprint, and does not suggest the one in the dossier.

## Three facts that are not the same

- **The personal signature** says that somebody used the key of that person on that act.
- **The account that merged** is what the merge record says that GitHub said. This check does not ask GitHub.
- **The attestation** is the seal of a separate service that checks who approves. This version neither makes it nor checks it, so every approval says `attested: false`, even if the merge record says something else.

froga gives each one in its own field. A valid signature does not turn an approval into an attested one.

## Why froga makes the names again

In git, the name of each object is a hash: a sum made from what the object holds. The signature covers those names. But git does not repeat the sum each time that it reads. Somebody could change an act inside the copy and leave its name, and the signature would still be valid. froga repeats the sum of each object that it reads.

## What this version does not do

- It does not prove when the person signed. The date of the commit comes from their computer.
- It does not know who had the key in their hands, or whether the person read the act.
- It does not prove that the key was still good: a dossier cannot remove a key yet. Ask the organisation whether it was lost.
- It does not check the files that are not acts. `git fsck` checks the whole copy.
- It does not say whether a later act replaced this one. Look at the acts that follow it in `froga status`.
- It does not say that the copy is the most recent one, or that nothing is missing in it.
- It trusts the sums that git uses. In most repositories it is SHA-1, which is no longer considered strong against somebody who prepares two files on purpose.
- Nobody from outside our team has tested it with a copy made to deceive it. froga does not start the programs that the settings of a copy name, and a test shows it. Even so, in this alpha make the copy with `git clone`. If you do not trust at all whoever gives it to you, check it on a computer or a virtual machine that has nothing of yours.
- It says nothing about whether the product meets a law.

---

[Check who signed an approval](tutorial.md) · [Solve a check that fails](how-to.md) · [froga verify reference](reference.md) · [Español](../../es/verify/explanation.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
