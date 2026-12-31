# Registra quién fusiona cada acto

Cuando alguien fusiona un acto en GitHub, esa fusión es su aprobación. En este tutorial vas a añadir un flujo que escribe quién la hizo, para que lo diga el propio repositorio. Después verás esa aprobación con `froga status`.

Parte del repositorio del [tutorial anterior](../init/tutorial.md), antes de fusionar su petición. Si ya la has fusionado, haz los pasos 1 y 2, y después [registra esa fusión a mano](how-to.md).

## 1. Permite que el flujo abra peticiones de fusión

En GitHub, abre **Settings**, **Actions**, **General**. En **Workflow permissions**, marca **Allow GitHub Actions to create and approve pull requests** y pulsa **Save**. Si no puedes marcarla, antes tiene que permitirla la organización en GitHub. froga lo necesita porque todo lo que escribe entra con una petición de fusión.

## 2. Añade el flujo

Guarda este fichero como `.github/workflows/froga.yml`. Cambia `VERSION` por la versión que has instalado, que muestra `uv tool list`. Fusiónalo en la rama principal.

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

## 3. Fusiona el acto

Como persona con la propiedad de la organización, abre la petición que propuso `froga init` y fusiónala con **Create a merge commit**. froga no registra un *squash* ni un *rebase*, porque pierden los commits del acto. El flujo empieza solo. En unos minutos verás una segunda petición, ya fusionada, que añade un fichero en `.froga/merges`.

## 4. Comprueba la aprobación

Actualiza tu copia con `git pull` y compruébala:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"7","self_approved":false}],"awaiting":[],"control_plane":false,"format_version":"1.2","keys":[],"missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"signatures":[],"state":"recorded","system":"kiosk"}
```

`recorded` significa que cada acto lo fusionó la persona que tenía que aprobarlo. `person` es la identidad de esa persona en el expediente. `opened_by` dice quién lo propuso, y `self_approved` es falso porque fue otra persona. Si una sola hizo las dos cosas, es verdadero. `attested` es falso: GitHub dice qué cuenta fusionó, y nadie ha comprobado quién la usaba. [Lee qué demuestra esta aprobación](explanation.md). En [el siguiente tutorial](../propose/tutorial.md) vas a describir el producto.

---

[Completar o corregir un registro](how-to.md) · [Referencia de froga record](reference.md) · [Qué demuestra una fusión](explanation.md) · [English](../../en/record/tutorial.md)

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
