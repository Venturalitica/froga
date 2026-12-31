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

El formato JSON es `1.2`. El protocolo experimental es `2`. El paquete base es `froga/base`, versión `0.3.0-dev`.

`control_plane` sólo es verdadero si `froga.yaml` tiene la línea `control_plane: true`, y falso si nada en él menciona `control_plane`. Escrito de otra forma, da `configuration_not_read`. `approvals` da cada fusión de un acto: la petición, el commit fusionado, la cuenta y la persona que el expediente liga a esa cuenta. `opened_by` dice lo mismo de quien abrió la petición. `self_approved` es verdadero si una misma persona la abrió y la fusionó, aunque usara dos cuentas, si el expediente liga las dos a esa persona. Es `null` si el registro de fusión no dice qué persona la abrió: no consta quién fue, el expediente no liga esa cuenta a nadie o la usa un programa. `opened_by` sólo es `null` si no consta quién la abrió. `personal_signature` es `signed` si el último commit de la rama del acto está vacío, dice que aprueba ese acto y lleva una firma de la persona que fusionó, con una clave que ya estaba en el expediente. Da la huella de esa clave en `fingerprint`, y en `proves` lo que prueba. Si no, es `unsigned`. Ese commit lo hace [`froga approve`](../approve/reference.md). `attested` siempre es falso, porque ni una fusión en GitHub ni una firma personal son una atestación sellada.

`keys` da cada clave del expediente: su persona, su huella, el número y el nombre que tenía su cuenta, y el acto que la dio de alta. `signatures` da cada firma SSH sobre lo que un acto dice ahora, con la persona que tiene esa clave. `attribution` es `not_attributable` si el expediente aún no tenía ninguna clave cuando se fusionó el acto. `proves` es `presence` si la clave está en una llave de seguridad que alguien tuvo que tocar, y `possession` si no. froga cree lo que dicen de ello la clave y la firma. La lista está vacía mientras ningún acto da de alta una clave. froga deja fuera las firmas que hace el propio GitHub.

