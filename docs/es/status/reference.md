# Referencia de la orden

Esta referencia cubre la consulta inicial de la alfa local. Para conocer el proceso completo, consulta [qué es froga y cómo se aprueba una versión](explanation.md).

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

## Paquete base y salida

La [definición de ejemplo](../../../packages/base.json) tiene licencia EUPL-1.2. Contiene seis campos obligatorios y no admite campos adicionales, anclas ni mapas de cobertura.

| Campo | Valor |
|---|---|
| `id` | `froga/base` |
| `version` | Tres números separados por puntos y un sufijo opcional `-dev` |
| `license` | `EUPL-1.2` |
| `requires_usage_license` | Booleano. Indica si hace falta una licencia de uso. |
| `requires_attested_approval` | Booleano. Indica si hace falta aprobación atestada. |
| `requires` | Lista no vacía, sin duplicados, de `acts`, `signatures` o `raci`. Esta última exige `initial_raci`. |

La compilación verifica la firma SSH de los bytes del archivo con la identidad `froga-package` y el espacio de nombres `froga-base-v1`. El archivo de confianza de OpenSSH debe autorizar esa identidad con la clave del flujo de publicación. La consulta usa el paquete integrado.

[Esquema de las respuestas JSON](../../../schemas/status-1.0.json)

## Instalación de la alfa local

| Elemento | Valor |
|---|---|
| Ejecutable | `0.5.0a1` |
| Sistema | Linux x86-64 con glibc 2.28 o posterior |
| Instalación | Python 3.11 o posterior y uv |
| Pruebas desde fuentes | Rust 1.95.0, Git, OpenSSH y jsonschema 4.x |

El wheel contiene el ejecutable. El ZIP contiene fuentes, instrucciones, matriz de requisitos y resultados. SHA256SUMS identifica ambos archivos. La versión de la orden y la del paquete base son independientes.

---

[Primeros pasos](tutorial.md) · [Retirar froga](how-to.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
