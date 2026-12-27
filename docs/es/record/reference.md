# Referencia de froga record

<!-- api -->
`froga record NUMBER [--system FOLDER]` lee en GitHub una petición ya fusionada y escribe quién fusionó su acto. Ejecútala en la rama principal actualizada del repositorio. Nunca hace preguntas y no escribe en la carpeta local.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `recorded` | El registro de la fusión está en la rama principal. Aparece `pull_request` si lo ha añadido esta ejecución. |
| 1 | `rejected` | froga no puede registrar esa fusión. `rejection` da el motivo. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el expediente, fija otra versión del motor o GitHub no ha completado una petición. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. El registro de fusión puede existir. |
| 4 | `requires_person` | Falta una variable, o una persona tiene que fusionar la petición de `pull_request`. |

Aparece `branch` siempre que la rama del registro de fusión existe o puede existir.

El formato JSON es `1.1`. El protocolo experimental es `1`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema de las respuestas JSON](../../../schemas/record-1.1.json)

## El fichero que escribe

Un fichero por fusión, `.froga/merges/NÚMERO.json`. Entra por la rama `froga/att/NÚMERO` y su propia petición de fusión.

| Campo | Valor |
|---|---|
| `forge_account` | La cuenta que fusionó: forja, servidor, número permanente y nombre en ese momento |
| `merged_head` | El commit que se fusionó |
| `node_id` | La identidad del acto |
| `request` | El número de la petición |

froga compara las cuentas por su número, porque un nombre puede cambiar de manos.

## Qué comprueba antes de escribir

- La petición está fusionada en la rama por defecto.
- Su rama es de este repositorio y lleva el nombre de un acto.
- La propia petición añadió el fichero de ese acto.
- No cambió nada más de lo que el expediente ya tenía, ni trajo un registro de fusión.
- Si ya existe un registro de fusión con ese número, dice lo mismo que GitHub.

`packages` da los paquetes que están activos antes del registro nuevo. Si el acto activa un paquete, `froga status` lo muestra cuando se fusiona el registro.

## Quién tiene que fusionar

El primer acto lo fusiona quien tiene la propiedad de la organización. Cada uno de los demás, la persona con la `A` de su tipo.

## Entorno

GitHub Actions pone las dos primeras variables.

| Variable | Uso |
|---|---|
| `GITHUB_REPOSITORY` | Obligatoria. `OWNER/NAME` del repositorio. |
| `GITHUB_SERVER_URL` | Opcional. Si falta, `https://github.com`. |
| `GITHUB_TOKEN` | Obligatoria. Necesita escribir contenidos y peticiones de fusión. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Opcionales. Las mismas que en [froga init](../init/reference.md). |

---

[Registrar quién fusiona](tutorial.md) · [Completar o corregir un registro](how-to.md) · [Qué demuestra una fusión](explanation.md) · [English](../../en/record/reference.md)

C-6 · C-278 · C-1422
