# Corrige o repite una aprobación

`froga approve` responde con una línea de JSON. Mira primero `state` y después el motivo. Si la respuesta no lleva `branch`, la rama del acto no ha cambiado.

## La orden se rechaza

| Motivo | Qué hacer |
|---|---|
| `revision_not_proposed` | Ninguna petición abierta de este sistema propone ahora esa revisión. Puede que alguien haya añadido un commit. Lee otra vez el último commit y da su nombre. |
| `revision_proposed_more_than_once` | Dos peticiones abiertas proponen esa misma revisión, y froga no puede saber cuál leíste. Cierra una de las dos. |
| `approver_not_accountable` | No tienes la `A` de este tipo de acto. Pídeselo a quien la tiene. |
| `approver_without_identity` | El expediente no liga la cuenta del token a ninguna persona. Usa tu propio token. |
| `key_not_linked` | El expediente no tiene esa clave. [Dala de alta](../propose/how-to.md#da-de-alta-tu-clave), o da la que diste de alta. |
| `signer_is_not_the_key_holder` | La clave es de una persona y la cuenta del token es de otra. Usa la clave y el token de la misma persona. |
| `key_not_authorized` | El acto da de alta una clave, y tu firma no es la que necesita. [Mira quién tiene que firmar](../propose/how-to.md#da-de-alta-tu-clave). |
| `proposer_is_the_approver` | La organización separa las dos funciones, y tú abriste esta petición. Otra persona con la `R` tiene que proponer el acto. |
| `proposer_not_a_known_person` | La organización separa las dos funciones, y la petición la abrió un programa o una cuenta que el expediente no liga a nadie. Una persona con la `R` tiene que proponer el acto. |
| `copy_out_of_date` | Tu copia y la rama principal no dicen lo mismo. Ve a la rama principal, ejecuta `git pull` y repite. |
| `merge_commits_not_allowed` | El repositorio no permite los commits de fusión. [Permítelos](#permite-los-commits-de-fusión). |
| `not_an_act_of_this_system` | La petición no añade el fichero de su acto, o va a otra rama. No la apruebes. |
| `act_changes_the_record` | La petición también cambia o añade otros ficheros del expediente, o del expediente de otro sistema. No la apruebes. |
| `act_not_after_the_others` | El nombre del acto va antes que el del último del expediente, o es el mismo. Alguien lo hizo a mano. Proponlo otra vez con `froga propose`. |
| `acts_awaiting_approval` | Un acto de tu copia aún no tiene registro de fusión. Espera a que acabe el flujo, ejecuta `git pull` y repite. |
| `key_not_attributable`, `signature_not_valid`, `signature_algorithm_not_admitted`, `presence_not_proven`, `key_not_proven` | Un commit que ya está en la petición lleva una firma que froga no admite, o le falta una que necesita. Hay que proponer el acto otra vez. [Mira qué significa cada motivo](../status/how-to.md#froga-no-admite-una-firma). |
| `engine_version_not_known`, `engine_version_not_later` | En un cambio de versión, instala la versión de froga que nombra la petición y repite. En cualquier otro acto, no lo apruebes. |
| `initial_raci_not_recorded` | La carpeta no tiene actos. Comprueba que estás en la rama principal, y `--system`. El primer acto no puede llevar firma personal, porque el expediente aún no tiene ninguna clave. |
| `record_not_admitted` | Tu copia del expediente tiene un problema. Ejecuta `froga status` y corrige lo que diga. |

Con cualquier otro motivo, froga no admitiría el acto después de la fusión. No lo apruebes. La guía para [corregir una propuesta](../propose/how-to.md) explica cada motivo a quien lo propuso.

## Permite los commits de fusión

Las formas *squash* y *rebase* crean commits nuevos y dejan los firmados fuera de la rama principal. froga no registra un acto que se fusionó así.

En GitHub, abre **Settings**, **General**. En **Pull requests**, marca **Allow merge commits**. Para evitar errores, desmarca las otras dos. Si una regla de la rama pide una historia lineal, GitHub no puede crear ahí commits de fusión. Quien administra tiene que quitar esa regla.

Si una regla de la rama tiene **Require signed commits**, GitHub sólo acepta commits que pueda verificar él mismo. Los que crea froga [aparecen como Unverified](explanation.md#por-qué-github-dice-unverified), y GitHub puede impedir la fusión. Quien administra tiene que quitar esa regla.

## Usa una llave de seguridad

Una llave de seguridad te pide que la toques cada vez, y por eso su firma prueba más. `proves` dice `presence`, presencia. Con una clave en un fichero dice `possession`, posesión.

1. Crea la clave con `ssh-keygen -t ed25519-sk`. Si tu llave no lo admite, usa `ecdsa-sk`.
2. [Dala de alta](../propose/how-to.md#da-de-alta-tu-clave) como cualquier otra clave.
3. Da su fichero en `--key`, y toca la llave cuando parpadee.

No crees la clave con la opción `no-touch-required`. froga no firma sin un toque, y responde `key_not_usable`. Si firmas con git, `froga status` responde `presence_not_proven`, y hay que proponer el acto otra vez.

## La aprobación no aparece como firmada

Si `personal_signature` dice `unsigned` después de la fusión, ha pasado una de estas cosas:

- **Hay un commit después de la firma.** La firma no cubre lo que vino después.
- **Fusionó otra persona.** La firma tiene que ser de quien fusionó.
- **El commit firmado cambia ficheros.** Sólo un commit vacío es una aprobación.
- **El commit lleva otro mensaje.** Con git, tiene que ser justo el de [la referencia](reference.md#qué-escribe).
- **Es el primer acto, o uno anterior a tu clave.** El expediente aún no la tenía.

La aprobación sigue valiendo, porque esta versión no exige una firma. Si la necesitas firmada, [deshaz el acto](../record/how-to.md) y proponlo otra vez.

## La clave o GitHub no responden como se espera

- **`key_file_not_read`.** No hay ningún fichero con ese nombre y `.pub`. `--key` lleva el nombre sin `.pub`.
- **`key_not_valid` o `key_algorithm_not_admitted`.** Ese fichero no tiene una clave pública que froga admita. `signature_algorithms`, en `froga status --catalog`, enumera los tipos.
- **`key_not_usable`.** OpenSSH no ha firmado, o nadie tocó la llave de seguridad. Si falló OpenSSH, su propio mensaje dice por qué.
- **`commit_not_as_signed`.** GitHub guardó un commit que no es el que firmaste. froga no lo ha puesto en la rama. Repite, y si vuelve a pasar, avisa al proyecto froga.
- **`forge_refused` con 422.** Alguien añadió un commit mientras firmabas. Lee otra vez el último commit.
- **`forge_refused` con 403 o 404.** La cuenta del token no puede escribir en el repositorio.
- **`forge_unreachable` o `forge_answer_not_valid`.** Mira la rama del acto antes de repetir: puede que tu firma ya esté.

Los demás motivos son los de [froga propose](../propose/how-to.md).

---

[Clasificar el producto y firmar la clase](tutorial.md) · [Referencia de froga approve](reference.md) · [Qué prueba tu firma](explanation.md) · [English](../../en/approve/how-to.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
