# What your signature proves, and what it does not

On GitHub, a merge says which account approved. The signature adds something that does not depend on GitHub: somebody with your key signed that act, with those words.

## Why you sign and also merge

The two answer different questions. The signature ties your key to what you read. The merge puts the act in the default branch, and GitHub says which account did it. froga shows them apart, and neither stands for the other. An approval counts as signed only if the person who merged is also the one who signed.

## Why your signature has to be the last commit

A signature covers everything that came before it, and nothing that comes after. If somebody adds a commit later, you have not seen it. So froga looks only at the last commit of the branch. It has to be empty, so that nobody can approve and change the act in one step.

## Why you give the revision

You read the proposal on one screen and sign it in another place. Between the two, somebody could change it. If you say which commit you read, froga signs that one or none.

## Why it has to be a merge commit

GitHub can also join a branch with a squash or a rebase. Both write new commits, without your signature. The act would arrive, and the proof would stay behind. So froga does not propose, sign or record in that way.

## Why GitHub says Unverified

GitHub shows the commits that froga signs as **Unverified**. It looks for an account with the email address of the commit, and does not find one. froga does not write your address there, because it would stay in the history for good.

The label does not say that the signature is wrong, and froga does not use it. `froga status` compares your signature with the key that the dossier links to you. `froga verify` lets another person repeat that check.

## A key in a file, and a security key

A key in a file proves that somebody could use it. A program that runs with your session could do so too, above all if the key has no passphrase or your agent has it open. A security key does not sign until somebody touches it. That is why froga says `possession` for the first and `presence` for the second. A touch does not say whose finger it was.

## Why it still says that the approval is not attested

`attested` is about something else: a separate service that checks who you are at the moment of the approval. This version does not have it. A signature with your key does not replace it, so `attested` stays false.

## What this version does not do

- It does not require a signature. An approval without one says `unsigned`, and it still counts.
- It does not prove when you signed. The date of the commit comes from your computer.
- It only knows that two accounts belong to one person if the dossier links both. One person with two accounts and two keys could propose and approve.
- It does not know whether you read the act, or how carefully.
- It does not check that a security key is a real device. It believes the type of the key and what the signature says. Somebody could make a false one for themselves.
- It does not know that a file key is protected, or that a key was stolen. It cannot remove a key from the dossier.
- It does not say what kind of electronic signature this is in law.
- It works with GitHub only.

---

[Classify the product and sign the class](tutorial.md) · [Correct or repeat an approval](how-to.md) · [froga approve reference](reference.md) · [Español](../../es/approve/explanation.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
