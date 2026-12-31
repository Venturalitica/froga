# Correct or repeat a proposal

`froga propose` answers with one line of JSON. Look at `state` first, and then at the reason.

## The content of the act is not valid

With `act_content_not_valid`, `defects` has one entry for each field. Correct them all and repeat. Nothing was written.

| `code` of the defect | What to do |
|---|---|
| `field_missing` | An active package asks for that field, and it is absent or empty. Write it. |
| `field_not_valid` | The value does not have the shape of the field. `froga status --catalog` gives its `shape`. `regulatory_class` is a text. In `raci`, a letter is not `R`, `A`, `C` or `I`, it does not hold a list of names, or the name of an act has a backtick, a vertical bar, a line break or an invisible sign. |
| `field_not_known` | No active package declares that field for this act type. Check the name, or activate its package first. froga writes `form_version`, `engine_version`, `accounts` and `approvals_without_time` itself. In an act that links a key, it writes everything except `type`. |
| `regulatory_class_not_declared` | The classification package of that act does not declare that class. `classifications`, in `froga status --catalog`, gives its classes. Copy the `id` exactly. |

The shapes are `text`, `boolean` and `items`. A `text` cannot be empty. A `boolean` is `true` or `false`, without quotes. `items` is a list, and each entry has exactly an `id` and a `text`. Two entries cannot have the same `id`. If you do not have an optional fact, leave its field out.

`froga/base:contains_ai_system` is always necessary. Say `false` if the product contains no AI system.

## The command is rejected for another reason

