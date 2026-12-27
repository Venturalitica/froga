# Record who merges each act

When someone merges an act on GitHub, that merge is its approval. In this tutorial you will add a workflow that writes down who merged it, so that the repository itself says so. You will then see that approval with `froga status`.

Start with the repository of [the previous tutorial](../init/tutorial.md), before you merge its pull request. If you have merged it already, do steps 1 and 2, and then [record that merge by hand](how-to.md).

## 1. Let the workflow open pull requests

On GitHub, open **Settings**, **Actions**, **General**. Under **Workflow permissions**, select **Allow GitHub Actions to create and approve pull requests** and click **Save**. If you cannot select it, the organisation on GitHub has to allow it first. froga needs it because everything it writes goes through a pull request.

## 2. Add the workflow

Save this file as `.github/workflows/froga.yml`. Replace `VERSION` with the version that you installed, as shown by `uv tool list`. Merge it into the default branch.

```yaml
name: froga
on:
  pull_request:
    types: [closed]
permissions:
  contents: write
  pull-requests: write
jobs:
  record:
    if: github.event.pull_request.merged && startsWith(github.head_ref, 'froga/act/')
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
        with:
          ref: ${{ github.event.repository.default_branch }}
          persist-credentials: false
      - uses: astral-sh/setup-uv@bec219d24cd3e171d82865faccec33120bb574f4
      - run: uvx --from froga==VERSION froga record "$NUMBER"
        env:
          GITHUB_TOKEN: ${{ github.token }}
          NUMBER: ${{ github.event.pull_request.number }}
```

## 3. Merge the act

As the organisation owner, open the pull request that `froga init` proposed and merge it. The workflow starts on its own. In a few minutes you will see a second pull request, already merged, that adds one file under `.froga/merges`.

## 4. Check the approval

Update your copy with `git pull` and check it:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"7"}],"awaiting":[],"control_plane":false,"format_version":"1.1","missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"}],"protocol_version":1,"state":"recorded","system":"kiosk"}
```

`recorded` means that every act was merged by the person who had to approve it. `person` is the identity of that person in the dossier. `attested` is false: GitHub says which account merged, and nobody has checked who was using it. [Read what this approval proves](explanation.md). In [the next tutorial](../propose/tutorial.md) you will describe the product.

---

[Complete or correct a merge record](how-to.md) · [froga record reference](reference.md) · [What a merge proves](explanation.md) · [Español](../../es/record/tutorial.md)

C-6 · C-278 · C-1422
