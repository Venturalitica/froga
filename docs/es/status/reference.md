# Referencia de la orden

Esta referencia cubre la orden `froga status` de la alfa. Para conocer el proceso completo, consulta [qué es froga y cómo se aprueba una versión](explanation.md).

<!-- api -->
`froga status [--catalog] [--system FOLDER]` lee el sistema del directorio actual o de la carpeta indicada.

| Salida | Estado | Significado |
|---|---|---|
| 0 | `unconfigured` | Falta `froga.yaml`. Se muestra el paquete base y lo que hace falta para empezar. |
| 0 | `incomplete` | Existe `froga.yaml` y no consta ningún acto, o falta `froga.yaml` en un expediente. `missing` dice cuál. |
| 0 | `awaiting_approval` | Se admite el contenido del expediente, y `awaiting` enumera los actos sin registro de fusión. |
| 0 | `recorded` | El motor admite el expediente. Según sus ficheros, cada acto lo fusionó la persona que tenía que aprobarlo. |
| 1 | `not_admitted` | El motor no admite el expediente. `rejection` da el motivo. |
| 2 | `unavailable` | Existe la configuración o el expediente y no se ha podido leer, o el expediente fija otra versión del motor. En ese caso, `engine_version` la da. |
| 2 | `error` | La invocación es incorrecta. El campo `usage` muestra la sintaxis. |
| 2 | Sin JSON fiable | Falló la escritura en la salida estándar. Descarta cualquier salida parcial. |

El formato JSON es `1.1`. El protocolo experimental es `1`. El paquete base es `froga/base`, versión `0.2.0-dev`.

`control_plane` sólo es verdadero si `froga.yaml` tiene la línea `control_plane: true`, y falso si nada en él menciona `control_plane`. Escrito de otra forma, da `configuration_not_read`. `approvals` da cada fusión de un acto: la petición, el commit fusionado, la cuenta y la persona que el expediente liga a esa cuenta. `attested` siempre es falso, porque una fusión en GitHub no lleva atestación sellada.

`packages` da los paquetes activos con su versión. El paquete base siempre está activo. Otro paquete está activo cuando la persona que tenía que aprobar su activación la fusionó, y los registros de fusión de ese acto y del primero están en el expediente. También vale con `control_plane: true`, porque esta versión todavía no exige aprobaciones atestadas. Si no se admite el expediente, sólo está activo el paquete base.

`--catalog` añade `catalog`, que dice qué declaran juntos los paquetes activos: los tipos con sus campos, y las exigencias. Un campo es opcional, `optional`, si ningún paquete activo lo pide. `activations` da los demás paquetes de este ejecutable, activos o no. `needs` dice qué hecho debe tener la descripción del producto aprobada antes de la activación. froga aún no lo comprueba. `not_loaded` enumera los paquetes de este ejecutable que el motor no carga, con el `defect` de cada uno. froga sólo admite un acto si lleva los campos que un paquete activo pide siempre. Aún no comprueba una exigencia que sólo se aplica con una condición.

`product_description` da la última descripción aprobada: su acto y sus datos, `facts`. Un dato está reunido, `gathered`, con su valor en `value`, o no reunido, `not_gathered`. No aparece si no hay ninguna descripción aprobada.

La orden no devuelve los códigos 3, 4 ni 5.
<!-- api -->

## Paquete base y salida

La [definición de ejemplo](../../../packages/base.json) tiene licencia EUPL-1.2. Contiene ocho campos obligatorios y no admite campos adicionales, anclas ni mapas de cobertura.

| Campo | Valor |
|---|---|
| `id` | `froga/base` |
| `version` | Tres números separados por puntos y un sufijo opcional `-dev` |
| `license` | `EUPL-1.2` |
| `requires_usage_license` | Booleano. Indica si hace falta una licencia de uso. |
| `requires_attested_approval` | Booleano. Indica si hace falta aprobación atestada. |
| `requires` | Lista no vacía, sin duplicados, de `acts`, `signatures` o `raci`. Esta última exige `initial_raci`. |
| `types` | Los tipos de acto que tiene todo sistema: la asignación de letras, la activación de un paquete y la descripción del producto |
| `fields` | Los campos que tiene toda descripción del producto: si el producto contiene un sistema de IA. `required` dice que el campo no puede faltar |

La compilación verifica la firma SSH de los bytes del archivo con la identidad `froga-package` y el espacio de nombres `froga-base-v1`. El archivo de confianza de OpenSSH debe autorizar esa identidad con la clave del flujo de publicación. Todos los paquetes se verifican igual. Un solo archivo lleva la firma de cada paquete de `packages/`, una detrás de otra y en el orden de los nombres de archivo. La consulta usa los paquetes integrados.

[Esquema de las respuestas JSON](../../../schemas/status-1.1.json)

## Paquete de orientación de froga

El paquete de orientación de froga, `froga/guidance`, contiene lo que froga recomienda. Esta edición trata de la descripción del producto. No está activo hasta que alguien lo activa. No necesita licencia de uso, aprobación atestada ni una descripción del producto anterior.

| Campo de la descripción del producto | |
|---|---|
| `froga/guidance:intended_purpose` | Se pide. Para qué está hecho el producto. |
| `froga/guidance:foreseeable_misuses` | Se pide. Usos para los que no está hecho y que cabe esperar de la gente. |
| `froga/guidance:intended_input` | Opcional. Los datos que recibe el producto. |
| `froga/guidance:intended_user` | Opcional. Quién usa el producto. |
| `froga/guidance:population` | Opcional. Las personas a las que afecta el producto. |

