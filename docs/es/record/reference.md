# Referencia de froga record

<!-- api -->
`froga record NUMBER [--system FOLDER]` lee en GitHub una petición ya fusionada y escribe quién la abrió, quién la fusionó, cuándo y qué exigía GitHub. Ejecútala en la rama principal actualizada del repositorio. Nunca hace preguntas y no escribe en la carpeta local.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `recorded` | El registro de la fusión está en la rama principal. Aparece `pull_request` si lo ha añadido esta ejecución. |
| 1 | `rejected` | froga no puede registrar esa fusión. `rejection` da el motivo. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el expediente, fija otra versión del motor o GitHub no ha completado una petición. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. El registro de fusión puede existir. |
| 4 | `requires_person` | Falta una variable, o una persona tiene que fusionar la petición de `pull_request`. |

Aparece `branch` siempre que la rama del registro de fusión existe o puede existir.

El formato JSON es `1.2`. El protocolo experimental es `2`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema de las respuestas JSON](../../../schemas/record-1.2.json)

## El fichero que escribe

Un fichero por fusión, `.froga/merges/NÚMERO.json`. Entra por la rama `froga/att/NÚMERO` y su propia petición de fusión.

| Campo | Valor |
|---|---|
| `forge_account` | La cuenta que fusionó: forja, servidor, número permanente, nombre en ese momento y `agent`: si GitHub dice que la usa un programa |
| `opened_by` | Lo mismo de la cuenta que abrió la petición. No aparece si GitHub ya no la conoce. |
| `merged_at` | Cuándo se fusionó, según GitHub |
| `protections` | Lo que GitHub decía que exigía la rama principal cuando froga escribió el registro: `review_by_another_account`, `second_factor`, los dos o ninguno |
| `merged_head` | El commit que se fusionó |
| `node_id` | La identidad del acto |
| `request` | El número de la petición |

froga compara las cuentas por su número, porque un nombre puede cambiar de manos.

`review_by_another_account` indica que la rama necesita al menos una revisión que apruebe. `second_factor` indica que la organización de GitHub exige a sus miembros la autenticación en dos pasos. Si froga no ha podido leer una protección, no aparece, así que una lista vacía no demuestra que no hubiera ninguna. El token del flujo puede leer las reglas de un conjunto de reglas (ruleset). No puede leer una protección de rama antigua, ni si la organización exige los dos pasos. Para que la revisión conste, usa un conjunto de reglas. A un administrador se le puede permitir saltarse una protección, y el registro no lo dice.

## Qué comprueba antes de escribir

- La petición está fusionada en la rama por defecto.
- Su rama es de este repositorio y lleva el nombre de un acto.
- La propia petición añadió el fichero de ese acto.
- Los commits de la petición están en la rama principal, tal como eran. No se aplica a un acto de la 0.5.0a3.
- Si el acto asigna letras, cada cuenta que trae tiene en GitHub el número que dice el acto. Quien aprobó leyó el nombre, y froga se guía por el número.
- No cambió ni añadió nada más en el expediente, ni en el de otro sistema. Hay dos excepciones: el primer acto trae los demás ficheros de su propio expediente, y un cambio de versión cambia `.froga/engine.json`.
- Si ya existe un registro de fusión con ese número, dice lo mismo que GitHub. froga no compara las protecciones, porque pueden cambiar, ni los datos que una versión anterior no escribía.

`packages` da los paquetes que están activos antes del registro nuevo. Si el acto activa un paquete, `froga status` lo muestra cuando se fusiona el registro.

## Quién tiene que fusionar

El primer acto lo fusiona quien tiene la propiedad de la organización. Cada uno de los demás, la persona con la `A` de su tipo, según las letras vigentes cuando se fusionó. Un programa no puede aprobar. Si GitHub dice que un programa usa la cuenta que fusionó, `froga record` lo escribe y `froga status` no lo admite.

La hora de la fusión decide qué letras estaban vigentes. Si dos fusiones tienen el mismo segundo, decide el orden de las identidades.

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

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
