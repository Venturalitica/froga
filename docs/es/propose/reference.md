# Referencia de froga propose

<!-- api -->
`froga propose FILE [--system FOLDER]` lee un acto de un fichero JSON, lo comprueba y abre la petición de fusión que lo propone. Ejecútala en la raíz del repositorio y en la rama principal actualizada. Si el sistema está en una carpeta, dala con `--system`. Nunca hace preguntas y no escribe en la carpeta local.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `proposed` | La petición de fusión está abierta. `revision` es la revisión propuesta: el commit que lleva el acto. |
| 1 | `rejected` | froga no propone ese acto. `rejection` da el motivo. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el fichero o el expediente, el expediente fija otra versión del motor o GitHub no ha completado una petición. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. La petición de fusión puede existir. |
| 4 | `requires_person` | Una persona tiene que dar los datos de `missing`. |

Aparece `branch` siempre que la rama del acto existe o puede existir. `packages` da los paquetes que están activos antes del acto. Si froga no ha leído el expediente, no los enumera todos.

El formato JSON es `1.1`. El protocolo experimental es `1`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema de las respuestas JSON](../../../schemas/propose-1.1.json)

## El fichero

Un objeto JSON con el tipo del acto, `type`, y los campos de ese tipo. `froga status --catalog` da los tipos y los campos que declaran los paquetes activos.

| `type` | Campos |
|---|---|
| `froga/base:product_description` | `froga/base:contains_ai_system`, siempre. Los demás vienen de los paquetes activos, como [el paquete de orientación de froga](../status/reference.md). |
| `froga/base:package_activation` | `package` y `version` |

Si un campo aparece dos veces, cuenta el último. Otro paquete puede añadir tipos suyos. La asignación de letras la propone `froga init`.

## Qué comprueba antes de escribir

- El expediente de la carpeta se admite, y cada uno de sus actos tiene su registro de fusión.
- El acto lleva cada campo que un paquete activo pide siempre, con la forma correcta, y ningún campo desconocido. froga aún no comprueba una exigencia que sólo se aplica con una condición.
- Una activación nombra un paquete que lleva este ejecutable, y están activos los paquetes de los que depende.
- La cuenta del token es de una persona con la `R` de ese tipo de acto, y alguien tiene la `A`.
- La carpeta y la rama principal en GitHub tienen las mismas letras, cuentas y versión del motor, y actos y registros de fusión con los mismos nombres.
- Ningún otro acto de este sistema espera en una petición abierta.

## Qué escribe

Un fichero, `.froga/acts/IDENTIDAD.json`, en la rama `froga/act/IDENTIDAD`. froga añade `form_version` y `engine_version` a tus datos. El commit no nombra a ninguna persona. La petición la abre la cuenta del token, y su texto enseña el acto. Si el acto tiene más de 30.000 caracteres, el texto da la ruta del fichero en su lugar.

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

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
