# Referencia de froga propose

<!-- api -->
`froga propose FILE [--key KEY] [--system FOLDER]` lee un acto de un fichero JSON, lo comprueba y abre la petición de fusión que lo propone. Ejecútala en la raíz del repositorio y en la rama principal actualizada. Si el sistema está en una carpeta, dala con `--system`. `--key` sólo va con el acto que da de alta una clave, y antes de `--system`. Nunca hace preguntas y no escribe en la carpeta local.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `proposed` | La petición de fusión está abierta. `revision` es la revisión propuesta: el commit que lleva el acto. |
| 1 | `rejected` | froga no propone ese acto. `rejection` da el motivo. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el fichero o el expediente, el expediente fija otra versión del motor y el acto no la cambia, la clave no se puede usar, o GitHub no ha completado una petición. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. La petición de fusión puede existir. |
| 4 | `requires_person` | Una persona tiene que dar los datos de `missing`. |

Aparece `branch` siempre que la rama del acto existe o puede existir. `packages` da los paquetes que están activos antes del acto. Si froga no ha leído el expediente, no los enumera todos.

El formato JSON es `1.2`. El protocolo experimental es `2`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema de las respuestas JSON](../../../schemas/propose-1.2.json)

## El fichero

Un objeto JSON con el tipo del acto, `type`, y los campos de ese tipo. `froga status --catalog` da los tipos y los campos que declaran los paquetes activos.

| `type` | Campos |
|---|---|
| `froga/base:product_description` | `froga/base:contains_ai_system`, siempre. Los demás vienen de los paquetes activos, como [el paquete de orientación de froga](../status/reference.md). |
| `froga/base:package_activation` | `package` y `version`. Con `active` en `false`, el acto [desactiva el paquete](how-to.md#desactiva-un-paquete). |
| `froga/base:activation_dismissal` | `package` y `reason`: por qué el producto no necesita ese paquete. [Cómo descartar una activación](how-to.md#descarta-una-activación-pendiente). |
| `froga/base:raci_assignment` | `raci`: para cada tipo de acto, las letras `R`, `A`, `C` e `I` con sus listas de cuentas de GitHub. [Cómo cambiar las letras](how-to.md#cambia-las-letras). |
| `froga/base:version_change` | Ninguno. froga escribe él mismo `approvals_without_time`, si hay alguna. El expediente sigue con la versión de este ejecutable. [Cómo cambiar la versión](how-to.md#cambia-la-versión-del-motor). |
| `froga/base:person_key` | Ninguno. froga escribe él mismo `person`, `key` y `account`, a partir de la clave de `--key` y de la cuenta del token. [Cómo dar de alta tu clave](how-to.md#da-de-alta-tu-clave). |
| El `type` que declara un paquete de clasificación | `regulatory_class`: el `id` de una de sus clases. Los demás salen de los paquetes activos. [Cómo clasificar el producto](how-to.md#clasifica-el-producto). |

Si un campo aparece dos veces, cuenta el último. Otro paquete puede añadir tipos suyos. Las primeras letras las propone `froga init`.

## Qué comprueba antes de escribir

- El expediente de la carpeta se admite, y cada uno de sus actos tiene su registro de fusión.
- El acto lleva cada campo que un paquete activo pide, con la forma correcta, y ningún campo desconocido. Una exigencia con condición sólo cuenta si la cumple la descripción del producto: la que propones, o la última aprobada si propones otro acto.
- Una activación nombra un paquete que lleva este ejecutable, y está activo cada paquete de su cadena de dependencias. La última descripción del producto aprobada tiene el hecho que hace aplicable a cada uno de esos paquetes, y el suyo.
- Una desactivación nombra un paquete activo en su versión, y ningún otro paquete activo se apoya en él.
- Un descarte tiene un motivo, con al menos una letra o un número, y nombra un paquete que está en `pending_activations`.
- Una clasificación nombra una clase que declara su paquete. Ese paquete está activo, y la última descripción del producto aprobada tiene el hecho que lo hace aplicable.
- La cuenta del token es de una persona con la `R` de ese tipo de acto, y alguien tiene la `A`. Si la organización separa las dos funciones, la `A` es de otra persona.
- Una clave está entre las claves de firma que GitHub enseña de la cuenta del token, y esa cuenta es de una persona del expediente. No hace falta ninguna letra. Cada persona propone su propia clave.
- Unas letras nuevas nombran cuentas de personas que existen en GitHub, como mucho una `A` por tipo de acto, y la `R` y la `A` de la asignación de letras.
- La carpeta y la rama principal en GitHub tienen las mismas letras, cuentas y versión del motor, y actos y registros de fusión con los mismos nombres.
- Un cambio de versión va a una posterior, desde una versión que este ejecutable puede juzgar. Juzga cada acto anterior con las reglas de la versión que lo escribió.
- Ningún otro acto de este sistema espera en una petición abierta.
- El repositorio permite los commits de fusión, si GitHub se lo enseña a la cuenta del token.

## Qué escribe

Un fichero, `.froga/acts/IDENTIDAD.json`, en la rama `froga/act/IDENTIDAD`. Un cambio de versión también reescribe `.froga/engine.json`. froga añade `form_version` y `engine_version` a tus datos. En una asignación de letras escribe identidades en lugar de nombres de cuenta, y añade `accounts` con la cuenta de cada persona nueva. En un acto que da de alta una clave, añade la identidad de la persona, la clave pública, y el número y el nombre de la cuenta que la tiene. Esa clave firma el commit, por medio de `ssh-keygen`. froga nunca lee la clave privada. `froga propose` no firma ningún otro commit. El commit no nombra a ninguna persona. La petición la abre la cuenta del token, y su texto enseña el acto. Si el acto desactiva un paquete o descarta una activación, el texto lo dice primero. Si el acto y su tabla de letras pasan juntos de 30.000 caracteres, el texto da la ruta del fichero en lugar del acto. Una tabla que pase ella sola de ese tamaño tampoco aparece.

Los signos que nadie puede ver, como los que dan la vuelta al texto, aparecen con su número: `\u202e`.

## Entorno

| Variable | Uso |
|---|---|
| `GITHUB_TOKEN` | Obligatoria. El token de la persona que propone. Necesita escribir contenidos y peticiones de fusión. |
| `GITHUB_REPOSITORY` | Opcional. `OWNER/NAME`, si el repositorio ha cambiado de sitio. Si falta, la dirección del primer acto. |
| `GITHUB_SERVER_URL` | Opcional. Si falta, `https://github.com`. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Opcionales. Las mismas que en [froga init](../init/reference.md). |

---

[Describir el producto](tutorial.md) · [Corregir o repetir una propuesta](how-to.md) · [Por qué se describe primero el producto](explanation.md) · [English](../../en/propose/reference.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
