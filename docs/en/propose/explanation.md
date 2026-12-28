# Why the product is described first

Everything that comes later is judged against what the product is for. The same error can be harmless in a museum and serious in a hospital. If the purpose changes, the risks and the tests have to be looked at again.

## Why froga asks for reasonably foreseeable misuses

People also use a product in ways that it was not made for. A visitor could follow a museum kiosk to leave the building in an emergency. If the team names that use early, the risk analysis can cover it. Each use has a name of its own, so that a risk can point at it.

## Why it always asks about AI

Whether the product contains an AI system decides which rules can apply to it. The answer can be no, but it has to be there. A missing answer looks the same as a forgotten one.

## Who asks for what

The base package asks only about AI. The purpose and the misuses come from the froga guidance package, which is a recommendation. You decide whether to activate it, and that decision is an act too. A standard can ask for more facts. froga shows an optional fact that nobody gave as not gathered, instead of hiding it.

## Why the proposal carries your account

One person proposes and another approves. If a program opened every pull request with its own account, nobody could see on GitHub who proposed. So froga uses the token of the person who proposes, and checks that this person has the `R`.

## What this version does not do

- It does not say whether the purpose is clear or whether a misuse is missing. The person who approves judges that.
- It does not choose the rules that apply to your product.
- It does not require that whoever proposes and whoever approves are different people, even if `segregation_of_duties` is true.
- It does not write down in the dossier who proposed. GitHub knows it. The dossier says who merged.
- It cannot stop two people who propose at the same moment. If one act breaks the other, `froga status` says so after the merge.
- It does not check the approval beyond the merge: no signature, no attestation, and nothing about how carefully somebody reviewed.
- The base package and the froga guidance package were written and approved by the same person. The [reference](../status/reference.md) names who.
- It works with GitHub only.
- It does not check a requirement rule that only applies under a condition.

---

[Describe the product](tutorial.md) · [Correct or repeat a proposal](how-to.md) · [froga propose reference](reference.md) · [Español](../../es/propose/explanation.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
