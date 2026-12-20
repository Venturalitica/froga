# Referencia de la orden

<!-- api -->
`froga status` lee el directorio actual. No acepta opciones ni argumentos adicionales.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `unconfigured` | Falta `froga.yaml`. Se muestra el paquete base y lo que hace falta para empezar. |
| 2 | `unavailable` | Existe la entrada de configuración o no se ha podido comprobar su ausencia. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. Descarta cualquier salida parcial. |

El formato JSON es `1.0`. El protocolo experimental es `0`. El paquete base es `froga/base`, versión `0.1.0-dev`.
La orden no devuelve los códigos 1, 3, 4 ni 5.
<!-- api -->

---

[Primeros pasos](tutorial.md) · [Detectar un directorio sin preparar](how-to.md) · [Qué es un expediente y por qué empieza con responsables](explanation.md) · [English](../../en/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427