También pide cada hecho que lee una condición de un paquete activo. Todas sus exigencias son orientación de froga. Este paquete no las convierte en obligaciones legales. Una ley que se aplique a tu producto puede exigir la misma información. Cada una da su origen, `origin`, su motivo, `reason`, y su cita, `citation`, en [el paquete](../../../packages/guidance.json). Rodrigo Cilla Ugarte hace la revisión experta y la firma. froga no publica el paquete sin esa firma, ni si el paquete cambia después.

## Otros paquetes

Un paquete añade tipos, campos y exigencias sin cambiar el programa. Esta versión lleva el paquete base y el paquete de orientación de froga. Los [paquetes de ensayo](../../../tests/packages) enseñan el resto del formato, y sólo los usan las pruebas.

| Campo | Valor |
|---|---|
| `id`, `version`, `license`, `requires_usage_license`, `requires_attested_approval` | Como en el paquete base. Cualquier licencia. froga carga y juzga un paquete que exige una licencia de uso aunque falte esa licencia. `requires_attested_approval` tiene que ser falso, porque esta versión no puede comprobarlo. |
| `kind` | `guidance`, de orientación, o `standard`, de norma |
| `depends_on` | Los paquetes en los que se apoya, además del paquete base |
| `types` | Cada uno con su `id` y su `class`: `act` o `node` |
| `fields` | Cada uno con su `id`, el `type` al que añade el campo y su forma, `shape`: `text`, un texto, `boolean`, verdadero o falso, o `items`, una lista de entradas con un nombre cada una |
| `requirement_rules` | Cada una con `id`, `type`, `field`, `legal_force` y `citation`. Si es de orientación, también `origin` y `reason`. En vez de `field`, `fields` con el valor `condition_facts` pide cada hecho que lee una condición de un paquete activo. |
| `applicability` | Obligatorio en una norma: el hecho que hace aplicable el paquete a un producto, escrito como una `condition` |
| `condition` | Opcional en una exigencia: el hecho, `fact`, que es un campo de la descripción del producto, y el valor que tiene que tener, `equals`: un texto, verdadero o falso |

Todo nombre que declara un paquete empieza por su identificador y dos puntos, por ejemplo `froga/base:product_description`. El orden de los paquetes es fijo: cada vez, el siguiente es el primero por identificador que ya tiene sus dependencias en la lista.

Una activación es un acto de tipo `froga/base:package_activation` con el `package` y su `version`. La propone [`froga propose`](../propose/reference.md). Sólo cuenta para los actos posteriores, según el orden de sus identificadores.

El motor no carga un paquete con uno de estos defectos:

| `defect` | Qué falla |
|---|---|
| `form_not_known` | Lleva un dato, un valor de `kind` o de `class`, o un mapa de cobertura que este motor no sabe leer. O pide algo que este motor no puede comprobar: una aprobación atestada o el `requires` del paquete base. |
| `dependency_not_loaded` | Un paquete del que depende falta o no se carga, o dos paquetes dependen uno del otro. |
| `type_without_prefix` | Un tipo no empieza por el identificador del paquete. |
| `field_without_prefix` | Un campo no empieza por el identificador del paquete. |
| `rule_without_prefix` | Una exigencia no empieza por el identificador del paquete. |
| `repeated_definition` | Declara dos veces el mismo tipo, campo o exigencia. |
| `type_not_in_dependencies` | Añade un campo a un tipo que no es suyo, del paquete base ni de un paquete de su `depends_on`. |
| `rule_field_not_known` | Una exigencia pide un campo que el tipo no tiene. |
| `guidance_with_covers_map` | Es de orientación y trae un mapa de cobertura. |
| `rule_without_origin` | Una exigencia no dice de dónde sale. En una norma sólo se aplica si `origin` está presente. |
| `rule_without_reason` | Una exigencia no dice por qué. En una norma sólo se aplica si `reason` está presente. |
| `rule_without_legal_force` | Una exigencia no dice si es obligatoria (`mandatory`) u orientación (`guidance`). |
| `rule_without_citation` | Una exigencia no cita lo que le da esa fuerza legal. |
| `condition_not_known` | Una condición usa un operador distinto de `equals`, o su valor no es un texto, verdadero o falso. O su hecho no es un campo de la descripción del producto que venga de este paquete o de uno de su `depends_on`, o el valor no tiene la forma de ese campo. |
| `applicability_not_known` | `applicability` tiene uno de los defectos de una condición. |
| `applicability_not_declared` | Es una norma y no dice qué hecho la hace aplicable. |

## Instalación de la alfa

| Elemento | Valor |
|---|---|
| Ejecutable | `0.5.0a3` |
| Sistema | Linux x86-64 con glibc 2.28 o posterior |
| Instalación | Python 3.11 o posterior y uv |
| Pruebas desde fuentes | Rust 1.95.0, un compilador de C, Git, OpenSSH, OpenSSL y jsonschema 4.x. Cargo descarga las dependencias la primera vez |

El wheel contiene el ejecutable. El ZIP contiene fuentes, instrucciones, matriz de requisitos y resultados. SHA256SUMS identifica ambos archivos. La versión de la orden y la del paquete base son independientes.

---

[Primeros pasos](tutorial.md) · [Retirar froga](how-to.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1457
