# Referencia de froga approve

<!-- api -->
`froga approve REVISION --key KEY [--system FOLDER]` firma una propuesta abierta con una clave de la persona que la aprueba. Ejecútala en la raíz del repositorio, en la rama principal actualizada. `REVISION` es el nombre completo del último commit de la propuesta. `--key` es la ruta de la clave privada, y va antes de `--system`. froga no fusiona, nunca hace preguntas y no escribe en la carpeta local. OpenSSH puede pedir la contraseña o que toques la llave.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `signed` | La rama del acto acaba con un commit que lleva tu firma. |
| 1 | `rejected` | froga no firma. `rejection` da el motivo. No se ha escrito nada. |
| 2 | `unavailable` | No se ha podido leer el expediente, fija otra versión del motor, la clave no se puede usar o GitHub no completó una petición. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. Una revisión que no es un nombre completo lo es. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. La firma puede estar en la rama. |
| 4 | `requires_person` | `missing` enumera los datos que faltan: `repository` o `GITHUB_TOKEN`. |

Con `signed`, la respuesta tiene estos campos:

| Campo | Valor |
|---|---|
| `act`, `content` | El acto que has firmado, y lo que dice |
| `approved_revision` | El commit que diste |
| `revision` | El commit con tu firma. Es el último de `branch`. |
| `person` | Tu identidad en el expediente |
| `fingerprint` | La huella de tu clave |
| `proves` | `presence` si la clave está en una llave que has tenido que tocar. `possession` si está en un fichero. |
| `pull_request` | Dónde fusionar |

Si la respuesta lleva `branch` sin `signed`, froga pidió a GitHub que añadiera la firma y no recibió una buena respuesta. Mira esa rama.

El formato JSON es `1.2`. El protocolo experimental es `2`.
La orden no devuelve los códigos 3 ni 5.
<!-- api -->

[Esquema JSON de la respuesta](../../../schemas/approve-1.2.json)

## Qué comprueba antes de firmar

- El expediente de la carpeta se admite, cada uno de sus actos tiene su registro de fusión, y dice lo mismo que la rama principal en GitHub.
- La revisión es el último commit de una petición abierta de este repositorio, y sólo de una, con el nombre de un acto que va después de los demás.
- La petición añade ese acto, y no cambia ni añade nada más en este expediente ni en el de otro sistema. Un cambio de versión también cambia `.froga/engine.json`. Cualquier otro fichero míralo tú.
- froga admite lo que dice el acto, y las firmas que la petición ya lleva.
- La cuenta del token es de una persona del expediente que tiene la `A` de ese tipo de acto. Un acto que da de alta una clave necesita, en su lugar, a una persona que pueda autorizarla.
- La clave está en el expediente, y es de esa misma persona.
- Si la organización separa las dos funciones, la petición la abrió otra persona del expediente. No se aplica a un acto que da de alta una clave.
- El repositorio permite los commits de fusión, si GitHub se lo enseña a la cuenta del token.

## Qué escribe

Un commit sin cambios, después de la revisión que diste, en la rama del acto. Su mensaje es `Approve ` y la ruta del acto en el repositorio. Lo firma `ssh-keygen`. froga nunca lee la clave privada. El commit que hace froga no nombra a nadie. froga sólo mueve la rama si nadie ha añadido un commit entretanto.

También puedes hacer ese commit con git:

```sh
git fetch origin
git switch froga/act/IDENTIDAD
git -c gpg.format=ssh -c user.signingkey="$HOME/.ssh/id_ed25519.pub" commit --allow-empty -S -m "Approve .froga/acts/IDENTIDAD.json"
git push
```

Si el sistema está en una carpeta, la ruta empieza por ella: `Approve products/kiosk/.froga/acts/IDENTIDAD.json`. `froga status` cuenta igual este commit. Pero git no hace ninguna de las comprobaciones de arriba, y escribe tu nombre y tu correo en el historial.

## Entorno

| Variable | Uso |
|---|---|
| `GITHUB_TOKEN` | Obligatoria. El token de quien aprueba. Necesita escribir contenidos y leer peticiones de fusión. |
| `GITHUB_REPOSITORY` | Opcional. `PROPIETARIO/NOMBRE`, si el repositorio se ha movido. Por defecto, la dirección del primer acto. |
| `GITHUB_SERVER_URL` | Opcional. Por defecto, `https://github.com`. |
| `HTTPS_PROXY`, `SSL_CERT_FILE` | Opcionales. Como en [froga init](../init/reference.md). |

---

[Clasificar el producto y firmar la clase](tutorial.md) · [Corregir o repetir una aprobación](how-to.md) · [Qué prueba tu firma](explanation.md) · [English](../../en/approve/reference.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
