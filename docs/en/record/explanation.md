# What a merge proves, and what it does not

In froga a person approves an act by merging its pull request. GitHub knows who did it, but the files of the repository do not. If the repository moved to another server, that answer would be lost. `froga record` writes it down next to the act.

## Why a program writes it

Nobody should have to remember it, and nobody should write their own approval by hand. The workflow asks GitHub who merged, and does not trust the message that started it. It also checks that the pull request added that act, so a branch with a borrowed name does not approve anything.

## Why the approval says it is not attested

A merge shows that someone used an account. It does not show that its owner was there: a session can be left open, and a program can hold a token. An approval attestation adds a fresh check of the person at the moment of approval. The control plane, a separate service, will add it. Without it, froga works in the same way and says `attested: false`, so that nobody takes one approval for the other.

## Who can approve

No letters exist before the first act, so the organisation owner approves it. After that, the person with the `A` does. If someone else merges, froga writes that down too, and `froga status` does not admit the dossier. Hiding the mistake would be worse than showing it.

## What this version does not do

- Someone who can change the default branch without an act could edit any file under `.froga`: a merge record, the letters, the accounts or the owner. The files are not signed or chained, and `froga status` judges what it finds. Protect that branch.
- It does not separate accounts of people from accounts that a program uses.
- It does not check that whoever proposed and whoever merged are different people, or which protections GitHub required.
- It does not support a change of letters after the initial assignment.
- If `froga.yaml` declares the control plane, `froga status` says so, and does not require approval attestations yet.

---

[Record who merges](tutorial.md) · [Complete or correct a merge record](how-to.md) · [froga record reference](reference.md) · [Español](../../es/record/explanation.md)

C-6 · C-278 · C-1422
