# What froga is and how a release is approved

froga is a quality assurance tool for teams developing regulated products that use high-risk artificial intelligence.

It is designed to guide teams from identifying risks to approving each release. At each step, froga shows which requirements apply, which tests are missing and who needs to decide. It blocks the next step if a required test or approval is missing.

## Who decides and what the evidence record contains

The people responsible sign their decisions in Git. The **evidence record** for each release links those decisions to risks, requirements and tests. Anyone who receives the record can verify it without installing froga.

The local alpha only shows what is missing from the project setup. The example below illustrates the planned workflow for the full product.

## From risk to test

Imagine an application that sends an alert when a reading reaches a threshold. If the threshold is too high, an important alert could arrive too late. The team decides that the application must send an alert at 80 units or above, including exactly 80.

To justify that decision, the team needs to find three things for the same release.

- The risk of a late alert and the reason for choosing the threshold.
- The requirement to alert at 80 or above and the results of tests at 79, 80 and 81.
- Who proposed the change and who approved it.

If the threshold changes later, the previous release should retain its own rationale and results.

## What the first command shows

Run `froga status` in an unconfigured directory and you will see `froga/base`. This **base package** contains the shared rules for recording decisions, signing them and assigning responsibilities. It does not select any legislation.

The `missing` field lists two outstanding items. The `froga.yaml` file identifies the product configuration. The initial assignment of responsibilities, `initial_raci`, specifies who prepares each decision, who approves it, who is consulted and who is informed. In the example, this distinguishes the person proposing the threshold from the person authorising the change.

Exit code 0 means the command could describe the starting state. The alert example illustrates the workflow in the [roadmap](https://github.com/Venturalitica/froga/issues/1). This preview cannot yet record or approve those decisions.

The definition license, the need for a usage license and the need for attested approval are separate declarations. False is an explicit value. A missing declaration stops the build.

## What the installation proves

TestPyPI is a rehearsal index. PyPI is the intended channel for installing a published version. Both are public. This rehearsal uses local files and does not establish that the package is available from either index.

Validating the froga files lets you repeat tests of the tool. Verifying a product’s evidence record is a separate task that this version cannot perform yet.

---

[Get started](tutorial.md) · [Remove froga](how-to.md) · [Command reference](reference.md) · [Español](../../es/status/explanation.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
