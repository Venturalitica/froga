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
printf '%s\n' "$result" | jq -e '.format_version == "1.1" and .state == "unconfigured"'
```

If the result says `configuration_not_read`, keep the file and check its location. The file must be readable text with a line that starts with `system:`. Write the name in double quotes if it has a colon or a number sign. If it mentions `control_plane`, that line must be exactly `control_plane: true` or `control_plane: false`, and appear once. The files in `.froga` must be readable JSON, and neither the files nor their folders can be links. Do not remove them to get exit code 0.

## froga does not admit a package

The `rejection` names the act, and the package or the type.

| Reason | What to do |
|---|---|
| `package_not_carried` | This executable does not contain that package in that version. Check both, or use the version of froga that contains it. |
| `package_not_loaded` | The package has a defect. Look up `defect` in the [reference](reference.md) and tell whoever publishes the package. |
| `dependency_not_active` | If an earlier act already activates each package that it depends on and is merged, a merge record is missing: of that act or of the first one. [Complete it](../record/how-to.md) and propose nothing again. Otherwise, activate first the packages that it depends on. Wait until their merge records are in the default branch. Then propose this activation again as a new act, because an activation only counts the earlier ones. If it is already merged, undo it first. |
| `act_content_not_valid` | The act lacks a field, or has one that is not valid or not known. `defects` names each one, and [the guide to correct a proposal](../propose/how-to.md) says what to do. If a field is not known and the activation of its package is merged, a merge record is missing: [complete it](../record/how-to.md) and propose nothing again. Otherwise, if the act is merged, undo it and propose it again. |
| `act_type_not_active` | No active package declares acts of that type. If an earlier act already activates its package and is merged, a merge record is missing: of that act or of the first one. [Complete it](../record/how-to.md) and propose nothing again. Otherwise, activate its package first and propose the act again, or correct the `type`. |

To undo an activation that is already merged, follow [the steps to undo an act](../record/how-to.md). Undo first the later acts that use that package, starting with the last one.

## If a signature is not valid

If package verification fails, check that the signature covers the exact file and that your trusted list authorizes the signer. Never trust a key just because it came with an unverified package.

---

[Get started](tutorial.md) · [Command reference](reference.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1457
