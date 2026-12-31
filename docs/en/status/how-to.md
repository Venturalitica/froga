# Remove froga without changing your project

In the same shell as the [tutorial](tutorial.md), confirm that the tool directory still points to your temporary installation. If you closed that shell, avoid removing another copy of froga.

```sh
test -n "$UV_TOOL_DIR" && test -n "$UV_TOOL_BIN_DIR" &&
uv --offline tool uninstall froga
```

Close the shell to restore your usual paths. This command only removes the tool. The [dossier for each release](explanation.md) belongs in the product’s Git repository. The repository and downloaded files remain intact.

## If verification fails

Check that the wheel, ZIP and SHA256SUMS belong to the same version. If a digest differs, keep the files for investigation and do not run the binary.

## Detect an unconfigured directory

Run `froga status` inside the directory in CI. With froga and jq on the PATH, this check only succeeds for the expected result.

```sh
result=$(froga status) || exit 2
printf '%s\n' "$result" | jq -e '.format_version == "1.2" and .state == "unconfigured"'
```

If the result says `configuration_not_read`, keep the file and check its location. The file must be readable text with a line that starts with `system:`. Write the name in double quotes if it has a colon or a number sign. If it mentions `control_plane`, that line must be exactly `control_plane: true` or `control_plane: false`, and appear once. The files in `.froga` must be readable JSON, and neither the files nor their folders can be links. Do not remove them to get exit code 0.

## froga does not admit a package

The `rejection` names the act, and the package or the type.

