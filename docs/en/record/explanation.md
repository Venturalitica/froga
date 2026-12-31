# What a merge proves, and what it does not

In froga a person approves an act by merging its pull request. GitHub knows who did it, but the files of the repository do not. If the repository moved to another server, that answer would be lost. `froga record` writes it down next to the act.

## Why a program writes it

Nobody should have to remember it, and nobody should write their own approval by hand. The workflow asks GitHub who merged, and does not trust the message that started it. It also checks that the pull request added that act, so a branch with a borrowed name does not approve anything.

## Why the approval says it is not attested

A merge shows that someone used an account. It does not show that its owner was there: a session can be left open, and a program can hold a token. An approval attestation adds a fresh check of the person at the moment of approval. The control plane, a separate service, will add it. Without it, froga works in the same way and says `attested: false`, so that nobody takes one approval for the other.

## Who can approve

No letters exist before the first act, so the organisation owner approves it. After that, the person with the `A` does. If someone else merges, froga writes that down too, and `froga status` does not admit the dossier. Hiding the mistake would be worse than showing it.

## Who opened it, and who merged it

Two pairs of eyes see more than one. The record says who opened the pull request and who merged it, and `froga status` says with `self_approved` if one person did both. That is allowed, unless the organisation asked for two people. Then froga does not admit the dossier.

## Which letters count

The letters can change. Each act is judged with the letters in force when it was merged, so new letters do not change the approvals that came before. A change of letters is approved with the old ones: nobody can give themselves the `A` and use it to approve that change.

## What this version does not do

- Someone who can change the default branch without an act could edit any file under `.froga`: a merge record, the letters, the accounts or the owner. The files are not signed or chained, and `froga status` judges what it finds. Protect that branch.
- It only knows that a program uses an account if GitHub marks it as one. A program with the token of a person looks like that person.
- It only knows that two accounts belong to one person if the dossier links both. If the dossier does not know the account that opened the request, froga says that it does not know whether one person did both.
- It does not check that whoever opened the request had the `R`, nor who wrote each commit in it. `froga propose` checks the `R`, and a request can also be opened by hand. Read what you approve.
- It writes down the protections that it could read. It does not require any.
- If `froga.yaml` declares the control plane, `froga status` says so, and does not require approval attestations yet.

---

[Record who merges](tutorial.md) · [Complete or correct a merge record](how-to.md) · [froga record reference](reference.md) · [Español](../../es/record/explanation.md)

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