| Reason | What to do |
|---|---|
| `initial_raci_not_recorded` | The folder has no acts. Check that you are in the default branch, and `--system`. If it is a new system, start with [froga init](../init/tutorial.md). |
| `record_not_admitted` | Run `froga status` and correct what it says. |
| `acts_awaiting_approval` | The acts in `awaiting` have no merge record in your copy. If you are in the branch of a proposal, go back to the default branch. Otherwise, wait for the workflow to finish, run `git pull` and repeat. If the merge record is still missing, [complete it](../record/how-to.md). |
| `copy_out_of_date` | Your copy and the default branch do not say the same: an act, a merge record, the letters, the accounts or the engine version. Go to the default branch, run `git pull` and repeat. If it still happens, check that you are at the root of the repository, that `--system` gives the folder of the system, and that `GITHUB_REPOSITORY` does not name another repository. |
| `merge_commits_not_allowed` | The repository does not allow merge commits, and froga needs them to keep the signatures. [Allow them](../approve/how-to.md#allow-merge-commits). |
| `act_already_proposed` | Another act of this system waits in an open pull request, and it could change what yours has to say. Merge it and wait for its merge record, or close it. Then repeat. |
| `proposer_without_identity` | The dossier does not link the account of the token to any person. Use the token of a person in the dossier. |
| `proposer_not_responsible` | That person does not have the `R` for this act type. Ask a person who has it to propose the act. If nobody has it, [change the letters](#change-the-letters). |
| `engine_version_not_later` | [See how to change the version](#change-the-engine-version). |
| `act_without_accountable` | Nobody has the `A` for this act type, so nobody could approve it. [Change the letters](#change-the-letters) first. |
| `proposer_is_the_approver` | The organisation keeps the two duties apart, and the account of the token belongs to the person with the `A`. Ask another person with the `R` to propose the act. If nobody else has it, [change the letters](#change-the-letters). |
| `nobody_can_change_the_letters` | The organisation keeps the two duties apart, and only the person with the `A` of `froga/base:raci_assignment` would have its `R`. That person could not propose the next letters. Give the `R` to another person too. |
| `account_not_found` | The account in `account` does not exist on GitHub, or belongs to an organisation or a program. Correct the name. |
| `raci_not_valid` | The new letters lack the `R` or the `A` of `froga/base:raci_assignment`. Without them, nobody could change the letters again. |
| `more_than_one_accountable` | An act type has more than one `A`. Leave one. |
| `act_type_not_active`, `package_not_carried`, `package_not_loaded`, `package_not_active`, `package_still_needed`, `package_always_active`, `activation_not_pending` | [See what to do](../status/how-to.md) when froga does not admit a package or a type. |
| `earlier_step_missing` | This activation or classification needs other acts approved first. `needs` names each one, in the order to follow. [Complete them](../status/how-to.md#complete-the-earlier-steps) and repeat. |

## Change the letters

New letters are an act like the others. The person with the `R` of `froga/base:raci_assignment` proposes them, and the person with its `A` approves them. Write account names of GitHub:

```json
{
  "type": "froga/base:raci_assignment",
  "raci": {
    "froga/base:raci_assignment": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:package_activation": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:product_description": { "R": ["luis-gh"], "A": ["eva-gh"], "C": ["ana-gh"] }
  }
}
```

Write all the letters, and not only the ones that change: this list replaces the previous one. If you leave an act type out, nobody can propose or approve it. The exception is [the version change](#change-the-engine-version). You can name an account that is not in the dossier yet. froga then gives that person an identity.

The new letters count from the moment of their merge, once its merge record is in the default branch. The acts merged before keep their approval.

This version cannot link a second account to a person who is already in the dossier. An account that the dossier does not know is a new person.

## Change the engine version

A dossier fixes the version of froga that judges it, in `.froga/engine.json`. Every other version answers `engine_version_mismatch`. To go on with a new one, propose the change as an act. What was approved before stays approved.

1. Finish what is open with the version that you use now: every act needs its merge record. `froga status` has to say `recorded`.
2. Install the new version. Update your copy of the default branch.
3. Save this as `act.json`, outside the repository, and run `froga propose act.json`:

   ```json
   { "type": "froga/base:version_change" }
   ```

4. Write the new version in the workflow that records merges, and merge that change into the default branch. Do it before the next step. If the act is not merged in the end, put the old version back.
5. Ask the person with the `A` to merge the act with a merge commit. To sign it with `froga approve`, that person needs the new version too. Wait for its merge record and run `git pull`.

The person who proposes needs the `R` for `froga/base:version_change`, and the one who approves needs its `A`. If the letters leave one of the two out, froga looks at the same letter of `froga/base:raci_assignment`.

If the organisation keeps the two duties apart, those are two people. A dossier of 0.5.0a3 can have only one person for both letters. Then nobody can propose the change: undo every act and repeat [froga init](../init/tutorial.md) with the new version.

Each version says in its notes from which ones it can change. If the workflow ran with the old version, update it and [record the merge by hand](../record/how-to.md).

If an earlier approval has no time in its merge record, froga names its act in `approvals_without_time`, inside the change. Only those approvals count without a time.

| Reason | What to do |
|---|---|
| `engine_version_not_later` | The dossier already uses the version of this executable, or a later one. Check the version that you run. If `froga status` gives this reason, [undo](../record/how-to.md) the act in `act`. |
| `engine_version_mismatch` | Check that the `type` in your file is `froga/base:version_change`. If it is, this executable cannot start from the version in `engine_version`. Look in the notes of the version for the ones that it accepts. |
| `engine_version_not_in_force` | The act in `act` was written with a version that was not in force when it was merged. [Undo it](../record/how-to.md) and propose it again with the version that the dossier fixes. |
| `approval_not_recorded` | The change in `act` names in `approvals_without_time` an act that nobody has approved in this copy. Run `git pull`. If it still says so, somebody changed the act by hand: do not merge it, and propose the change again. |
| `engine_version_not_known` | This executable cannot judge the version of the act in `act`. If the version exists, use a froga that knows it. If the act does not say its version, someone wrote it by hand: undo it. |
| `engine_version_changed_without_an_act` | `.froga/engine.json` says a version that no act gives, or is missing. Restore the file from the history. |
| `raci_change_not_supported` | A change of letters was written with 0.5.0a3, which did not support it. Undo it and propose it again after the version change. |

If the change is rejected with any other reason that is not about who proposes it, the problem is already in the dossier. Look for the reason in [froga status](../status/how-to.md), [froga record](../record/how-to.md) or [froga init](../init/how-to.md).

## Link your key

A key that is yours and that nobody else can use lets you sign. This act says in the dossier which key it is, and from when. Each person links their own.

The organisation owner goes first. Until the dossier has the key of the owner, nobody can sign for another person, and an open request blocks the next one.

1. Use an SSH key of the type Ed25519, or ECDSA with P-256 or P-384. To make one, run `ssh-keygen -t ed25519`. A [security key](../approve/how-to.md#use-a-security-key) also works, and proves more.
2. Add the public key to your GitHub account, as a **signing key**. An authentication key does not count.
3. Save this as `act.json`, outside the repository:

   ```json
   { "type": "froga/base:person_key" }
   ```

4. Propose the act with your own token. froga reads only the public key, in the file that ends with `.pub`. OpenSSH uses the private one to sign, and asks you for its passphrase.

   ```sh
   froga propose act.json --key ~/.ssh/id_ed25519
   ```

5. Get the other signature that the table below asks for. The first key of the organisation owner needs none. `froga status` answers `key_not_authorized` in that branch until then. If another person signs, that person first asks you for the fingerprint, outside GitHub, and compares it with the one in the pull request. You get yours with `ssh-keygen -lf ~/.ssh/id_ed25519.pub`.
6. Merge the pull request with a merge commit. Squash and rebase leave the signatures out of the default branch, and froga does not record an act that was merged in that way. The organisation owner has to merge the act of their own first key. Any person in the dossier can merge the others.
7. Wait for the merge record and run `git pull`. `keys`, in `froga status`, shows your key.

| Key | Who has to sign, besides the key itself |
|---|---|
| The first one of the organisation owner | Nobody. It comes before every other key. |
| The first one of another person | The organisation owner, or the person who approved the letters that brought that person into the dossier |
| Another one of the same person | That person, with a key that is already in the dossier, or the organisation owner |

Whoever signs needs a key that was in the dossier before. They sign with [froga approve](../approve/tutorial.md), their own token and the last commit of the pull request:

```sh
froga approve REVISION --key ~/.ssh/id_ed25519
```

froga counts a signature only if its commit is about the act. The commit changes the file of the act and nothing else, or it is empty and its message says that it approves the act. `froga approve` makes one of these. Other signed work on that branch does not authorise anything.

Once the dossier has a key, froga checks the SSH signatures in the branch of each act. If the act was merged later than the first key, froga does not admit a signature with a key that the dossier did not have at that moment. An act that nobody signed is still admitted.

| Reason | What to do |
|---|---|
| `key_file_not_read` | There is no file with that name and `.pub`. `--key` takes the name without `.pub`. |
| `key_not_valid` | That file does not hold a public key as OpenSSH writes it. If `froga status` gives this reason, somebody wrote the act by hand: undo it. |
| `key_algorithm_not_admitted` | froga does not take a new key of that type. `signature_algorithms`, in `froga status --catalog`, lists the ones that it takes. |
| `key_not_in_the_account` | Your account on GitHub does not list the key as a signing key. Add it and repeat. |
| `key_not_usable` | OpenSSH did not sign: its own message says why. Check the passphrase, and that the private key is next to the public one or in your agent. |
| `commit_not_as_signed` | GitHub kept a commit that is not the one that you signed. Nothing was proposed. Repeat, and if it happens again, tell the froga project. |
| `key_not_used` | `--key` only goes with an act of the type `froga/base:person_key`. |
| `key_not_proven` | No commit in the branch of the act has the signature of the key that it links. If the act changed after that signature, or that commit changed other files too, the signature does not count. Propose it again with `--key`. |
| `key_not_authorized` | The signature of the table above is missing or its message does not approve the act, or the owner did not merge the act of their first key. If the act is not merged, get the signature. If it is, undo it. If that person signed and later somebody joined two copies of the branch, that person has to sign again. |
| `key_already_linked` | That key was already in the dossier. Close the pull request, or undo the act. |
| `signer_is_not_the_key_holder` | That key belongs to another person in the dossier. Nobody can have the key of somebody else: make a new one. |
| `key_act_not_valid` | The account in the act does not belong to its person, or the key is written in another way. Somebody wrote it by hand: undo it. |

This version cannot remove a key from the dossier.

## Data is missing

With `requires_person`, `missing` lists what to supply.

- `act.json` means that you did not name a file.
- `type` means that the file does not say the act type.
- `froga.yaml` means that the file is absent, or that the name of the system cannot be shown. A name has at most 100 characters, and no backtick, vertical bar, line break or invisible sign.
- `repository` means that the repository is not on the server in `GITHUB_SERVER_URL`, or that `GITHUB_REPOSITORY` is not valid.
- `--key` means that the act links a key and you did not give it. [See how](#link-your-key).
- `GITHUB_TOKEN` is a variable of the terminal.

## The repository has changed its name

Give the new name. It must be the same repository:

```sh
export GITHUB_REPOSITORY=acme/new-name
froga propose act.json
```

## Prepare a standard

This version contains no standard yet. When one arrives, this is how it works.

A standard says which fact makes it applicable to a product. `activations`, in `froga status --catalog`, gives that fact in `needs`. State it in the product description, and wait for its approval. Only then does froga let you propose the activation. In that description, froga does not accept other fields of a package that is not active.

Once the standard is active, some of its requirement rules can apply only under a condition. froga checks them with the facts in the description that you propose. For another act, it uses the last approved description.

## Classify the product

A classification says which regulatory class your product has under one legislation. froga does not choose the class: a person proposes it and the person with the `A` approves it.

For the AI Act, read [how to choose a class](#choose-a-class-of-the-ai-act) before you start. Check the scope and the prohibited practices before you activate the package. Once the package is active, this version of froga cannot take it off the list for good: if you deactivate it, it goes back to `pending_activations`.

1. Look for the legislation in `classifications`, in `froga status --catalog`. It gives the `type` of the act, the classes with their citations, and in `needs` the fact that makes the legislation applicable.
2. State that fact in the product description. A new description replaces the previous one, so keep what it said. For the AI Act, the fact is `"froga/base:contains_ai_system": true`. Wait for its approval and its merge record. Then propose the activation of the package, and wait again. Its `version` is in `activations`, in `froga status --catalog`:

   ```json
   {
     "type": "froga/base:package_activation",
     "package": "froga/ai-act",
     "version": "0.1.0-dev"
   }
   ```

3. Check that the letters name who proposes and who approves that `type`. If they do not, [change them](#change-the-letters).
4. Propose the classification, with the `id` of the class:

   ```json
   {
     "type": "froga/ai-act:classification",
     "regulatory_class": "froga/ai-act:high_risk_use",
     "froga/ai-act:reasoning": "The system ranks job applicants, a use listed in Annex III, point 4."
   }
   ```

5. When it is approved and has its merge record, `froga status` shows it in `classifications`. `pending_activations` gives the packages that the class leads to. Look first at the `version` of each one:
   - **It is `null`.** This version of froga does not have that package. Do not propose its activation, and do not dismiss it. It stays on the list, and `state` is still `recorded`. You can activate it when you use a version of froga that has it.
   - **It has a version.** Look at the `needs` of the package in `activations`, in `froga status --catalog`. If the list is empty, propose the activation. If it has a fact and that fact is true of your product, state it in the description and propose the activation, one act at a time. If it is not true, do not activate the package: [dismiss it](#dismiss-a-pending-activation).

### Choose a class of the AI Act

This version has one classification package, for [the AI Act](../status/reference.md#ai-act-package). The Regulation looks at two things, and each has its list at the end of the law:

- **The product.** Annex I lists the EU laws on certain products. Section A has, for example, toys, lifts and gas appliances. Section B has, for example, cars, drones and machinery. If one of those laws makes an AI system high risk, only a few articles of the Regulation apply to that system. If not, the rest of the Regulation can still apply.
- **The use.** Annex III lists sensitive uses, such as selecting job applicants, assessing students or assessing whether a person is creditworthy.

Read the full text of each class in [the package](../../../packages/ai-act.json) before you choose. Follow this order, and write each answer in the field of the classification that the step names:

1. **Scope.** Check Article 2 for the system as you will place it on the market or put it into service, not for the development work. If the Regulation does not apply, do not activate the package. If the system is free and open source, do steps 2 to 4 and check Article 50 before you decide that it is out of scope. It is out only if it is not high risk and neither Article 5 nor Article 50 covers it. Classify the system even if the rules for its class do not apply yet: Article 113 gives the dates.
2. **Prohibited practices.** Check Article 5. If it prohibits the system, stop. Do not activate the package and do not propose a class: no class makes the system lawful. If the product is of Section B and Article 5 seems to prohibit the system, ask an expert. Write how you checked it in `froga/ai-act:prohibited_practices_check`.
3. **Product.** Check whether Article 6(1) makes the system high risk because of a law listed in Annex I. Note whether that law is in Section A or in Section B, in the version of Annex I in force on the day you classify. Write the law in `froga/ai-act:product_law`.
4. **Use.** Check whether the use is listed in Annex III, and write it in `froga/ai-act:annex_iii_use`. If it is, check whether the exception of Article 6(3) applies, and write the condition that the system meets in `froga/ai-act:exception_condition`. That exception never applies if the system does profiling, that is, if it uses personal data automatically to assess or predict something about a person, such as their work performance, finances, health, interests or behaviour. If the system has several uses, check each one: one listed use without the exception makes it high risk.
5. **Transparency.** Say in `froga/ai-act:interacts_with_people` and `froga/ai-act:generates_synthetic_content` whether the system does those things.
6. **Class.** Choose the class that matches the answers of steps 3 and 4, and write why in `froga/ai-act:reasoning`. The exception of Article 6(3) never removes a high risk that comes from the product.

No class covers a system that is high risk because of a law of Section B if a law of Section A also makes it high risk, or if its use is also listed in Annex III. A product with several AI systems of different classes does not fit in one class either. In both cases, ask for expert advice, and do not propose a class until you have it.

The texts of the classes name two duties that apply to many systems, whatever their class:

- **AI literacy, in Article 4.** The provider, and anyone who uses the system for more than private purposes, must take measures to help their staff learn what they need to know about AI. This includes other people who run or use it for them.
- **Transparency, in Article 50.** In some cases people must be told that they are dealing with AI, that AI made or altered the content, or that a system recognises their emotions or sorts them by biometric data.

### If a law moves to another section

A law can move from Section A to Section B of Annex I. That changes the class of its products. For example, the laws on medical devices, Regulations (EU) 2017/745 and 2017/746, are in Section A. In December 2025 the European Commission proposed to move them to Section B, in [COM(2025) 1023](https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:52025PC1023). At the end of December 2026 the proposal was not adopted. Until a change like this applies, use Section A.

When it applies:

1. Look in the dossier for the classifications whose `froga/ai-act:product_law` names that law.
2. Go through [the steps to choose a class](#choose-a-class-of-the-ai-act) again, with the new version of Annex I.
3. Propose the new classification. Write in `froga/ai-act:reasoning` which act moved the law and since when. The previous classification stays in the dossier.

The class of Section B leads to no package. But `froga/ai-act-high-risk` stays in `pending_activations`, with the new act in `withheld_acts`, because this version of froga cannot check the attested approval that taking it off needs. Do not dismiss it.

### Correct a class

To correct a class, propose another classification under the same legislation. The last one to be merged is the one in force, and both stay in the dossier. If you change the product description, check that the class is still right: froga does not warn you. If the new description no longer has the fact that makes the legislation applicable, froga refuses another classification under it. The last one stays in force until you deactivate the package of the legislation.

If the legislation is on regulated products, a new class does not take any package off the list. froga shows the new act in `withheld_acts` of each pending package that the earlier class led to and the new one does not, because the change needs an attested approval.

## Dismiss a pending activation

If a class leads to a package that your product does not need, somebody can dismiss it and say why.

1. Check that the package is in `pending_activations`, in `froga status`.
2. Check that the letters name who proposes and who approves `froga/base:activation_dismissal`. If they do not, the letters of `froga/base:package_activation` apply.
3. Propose the act, with the reason:

   ```json
   {
     "type": "froga/base:activation_dismissal",
     "package": "example/guide",
     "reason": "The product has no part that this guide covers."
   }
   ```

4. When it is merged and has its merge record, look at `dismissals`, in `froga status`. If `approved` is `true`, the package is no longer in the list. If it is `false`, the package comes from a regulated product legislation and stays in the list. The act and its reason stay in the dossier.

A later classification that leads to the package puts it in the list again. To activate a dismissed package, propose its activation.

## Deactivate a package

Propose its activation again, with `active` set to `false` and the version that is active:

```json
{
  "type": "froga/base:package_activation",
  "package": "example/guide",
  "version": "1.0.0",
  "active": false
}
```

Deactivate first the packages that build on it. froga keeps the acts that used the package, and accepts no new act of its types. If the package comes from a regulated product legislation, it goes back to `pending_activations`. The same happens if a class in force leads to it and nobody has dismissed it since.

Do not delete the activation from the repository: froga then stops admitting the dossier.

## Change a description

Propose a complete description again. `froga status` shows the last approved one, and the history keeps the earlier ones.

## GitHub does not answer as expected

With `forge_refused`, look at `http_status`. If the answer includes `branch`, look on GitHub for that branch and its pull request. If there is no pull request, delete the branch before you repeat.

- 301 means that the repository has a new name. [Give it](#the-repository-has-changed-its-name).
- With `act_file_not_read`, check the path of the file. With `act_file_not_valid`, check that it is JSON.
- With `forge_answer_not_valid`, the answer lacks something. It also happens if a folder of the dossier has 1,000 files or more, because GitHub cuts the list.
- `configuration_not_read`, `history_altered`, `history_not_read` and `history_incomplete` are explained in [froga status](../status/how-to.md), and `engine_version_mismatch` in [the version change](#change-the-engine-version).

The other reasons are the same as in [froga init](../init/how-to.md).

---

[Describe the product](tutorial.md) · [froga propose reference](reference.md) · [Why the product is described first](explanation.md) · [Español](../../es/propose/how-to.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
