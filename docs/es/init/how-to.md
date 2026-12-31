# Corrige o repite froga init

`froga init` contesta con una línea de JSON. Mira primero `state` y después el motivo.

## Faltan datos

Con `requires_person`, `missing` enumera todo lo que tiene que aportar una persona. Corrige el fichero y repite la orden. No se ha escrito nada.

- `GITHUB_TOKEN` es una variable de la terminal, no un campo del fichero.
- `first_commit` indica que el repositorio está vacío. Crea un README en GitHub.
- `repository` indica que la dirección está incompleta, o que no es del servidor de `GITHUB_SERVER_URL`. Sin esa variable, el servidor es `https://github.com`.
- `system` y `people` indican que un nombre está vacío, pasa de 100 caracteres, o lleva un acento grave, una barra vertical, un salto de línea o un signo invisible.
- `raci` indica que hay una letra distinta de `R`, `A`, `C` o `I`, una letra sin su lista de nombres, o un acto con uno de esos signos en el nombre.

## La orden se rechaza

| Motivo | Qué hacer |
|---|---|
| `raci_exists` | El sistema ya tiene sus letras. No repitas la orden. Para cambiarlas, [propón otras](../propose/how-to.md#cambia-las-letras). |
| `configuration_exists` | Hay un `froga.yaml` sin letras. Si nada lo usa, bórralo con una petición de fusión y repite. |
| `record_exists` | Hay una carpeta `.froga` sin letras. Si deshiciste el primer acto, [revierte también su registro de fusión](../record/how-to.md). Si no, averigua quién creó la carpeta antes de borrarla. |
| `system_folder_is_not_a_folder` | Un fichero o un enlace ocupa el lugar de la carpeta de `--system`. Elige otra carpeta. |
| `initial_raci_proposed` | Una petición abierta ya propone las letras. Fusiónala, o ciérrala y repite. |
| `merge_commits_not_allowed` | El repositorio no permite los commits de fusión. [Permítelos](../approve/how-to.md#permite-los-commits-de-fusión). |
| `letter_without_forge_account` | Alguien con una letra no tiene cuenta de GitHub en el fichero, o la cuenta no existe o es de una organización. |
| `person_without_forge_account` | Lo mismo le ocurre a alguien de `people` que no tiene letra. Corrige la cuenta o quita a esa persona. |
| `owner_without_forge_account` | Lo mismo le ocurre a quien tiene la propiedad de la organización. |
| `more_than_one_accountable` | Un acto tiene más de una `A`. Deja una. |
| `proposer_is_the_approver` | La organización separa las dos funciones, y el token es de quien tiene la propiedad, que tiene que aprobar este acto. Usa el token de otra persona. |
| `proposer_without_identity` | La organización separa las dos funciones, y la cuenta del token no es de nadie de `people`. Usa el token de una persona del fichero. |
| `nobody_can_change_the_letters` | La organización separa las dos funciones, y sólo la persona con la `A` de `froga/base:raci_assignment` tiene su `R`. Esa persona no podría proponer letras nuevas. Da la `R` también a otra persona. |

## GitHub no responde como se espera

Con `forge_refused`, mira `http_status`. 401 indica que el token no vale. 403 y 404 suelen indicar que no tiene acceso a ese repositorio. 301 indica que el repositorio ha cambiado de nombre. Escribe la dirección nueva en el fichero. 422 puede indicar que el repositorio tiene una rama llamada `froga`. GitHub no puede crear `froga/act/IDENTIDAD` a su lado.

Con `forge_answer_not_valid`, GitHub ha enviado una respuesta que froga no puede usar. Repite la orden.

Si la respuesta incluye `branch`, esa rama puede existir, y también su petición de fusión. Míralo en GitHub. Si está la petición, úsala. Si sólo está la rama, bórrala y repite.

Con `forge_unreachable`, revisa la red. Si tu empresa usa certificados propios, pon la ruta del fichero PEM en `SSL_CERT_FILE`. `certificates_not_read` indica que ese fichero no tiene ningún certificado legible.

Con `init_file_not_read`, comprueba la ruta del fichero. Con `init_file_not_valid`, comprueba que es JSON.

## Varios productos en un repositorio

Da a cada producto su carpeta y usa la misma en todas las órdenes:

```sh
froga init kiosk.json --system products/kiosk
froga status --system products/kiosk
```

---

[Preparar un repositorio](tutorial.md) · [Referencia de froga init](reference.md) · [Por qué el primer acto asigna responsabilidades](explanation.md) · [English](../../en/init/how-to.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
