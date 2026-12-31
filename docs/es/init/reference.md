# Referencia de froga init

<!-- api -->
`froga init FILE [--system FOLDER]` lee el fichero, comprueba el repositorio en GitHub y propone el primer acto en una petición de fusión. Nunca hace preguntas y no escribe en la carpeta local.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `proposed` | Existen la rama y la petición de fusión. |
| 1 | `rejected` | El repositorio o las letras no lo permiten. `rejection` da el motivo y lo que falta. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el fichero o GitHub no ha completado una petición. Aparece `branch` si la rama puede existir. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. La petición de fusión puede existir. |
| 4 | `requires_person` | Una persona tiene que aportar los datos que enumera `missing`. No se ha escrito nada. |

El formato JSON es `1.2`. El protocolo experimental es `2`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema de las respuestas JSON](../../../schemas/init-1.2.json)

## El fichero

| Campo | Valor |
|---|---|
| `repository` | `https://HOST/OWNER/NAME`. El servidor es `github.com` o el de `GITHUB_SERVER_URL`. |
| `system` | Nombre del producto |
| `organization.owner` | Nombre de quien tiene la propiedad de la organización en froga |
| `organization.segregation_of_duties` | Booleano. Verdadero si la organización exige que una persona proponga cada acto y otra lo apruebe. En ese caso froga sólo admite un acto si su registro de fusión nombra a dos personas distintas del expediente. Las letras necesitan a alguien con la `R` de `froga/base:raci_assignment` que no tenga su `A`. |
| `people` | Para cada nombre, su cuenta de GitHub en `account` |
| `raci` | Para cada tipo de acto, las letras `R`, `A`, `C` e `I` con sus listas de nombres |

`froga/base:raci_assignment` es obligatorio, con `R` y `A`. Rige los cambios posteriores de las letras. Incluye también `froga/base:package_activation` y `froga/base:product_description`, cada uno con su `R` y su `A`. Sin ellas nadie puede proponer ni aprobar esos actos hasta que [cambien las letras](../propose/how-to.md#cambia-las-letras). `froga/base:version_change` es opcional: sin sus letras, froga mira las de `froga/base:raci_assignment`. La orden no comprueba los nombres de los demás tipos.

La petición de fusión muestra los nombres y las cuentas. El commit no nombra a nadie, y froga figura en su autoría. Los ficheros del expediente identifican a cada persona con una identidad opaca y su cuenta de GitHub.

## Qué contiene la petición de fusión

Un commit con un acto, en la rama `froga/act/IDENTIDAD`. Todas las rutas parten de la carpeta del sistema.

| Ruta | Contenido |
|---|---|
| `froga.yaml` | Nombre del sistema |
| `.froga/acts/IDENTIDAD.json` | El acto, con las versiones de su forma y del motor |
| `.froga/engine.json` | Versión del motor |
| `.froga/keyring.json` | Cada identidad y sus cuentas de GitHub, con su número permanente |
| `.froga/organization.json` | Propiedad y separación de funciones |
| `.froga/raci.json` | Primeras letras de cada tipo de acto |
| `.froga/repository.json` | La forja |

## Entorno

| Variable | Uso |
|---|---|
| `GITHUB_TOKEN` | Obligatoria. froga sólo la envía al servidor de `GITHUB_SERVER_URL`. |
| `GITHUB_SERVER_URL` | Opcional. Dirección de tu GitHub Enterprise Server. Si falta, `https://github.com`. La API tiene que responder en `https://HOST/api/v3`. |
| `HTTPS_PROXY` | Opcional. Proxy para las peticiones |
| `SSL_CERT_FILE` | Opcional. Fichero PEM con las autoridades de confianza, en lugar de las incluidas |

---

[Preparar un repositorio](tutorial.md) · [Corregir o repetir froga init](how-to.md) · [Por qué el primer acto asigna responsabilidades](explanation.md) · [English](../../en/init/reference.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
