# Completa o corrige el registro de una fusión

`froga record` contesta con una línea de JSON, que está en el registro del flujo. Mira primero `state` y después el motivo.

## El flujo no se ejecutó

Puedes registrar una fusión más tarde, desde una copia actualizada de la rama principal. Usa un token como el del [primer acto](../init/tutorial.md) y el número de la petición:

```sh
export GITHUB_REPOSITORY=acme/kiosk
froga record 7
```

Si la fusión ya estaba registrada, froga dice `recorded` y no escribe nada.

## Una persona tiene que fusionar el registro

Con `merge_of_the_record`, las reglas de tu rama principal no dejan que el flujo fusione. Abre la dirección de `pull_request`, comprueba que sólo añade un fichero en `.froga/merges` y fusiónala.

Si `missing` enumera `GITHUB_REPOSITORY` o `GITHUB_TOKEN`, esa variable está vacía o no es válida.

## La orden se rechaza

| Motivo | Qué hacer |
|---|---|
| `pull_request_not_merged` | El número no existe o la petición no está fusionada. Comprueba el número. |
| `not_an_act_of_this_system` | La petición no añadió ningún acto a esta carpeta. Actualiza tu copia, y comprueba el número y `--system`. También ocurre si el acto se fusionó en otra rama. |
| `act_changes_the_record` | La petición también cambia ficheros que el expediente ya tenía, o trae su propio registro de fusión. No la registres. Reviértela y vuelve a proponer el acto. |
| `merge_record_differs` | La rama principal ya tiene un registro de fusión con ese número, y tu copia no lo tiene o no dice lo mismo que GitHub. Actualiza tu copia y repite. Si sigue sin coincidir, alguien escribió ese fichero a mano: averigua quién. |
| `record_branch_exists` | Un intento anterior dejó su rama. Si su petición está abierta, compruébala y fusiónala. Si no hay petición, borra la rama y repite. |
| `control_plane_records_merges` | `froga.yaml` dice que el sistema usa el plano de control, que escribe él mismo este registro. |

## GitHub no responde como se espera

Con `forge_refused`, mira `http_status`. 403 suele indicar que el flujo no tiene permiso para escribir o para abrir peticiones. 409 indica que alguien cambió la rama del registro: no la fusiones y averigua quién. Si la respuesta incluye `branch`, busca en GitHub esa rama y su petición antes de repetir.

Los demás motivos son los de [froga init](../init/how-to.md).

## froga status no admite la fusión

| Motivo | Qué significa y qué hacer |
|---|---|
| `merged_by_unlinked_account` | El expediente no liga a ninguna persona la cuenta que fusionó. Deshaz el acto. |
| `merged_without_accountable` | Quien fusionó no es la persona que tenía que aprobar ese acto. Deshaz el acto. |
| `act_merged_more_than_once` | Dos registros de fusión nombran el mismo acto. Deshaz el acto y los dos registros. |
| `merged_act_missing` | Un registro de fusión nombra un acto que ya no está. Si deshiciste el acto, revierte también su registro de fusión. |
| `merge_record_not_valid` | Un fichero de `.froga/merges` está incompleto. Recupéralo del historial del repositorio. |
| `raci_change_not_supported` | Esta versión sólo admite la asignación inicial de letras. Deshaz la posterior. |

Para deshacer un acto, revierte dos peticiones: la del acto y la de su registro de fusión. Después vuelve a proponer el acto y pide a la persona correcta que lo fusione. El historial conserva los dos intentos.

## Varios productos en un repositorio

Haz una copia del flujo para cada producto, con su propio nombre de fichero. Limita cada copia a los actos de su carpeta y da la misma carpeta a la orden:

```yaml
on:
  pull_request:
    types: [closed]
    paths: ['products/kiosk/.froga/acts/**']
```

```yaml
      - run: uvx --from froga==VERSION froga record "$NUMBER" --system products/kiosk
```

## El expediente fija otra versión del motor

Con `engine_version_mismatch`, instala la versión de `engine_version`. El flujo y tu terminal tienen que usar la misma.

---

[Registrar quién fusiona](tutorial.md) · [Referencia de froga record](reference.md) · [Qué demuestra una fusión](explanation.md) · [English](../../en/record/how-to.md)

C-6 · C-278 · C-1422
