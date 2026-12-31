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
| `act_changes_the_record` | La petición también cambia o añade otros ficheros del expediente, o del expediente de otro sistema. No la registres. Reviértela y vuelve a proponer el acto. |
| `act_commits_not_merged` | El acto se fusionó con *squash* o con *rebase*, y sus commits no están en la rama principal. No lo registres. Reviértelo, vuelve a proponer el acto y fusiónalo con un commit de fusión. [Permite sólo esos](../approve/how-to.md#permite-los-commits-de-fusión). |
| `merge_record_differs` | La rama principal ya tiene un registro de fusión con ese número, y tu copia no lo tiene o no dice lo mismo que GitHub. Actualiza tu copia y repite. Si sigue sin coincidir, alguien escribió ese fichero a mano: averigua quién. |
| `account_does_not_match` | El acto, de letras o de una clave, liga el nombre de una cuenta a un número que en GitHub no es el suyo, o la cuenta ya no existe. Si nadie ha cambiado el nombre de su cuenta, alguien cambió el acto a mano: averigua quién. Deshaz el acto y vuelve a proponerlo. Si estabas volviendo a escribir un registro antiguo y la cuenta sólo ha cambiado de nombre, recupera el fichero que borraste. |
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
| `merged_act_missing` | Un registro de fusión nombra un acto que ya no está. Si deshiciste el acto, revierte también su registro de fusión. Si nadie quería deshacerlo, [restaura el acto](../status/how-to.md#alguien-cambió-el-expediente-a-mano). |
| `merge_record_not_valid` | Un fichero de `.froga/merges` está incompleto. Recupéralo del historial del repositorio. |
| `merged_by_agent_account` | GitHub dice que la cuenta que fusionó la usa un programa. Deshaz el acto y vuelve a proponerlo. Lo tiene que fusionar la persona con la `A`, o quien tiene la propiedad de la organización si es el primero. |
| `merged_by_its_proposer` | La organización separa las dos funciones, y una misma persona abrió y fusionó la petición. Deshaz el acto. Lo tiene que proponer otra persona que tenga la `R`. |
| `proposer_not_recorded` | La organización separa las dos funciones, y el registro de fusión no dice quién abrió la petición. [Vuelve a escribir el registro](#vuelve-a-escribir-un-registro-antiguo). |
| `proposer_not_a_known_person` | La organización separa las dos funciones, y la petición la abrió un programa o una cuenta que el expediente no liga a nadie. Deshaz el acto. Lo tiene que proponer una persona con la `R`. |
| `merge_time_not_recorded` | froga necesita el orden de algunos actos, y un registro de fusión no dice cuándo se fusionó su acto. Lo necesita si cambiaron las letras o la versión del motor, o si alguien dio de alta una clave. También tras dos descripciones del producto, dos clasificaciones de una legislación, una desactivación o un descarte. [Vuelve a escribir el registro](#vuelve-a-escribir-un-registro-antiguo). |
| `nobody_can_change_the_letters` | La organización separa las dos funciones, y sólo la persona con la `A` de `froga/base:raci_assignment` tiene su `R`. Si esas letras las asignó un acto posterior, deshazlo. Si son las primeras, ningún acto posterior puede corregirlas: deshaz todos los actos y repite [froga init](../init/tutorial.md), dando la `R` también a otra persona. |
| `act_without_type`, `first_act_is_not_a_raci_assignment` | Alguien escribió o borró a mano un fichero de `.froga/acts`. Recupéralo del historial. |
| `raci_not_valid`, `more_than_one_accountable`, `letter_without_forge_account` | A unas letras les falta algo, dan a dos personas la `A` de un tipo de acto o nombran a una persona sin cuenta. Si las asignó un acto posterior, deshazlo. Si son las primeras, alguien cambió `.froga` a mano: recupéralo del historial. |
| `accounts_not_valid` | Un cambio de letras toma una identidad o una cuenta que ya es de alguien, o no da a cada persona nueva una sola cuenta con su nombre. Deshazlo. |

Los motivos que empiezan por `engine_version` están en [el cambio de versión](../propose/how-to.md#cambia-la-versión-del-motor).

Para deshacer un acto, revierte dos peticiones: la del acto y la de su registro de fusión. Si hay actos posteriores que lo necesitan, deshazlos antes, empezando por el último: un acto necesita las letras y las personas que había cuando se fusionó. Después vuelve a proponer el acto y pide a la persona correcta que lo fusione. El historial conserva los dos intentos.

Hazlo sólo con un acto que froga no admite. froga detecta si desaparece una activación, una desactivación, una clasificación o un descarte ya aprobados, y [deja de admitir el expediente](../status/how-to.md#alguien-cambió-el-expediente-a-mano). Para cambiar uno de ésos, propón otro acto.

## Vuelve a escribir un registro antiguo

froga 0.5.0a3 no escribía quién abrió la petición ni cuándo se fusionó. Para los actos de esa versión es suficiente, salvo que un cambio de versión posterior no los nombre. Un acto posterior necesita la hora en los casos de `merge_time_not_recorded`. También necesita saber quién abrió la petición si la organización separa las dos funciones.

1. Borra `.froga/merges/NÚMERO.json` con una petición de fusión y fusiónala.
2. Borra en GitHub la rama `froga/att/NÚMERO`, si sigue ahí.
3. Actualiza tu copia y repite `froga record NÚMERO`. froga pregunta a GitHub y escribe el registro completo.

Si `froga status` sigue diciendo `proposer_not_recorded`, GitHub ya no sabe quién la abrió. Deshaz el acto y vuelve a proponerlo.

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

Con `engine_version_mismatch`, usa la versión de `engine_version`. El flujo y tu terminal tienen que usar la misma. Para seguir con una versión más nueva, [cambia la versión](../propose/how-to.md#cambia-la-versión-del-motor).

---

[Registrar quién fusiona](tutorial.md) · [Referencia de froga record](reference.md) · [Qué demuestra una fusión](explanation.md) · [English](../../en/record/how-to.md)

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
