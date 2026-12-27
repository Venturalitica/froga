# Command reference

This reference covers the `froga status` command of the alpha. For the full process, see [what froga is and how a release is approved](explanation.md).

<!-- api -->
`froga status [--catalog] [--system FOLDER]` reads the system in the current directory, or in the given folder.

| Exit | State | Meaning |
|---|---|---|
| 0 | `unconfigured` | No `froga.yaml` entry exists. The result lists the base package and setup requirements. |
| 0 | `incomplete` | `froga.yaml` exists and no act has been recorded, or `froga.yaml` is missing from a dossier. `missing` says which. |
| 0 | `awaiting_approval` | The content of the dossier is admitted, and `awaiting` lists the acts without a merge record. |
| 0 | `recorded` | The engine admits the dossier. According to its files, the person who had to approve each act merged it. |
| 1 | `not_admitted` | The engine does not admit the dossier. `rejection` gives the reason. |
| 2 | `unavailable` | The configuration or the dossier exists and could not be read, or the dossier fixes another engine version. In that case, `engine_version` gives it. |
| 2 | `error` | Invalid invocation. The `usage` field shows the syntax. |
| 2 | No reliable JSON | Writing to standard output failed. Discard any partial output. |

The JSON format is `1.1`. The experimental protocol is `1`. The base package is `froga/base`, version `0.2.0-dev`.

`control_plane` is true only if `froga.yaml` has the line `control_plane: true`, and false if nothing in it mentions `control_plane`. Any other way to write it gives `configuration_not_read`. `approvals` gives each merge of an act: the pull request, the merged commit, the account and the person that the dossier links to that account. `attested` is always false, because a merge on GitHub carries no approval attestation.

`packages` gives the active packages with their versions. The base package is always active. Another package is active when the person who had to approve its activation merged it, and the merge records of that act and of the first act are in the dossier. This also applies with `control_plane: true`, because this version does not require attested approvals yet. If the dossier is not admitted, only the base package is active.

`--catalog` adds `catalog`, which says what the active packages declare together: the types with their fields, and the requirement rules. A field is `optional` if no active package asks for it. `activations` gives the other packages of this executable, active or not. `needs` says which fact the approved product description must have before the activation. froga does not check it yet. `not_loaded` lists the packages of this executable that the engine does not load, with the `defect` of each one. froga admits an act only if it has the fields that an active package always asks for. It does not check yet a requirement rule that only applies under a condition.

`product_description` gives the last approved description: its act and its `facts`. A fact is `gathered`, with its `value`, or `not_gathered`. It does not appear if no description is approved.

This command does not return codes 3, 4 or 5.
<!-- api -->

## Base package and output

The [example definition](../../../packages/base.json) is licensed under EUPL-1.2. All eight fields are required. Additional fields, anchors and coverage maps are not allowed.

| Field | Value |
|---|---|
| `id` | `froga/base` |
| `version` | Three dot-separated numbers with an optional `-dev` suffix |
| `license` | `EUPL-1.2` |
| `requires_usage_license` | Boolean. A usage licence is required when true. |
| `requires_attested_approval` | Boolean. Attested approval is required when true. |
| `requires` | A nonempty list of distinct entries from `acts`, `signatures` and `raci`. The latter requires `initial_raci`. |
| `types` | The act types that every system has: the assignment of letters, the activation of a package and the product description |
| `fields` | The fields that every product description has: whether the product contains an AI system. `required` says that the field cannot be absent |

The compilation verifies an SSH signature over the exact file bytes for identity `froga-package` and namespace `froga-base-v1`. The trusted OpenSSH allowed signers file must authorize that identity with the key of the publication workflow. Every package is verified in the same way. One file holds the signature of each package in `packages/`, one after another in the order of the file names. The command uses the embedded packages.

[JSON response schema](../../../schemas/status-1.1.json)

## Froga guidance package

The froga guidance package, `froga/guidance`, contains what froga recommends. This edition covers the product description. It is not active until somebody activates it. It needs no usage licence, no attested approval and no earlier product description.

| Field of the product description | |
|---|---|
| `froga/guidance:intended_purpose` | Asked for. What the product is made for. |
| `froga/guidance:foreseeable_misuses` | Asked for. Uses that the product is not made for and that people can be expected to make of it. |
| `froga/guidance:intended_input` | Optional. The data that the product receives. |
| `froga/guidance:intended_user` | Optional. Who uses the product. |
| `froga/guidance:population` | Optional. The people that the product affects. |

