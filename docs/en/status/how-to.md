# Remove froga without changing your project

In the same shell as the [tutorial](tutorial.md), confirm that the tool directory still points to your temporary installation. If you closed that shell, avoid removing another copy of froga.

```sh
test -n "$UV_TOOL_DIR" && test -n "$UV_TOOL_BIN_DIR" &&
uv --offline tool uninstall froga
```

Close the shell to restore your usual paths. This command only removes the tool. The [evidence record for each release](explanation.md) belongs in the product’s Git repository. The repository and downloaded files remain intact.

## If verification fails

Check that the wheel, ZIP and SHA256SUMS belong to the same version. If a hash differs, keep the files for investigation and do not run the binary.

## Detect an unconfigured directory

Run `froga status` inside the directory in CI. With froga and jq on the PATH, this check only succeeds for the expected result.

```sh
result=$(froga status) || exit 2
printf '%s\n' "$result" | jq -e '.format_version == "1.0" and .state == "unconfigured"'
```

If the result says `configuration_not_read`, keep the file and check its location. This preview cannot interpret the file. Do not remove it to get exit code 0.

If package verification fails, check that the signature covers the exact file and that your trusted list authorizes the signer. Never trust a key just because it came with an unverified package.

---

[Get started](tutorial.md) · [Command reference](reference.md) · [What froga is and how a release is approved](explanation.md) · [Español](../../es/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
