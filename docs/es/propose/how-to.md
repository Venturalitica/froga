# Corrige o repite una propuesta

`froga propose` contesta con una línea de JSON. Mira primero `state` y después el motivo.

## El contenido del acto no es válido

Con `act_content_not_valid`, `defects` lleva una entrada por cada campo. Corrígelos todos y repite. No se ha escrito nada.

| `code` del defecto | Qué hacer |
|---|---|
| `field_missing` | Un paquete activo pide ese campo, y falta o está vacío. Escríbelo. |
| `field_not_valid` | El valor no tiene la forma del campo. `froga status --catalog` la da en `shape`. |
| `field_not_known` | Ningún paquete activo declara ese campo para este tipo de acto. Comprueba el nombre o activa antes su paquete. froga escribe él mismo `form_version` y `engine_version`. |

Las formas son `text`, `boolean` e `items`. Un `text` no puede estar vacío. Un `boolean` es `true` o `false`, sin comillas. `items` es una lista, y cada entrada tiene exactamente un `id` y un `text`. Dos entradas no pueden tener el mismo `id`. Si no tienes un dato opcional, no pongas su campo.

`froga/base:contains_ai_system` siempre hace falta. Pon `false` si el producto no contiene ningún sistema de IA.

## La orden se rechaza por otro motivo

| Motivo | Qué hacer |
|---|---|
| `initial_raci_not_recorded` | La carpeta no tiene actos. Comprueba que estás en la rama principal, y `--system`. Si el sistema es nuevo, empieza con [froga init](../init/tutorial.md). |
| `record_not_admitted` | Ejecuta `froga status` y corrige lo que diga. |
| `acts_awaiting_approval` | Un acto de tu copia no tiene registro de fusión. Si estás en la rama de una propuesta, vuelve a la rama principal. Si no, espera a que termine el flujo, ejecuta `git pull` y repite. Si sigue faltando el registro de fusión, [complétalo](../record/how-to.md). |
| `copy_out_of_date` | Tu copia y la rama principal no dicen lo mismo: un acto, un registro de fusión, las letras, las cuentas o la versión del motor. Ve a la rama principal, ejecuta `git pull` y repite. Si sigue igual, comprueba que estás en la raíz del repositorio, que `--system` da la carpeta del sistema y que `GITHUB_REPOSITORY` no nombra otro repositorio. |
| `act_already_proposed` | Otro acto de este sistema espera en una petición abierta, y podría cambiar lo que tiene que decir el tuyo. Fusiónala y espera a su registro de fusión, o ciérrala. Después repite. |
| `proposer_without_identity` | El expediente no liga a ninguna persona la cuenta del token. Usa el token de una persona del expediente. |
| `proposer_not_responsible` | Esa persona no tiene la `R` de este tipo de acto. Pide que lo proponga una persona que la tenga. Si no la tiene nadie, haz lo que dice la fila siguiente. |
| `act_without_accountable` | Nadie tiene la `A` de este tipo de acto, así que nadie podría aprobarlo. Esta versión no puede añadir letras. Cierra las peticiones abiertas de otros actos, [deshaz todos los actos](../record/how-to.md) y repite `froga init` con las letras de ese tipo. |
| `raci_change_not_supported` | Esta versión sólo admite la asignación inicial de letras. |
| `act_type_not_active`, `package_not_carried`, `package_not_loaded`, `dependency_not_active` | [Mira qué hacer](../status/how-to.md) cuando froga no admite un paquete o un tipo. |

## Faltan datos

Con `requires_person`, `missing` enumera lo que tienes que dar.

- `act.json` indica que no has nombrado ningún fichero.
- `type` indica que el fichero no dice el tipo del acto.
- `froga.yaml` indica que falta el fichero, o que el nombre del sistema no se puede mostrar. Un nombre tiene como mucho 100 caracteres, y no lleva acento grave, barra vertical, salto de línea ni signos invisibles.
- `repository` indica que el repositorio no está en el servidor de `GITHUB_SERVER_URL`, o que `GITHUB_REPOSITORY` no es válida.
- `GITHUB_TOKEN` es una variable del terminal.

## El repositorio ha cambiado de nombre

Da el nombre nuevo. Tiene que ser el mismo repositorio:

```sh
export GITHUB_REPOSITORY=acme/new-name
froga propose act.json
```

## Prepara una norma

Esta versión aún no lleva ninguna norma. Cuando llegue una, funciona así.

Una norma dice qué hecho la hace aplicable a un producto. `activations`, en `froga status --catalog`, da ese hecho en `needs`. Puedes declararlo en la descripción del producto antes de activar la norma. froga no acepta otros campos de un paquete que no está activo.

## Cambia una descripción

Vuelve a proponer una descripción completa. `froga status` enseña la última aprobada, y el historial conserva las anteriores.

## GitHub no responde como se espera

Con `forge_refused`, mira `http_status`. Si la respuesta incluye `branch`, busca en GitHub esa rama y su petición. Si no hay petición, borra la rama antes de repetir.

- 301 indica que el repositorio tiene otro nombre. [Dalo](#el-repositorio-ha-cambiado-de-nombre).
- Con `act_file_not_read`, comprueba la ruta del fichero. Con `act_file_not_valid`, comprueba que es JSON.
- Con `forge_answer_not_valid`, a la respuesta le falta algo. También ocurre si una carpeta del expediente tiene 1.000 ficheros o más, porque GitHub corta la lista.
- `configuration_not_read` se explica en [froga status](../status/how-to.md), y `engine_version_mismatch` en [froga record](../record/how-to.md).

Los demás motivos son los de [froga init](../init/how-to.md).

---

[Describir el producto](tutorial.md) · [Referencia de froga propose](reference.md) · [Por qué se describe primero el producto](explanation.md) · [English](../../en/propose/how-to.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
