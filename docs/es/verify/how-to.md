# Resolver una comprobación que falla

Si froga no dice `verified`, la comprobación no prueba que la persona aprobara el acto. El motivo te dice qué pedir.

## La comprobación se rechaza

| Código | Qué hacer |
|---|---|
| `fingerprint_does_not_match` | Comprueba primero que la escribiste bien. Si es así, la aprobación la firmó otra clave. Pide la huella otra vez, por una vía que no pase por quien te dio la copia. Si es la misma, no aceptes la aprobación. No tomes la huella del propio expediente: siempre coincide. |
| `approval_not_signed` | La persona que fusionó no firmó. La aprobación sólo tiene la fusión en GitHub. También pasa si firmó otra persona, si alguien añadió un commit después de la firma, o si esa persona aún no tenía clave en el expediente. El primer acto siempre está así. |
| `act_not_approved` | El acto está en el expediente, y su registro de fusión no. Pide una copia más reciente. |
| `act_not_in_the_record` | Ningún acto tiene esa identidad. Búscala en `froga status`. Comprueba que estás en la raíz de la copia. Si el sistema está en una carpeta, da `--system`. |
| Otro código, como `act_changed_after_its_merge` | froga no admite el expediente. Di el código a la organización y pídele que lo corrija. Estas guías explican los códigos: [status](../status/how-to.md), [record](../record/how-to.md) y [propose](../propose/how-to.md). |

## La copia no se puede leer

- **`history_altered`.** Lo que contiene un objeto de la historia no corresponde a su nombre. La copia está dañada, o alguien la cambió. Pide otra, y no aceptes ésta.
- **`history_incomplete`.** La copia no tiene todos los commits. Pide una completa.
- **`history_not_read`.** `git` no está instalado, la carpeta no es un repositorio de git o le falta algo. Git también rechaza una carpeta de otro usuario. No la copies ni le digas a git que se fíe de ella: pide la dirección del repositorio o un fichero hecho con `git bundle`, y usa `git clone`.
- **`configuration_not_read`.** Un fichero del expediente está dañado o falta. Pide otra copia.
- **`engine_version_mismatch`.** Instala la versión de froga que dice `engine_version`.
- **`usage`.** Mira el orden: el acto, `--fingerprint` con la huella entera y después `--system`.

## Preparar la copia para otra persona

Si tu organización entrega el expediente, haz esto:

1. Crea un fichero con toda la historia: `git bundle create kiosk.bundle HEAD main`. Si tu rama por defecto tiene otro nombre, ponlo en lugar de `main`.
2. Busca el acto en `approvals`, en la respuesta de `froga status`, y da su identidad.
3. Saca la huella de la clave de la persona, y no del expediente: `ssh-keygen -l -f CLAVE.pub`.
4. Envía la huella por otra vía, no con el fichero.

---

[Comprobar quién firmó una aprobación](tutorial.md) · [Referencia de froga verify](reference.md) · [Qué prueba la comprobación](explanation.md) · [English](../../en/verify/how-to.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