froga usa `git` para comprobar que nadie [cambió el expediente a mano](how-to.md#alguien-cambió-el-expediente-a-mano). En cuanto un acto da de alta una clave, también lee toda la historia, y necesita una copia completa del repositorio.

`packages` da los paquetes activos con su versión. El paquete base siempre está activo. Otro paquete está activo cuando la persona que tenía que aprobar su activación la fusionó, y los registros de fusión de ese acto y del primero están en el expediente. Sigue activo hasta que alguien [lo desactiva](../propose/how-to.md#desactiva-un-paquete), diga lo que diga una descripción o una clasificación posterior. También vale con `control_plane: true`, porque esta versión todavía no exige aprobaciones atestadas. Si no se admite el expediente, sólo está activo el paquete base.

`--catalog` añade `catalog`, que dice qué declaran juntos los paquetes activos: los tipos con sus campos, y las exigencias. Un campo es opcional, `optional`, si ningún paquete activo lo pide, tampoco con una condición. `activations` da los demás paquetes de este ejecutable, activos o no. `needs` dice qué hecho debe tener la descripción del producto aprobada antes de la activación, y sin él froga no la admite. `classifications` da cada paquete de clasificación de este ejecutable, activo o no: el tipo de su acto, `type`, si es de una legislación de producto regulado, y sus clases regulatorias con los paquetes a los que lleva cada una. Ahí, `needs` dice qué necesita antes una clasificación: una descripción del producto aprobada con ese hecho. En cada exigencia, `applies` es falso si tiene una condición que la última descripción aprobada no cumple. Un hecho sin declarar no cumple ninguna condición. `signature_algorithms` es la lista cerrada de algoritmos que el motor admite en una firma. `use` es `sign` si una clave nueva puede ser de ese tipo, y `check` si froga sólo comprueba las firmas que ya existen. `not_loaded` enumera los paquetes de este ejecutable que el motor no carga, con el `defect` de cada uno. froga sólo admite un acto si lleva los campos que piden los paquetes activos. En una descripción del producto, froga comprueba las condiciones con sus propios hechos, porque es la vigente en cuanto se aprueba.

`product_description` da la última descripción aprobada que se fusionó: su acto y sus datos, `facts`. Un dato está reunido, `gathered`, con su valor en `value`, o no reunido, `not_gathered`. No aparece si no hay ninguna descripción aprobada.

`classifications` da la clasificación vigente de cada paquete de clasificación activo: su acto, su clase regulatoria en `regulatory_class` y si la legislación es una legislación de producto regulado. Si un paquete tiene varias aprobadas, la vigente es la última que se fusionó. Una clasificación mira la descripción que se fusionó antes que ella.

`pending_activations` da los paquetes que no están activos y que alguien tiene que activar o descartar todavía. froga no activa ninguno: alguien tiene que proponer cada activación. Cada entrada tiene estos campos:

| Campo | Valor |
|---|---|
| `package` | El identificador del paquete |
| `version` | La que lleva este ejecutable, o `null` si no lleva el paquete o no lo carga |
| `classifications` | Los actos que llevan ahora al paquete: clasificaciones vigentes de paquetes activos. Puede estar vacía. |
| `withheld_acts` | Los actos que quitarían el paquete de la lista, pero cuya aprobación no basta |

Un paquete de una **legislación de producto regulado** es el paquete de clasificación de una de ellas, un paquete al que lleva alguna de sus clases, o un paquete en el que se apoya cualquiera de éstos. Quitar uno de esos paquetes necesita una aprobación atestada, y esta versión de froga no puede atestar ninguna. Por eso, desde que una clase lleva a ese paquete, o alguien lo activa, está activo o está en esta lista. No lo saca de ella ni otra clase, ni otra descripción, ni un descarte, ni una desactivación. Los demás paquetes salen de la lista cuando ninguna clase vigente lleva a ellos, o cuando alguien los descarta.

`classifications` y `pending_activations` aparecen juntas, si alguna de las dos tiene algo. Estos tres campos sólo aparecen si tienen algo. Ninguno de los cinco aparece si el expediente no se admite.

| Campo | Qué da |
|---|---|
| `dismissals` | Cada acto fusionado que descarta una activación: su `act`, su `package`, su motivo en `reason` y si está aprobado, en `approved`. No lo está si el paquete es de una legislación de producto regulado. |
| `insufficient_approvals` | Las fusiones de los descartes que no están aprobados, con la misma forma que `approvals`. No están en `approvals`. |
| `attestation_required` | Los actos cuya revisión necesita una aprobación atestada que falta: la última descripción del producto y la última clasificación de cada legislación de producto regulado. También si son las primeras. |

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
| `types` | Los tipos de acto que tiene todo sistema: la asignación de letras, la activación de un paquete, el descarte de una activación, la descripción del producto, la clave de una persona y el cambio de versión |
| `fields` | Los campos que tiene toda descripción del producto: si el producto contiene un sistema de IA. `required` dice que el campo no puede faltar |

La compilación verifica la firma SSH de los bytes del archivo con la identidad `froga-package` y el espacio de nombres `froga-base-v1`. El archivo de confianza de OpenSSH debe autorizar esa identidad con la clave del flujo de publicación. Todos los paquetes se verifican igual. Un solo archivo lleva la firma de cada paquete de `packages/`, una detrás de otra y en el orden de los nombres de archivo. La consulta usa los paquetes integrados.

[Esquema de las respuestas JSON](../../../schemas/status-1.2.json)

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

## Paquete del Reglamento de IA

El paquete del Reglamento de IA, `froga/ai-act`, contiene las clases regulatorias de un sistema de IA según el Reglamento (UE) 2024/1689, modificado por el Reglamento (UE) 2026/1744. No está activo hasta que alguien lo activa, y sólo se aplica a un producto cuya descripción dice que contiene un sistema de IA. No necesita licencia de uso, y puedes activarlo sin una aprobación atestada. La legislación es de producto regulado. Por eso `froga status` muestra la última clasificación en `attestation_required`, y esta versión no puede sacar de la lista un paquete al que llevó una clase. Nada de eso te impide seguir.

| `regulatory_class` | Cuándo | Lleva a |
|---|---|---|
| `froga/ai-act:high_risk_product_section_a` | Alto riesgo por el producto, como un juguete, un ascensor o un aparato de gas | `froga/ai-act-high-risk` |
| `froga/ai-act:high_risk_product_section_b` | Alto riesgo por el producto, como un coche, un dron o una máquina | Ningún paquete |
| `froga/ai-act:high_risk_use` | Alto riesgo por el uso, como seleccionar candidatos a un empleo | `froga/ai-act-high-risk` |
| `froga/ai-act:high_risk_product_section_a_and_use` | Alto riesgo por el producto, de la sección A, y por el uso | `froga/ai-act-high-risk` |
| `froga/ai-act:annex_iii_exception` | El uso está en la lista del anexo III, pero se aplica una excepción y el producto no lo hace de alto riesgo | `froga/ai-act-exception` |
| `froga/ai-act:not_high_risk` | El Reglamento se aplica y no prohíbe el sistema, y ni el producto ni el uso lo hacen de alto riesgo | Ningún paquete |

Los ejemplos dan una idea de cada clase. Su texto completo tiene todas las condiciones.

Esta versión no lleva ninguno de los dos paquetes a los que llevan las clases. `froga status` los muestra pendientes, con `version` igual a `null`.

La clasificación admite además estos campos, todos opcionales. froga no comprueba que concuerden con la clase.

| Campo de la clasificación | |
|---|---|
| `froga/ai-act:reasoning` | Por qué el producto tiene esa clase |
| `froga/ai-act:prohibited_practices_check` | Cómo has comprobado que el artículo 5 no prohíbe el sistema |
| `froga/ai-act:product_law` | El acto legislativo de la Unión del anexo I al que está sujeto el producto |
| `froga/ai-act:annex_iii_use` | El uso que figura en el anexo III |
| `froga/ai-act:exception_condition` | La condición del artículo 6, apartado 3, que cumple el sistema |
| `froga/ai-act:interacts_with_people` | Booleano. El sistema interactúa directamente con personas. |
| `froga/ai-act:generates_synthetic_content` | Booleano. El sistema genera audio, imágenes, vídeo o texto sintéticos. |

El paquete no cubre todo el Reglamento:

- No tiene clase para un sistema prohibido o fuera del ámbito de aplicación, ni para un modelo de IA de uso general.
- No tiene ninguna clase llamada «riesgo limitado» o «riesgo mínimo», porque el Reglamento no usa esos nombres.
- No tiene clase para un sistema que es de alto riesgo por un acto legislativo de la sección B si además lo es por uno de la sección A, o si su uso figura en el anexo III.
- No da una lista completa de obligaciones. El texto de algunas clases menciona unas pocas, como el registro, la transparencia o la alfabetización en materia de IA. Puede haber otras.

Cada clase tiene su texto completo, `text`, y su cita, `citation`, en [el paquete](../../../packages/ai-act.json), en inglés. Abajo está traducido. Si algo no coincide, vale el texto del paquete. Rodrigo Cilla Ugarte hace la revisión experta y la firma. froga no publica el paquete sin esa firma, ni si el paquete cambia después.

### Texto de cada clase, en español

#### Alto riesgo por el producto

`froga/ai-act:high_risk_product_section_a`. Elige esta clase si se cumple todo esto.

1. El sistema de IA es un producto sujeto a una ley europea del anexo I, sección A, o un componente de seguridad de ese producto. Esas leyes tratan, por ejemplo, de juguetes, ascensores y aparatos de gas. Da igual si el sistema se suministra por separado, gratis o para uso propio.
2. Según esa ley, un organismo externo e independiente tiene que evaluar el producto por los riesgos para la salud o la seguridad. Si el sistema de IA es un componente, mira el producto del que forma parte. La condición también se cumple si el fabricante puede prescindir de ese organismo al aplicar normas armonizadas.
3. El uso no hace que el sistema sea de alto riesgo: no figura en el anexo III, o se aplica la excepción del artículo 6, apartado 3. Esa excepción nunca se aplica si el sistema elabora perfiles, es decir, si usa datos personales de forma automática para evaluar o predecir algo de una persona, como su rendimiento en el trabajo, su situación económica, su salud, sus intereses o su comportamiento.
4. El artículo 5 no prohíbe el sistema.

Además:

- Un sistema de IA es un componente de seguridad si su finalidad es proteger la salud y la seguridad de las personas o los bienes, o si puede ponerlos en peligro cuando falla.
- Mira la versión del anexo I vigente el día en que clasificas el sistema, porque una ley puede pasar de una sección a la otra.
- Detente y pregunta a una persona experta si una ley de la sección B también hace que el sistema sea de alto riesgo.
- Si te acoges a la excepción del artículo 6, apartado 3, comprueba si además tienes que documentarla y registrar el sistema (artículo 6, apartado 4, y artículo 49).
- También hay otras obligaciones, como la formación en IA (artículo 4) y, en algunos casos, la transparencia (artículo 50).

#### Alto riesgo por el producto, con reglas propias

`froga/ai-act:high_risk_product_section_b`. Elige esta clase si se cumple todo esto.

1. El sistema de IA es un producto sujeto a una ley europea del anexo I, sección B, o un componente de seguridad de ese producto. Esas leyes tratan, por ejemplo, de coches, drones y máquinas. Da igual si el sistema se suministra por separado, gratis o para uso propio.
2. Según esa ley, un organismo externo e independiente tiene que evaluar el producto por los riesgos para la salud o la seguridad. Si el sistema de IA es un componente, mira el producto del que forma parte. La condición también se cumple si el fabricante puede prescindir de ese organismo al aplicar normas armonizadas.

Además:

- Un sistema de IA es un componente de seguridad si su finalidad es proteger la salud y la seguridad de las personas o los bienes, o si puede ponerlos en peligro cuando falla.
- Mira la versión del anexo I vigente el día en que clasificas el sistema, porque una ley puede pasar de una sección a la otra.
- A estos sistemas sólo se les aplican unos pocos artículos de este Reglamento. Sus requisitos pueden venir en reglas europeas más detalladas, dictadas en aplicación de la ley de ese producto. froga no los enumera.
- Detente y pregunta a una persona experta si una ley de la sección A también hace que el sistema sea de alto riesgo, o si el uso figura en el anexo III.

#### Alto riesgo por el uso

`froga/ai-act:high_risk_use`. Elige esta clase si se cumple todo esto.

1. El uso figura en el anexo III. Por ejemplo, seleccionar candidatos a un empleo, evaluar a estudiantes o valorar si una persona es solvente.
2. No se aplica la excepción del artículo 6, apartado 3. Esa excepción nunca se aplica si el sistema elabora perfiles, es decir, si usa datos personales de forma automática para evaluar o predecir algo de una persona, como su rendimiento en el trabajo, su situación económica, su salud, sus intereses o su comportamiento.
3. El producto no hace que el sistema sea de alto riesgo según el artículo 6, apartado 1.
4. El artículo 5 no prohíbe el sistema.

Además:

- También hay otras obligaciones, como el registro de la mayoría de los sistemas (artículo 49), la formación en IA (artículo 4) y, en algunos casos, la transparencia (artículo 50).

#### Alto riesgo por el producto y por el uso

`froga/ai-act:high_risk_product_section_a_and_use`. Elige esta clase si se cumple todo esto.

1. El sistema de IA es un producto sujeto a una ley europea del anexo I, sección A, o un componente de seguridad de ese producto. Esas leyes tratan, por ejemplo, de juguetes, ascensores y aparatos de gas. Da igual si el sistema se suministra por separado, gratis o para uso propio.
2. Según esa ley, un organismo externo e independiente tiene que evaluar el producto por los riesgos para la salud o la seguridad. Si el sistema de IA es un componente, mira el producto del que forma parte. La condición también se cumple si el fabricante puede prescindir de ese organismo al aplicar normas armonizadas.
3. El uso figura en el anexo III. Por ejemplo, seleccionar candidatos a un empleo, evaluar a estudiantes o valorar si una persona es solvente.
4. No se aplica la excepción del artículo 6, apartado 3. Esa excepción nunca se aplica si el sistema elabora perfiles, es decir, si usa datos personales de forma automática para evaluar o predecir algo de una persona, como su rendimiento en el trabajo, su situación económica, su salud, sus intereses o su comportamiento.
5. El artículo 5 no prohíbe el sistema.

Además:

- Un sistema de IA es un componente de seguridad si su finalidad es proteger la salud y la seguridad de las personas o los bienes, o si puede ponerlos en peligro cuando falla.
- Mira la versión del anexo I vigente el día en que clasificas el sistema, porque una ley puede pasar de una sección a la otra.
- Detente y pregunta a una persona experta si una ley de la sección B también hace que el sistema sea de alto riesgo.
- El proveedor tiene que someter el sistema al procedimiento de evaluación de la ley de ese producto. Esa evaluación también tiene que cubrir los requisitos de alto riesgo de este Reglamento (artículo 43, apartado 3).
- También hay otras obligaciones, como el registro de la mayoría de los sistemas (artículo 49), la formación en IA (artículo 4) y, en algunos casos, la transparencia (artículo 50).

#### No es de alto riesgo, por una excepción

`froga/ai-act:annex_iii_exception`. Elige esta clase si se cumple todo esto.

1. El uso figura en el anexo III. Un uso de esa lista es de alto riesgo, salvo que se cumplan todas las condiciones siguientes.
2. El proveedor concluye que el sistema no plantea un riesgo importante de causar un perjuicio a la salud, la seguridad o los derechos fundamentales de las personas, porque cumple una condición del artículo 6, apartado 3. Por ejemplo, sólo está pensado para una tarea de procedimiento limitada, como ordenar por tipo los documentos que llegan.
3. El sistema no elabora perfiles, es decir, no usa datos personales de forma automática para evaluar o predecir algo de una persona, como su rendimiento en el trabajo, su situación económica, su salud, sus intereses o su comportamiento.
4. El producto no hace que el sistema sea de alto riesgo según el artículo 6, apartado 1.
5. El artículo 5 no prohíbe el sistema.

Además:

- Antes de introducir el sistema en el mercado o ponerlo en servicio, el proveedor tiene que documentar esta evaluación, y registrarse y registrar el sistema en la base de datos de la UE (artículo 6, apartado 4, y artículo 49).
- También hay otras obligaciones, como la formación en IA (artículo 4) y, en algunos casos, la transparencia (artículo 50).

#### No es de alto riesgo

`froga/ai-act:not_high_risk`. Elige esta clase si se cumple todo esto.

1. El Reglamento se aplica al sistema.
2. El producto no hace que el sistema sea de alto riesgo según el artículo 6, apartado 1.
3. El uso no figura en el anexo III.
4. El artículo 5 no prohíbe el sistema.

Además:

- Aun así hay obligaciones, como la formación en IA (artículo 4) y, en algunos casos, la transparencia (artículo 50). froga todavía no las enumera.

## Otros paquetes

Un paquete añade tipos, campos, exigencias o clases regulatorias sin cambiar el programa. Esta versión lleva el paquete base, el paquete de orientación de froga y el del Reglamento de IA. Los [paquetes de ensayo](../../../tests/packages) enseñan el resto del formato, y sólo los usan las pruebas.

| Campo | Valor |
|---|---|
| `id`, `version`, `license`, `requires_usage_license`, `requires_attested_approval` | Como en el paquete base. Cualquier licencia. froga carga y juzga un paquete que exige una licencia de uso aunque falte esa licencia. `requires_attested_approval` tiene que ser falso, porque esta versión no puede comprobarlo. |
| `kind` | `guidance`, de orientación, `standard`, de norma, o `classification`, de clasificación |
| `depends_on` | Los paquetes en los que se apoya, además del paquete base |
| `types` | Cada uno con su `id` y su `class`: `act` o `node` |
| `fields` | Cada uno con su `id`, el `type` al que añade el campo y su forma, `shape`: `text`, un texto, `boolean`, verdadero o falso, o `items`, una lista de entradas con un nombre cada una |
| `requirement_rules` | Cada una con `id`, `type`, `field`, `legal_force` y `citation`. Si es de orientación, también `origin` y `reason`. En vez de `field`, `fields` con el valor `condition_facts` pide cada hecho que lee una condición de un paquete activo. |
| `applicability` | Obligatorio en una norma y en un paquete de clasificación: el hecho que hace aplicable el paquete a un producto, escrito como una `condition` |
| `condition` | Opcional en una exigencia: el hecho, `fact`, que es un campo de la descripción del producto, y el valor que tiene que tener, `equals`: un texto, verdadero o falso |

Un **paquete de clasificación** tiene las clases regulatorias de una legislación. Lleva los campos de la tabla anterior, menos `requirement_rules`. No tiene mapa de cobertura, y declara exactamente un tipo, de clase `act`: la clasificación. Lleva además estos:

| Campo | Valor |
|---|---|
| `regulated_product_legislation` | Booleano. Verdadero si la legislación exige demostrar la conformidad de un producto regulado. |
| `regulatory_classes` | Cada una con su `id`, su texto en `text`, la cita que la sostiene en `citation` y, en `pending_activations`, los paquetes a los que lleva esa clase. Una clase que no lleva a ninguno tiene la lista vacía. |

El [paquete del Reglamento de IA](#paquete-del-reglamento-de-ia) es el único paquete de clasificación de esta versión. Dos de los [paquetes de ensayo](../../../tests/packages), `trial/law` y `trial/market`, son de legislaciones que no existen.

Todo nombre que declara un paquete empieza por su identificador y dos puntos, por ejemplo `froga/base:product_description`. El orden de los paquetes es fijo: cada vez, el siguiente es el primero por identificador que ya tiene sus dependencias en la lista.

Una activación es un acto de tipo `froga/base:package_activation` con el `package` y su `version`. La propone [`froga propose`](../propose/reference.md). Sólo cuenta para los actos que se fusionan después. Con `active` en `false`, el acto desactiva el paquete. Un acto de tipo `froga/base:activation_dismissal`, con el `package` y un motivo en `reason`, descarta una activación pendiente.

El motor no carga un paquete con uno de estos defectos:

| `defect` | Qué falla |
|---|---|
| `form_not_known` | Lleva un dato, un valor de `kind` o de `class`, o un mapa de cobertura que este motor no sabe leer. O pide algo que este motor no puede comprobar: una aprobación atestada o el `requires` del paquete base. |
| `dependency_not_loaded` | Un paquete del que depende falta o no se carga, o dos paquetes dependen uno del otro. |
| `type_without_prefix` | Un tipo no empieza por el identificador del paquete. |
| `field_without_prefix` | Un campo no empieza por el identificador del paquete. |
| `rule_without_prefix` | Una exigencia no empieza por el identificador del paquete. |
| `class_without_prefix` | Una clase regulatoria no empieza por el identificador del paquete. |
| `repeated_definition` | Declara dos veces el mismo tipo, campo, exigencia o clase regulatoria. |
| `type_not_in_dependencies` | Añade un campo a un tipo que no es suyo, del paquete base ni de un paquete de su `depends_on`. |
| `rule_field_not_known` | Una exigencia pide un campo que el tipo no tiene. |
| `guidance_with_covers_map` | Es de orientación y trae un mapa de cobertura. |
| `rule_without_origin` | Una exigencia no dice de dónde sale. En una norma sólo se aplica si `origin` está presente. |
| `rule_without_reason` | Una exigencia no dice por qué. En una norma sólo se aplica si `reason` está presente. |
| `rule_without_legal_force` | Una exigencia no dice si es obligatoria (`mandatory`) u orientación (`guidance`). |
| `rule_without_citation` | Una exigencia no cita lo que le da esa fuerza legal. |
| `condition_not_known` | Una condición usa un operador distinto de `equals`, o su valor no es un texto, verdadero o falso. O su hecho no es un campo de la descripción del producto que venga de este paquete o de uno de su `depends_on`, o el valor no tiene la forma de ese campo. |
| `applicability_not_known` | `applicability` tiene uno de los defectos de una condición. |
| `applicability_not_declared` | Es una norma o un paquete de clasificación y no dice qué hecho lo hace aplicable. |
| `regulated_legislation_not_declared` | Es un paquete de clasificación, y `regulated_product_legislation` falta o no es verdadero ni falso. |
| `classification_with_requirement_rules` | Es un paquete de clasificación y lleva exigencias. |
| `classification_without_one_act_type` | Es un paquete de clasificación y no declara exactamente un tipo, de clase `act`. |
| `regulatory_class_not_valid` | Es un paquete de clasificación sin clases regulatorias. O a alguna le falta su texto, su cita o su lista de paquetes, nombra un paquete dos veces o sin la forma de un identificador, o lleva un dato que el motor no sabe leer. |

## Instalación de la alfa

| Elemento | Valor |
|---|---|
| Ejecutable | `0.5.0a4` |
| Sistema | Linux x86-64 con glibc 2.28 o posterior |
| Instalación | Python 3.11 o posterior y uv |
| Para dar de alta y comprobar claves | Git y OpenSSH 8.9 o posterior |
| Pruebas desde fuentes | Rust 1.95.0, un compilador de C, Git, OpenSSH, OpenSSL y jsonschema 4.x. Cargo descarga las dependencias la primera vez |

El wheel contiene el ejecutable. El ZIP contiene fuentes, instrucciones, matriz de requisitos y resultados. SHA256SUMS identifica ambos archivos. La versión de la orden y la del paquete base son independientes.

---

[Primeros pasos](tutorial.md) · [Retirar froga](how-to.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/reference.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