| Reason | What to do |
|---|---|
| `package_not_carried` | This executable does not contain that package in that version. Check both, or use the version of froga that contains it. |
| `package_not_loaded` | The package has a defect. Look up `defect` in the [reference](reference.md) and tell whoever publishes the package. |
| `earlier_step_missing` | This activation or classification needs other acts approved first. `needs` names each one. [Complete them](#complete-the-earlier-steps). |
| `act_content_not_valid` | If an earlier product description is merged without its merge record, [complete it](../record/how-to.md) first and run `froga status` again: it can change which fields froga asks for. The act lacks a field, or has one that is not valid or not known. `defects` names each one, and [the guide to correct a proposal](../propose/how-to.md) says what to do. If a field is not known and the activation of its package is merged, a merge record is missing: [complete it](../record/how-to.md) and propose nothing again. Otherwise, if the act is merged, undo it and propose it again. |
| `act_type_not_active` | No active package declares acts of that type. `needs` names the steps that lead to it. [Complete them](#complete-the-earlier-steps). |
| `package_not_active` | The act deactivates a package that is not active. Close its pull request, or undo it if it is merged. |
| `package_still_needed` | Another active package builds on this one. `needed_by` names each one. If the act is merged, undo it. Then [deactivate them](../propose/how-to.md#deactivate-a-package) first. |
| `package_always_active` | Nobody can deactivate the base package. Close the pull request, or undo the act if it is merged. |
| `activation_not_pending` | The act dismisses an activation that was not pending when the act was merged. Look at `pending_activations`. Close the pull request, or undo the act if it is merged. |
| `approved_act_removed` | An approved act about packages, or its merge record, is no longer in the default branch or in this copy. [Put it back](#somebody-changed-the-dossier-by-hand). |
| `act_changed_after_its_merge` | An act does not say what it said when it was merged. [Put it back](#somebody-changed-the-dossier-by-hand). |

If froga does not admit an activation that is already merged, follow [the steps to undo an act](../record/how-to.md). If froga admitted it, you cannot undo it like that: [deactivate the package](../propose/how-to.md#deactivate-a-package).

## Complete the earlier steps

With `earlier_step_missing` or `act_type_not_active`, `needs` lists what is missing, in the order to follow. If the list is empty, froga loads no package with that act type. Check the `type`, and look for its package in `not_loaded`, in `froga status --catalog`.

Each entry gives the `type` of act that you need. `act` is the one that froga found before yours, or `null` if there is none. `lacks` says what that act lacks.

1. If an entry has `approval` and gives an `act`, start there. That act is not approved in this copy. If it is merged, only its merge record is missing: [complete it](../record/how-to.md) and propose nothing again. If it is not merged, it has to be approved first. Run `froga status` again. If nothing is missing, you have finished.
2. If your act is already merged and the other entries remain, [undo it](../record/how-to.md). Until then, froga accepts no other proposal.
3. If the missing act was already approved, but later than yours, go to step 4. Otherwise, do what each entry says:

   - **`approval`, for an activation.** Propose the activation of `package`. Its `version` is in `activations`, in `froga status --catalog`.
   - **`approval`, for a product description.** Propose a description that states the fact in `fact` with the value in `equals`, if it is true of your product. If it is not, the package does not apply: do not activate it.
   - **`result`.** The last approved description does not state the fact in `fact`, or gives it another value. If the description is right, the package does not apply: do not activate it. If it is already active, do not propose a classification under it. If the description is wrong, propose a new one.

4. Wait until the merge records are in the default branch. Then propose your act again, as a new one. froga only looks at the acts that come before it.

A new description replaces the previous one. State in it every `fact` of the list, and keep what the previous one said.

## Somebody changed the dossier by hand

Only a merged act activates a package, deactivates it, classifies the product or dismisses an activation. froga compares the dossier with the history of the default branch. If somebody deleted an approved act of those, or its merge record, froga says `approved_act_removed`. While the merge record of a deleted act is still there, it says `merged_act_missing`. If somebody changed any act after its merge, it says `act_changed_after_its_merge`.

1. Go to the folder of the system, the one that has `.froga`. Find the change there. The first command shows what is only in your copy, and the second one what is in the default branch. If the answer has `act`, look for that name:

   ```sh
   git status --short -- .froga
   git log -m --first-parent --stat -- .froga/acts .froga/merges
   ```

2. If the change is in the default branch, revert it with a pull request. If it is only in your copy, the next command puts back both folders. It also deletes any other change that you have not saved in them:

   ```sh
   git restore --source=HEAD --staged --worktree -- .froga/acts .froga/merges
   ```

3. Run `froga status` again.
4. If the change was right, propose it as an act: [deactivate the package](../propose/how-to.md#deactivate-a-package), [dismiss the activation](../propose/how-to.md#dismiss-a-pending-activation) or [classify the product again](../propose/how-to.md#classify-the-product).

froga also says `approved_act_removed` while you [write an older merge record again](../record/how-to.md#write-an-older-record-again). It stops when the new record is in the default branch.

Without `git`, or in a copy that lacks part of the history, froga may not see these changes. It does not notice them either in these cases:

- Somebody first made the dossier not admitted.
- Somebody moved the folder of the system and deleted the act in the same commit.
- Somebody replaced the default branch with another branch that does not have the act.
- Somebody wrote a merge record by hand.
- Git does not keep the files of `.froga` as they are, because a filter such as Git LFS or git-crypt changes them.

There are two cases that putting the files back does not solve:

- **You start another system where there was one.** froga still looks for the acts of the first one, and says `approved_act_removed`. Give each system its own folder.
- **An old act was merged with rebase, and its branch had several commits.** A new clone can say `act_changed_after_its_merge`, although nobody changed the act. Undo the act and propose it again. `froga record` no longer admits those merges.

## froga does not admit a signature

froga gives these reasons only if the dossier has a key. [The other reasons about keys](../propose/how-to.md#link-your-key) are in the guide to link one.

| Reason | What to do |
|---|---|
| `act_before_its_key` | The act has the signature of a key that entered the dossier later. |
| `key_not_attributable` | The act has the signature of a key that the dossier does not have. froga does not say that the signature is wrong. It cannot say whose it is. |
| `signature_not_valid` | The signature does not match the commit, or was made for something other than git. |
| `presence_not_proven` | The signature is of a security key, and nobody touched it. Link a key that was made without the option `no-touch-required`. The act has to be proposed again. |
| `signature_algorithm_not_admitted` | No engine version has admitted that algorithm. |
| `act_changed_after_its_merge` | Somebody changed the file of the act after its merge. [Put it back](#somebody-changed-the-dossier-by-hand), and find out who did it. froga gives this reason without keys too. |
| `act_commits_not_found` | The default branch does not have the commits of the branch of the act. It was merged with squash or rebase, or somebody moved the folder of the system. Once there is a key, that folder has to stay where it is. If it moved, move it back. |

For the other reasons, if the act is merged, [undo it](../record/how-to.md) and propose it again. If it is not, close its pull request and propose it again. A person whose key is not in the dossier has to [link it](../propose/how-to.md#link-your-key) before signing.

## froga cannot read the history

- **`history_incomplete`.** The copy does not have all the commits. Run `git fetch --unshallow`. In a GitHub workflow that runs `froga status`, give `fetch-depth: 0` to `actions/checkout`. `froga record` does not need it.
- **`history_altered`.** What an object of the history holds does not match its name. The copy is damaged, or somebody changed it. Make another clone, and find out what happened to this one.
- **`history_not_read`.** `git` is not installed, the folder is not a repository of git, or the repository has no commit or is damaged. In a container, git can also refuse a folder that belongs to another user.

## If a signature is not valid

If package verification fails, check that the signature covers the exact file and that your trusted list authorizes the signer. Never trust a key just because it came with an unverified package.

---

[Get started](tutorial.md) · [Command reference](reference.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
