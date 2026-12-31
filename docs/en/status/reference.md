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

The JSON format is `1.2`. The experimental protocol is `2`. The base package is `froga/base`, version `0.3.0-dev`.

`control_plane` is true only if `froga.yaml` has the line `control_plane: true`, and false if nothing in it mentions `control_plane`. Any other way to write it gives `configuration_not_read`. `approvals` gives each merge of an act: the pull request, the merged commit, the account and the person that the dossier links to that account. `opened_by` gives the same about whoever opened the pull request. `self_approved` is true if one person opened it and merged it, even with two accounts, if the dossier links both to that person. It is `null` if the merge record does not say which person opened it: the record has no opener, the dossier links that account to nobody, or a program uses it. `opened_by` is `null` only if the record has no opener. `personal_signature` is `signed` if the last commit of the branch of the act is empty, says that it approves that act and has a signature of the person who merged, with a key that was already in the dossier. It gives the `fingerprint` of that key and what it `proves`. Otherwise it is `unsigned`. [`froga approve`](../approve/reference.md) makes that commit. `attested` is always false, because neither a merge on GitHub nor a personal signature is an approval attestation.

`keys` gives each key of the dossier: its person, its fingerprint, the number and the name that its account had, and the act that linked it. `signatures` gives each SSH signature on what an act says now, with the person who has that key. `attribution` is `not_attributable` if the dossier had no key yet when the act was merged. `proves` is `presence` if the key is in a security key that somebody had to touch, and `possession` if not. froga believes what the key and the signature say about it. The list is empty while no act links a key. froga leaves out the signatures that GitHub makes itself.