It also asks for each fact that a condition of an active package reads. All its requirement rules are guidance from froga. This package does not make them legal obligations. A law that applies to your product can still require the same information. Each one gives its origin (`origin`), its reason (`reason`) and its citation (`citation`) in [the package](../../../packages/guidance.json). Rodrigo Cilla Ugarte does the expert review and signs it. froga does not publish the package without that signature, or if the package changes after it.

## Other packages

A package adds types, fields and requirement rules without a change in the program. This version contains the base package and the froga guidance package. The [trial packages](../../../tests/packages) show the rest of the format, and only the tests use them.

| Field | Value |
|---|---|
| `id`, `version`, `license`, `requires_usage_license`, `requires_attested_approval` | As in the base package. Any licence. froga loads and judges a package that requires a usage licence even without that licence. `requires_attested_approval` must be false, because this version cannot check it. |
| `kind` | `guidance` or `standard` |
| `depends_on` | The packages that it builds on, besides the base package |
| `types` | Each with its `id` and its `class`: `act` or `node` |
| `fields` | Each with its `id`, the `type` that receives it and its `shape`: `text`, `boolean` or `items`, a list of entries with a name each |
| `requirement_rules` | Each with `id`, `type`, `field`, `legal_force` and `citation`. Guidance also needs `origin` and `reason`. Instead of `field`, `fields` with the value `condition_facts` asks for each fact that a condition of an active package reads. |
| `applicability` | Required in a standard: the fact that makes the package applicable to a product, written like a `condition` |
| `condition` | Optional in a requirement rule: the `fact`, which is a field of the product description, and the value that it `equals`: text, true or false |

Every name that a package declares starts with its identifier and a colon, for example `froga/base:product_description`. The order of the packages is fixed: each time, the next one is the first by identifier that has each dependency already in the list.

An activation is an act with the act type `froga/base:package_activation`, and with the `package` and its `version`. [`froga propose`](../propose/reference.md) proposes one. It counts only for the acts that come after it, in the order of their identifiers.

The engine does not load a package with one of these defects:

| `defect` | What is wrong |
|---|---|
| `form_not_known` | It has a member, a kind, a class or a coverage map that this engine cannot read. Or it asks for something that this engine cannot check: an attested approval or the `requires` of the base package. |
| `dependency_not_loaded` | A package that it depends on is absent or is not loaded, or two packages depend on each other. |
| `type_without_prefix` | A type does not start with the identifier of the package. |
| `field_without_prefix` | A field does not start with the identifier of the package. |
| `rule_without_prefix` | A requirement rule does not start with the identifier of the package. |
| `repeated_definition` | It declares the same type, field or requirement rule twice. |
| `type_not_in_dependencies` | It adds a field to a type that is not its own, of the base package or of a package in its `depends_on`. |
| `rule_field_not_known` | A requirement rule asks for a field that the type does not have. |
| `guidance_with_covers_map` | It is guidance and has a coverage map. |
| `rule_without_origin` | A requirement rule does not say where it comes from. In a standard, this only applies if `origin` is present. |
| `rule_without_reason` | A requirement rule does not say why. In a standard, this only applies if `reason` is present. |
| `rule_without_legal_force` | A requirement rule does not say whether it is `mandatory` or `guidance`. |
| `rule_without_citation` | A requirement rule has no citation for its legal force. |
| `condition_not_known` | A condition has an operator other than `equals`, or its value is not text, true or false. Or its fact is not a field of the product description that comes from this package or from one in its `depends_on`, or the value does not have the shape of that field. |
| `applicability_not_known` | The `applicability` has one of the defects of a condition. |
| `applicability_not_declared` | It is a standard and does not say which fact makes it applicable. |

## Alpha installation

| Item | Value |
|---|---|
| Executable | `0.5.0a3` |
| Platform | Linux x86-64 with glibc 2.28 or later |
| Installation | Python 3.11 or later and uv |
| Source tests | Rust 1.95.0, a C compiler, Git, OpenSSH, OpenSSL and jsonschema 4.x. Cargo downloads the dependencies the first time |

The wheel contains the executable. The ZIP contains source, instructions, the requirements matrix and results. SHA256SUMS identifies both files. The CLI and the base package have separate versions.

---

[Get started](tutorial.md) · [Remove froga](how-to.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1457
