# Why the first act assigns responsibilities

`froga init` does not create an empty template. It proposes a decision, because every later decision depends on it.

## Before the first decision

To know whether an approval is valid, froga has to know who could give it. That is why the first act of a system assigns the RACI letters: who is responsible for preparing each act (`R`), who is accountable for approving it (`A`), who is consulted (`C`) and who is informed (`I`). If a dossier starts with anything else, the engine does not admit it.

Each act type has a single `A`. With two, nobody could tell whose decision it was. Everyone with a letter needs a GitHub account, because the account is what identifies whoever proposes and whoever merges.

## Why it is a pull request

froga proposes and a person approves. The command writes a branch and stops there. The default branch only changes when someone merges it. The pull request contains a single act, so its approval says one thing.

The organisation owner merges this first act. No letters exist before it, so there is no one else to appoint as approver.

## Why it can only be done once

A second initial assignment would replace the origin of all the later decisions without saying so. That is why froga rejects the command if the repository has a configuration, a dossier or an open pull request with its letters. Two people who run it at the same moment can still open two requests. Merge one and close the other.

## When one person proposes and approves

A small team can have one person for everything, so froga lets the same person have the `R` and the `A`. The dossier says whether one person did both. An organisation that wants two people says so with `segregation_of_duties`, and froga then does not admit an act that one person opened and merged. The same person can still have both letters if another person has the `R` too, and that other person proposes.

## Why it never asks

froga also runs in CI and in the hands of other programs. A command that waits for an answer would stop them. When something is missing, froga lists it and ends with exit code 4.

## What this version does not do

It works with GitHub only. It cannot change the organisation owner, or whether the organisation keeps the two duties apart, after this act.

---

[Set up a repository](tutorial.md) · [Correct or repeat froga init](how-to.md) · [froga init reference](reference.md) · [Español](../../es/init/explanation.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