froga uses `git` to check that nobody [changed the dossier by hand](how-to.md#somebody-changed-the-dossier-by-hand). As soon as an act links a key, it also reads the whole history, and needs a complete copy of the repository.

`packages` gives the active packages with their versions. The base package is always active. Another package is active when the person who had to approve its activation merged it, and the merge records of that act and of the first act are in the dossier. It stays active until somebody [deactivates it](../propose/how-to.md#deactivate-a-package), whatever a later description or classification says. This also applies with `control_plane: true`, because this version does not require attested approvals yet. If the dossier is not admitted, only the base package is active.

`--catalog` adds `catalog`, which says what the active packages declare together: the types with their fields, and the requirement rules. A field is `optional` if no active package asks for it, not even under a condition. `activations` gives the other packages of this executable, active or not. `needs` says which fact the approved product description must have before the activation, and froga does not admit the activation without it. `classifications` gives each classification package of this executable, active or not: the `type` of its act, whether it is of a regulated product legislation, and its regulatory classes with the packages that each one leads to. In it, `needs` says what a classification needs first: an approved product description with that fact. In each requirement rule, `applies` is false if it has a condition that the last approved description does not meet. A fact that is not stated meets no condition. `signature_algorithms` is the closed list of algorithms that the engine admits in a signature. `use` is `sign` if a new key can be of that type, and `check` if froga only checks the signatures that already exist. `not_loaded` lists the packages of this executable that the engine does not load, with the `defect` of each one. froga admits an act only if it has the fields that the active packages ask for. For a product description, froga checks the conditions with its own facts, because it is the one in force as soon as it is approved.

`product_description` gives the approved description that was merged last: its act and its `facts`. A fact is `gathered`, with its `value`, or `not_gathered`. It does not appear if no description is approved.

`classifications` gives the classification in force under each active classification package: its act, its `regulatory_class` and whether the legislation is a regulated product legislation. If several are approved under one package, the one in force is the last to be merged. A classification looks at the description that was merged before it.

`pending_activations` gives the packages that are not active and that somebody still has to activate or dismiss. froga does not activate any of them: somebody has to propose each activation. Each entry has these fields:

| Field | Value |
|---|---|
| `package` | The identifier of the package |
| `version` | The one that this executable has, or `null` if it does not have the package or does not load it |
| `classifications` | The acts that lead to the package now: classifications in force of active packages. It can be empty. |
| `withheld_acts` | The acts that would take the package off the list, but whose approval is not enough |

A package of a **regulated product legislation** is the classification package of one, a package that one of its classes leads to, or a package that any of these builds on. Taking away one of those packages needs an attested approval, and this version of froga cannot attest any. So once a class leads to that package, or somebody has activated it, it is either active or on this list. A new class, a new description, a dismissal or a deactivation does not take it off. The other packages leave the list when no class in force leads to them, or when somebody dismisses them.

`classifications` and `pending_activations` appear together, if either has something to say. These three appear only if they have something to say. None of the five appears if the dossier is not admitted.

| Field | What it gives |
|---|---|
| `dismissals` | Each merged act that dismisses an activation: its `act`, its `package`, its `reason` and whether it is `approved`. It is not if the package is one of a regulated product legislation. |
| `insufficient_approvals` | The merges of the dismissals that are not approved, in the same form as `approvals`. They are not in `approvals`. |
| `attestation_required` | The acts whose review needs an attested approval that is missing: the last product description, and the last classification under each regulated product legislation. This is so even if they are the first ones. |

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
| `types` | The act types that every system has: the assignment of letters, the activation of a package, the dismissal of an activation, the product description, the key of a person and the version change |
| `fields` | The fields that every product description has: whether the product contains an AI system. `required` says that the field cannot be absent |

The compilation verifies an SSH signature over the exact file bytes for identity `froga-package` and namespace `froga-base-v1`. The trusted OpenSSH allowed signers file must authorize that identity with the key of the publication workflow. Every package is verified in the same way. One file holds the signature of each package in `packages/`, one after another in the order of the file names. The command uses the embedded packages.

[JSON response schema](../../../schemas/status-1.2.json)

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

## AI Act package

The AI Act package, `froga/ai-act`, contains the regulatory classes of an AI system under Regulation (EU) 2024/1689, as amended by Regulation (EU) 2026/1744. It is not active until somebody activates it, and only applies to a product whose description says that it contains an AI system. It needs no usage licence, and you can activate it without an attested approval. The legislation is on regulated products. So `froga status` lists the last classification in `attestation_required`, and this version cannot take off the list a package that a class led to. Neither stops you from going on.

| `regulatory_class` | When | Leads to |
|---|---|---|
| `froga/ai-act:high_risk_product_section_a` | High risk because of the product, such as a toy, a lift or a gas appliance | `froga/ai-act-high-risk` |
| `froga/ai-act:high_risk_product_section_b` | High risk because of the product, such as a car, a drone or a machine | No package |
| `froga/ai-act:high_risk_use` | High risk because of the use, such as selecting job applicants | `froga/ai-act-high-risk` |
| `froga/ai-act:high_risk_product_section_a_and_use` | High risk because of the product, of Section A, and because of the use | `froga/ai-act-high-risk` |
| `froga/ai-act:annex_iii_exception` | The use is on the list of Annex III, but an exception applies and the product does not make it high risk | `froga/ai-act-exception` |
| `froga/ai-act:not_high_risk` | The Regulation applies and does not prohibit the system, and neither the product nor the use makes it high risk | No package |

The examples give an idea of each class. Its full text has all the conditions.

This version contains neither of the two packages that the classes lead to. `froga status` shows them as pending, with a `version` of `null`.

The classification also admits these fields, all of them optional. froga does not check that they agree with the class.

| Field of the classification | |
|---|---|
| `froga/ai-act:reasoning` | Why the product has that class |
| `froga/ai-act:prohibited_practices_check` | How you checked that Article 5 does not prohibit the system |
| `froga/ai-act:product_law` | The law of Annex I that covers the product |
| `froga/ai-act:annex_iii_use` | The use listed in Annex III |
| `froga/ai-act:exception_condition` | The condition of Article 6(3) that the system meets |
| `froga/ai-act:interacts_with_people` | Boolean. The system interacts directly with people. |
| `froga/ai-act:generates_synthetic_content` | Boolean. The system generates synthetic audio, images, video or text. |

The package does not cover everything in the Regulation:

- It has no class for a system that is out of scope or prohibited, or for a general-purpose AI model.
- It has no class called "limited risk" or "minimal risk", because the Regulation does not use those names.
- It has no class for a system that is high risk because of a law of Section B if a law of Section A also makes it high risk, or if its use is also listed in Annex III.
- It does not give a complete list of duties. The text of some classes mentions a few, such as registration, transparency or AI literacy. Others can apply.

Each class has its full text (`text`) and its citation (`citation`) in [the package](../../../packages/ai-act.json). Rodrigo Cilla Ugarte does the expert review and signs it. froga does not publish the package without that signature, or if the package changes after it.

## Other packages

A package adds types, fields, requirement rules or regulatory classes without a change in the program. This version contains the base package, the froga guidance package and the AI Act package. The [trial packages](../../../tests/packages) show the rest of the format, and only the tests use them.

| Field | Value |
|---|---|
| `id`, `version`, `license`, `requires_usage_license`, `requires_attested_approval` | As in the base package. Any licence. froga loads and judges a package that requires a usage licence even without that licence. `requires_attested_approval` must be false, because this version cannot check it. |
| `kind` | `guidance`, `standard` or `classification` |
| `depends_on` | The packages that it builds on, besides the base package |
| `types` | Each with its `id` and its `class`: `act` or `node` |
| `fields` | Each with its `id`, the `type` that receives it and its `shape`: `text`, `boolean` or `items`, a list of entries with a name each |
| `requirement_rules` | Each with `id`, `type`, `field`, `legal_force` and `citation`. Guidance also needs `origin` and `reason`. Instead of `field`, `fields` with the value `condition_facts` asks for each fact that a condition of an active package reads. |
| `applicability` | Required in a standard and in a classification package: the fact that makes the package applicable to a product, written like a `condition` |
| `condition` | Optional in a requirement rule: the `fact`, which is a field of the product description, and the value that it `equals`: text, true or false |

A **classification package** has the regulatory classes of one legislation. It has the fields of the table above, except `requirement_rules`. It has no coverage map, and declares exactly one type, of the class `act`: the classification. It also has these:

| Field | Value |
|---|---|
| `regulated_product_legislation` | Boolean. True if the legislation requires you to show that a regulated product conforms. |
| `regulatory_classes` | Each with its `id`, its `text`, the `citation` that supports it and `pending_activations`: the packages that the class leads to. A class that leads to none has an empty list. |

The [AI Act package](#ai-act-package) is the only classification package of this version. Two of the [trial packages](../../../tests/packages), `trial/law` and `trial/market`, are for legislations that do not exist.

Every name that a package declares starts with its identifier and a colon, for example `froga/base:product_description`. The order of the packages is fixed: each time, the next one is the first by identifier that has each dependency already in the list.

An activation is an act with the act type `froga/base:package_activation`, and with the `package` and its `version`. [`froga propose`](../propose/reference.md) proposes one. It counts only for the acts that are merged after it. With `active` set to `false`, the act deactivates the package. An act of the type `froga/base:activation_dismissal`, with the `package` and a `reason`, dismisses a pending activation.

The engine does not load a package with one of these defects:

| `defect` | What is wrong |
|---|---|
| `form_not_known` | It has a member, a kind, a class or a coverage map that this engine cannot read. Or it asks for something that this engine cannot check: an attested approval or the `requires` of the base package. |
| `dependency_not_loaded` | A package that it depends on is absent or is not loaded, or two packages depend on each other. |
| `type_without_prefix` | A type does not start with the identifier of the package. |
| `field_without_prefix` | A field does not start with the identifier of the package. |
| `rule_without_prefix` | A requirement rule does not start with the identifier of the package. |
| `class_without_prefix` | A regulatory class does not start with the identifier of the package. |
| `repeated_definition` | It declares the same type, field, requirement rule or regulatory class twice. |
| `type_not_in_dependencies` | It adds a field to a type that is not its own, of the base package or of a package in its `depends_on`. |
| `rule_field_not_known` | A requirement rule asks for a field that the type does not have. |
| `guidance_with_covers_map` | It is guidance and has a coverage map. |
| `rule_without_origin` | A requirement rule does not say where it comes from. In a standard, this only applies if `origin` is present. |
| `rule_without_reason` | A requirement rule does not say why. In a standard, this only applies if `reason` is present. |
| `rule_without_legal_force` | A requirement rule does not say whether it is `mandatory` or `guidance`. |
| `rule_without_citation` | A requirement rule has no citation for its legal force. |
| `condition_not_known` | A condition has an operator other than `equals`, or its value is not text, true or false. Or its fact is not a field of the product description that comes from this package or from one in its `depends_on`, or the value does not have the shape of that field. |
| `applicability_not_known` | The `applicability` has one of the defects of a condition. |
| `applicability_not_declared` | It is a standard or a classification package, and does not say which fact makes it applicable. |
| `regulated_legislation_not_declared` | It is a classification package, and `regulated_product_legislation` is absent or is not true or false. |
| `classification_with_requirement_rules` | It is a classification package and has requirement rules. |
| `classification_without_one_act_type` | It is a classification package, and it does not declare exactly one type, of the class `act`. |
| `regulatory_class_not_valid` | It is a classification package without regulatory classes. Or one of them lacks its text, its citation or its list of packages, names a package twice or without the form of an identifier, or has a member that the engine cannot read. |

## Alpha installation

| Item | Value |
|---|---|
| Executable | `0.5.0a4` |
| Platform | Linux x86-64 with glibc 2.28 or later |
| Installation | Python 3.11 or later and uv |
| To link and check keys | Git and OpenSSH 8.9 or later |
| Source tests | Rust 1.95.0, a C compiler, Git, OpenSSH, OpenSSL and jsonschema 4.x. Cargo downloads the dependencies the first time |

The wheel contains the executable. The ZIP contains source, instructions, the requirements matrix and results. SHA256SUMS identifies both files. The CLI and the base package have separate versions.

---

[Get started](tutorial.md) · [Remove froga](how-to.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
