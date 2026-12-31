# What froga is and how a release is approved

froga is a quality assurance tool for teams developing regulated products that use high-risk artificial intelligence.

It is designed to guide teams from identifying risks to approving each release. At each step, froga shows which requirements apply, which tests are missing and who needs to decide. It blocks the next step if a required test or approval is missing.

## Who decides and what the dossier contains

The aim is for the people responsible to sign their decisions in Git, and for the **dossier** of each release to link them to risks, requirements and tests. Anyone who receives the dossier will be able to verify it without installing froga.

The alpha proposes who answers for what, the packages to use, the product description and its class. It also signs an approval with the key of the person who approves, and shows whether the dossier is admitted. The example below illustrates the planned process for the full product.

## From risk to test

Imagine an application that sends an alert when a reading reaches a threshold. If the threshold is too high, an important alert could arrive too late. The team decides that the application must send an alert at 80 units or above, including exactly 80.

To justify that decision, the team needs to find three things for the same release.

- The risk of a late alert and the reason for choosing the threshold.
- The requirement to alert at 80 or above and the outcomes of tests at 79, 80 and 81.
- Who proposed the change and who approved it.

If the threshold changes later, the previous release should retain its own reasons and outcomes.

## What the first command shows

Run `froga status` in an unconfigured directory and you will see `froga/base`. This **base package** contains the shared rules for recording decisions, signing them and assigning responsibilities. It does not select any legislation.

The `missing` field lists two outstanding items. The `froga.yaml` file identifies the product configuration. The initial assignment of responsibilities, `initial_raci`, specifies who prepares each decision, who approves it, who is consulted and who is informed. In the example, this distinguishes the person proposing the threshold from the person authorising the change.

Exit code 0 means the command could describe the starting state. The alert example illustrates the workflow in the [roadmap](https://github.com/Venturalitica/froga/issues/1). This version cannot yet record the threshold, its risk or its tests.

The definition licence, the need for a usage licence and the need for attested approval are separate declarations. False is an explicit value. A missing declaration stops the compilation.

## Why requirement rules come in packages

Not every product has to meet the same requirement rules. froga keeps them out of the program, in packages. Adding a guidance document, a standard or the classes of a legislation does not change the engine, and each requirement rule says where it comes from.

A package counts only after an activation, which is an act that somebody proposes and somebody else can review. froga does not activate anything by itself, and it says no if the package is not well formed. That way, nobody finds out later that half of a guidance document was ignored.

Each requirement rule declares its legal force. A recommendation from froga is guidance, and it must not look like a legal obligation. Without control plane, the merge on GitHub and its merge record are enough to activate a package, and `froga status` shows that this approval is not attested.

## Why a class does not activate anything

A legislation can put your product in one of several regulatory classes, and a class can lead to other packages. froga lists those packages as pending. It does not activate them, because a person has to decide and another can review it. That way, no obligation arrives without somebody seeing it.

It works the same way in the other direction. A package stops being active only by an act, and somebody can dismiss a pending one, with a reason. If the package comes from regulated product legislation, that decision needs an **attested approval**: one that a service outside the repository confirms. froga cannot give one yet. Until then, it keeps the package on the list and says which acts wait for that approval. That way, no obligation disappears because somebody changed a class.

The package of the legislation has the classes, each with the citation that supports it. froga checks that the class exists. It does not check that it is the right one for your product.

## What the installation proves

TestPyPI is a rehearsal index. PyPI is the channel for installing a published version. Both are public. The same wheel goes through TestPyPI first and then PyPI.

Validating the froga files lets you repeat tests of the tool. Verifying a product’s dossier is a separate task. This version does only one part of it: [it verifies the signature of an approval](../verify/explanation.md).

---

[Get started](tutorial.md) · [Remove froga](how-to.md) · [Command reference](reference.md) · [Español](../../es/status/explanation.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
