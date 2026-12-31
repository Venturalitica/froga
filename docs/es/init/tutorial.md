# Prepara un repositorio y di quién responde

`froga init` prepara el repositorio de un producto. Propone el primer acto: quién prepara cada decisión, quién la aprueba, a quién se consulta y a quién se informa. En este tutorial vas a escribir ese reparto en un fichero, proponerlo y comprobar la propuesta.

## 1. Prepara el repositorio

Instala froga como en [el primer tutorial](../status/tutorial.md). Crea en GitHub un repositorio con un README, para que tenga un primer commit. En este tutorial se llama `acme/kiosk`. Clónalo y abre una terminal en él.

## 2. Crea un token

`Luis` propone este primer acto, y `Ana` lo aprobará. Con la cuenta de `Luis` en GitHub, crea un token personal de permisos detallados sólo para ese repositorio. Dale lectura y escritura en **Contents** y en **Pull requests**. Esa cuenta necesita permiso de escritura en el repositorio. Si el repositorio es de la cuenta personal de otra persona, crea un token clásico con el permiso `repo`. Guárdalo en la terminal sin dejarlo en el historial:

```sh
read -rs GITHUB_TOKEN && export GITHUB_TOKEN
```

## 3. Di quién hace qué

Guarda este fichero como `init.json` fuera del repositorio, o no lo incluyas en ningún commit. Cambia la dirección, los nombres y las cuentas de GitHub por los tuyos. `Ana` y `Luis` pueden tener la misma cuenta si trabajas en solitario.

```json
{
  "repository": "https://github.com/acme/kiosk",
  "system": "kiosk",
  "organization": { "owner": "Ana", "segregation_of_duties": false },
  "people": {
    "Ana": { "account": "ana-gh" },
    "Luis": { "account": "luis-gh" }
  },
  "raci": {
    "froga/base:raci_assignment": { "R": ["Luis"], "A": ["Ana"] },
    "froga/base:package_activation": { "R": ["Luis"], "A": ["Ana"] },
    "froga/base:product_description": { "R": ["Luis"], "A": ["Ana"], "C": ["Ana"] }
  }
}
```

`R` prepara el acto y `A` lo aprueba. Cada acto tiene una sola `A`. A `C` se le consulta y a `I` se le informa.

## 4. Propón el primer acto

```console
$ froga init init.json
{"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","branch":"froga/act/019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/7","state":"proposed"}
```

Tus identidades, commits y números serán otros. froga ha escrito una rama y ha abierto una petición de fusión. Tu carpeta y la rama principal no han cambiado.

## 5. Comprueba la propuesta

Abre la dirección de `pull_request` y lee la tabla de letras y los siete ficheros. No la fusiones todavía. Mira la propuesta con froga, en la rama que te dio en `branch`:

```sh
git fetch
git switch froga/act/019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16
```

```console
$ froga status
{"approvals":[],"awaiting":["019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16"],"control_plane":false,"format_version":"1.2","keys":[],"missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"signatures":[],"state":"awaiting_approval","system":"kiosk"}
```

`awaiting_approval` significa que el contenido del expediente es correcto y que su acto aún no tiene aprobación. Vuelve a tu rama con `git switch -`. En [el tutorial siguiente](../record/tutorial.md), la persona con la propiedad de la organización fusiona el acto y el repositorio guarda constancia.

---

[Corregir o repetir froga init](how-to.md) · [Referencia de froga init](reference.md) · [Por qué el primer acto asigna responsabilidades](explanation.md) · [English](../../en/init/tutorial.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
