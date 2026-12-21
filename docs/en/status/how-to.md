# Detect an unconfigured directory

Run `froga status` inside the directory in CI. With froga and jq on the PATH, this check only succeeds for the expected result.

```sh
result=$(froga status) || exit 2
printf '%s\n' "$result" | jq -e '.format_version == "1.0" and .state == "unconfigured"'
```

If the result says `configuration_not_read`, keep the file and check its location. This preview cannot interpret the file. Do not remove it to get exit code 0.

---

[Get started](tutorial.md) · [Command reference](reference.md) · [What an evidence record is and why responsibilities come first](explanation.md) · [Español](../../es/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427
