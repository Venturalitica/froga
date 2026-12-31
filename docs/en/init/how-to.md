# Correct or repeat froga init

`froga init` answers with one line of JSON. Look at `state` first, and then at the reason.

## Data is missing

With `requires_person`, `missing` lists everything that a person has to supply. Correct the file and run the command again. Nothing was written.

- `GITHUB_TOKEN` is a variable of the terminal, not a field of the file.
- `first_commit` means that the repository is empty. Create a README on GitHub.
- `repository` means that the address is incomplete, or that it is not on the server in `GITHUB_SERVER_URL`. Without that variable, the server is `https://github.com`.
- `system` and `people` mean that a name is empty, is longer than 100 characters, or has a backtick, a vertical bar, a line break or an invisible sign.
- `raci` means that a letter is not `R`, `A`, `C` or `I`, that it does not hold a list of names, or that the name of an act has one of those signs.

## The command is rejected

| Reason | What to do |
|---|---|
| `raci_exists` | The system already has its letters. Do not run the command again. To change them, [propose new ones](../propose/how-to.md#change-the-letters). |
| `configuration_exists` | There is a `froga.yaml` without letters. If nothing uses it, delete it with a pull request and repeat. |
| `record_exists` | There is a `.froga` folder without letters. If you undid the first act, [revert its merge record too](../record/how-to.md). Otherwise, find out who created the folder before you delete it. |
| `system_folder_is_not_a_folder` | A file or a link is in the place of the folder given with `--system`. Choose another folder. |
| `initial_raci_proposed` | An open pull request already proposes the letters. Merge it, or close it and repeat. |
| `merge_commits_not_allowed` | The repository does not allow merge commits. [Allow them](../approve/how-to.md#allow-merge-commits). |
| `letter_without_forge_account` | Someone with a letter has no GitHub account in the file, or the account does not exist or belongs to an organisation. |
| `person_without_forge_account` | The same happens to someone in `people` who has no letter. Correct the account or remove the person. |
| `owner_without_forge_account` | The same happens to the organisation owner. |
| `more_than_one_accountable` | An act has more than one `A`. Leave one. |
| `proposer_is_the_approver` | The organisation keeps the two duties apart, and the token belongs to the organisation owner, who has to approve this act. Use the token of another person. |
| `proposer_without_identity` | The organisation keeps the two duties apart, and the account of the token belongs to nobody in `people`. Use the token of a person in the file. |
| `nobody_can_change_the_letters` | The organisation keeps the two duties apart, and only the person with the `A` of `froga/base:raci_assignment` has its `R`. That person could not propose new letters. Give the `R` to another person too. |

## GitHub does not answer as expected

With `forge_refused`, look at `http_status`. 401 means that the token is not valid. 403 and 404 usually mean that it has no access to that repository. 301 means that the repository has a new name. Write the new address in the file. 422 can mean that the repository has a branch called `froga`. GitHub cannot create `froga/act/IDENTITY` next to it.

With `forge_answer_not_valid`, GitHub sent an answer that froga cannot use. Repeat the command.

If the answer includes `branch`, that branch can exist, and so can its pull request. Look on GitHub. If the pull request is there, use it. If there is only a branch, delete it and repeat.

With `forge_unreachable`, check the network. If your company uses its own certificates, put the path of the PEM file in `SSL_CERT_FILE`. `certificates_not_read` means that the file has no readable certificate.

With `init_file_not_read`, check the path of the file. With `init_file_not_valid`, check that it is JSON.

## Several products in one repository

Give each product its folder, and use the same folder with every command:

```sh
froga init kiosk.json --system products/kiosk
froga status --system products/kiosk
```

---

[Set up a repository](tutorial.md) · [froga init reference](reference.md) · [Why the first act assigns responsibilities](explanation.md) · [Español](../../es/init/how-to.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
