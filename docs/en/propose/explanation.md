# Why the product is described first

Everything that comes later is judged against what the product is for. The same error can be harmless in a museum and serious in a hospital. If the purpose changes, the risks and the tests have to be looked at again.

## Why froga asks for reasonably foreseeable misuses

People also use a product in ways that it was not made for. A visitor could follow a museum kiosk to leave the building in an emergency. If the team names that use early, the risk analysis can cover it. Each use has a name of its own, so that a risk can point at it.

## Why it always asks about AI

Whether the product contains an AI system decides which rules can apply to it. The answer can be no, but it has to be there. A missing answer looks the same as a forgotten one.

## Who asks for what

The base package asks only about AI. The purpose and the misuses come from the froga guidance package, which is a recommendation. You decide whether to activate it, and that decision is an act too. A standard can ask for more facts. froga shows an optional fact that nobody gave as not gathered, instead of hiding it.

## Why the proposal carries your account

One person proposes and another approves. If a program opened every pull request with its own account, nobody could see on GitHub who proposed. So froga uses the token of the person who proposes, and checks that this person has the `R`. If the organisation asked for two people, it also checks that the `A` belongs to somebody else. After the merge, the dossier says who opened the request and who merged it.

## Why a version change is an act

Each version of froga can ask for more than the one before. If a tool update changed the rules on its own, an approved dossier could stop being valid, or the opposite, and nobody would have decided it. So a person proposes the change and another one approves it. Each act keeps the rules of the version that wrote it, and nobody can go back to a version that asks for less.

## Why a key needs a signature that is not its own

The signature of the key shows that whoever proposes can use it. It does not show who that person is. If that were enough, anybody with an open session of your account could link a key of their own as yours. So somebody who is already known in the dossier signs too, after comparing the fingerprint with you. The first key of the organisation owner has nobody before it. There, froga only knows that the account of the owner merged it. If somebody undoes that act, the owner can begin again in the same way, so protect that account and the default branch. The history of the repository keeps both attempts.

A key counts from its act on. Linking it later does not turn an earlier signature into a valid one. If a signature is from before the first key of the dossier, froga says that it is `not_attributable`: neither valid nor invalid.

## What this version does not do

- It does not say whether the purpose is clear or whether a misuse is missing. The person who approves judges that.
- It does not choose the packages that apply to your product. Within an active package, it only leaves out the rules whose condition your description does not meet.
- It cannot stop two people who propose at the same moment. If one act breaks the other, `froga status` says so after the merge.
- It does not require a signature on an approval. You can add one with [froga approve](../approve/tutorial.md). Nothing says how carefully somebody reviewed.
- The base package, the froga guidance package and the AI Act package were written and approved by the same person. The [reference](../status/reference.md) names who.
- It works with GitHub only.

---

[Describe the product](tutorial.md) · [Correct or repeat a proposal](how-to.md) · [froga propose reference](reference.md) · [Español](../../es/propose/explanation.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
