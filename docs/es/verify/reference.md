# Referencia de froga verify

<!-- api -->
`froga verify ACTO --fingerprint HUELLA [--system CARPETA]` comprueba que la clave con esa huella firmó la aprobación de un acto. Ejecútala en la raíz de la copia del repositorio. `ACTO` es la identidad del acto. `HUELLA` empieza por `SHA256:` y tiene 43 caracteres más, como la enseña `ssh-keygen -l`. Va antes de `--system`. froga no usa la red ni ninguna credencial, nunca pregunta y no escribe nada.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `verified` | Esa clave firmó la aprobación, y es una clave de la persona que fusionó. |
| 1 | `rejected` | La comprobación no lo prueba. `rejection` da el motivo. |
| 2 | `unavailable` | No se pudo leer el expediente o su historia, la historia fue alterada, o el expediente fija otra versión del motor. |
| 2 | `error` | Llamada no válida. El campo `usage` enseña la sintaxis. Sin huella no hay comprobación. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. |

Con `verified`, la respuesta lleva estos campos:

| Campo | Valor |
|---|---|
| `act`, `content` | El acto, y lo que dice |
| `fingerprint` | La huella que diste, que es la de la clave que firmó |
| `signer` | La persona que tiene esa clave en el expediente, la cuenta de la que vino la clave y el acto que la dio de alta |
| `revision` | El commit firmado |
| `approved_revision` | El commit anterior, con los mismos ficheros |
| `approval` | La aprobación, como la da [`froga status`](../status/reference.md): `personal_signature` para la firma, `account` para la cuenta que fusionó y `attested` para el sello. Las cuentas, `opened_by` y `self_approved` son lo que dice el expediente. |

El formato JSON es `1.2`. El protocolo experimental es `2`.
La orden no devuelve los códigos 3, 4 ni 5.
<!-- api -->

[Esquema de la respuesta JSON](../../../schemas/verify-1.2.json)

## Qué comprueba

- El motor admite el expediente, como en `froga status`.
- El nombre de cada objeto de la historia que lee corresponde a lo que contiene. froga lee todos los commits y, en la rama de cada acto, el acto y las carpetas que necesita comparar. Git solo no nota un cambio así.
- El último commit de la rama del acto lleva una firma válida, no cambia ningún fichero y dice que aprueba ese acto.
- La clave estaba en el expediente antes de la aprobación, y es de la persona que fusionó.
- Lo que dice ahora el acto es lo que decía en el commit firmado.
- La huella de la clave es la que diste.

---

[Comprobar quién firmó una aprobación](tutorial.md) · [Resolver una comprobación que falla](how-to.md) · [Qué prueba la comprobación](explanation.md) · [English](../../en/verify/reference.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
