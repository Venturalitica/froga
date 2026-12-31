# Corrige o repite una propuesta

`froga propose` contesta con una línea de JSON. Mira primero `state` y después el motivo.

## El contenido del acto no es válido

Con `act_content_not_valid`, `defects` lleva una entrada por cada campo. Corrígelos todos y repite. No se ha escrito nada.

| `code` del defecto | Qué hacer |
|---|---|
| `field_missing` | Un paquete activo pide ese campo, y falta o está vacío. Escríbelo. |
| `field_not_valid` | El valor no tiene la forma del campo. `froga status --catalog` la da en `shape`. `regulatory_class` es un texto. En `raci`, hay una letra distinta de `R`, `A`, `C` o `I`, una letra sin su lista de nombres, o un acto con un acento grave, una barra vertical, un salto de línea o un signo invisible en el nombre. |
| `field_not_known` | Ningún paquete activo declara ese campo para este tipo de acto. Comprueba el nombre o activa antes su paquete. froga escribe él mismo `form_version`, `engine_version`, `accounts` y `approvals_without_time`. En un acto que da de alta una clave, lo escribe todo menos `type`. |
| `regulatory_class_not_declared` | El paquete de clasificación de ese acto no declara esa clase. `classifications`, en `froga status --catalog`, da sus clases. Copia el `id` exactamente. |

Las formas son `text`, `boolean` e `items`. Un `text` no puede estar vacío. Un `boolean` es `true` o `false`, sin comillas. `items` es una lista, y cada entrada tiene exactamente un `id` y un `text`. Dos entradas no pueden tener el mismo `id`. Si no tienes un dato opcional, no pongas su campo.

`froga/base:contains_ai_system` siempre hace falta. Pon `false` si el producto no contiene ningún sistema de IA.

## La orden se rechaza por otro motivo

| Motivo | Qué hacer |
|---|---|
| `initial_raci_not_recorded` | La carpeta no tiene actos. Comprueba que estás en la rama principal, y `--system`. Si el sistema es nuevo, empieza con [froga init](../init/tutorial.md). |
| `record_not_admitted` | Ejecuta `froga status` y corrige lo que diga. |
| `acts_awaiting_approval` | Los actos de `awaiting` no tienen registro de fusión en tu copia. Si estás en la rama de una propuesta, vuelve a la rama principal. Si no, espera a que termine el flujo, ejecuta `git pull` y repite. Si sigue faltando el registro de fusión, [complétalo](../record/how-to.md). |
| `copy_out_of_date` | Tu copia y la rama principal no dicen lo mismo: un acto, un registro de fusión, las letras, las cuentas o la versión del motor. Ve a la rama principal, ejecuta `git pull` y repite. Si sigue igual, comprueba que estás en la raíz del repositorio, que `--system` da la carpeta del sistema y que `GITHUB_REPOSITORY` no nombra otro repositorio. |
| `merge_commits_not_allowed` | El repositorio no permite los commits de fusión, y froga los necesita para conservar las firmas. [Permítelos](../approve/how-to.md#permite-los-commits-de-fusión). |
| `act_already_proposed` | Otro acto de este sistema espera en una petición abierta, y podría cambiar lo que tiene que decir el tuyo. Fusiónala y espera a su registro de fusión, o ciérrala. Después repite. |
| `proposer_without_identity` | El expediente no liga a ninguna persona la cuenta del token. Usa el token de una persona del expediente. |
| `proposer_not_responsible` | Esa persona no tiene la `R` de este tipo de acto. Pide que lo proponga una persona que la tenga. Si no la tiene nadie, [cambia las letras](#cambia-las-letras). |
| `engine_version_not_later` | [Mira cómo se cambia la versión](#cambia-la-versión-del-motor). |
| `act_without_accountable` | Nadie tiene la `A` de este tipo de acto, así que nadie podría aprobarlo. [Cambia antes las letras](#cambia-las-letras). |
| `proposer_is_the_approver` | La organización separa las dos funciones, y la cuenta del token es de la persona con la `A`. Pide que lo proponga otra persona que tenga la `R`. Si no la tiene nadie más, [cambia las letras](#cambia-las-letras). |
| `nobody_can_change_the_letters` | La organización separa las dos funciones, y sólo la persona con la `A` de `froga/base:raci_assignment` tendría su `R`. Esa persona no podría proponer las letras siguientes. Da la `R` también a otra. |
| `account_not_found` | La cuenta de `account` no existe en GitHub, o es de una organización o de un programa. Corrige el nombre. |
| `raci_not_valid` | A las letras nuevas les falta la `R` o la `A` de `froga/base:raci_assignment`. Sin ellas, nadie podría volver a cambiar las letras. |
| `more_than_one_accountable` | Un tipo de acto tiene más de una `A`. Deja una. |
| `act_type_not_active`, `package_not_carried`, `package_not_loaded`, `package_not_active`, `package_still_needed`, `package_always_active`, `activation_not_pending` | [Mira qué hacer](../status/how-to.md) cuando froga no admite un paquete o un tipo. |
| `earlier_step_missing` | Esta activación o clasificación necesita antes otros actos aprobados. `needs` nombra cada uno, en el orden que hay que seguir. [Complétalos](../status/how-to.md#completa-los-pasos-anteriores) y repite. |

## Cambia las letras

Unas letras nuevas son un acto como los demás. Las propone la persona con la `R` de `froga/base:raci_assignment` y las aprueba la persona con su `A`. Escribe nombres de cuenta de GitHub:

```json
{
  "type": "froga/base:raci_assignment",
  "raci": {
    "froga/base:raci_assignment": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:package_activation": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:product_description": { "R": ["luis-gh"], "A": ["eva-gh"], "C": ["ana-gh"] }
  }
}
```

Escribe todas las letras, y no sólo las que cambian: esta lista sustituye a la anterior. Si dejas fuera un tipo de acto, nadie podrá proponerlo ni aprobarlo. La excepción es [el cambio de versión](#cambia-la-versión-del-motor). Puedes nombrar una cuenta que aún no esté en el expediente. En ese caso, froga da una identidad a esa persona.

Las letras nuevas cuentan desde el momento de su fusión, cuando su registro de fusión ya está en la rama principal. Los actos fusionados antes conservan su aprobación.

Esta versión no puede ligar una segunda cuenta a una persona que ya está en el expediente. Una cuenta que el expediente no conoce es una persona nueva.

## Cambia la versión del motor

Un expediente fija la versión de froga que lo juzga, en `.froga/engine.json`. Todas las demás responden `engine_version_mismatch`. Para seguir con una nueva, propón el cambio como un acto. Lo que ya estaba aprobado sigue aprobado.

1. Termina lo que esté abierto con la versión que usas ahora: cada acto necesita su registro de fusión. `froga status` tiene que decir `recorded`.
2. Instala la versión nueva. Actualiza tu copia de la rama principal.
3. Guarda esto como `act.json`, fuera del repositorio, y ejecuta `froga propose act.json`:

   ```json
   { "type": "froga/base:version_change" }
   ```

4. Escribe la versión nueva en el flujo que registra las fusiones y fusiona ese cambio en la rama principal. Hazlo antes del paso siguiente. Si al final no se fusiona el acto, vuelve a poner la versión antigua.
5. Pide a la persona con la `A` que fusione el acto con un commit de fusión. Para firmarlo con `froga approve`, esa persona también necesita la versión nueva. Espera a su registro de fusión y ejecuta `git pull`.

Quien lo propone necesita la `R` de `froga/base:version_change`, y quien lo aprueba, su `A`. Si las letras no dan alguna de las dos, froga mira la misma letra de `froga/base:raci_assignment`.

Si la organización separa las dos funciones, son dos personas. Un expediente de la 0.5.0a3 puede tener una sola persona con las dos letras. En ese caso nadie puede proponer el cambio: deshaz todos los actos y repite [froga init](../init/tutorial.md) con la versión nueva.

Las notas de cada versión dicen desde cuáles se puede cambiar. Si el flujo se ejecutó con la versión antigua, actualízalo y [registra la fusión a mano](../record/how-to.md).

Si el registro de fusión de una aprobación anterior no tiene hora, froga nombra su acto en `approvals_without_time`, dentro del cambio. Sólo esas aprobaciones valen sin hora.

| Motivo | Qué hacer |
|---|---|
| `engine_version_not_later` | El expediente ya usa la versión de este ejecutable, o una posterior. Comprueba qué versión ejecutas. Si este motivo lo da `froga status`, [deshaz](../record/how-to.md) el acto de `act`. |
| `engine_version_mismatch` | Comprueba que el `type` de tu fichero es `froga/base:version_change`. Si lo es, este ejecutable no puede partir de la versión de `engine_version`. Mira en las notas de la versión cuáles admite. |
| `engine_version_not_in_force` | El acto de `act` se escribió con una versión que no estaba vigente cuando se fusionó. [Deshazlo](../record/how-to.md) y vuelve a proponerlo con la versión que fija el expediente. |
| `approval_not_recorded` | El cambio de `act` nombra en `approvals_without_time` un acto que nadie ha aprobado en esta copia. Ejecuta `git pull`. Si sigue diciéndolo, alguien cambió el acto a mano: no lo fusiones y vuelve a proponer el cambio. |
| `engine_version_not_known` | Este ejecutable no puede juzgar la versión del acto de `act`. Si esa versión existe, usa una versión de froga que la conozca. Si el acto no dice su versión, alguien lo escribió a mano: deshazlo. |
| `engine_version_changed_without_an_act` | `.froga/engine.json` dice una versión que no da ningún acto, o no está. Recupera el fichero del historial. |
| `raci_change_not_supported` | Un cambio de letras se escribió con la 0.5.0a3, que no lo admitía. Deshazlo y vuelve a proponerlo después del cambio de versión. |

Si el cambio se rechaza con cualquier otro motivo que no trate de quién lo propone, el problema ya está en el expediente. Busca el motivo en [froga status](../status/how-to.md), [froga record](../record/how-to.md) o [froga init](../init/how-to.md).

## Da de alta tu clave

Una clave que es tuya y que nadie más puede usar te permite firmar. Este acto dice en el expediente cuál es, y desde cuándo. Cada persona da de alta la suya.

Va primero la persona con la propiedad de la organización. Hasta que el expediente tenga su clave, nadie puede firmar por otra persona, y una petición abierta impide la siguiente.

1. Usa una clave SSH del tipo Ed25519, o ECDSA con P-256 o P-384. Para crear una clave, ejecuta `ssh-keygen -t ed25519`. Una [llave de seguridad](../approve/how-to.md#usa-una-llave-de-seguridad) también sirve, y prueba más.
2. Añade la clave pública a tu cuenta de GitHub, como **clave de firma** (*signing key*). Una clave de autenticación no cuenta.
3. Guarda esto como `act.json`, fuera del repositorio:

   ```json
   { "type": "froga/base:person_key" }
   ```

4. Propón el acto con tu propio token. froga sólo lee la clave pública, en el fichero que acaba en `.pub`. OpenSSH usa la privada para firmar, y te pide su contraseña.

   ```sh
   froga propose act.json --key ~/.ssh/id_ed25519
   ```

5. Consigue la otra firma que pide la tabla de abajo. La primera clave de la persona con la propiedad de la organización no necesita ninguna. Hasta entonces, `froga status` responde `key_not_authorized` en esa rama. Si firma otra persona, antes te pide la huella fuera de GitHub y la compara con la de la petición de fusión. La tuya te la da `ssh-keygen -lf ~/.ssh/id_ed25519.pub`.
6. Fusiona la petición con un commit de fusión. Las otras dos formas, *squash* y *rebase*, dejan las firmas fuera de la rama principal, y froga no registra un acto que se fusionó así. La persona con la propiedad de la organización tiene que fusionar ella misma el acto de su primera clave. Los demás los puede fusionar cualquier persona del expediente.
7. Espera al registro de fusión y ejecuta `git pull`. `keys`, en `froga status`, enseña tu clave.

| Clave | Quién tiene que firmar, además de la propia clave |
|---|---|
| La primera de la propiedad de la organización | Nadie. Va antes que todas las demás. |
| La primera de otra persona | La propiedad de la organización, o quien aprobó las letras que trajeron a esa persona al expediente |
| Otra de la misma persona | Esa persona, con una clave que ya está en el expediente, o la propiedad de la organización |

Quien firma necesita una clave que ya estuviera en el expediente. Firma con [froga approve](../approve/tutorial.md), su propio token y el último commit de la petición:

```sh
froga approve REVISION --key ~/.ssh/id_ed25519
```

froga sólo cuenta una firma si su commit trata del acto. El commit cambia el fichero del acto y nada más, o está vacío y su mensaje dice que aprueba el acto. `froga approve` hace uno de estos. Otro trabajo firmado en esa rama no autoriza nada.

En cuanto el expediente tiene una clave, froga comprueba las firmas SSH de la rama de cada acto. Si el acto se fusionó después de la primera clave, froga no admite una firma con una clave que el expediente no tenía en ese momento. Un acto que nadie firmó se sigue admitiendo.

| Motivo | Qué hacer |
|---|---|
| `key_file_not_read` | No hay ningún fichero con ese nombre y `.pub`. `--key` lleva el nombre sin `.pub`. |
| `key_not_valid` | Ese fichero no tiene una clave pública como la escribe OpenSSH. Si el motivo lo da `froga status`, alguien escribió el acto a mano: deshazlo. |
| `key_algorithm_not_admitted` | froga no admite una clave nueva de ese tipo. `signature_algorithms`, en `froga status --catalog`, enumera los que admite. |
| `key_not_in_the_account` | Tu cuenta de GitHub no tiene esa clave entre sus claves de firma. Añádela y repite. |
| `key_not_usable` | OpenSSH no ha firmado: su propio mensaje dice por qué. Comprueba la contraseña, y que la clave privada esté junto a la pública o en tu agente. |
| `commit_not_as_signed` | GitHub guardó un commit que no es el que firmaste. No se ha propuesto nada. Repite, y si vuelve a pasar, avisa al proyecto froga. |
| `key_not_used` | `--key` sólo va con un acto del tipo `froga/base:person_key`. |
| `key_not_proven` | Ningún commit de la rama del acto lleva la firma de la clave que da de alta. Si el acto cambió después de esa firma, o ese commit cambió también otros ficheros, la firma no cuenta. Proponlo otra vez con `--key`. |
| `key_not_authorized` | Falta la firma de la tabla de arriba o su mensaje no aprueba el acto, o la propiedad no fusionó el acto de su primera clave. Si el acto no está fusionado, consigue la firma. Si lo está, deshazlo. Si esa persona firmó y después alguien unió dos copias de la rama, tiene que volver a firmar. |
| `key_already_linked` | Esa clave ya estaba en el expediente. Cierra la petición, o deshaz el acto. |
| `signer_is_not_the_key_holder` | Esa clave es de otra persona del expediente. Nadie puede tener la clave de otra persona: crea una nueva. |
| `key_act_not_valid` | La cuenta del acto no es de su persona, o la clave está escrita de otra forma. Alguien lo escribió a mano: deshazlo. |

Esta versión no puede quitar una clave del expediente.

## Faltan datos

Con `requires_person`, `missing` enumera lo que tienes que dar.

- `act.json` indica que no has nombrado ningún fichero.
- `type` indica que el fichero no dice el tipo del acto.
- `froga.yaml` indica que falta el fichero, o que el nombre del sistema no se puede mostrar. Un nombre tiene como mucho 100 caracteres, y no lleva acento grave, barra vertical, salto de línea ni signos invisibles.
- `repository` indica que el repositorio no está en el servidor de `GITHUB_SERVER_URL`, o que `GITHUB_REPOSITORY` no es válida.
- `--key` indica que el acto da de alta una clave y no la has dado. [Mira cómo](#da-de-alta-tu-clave).
- `GITHUB_TOKEN` es una variable del terminal.

## El repositorio ha cambiado de nombre

Da el nombre nuevo. Tiene que ser el mismo repositorio:

```sh
export GITHUB_REPOSITORY=acme/new-name
froga propose act.json
```

## Prepara una norma

Esta versión aún no lleva ninguna norma. Cuando llegue una, funciona así.

Una norma dice qué hecho la hace aplicable a un producto. `activations`, en `froga status --catalog`, da ese hecho en `needs`. Decláralo en la descripción del producto y espera a que se apruebe. Hasta entonces, froga no te deja proponer la activación. En esa descripción, froga no acepta otros campos de un paquete que no está activo.

Con la norma activa, algunas de sus exigencias pueden aplicarse sólo con una condición. froga las comprueba con los hechos de la descripción que propones. Para otro acto, usa la última descripción aprobada.

## Clasifica el producto

Una clasificación dice qué clase regulatoria tiene tu producto según una legislación. froga no elige la clase: la propone una persona y la aprueba quien tiene la `A`.

Para el Reglamento de IA, lee antes de empezar [cómo elegir una clase](#elige-una-clase-del-reglamento-de-ia). Comprueba el ámbito de aplicación y las prácticas prohibidas antes de activar el paquete. Una vez activo, esta versión de froga no puede quitarlo del todo: si lo desactivas, vuelve a `pending_activations`.

1. Busca la legislación en `classifications`, en `froga status --catalog`. Da el tipo del acto en `type`, las clases con sus citas y, en `needs`, el hecho que hace aplicable la legislación.
2. Declara ese hecho en la descripción del producto. Una descripción nueva sustituye a la anterior: conserva lo que decía. En el Reglamento de IA, el hecho es `"froga/base:contains_ai_system": true`. Espera a su aprobación y a su registro de fusión. Después propón la activación del paquete y vuelve a esperar. Su `version` está en `activations`, en `froga status --catalog`:

   ```json
   {
     "type": "froga/base:package_activation",
     "package": "froga/ai-act",
     "version": "0.1.0-dev"
   }
   ```

3. Comprueba que las letras dicen quién propone y quién aprueba ese `type`. Si no lo dicen, [cámbialas](#cambia-las-letras).
4. Propón la clasificación, con el `id` de la clase:

   ```json
   {
     "type": "froga/ai-act:classification",
     "regulatory_class": "froga/ai-act:high_risk_use",
     "froga/ai-act:reasoning": "El sistema ordena candidaturas a un empleo, un uso del anexo III, punto 4."
   }
   ```

5. Cuando esté aprobada y tenga su registro de fusión, `froga status` la muestra en `classifications`. `pending_activations` da los paquetes a los que lleva la clase. Mira primero la `version` de cada uno:
   - **Es `null`.** Esta versión de froga no lleva ese paquete. No propongas su activación ni lo descartes. Sigue en la lista, y `state` sigue siendo `recorded`. Podrás activarlo cuando uses una versión de froga que lo lleve.
   - **Tiene una versión.** Mira qué necesita el paquete, en `needs`, dentro de `activations`, en `froga status --catalog`. Si la lista está vacía, propón la activación. Si tiene un hecho y es cierto en tu producto, decláralo en la descripción y propón la activación, un acto cada vez. Si no es cierto, no actives el paquete: [descártalo](#descarta-una-activación-pendiente).

### Elige una clase del Reglamento de IA

Esta versión lleva un paquete de clasificación, el [del Reglamento de IA](../status/reference.md#paquete-del-reglamento-de-ia). El Reglamento mira dos cosas, y cada una tiene su lista al final de la ley:

- **El producto.** El anexo I enumera las leyes europeas sobre ciertos productos. En la sección A están, por ejemplo, los juguetes, los ascensores y los aparatos de gas. En la sección B están, por ejemplo, los coches, los drones y las máquinas. Si una de esas leyes hace que un sistema de IA sea de alto riesgo, a ese sistema sólo se le aplican unos pocos artículos del Reglamento. Si no, el resto del Reglamento se le puede aplicar.
- **El uso.** El anexo III enumera usos delicados, como seleccionar candidatos a un empleo, evaluar a estudiantes o valorar si una persona es solvente.

Lee antes de elegir el [texto completo de cada clase](../status/reference.md#texto-de-cada-clase-en-español). Sigue este orden, y escribe cada respuesta en el campo de la clasificación que nombra el paso:

1. **Ámbito de aplicación.** Comprueba el artículo 2 para el sistema tal como lo vas a introducir en el mercado o poner en servicio, no para el trabajo de desarrollo. Si el Reglamento no se aplica, no actives el paquete. Si el sistema es libre y de código abierto, haz los pasos 2 a 4 y comprueba el artículo 50 antes de decidir que queda fuera. Sólo queda fuera si no es de alto riesgo y no le afectan ni el artículo 5 ni el 50. Clasifica el sistema aunque las reglas de su clase todavía no se apliquen: el artículo 113 da las fechas.
2. **Prácticas prohibidas.** Comprueba el artículo 5. Si prohíbe el sistema, detente. No actives el paquete ni propongas una clase: ninguna clase hace lícito el sistema. Si el producto es de la sección B y parece que el artículo 5 prohíbe el sistema, pregunta a una persona experta. Escribe cómo lo has comprobado en `froga/ai-act:prohibited_practices_check`.
3. **Producto.** Comprueba si el artículo 6, apartado 1, hace el sistema de alto riesgo por un acto legislativo de la Unión del anexo I, que es un reglamento o una directiva. Anota si ese acto está en la sección A o en la B, en la versión del anexo I vigente el día en que clasificas. Escríbelo en `froga/ai-act:product_law`.
4. **Uso.** Comprueba si el uso figura en el anexo III, y escríbelo en `froga/ai-act:annex_iii_use`. Si figura, comprueba si se aplica la excepción del artículo 6, apartado 3, y escribe la condición que cumple el sistema en `froga/ai-act:exception_condition`. Esa excepción nunca se aplica si el sistema elabora perfiles, es decir, si usa datos personales de forma automática para evaluar o predecir algo de una persona, como su rendimiento en el trabajo, su situación económica, su salud, sus intereses o su comportamiento. Si el sistema tiene varios usos, comprueba cada uno: basta un uso de la lista sin la excepción para que sea de alto riesgo.
5. **Transparencia.** Di en `froga/ai-act:interacts_with_people` y en `froga/ai-act:generates_synthetic_content` si el sistema hace esas cosas.
6. **Clase.** Elige la clase que corresponde a las respuestas de los pasos 3 y 4, y escribe por qué en `froga/ai-act:reasoning`. La excepción del artículo 6, apartado 3, nunca quita el alto riesgo que viene del producto.

Ninguna clase cubre un sistema que es de alto riesgo por un acto legislativo de la sección B si además lo es por uno de la sección A, o si su uso figura en el anexo III. Tampoco cabe en una sola clase un producto con varios sistemas de IA de clases distintas. En los dos casos, pide consejo experto, y no propongas ninguna clase hasta tenerlo.

Los textos de las clases nombran dos obligaciones que afectan a muchos sistemas, sea cual sea su clase:

- **Formación en IA, en el artículo 4.** El proveedor, y quien use el sistema para algo más que fines privados, tienen que tomar medidas para ayudar a su personal a aprender lo que necesita saber sobre la IA. Eso incluye a otras personas que lo manejen en su nombre. La ley la llama «alfabetización en materia de IA».
- **Transparencia, en el artículo 50.** En algunos casos hay que avisar a las personas de que tratan con una IA, de que una IA ha hecho o modificado el contenido, o de que un sistema reconoce sus emociones o las clasifica por sus datos biométricos.

### Si una ley cambia de sección

Una ley puede pasar de la sección A a la sección B del anexo I. Entonces cambia la clase de sus productos. Por ejemplo, las leyes de productos sanitarios, los Reglamentos (UE) 2017/745 y 2017/746, están en la sección A. En diciembre de 2025 la Comisión Europea propuso pasarlas a la sección B, en [COM(2025) 1023](https://eur-lex.europa.eu/legal-content/ES/TXT/?uri=CELEX:52025PC1023). A finales de diciembre de 2026 la propuesta no estaba adoptada. Mientras un cambio así no se aplique, usa la sección A.

Cuando se aplique:

1. Busca en el expediente las clasificaciones que nombran esa ley en `froga/ai-act:product_law`.
2. Sigue otra vez [los pasos para elegir una clase](#elige-una-clase-del-reglamento-de-ia), con la versión nueva del anexo I.
3. Propón la clasificación nueva. Escribe en `froga/ai-act:reasoning` qué acto legislativo cambió la ley de sección y desde cuándo. La clasificación anterior queda en el expediente.

La clase de la sección B no lleva a ningún paquete. Pero `froga/ai-act-high-risk` sigue en `pending_activations`, con el acto nuevo en `withheld_acts`, porque esta versión de froga no puede comprobar la aprobación atestada que hace falta para quitarlo. No lo descartes.

### Corrige una clase

Para corregir una clase, propón otra clasificación de la misma legislación. La vigente es la última que se fusiona, y las dos quedan en el expediente. Si cambias la descripción del producto, comprueba que la clase sigue siendo correcta: froga no te avisa. Si la descripción nueva ya no tiene el hecho que hace aplicable la legislación, froga rechaza otra clasificación de esa legislación. La última sigue vigente hasta que desactivas el paquete de la legislación.

Si la legislación es de producto regulado, una clase nueva no saca ningún paquete de la lista. froga enseña el acto nuevo en `withheld_acts` de cada paquete pendiente al que llevaba la clase anterior y no lleva la nueva, porque el cambio necesita una aprobación atestada.

## Descarta una activación pendiente

Si una clase lleva a un paquete que tu producto no necesita, alguien puede descartarlo y decir por qué.

1. Comprueba que el paquete está en `pending_activations`, en `froga status`.
2. Comprueba que las letras dicen quién propone y quién aprueba `froga/base:activation_dismissal`. Si no lo dicen, valen las de `froga/base:package_activation`.
3. Propón el acto, con el motivo:

   ```json
   {
     "type": "froga/base:activation_dismissal",
     "package": "example/guide",
     "reason": "El producto no tiene ninguna parte de las que trata esta guía."
   }
   ```

4. Cuando esté fusionado y tenga su registro de fusión, mira `dismissals`, en `froga status`. Si `approved` es `true`, el paquete ya no está en la lista. Si es `false`, el paquete viene de una legislación de producto regulado y sigue en la lista. El acto y su motivo quedan en el expediente.

Una clasificación posterior que lleve al paquete lo devuelve a la lista. Para activar un paquete descartado, propón su activación.

## Desactiva un paquete

Propón otra vez su activación, con `active` en `false` y la versión que está activa:

```json
{
  "type": "froga/base:package_activation",
  "package": "example/guide",
  "version": "1.0.0",
  "active": false
}
```

Desactiva antes los paquetes que se apoyan en él. froga conserva los actos que usaron el paquete, y no acepta ninguno nuevo de sus tipos. Si el paquete viene de una legislación de producto regulado, vuelve a `pending_activations`. Ocurre lo mismo si una clase vigente lleva a él y nadie lo ha descartado después.

No borres la activación del repositorio: froga deja entonces de admitir el expediente.

## Cambia una descripción

Vuelve a proponer una descripción completa. `froga status` enseña la última aprobada, y el historial conserva las anteriores.

## GitHub no responde como se espera

Con `forge_refused`, mira `http_status`. Si la respuesta incluye `branch`, busca en GitHub esa rama y su petición. Si no hay petición, borra la rama antes de repetir.

- 301 indica que el repositorio tiene otro nombre. [Dalo](#el-repositorio-ha-cambiado-de-nombre).
- Con `act_file_not_read`, comprueba la ruta del fichero. Con `act_file_not_valid`, comprueba que es JSON.
- Con `forge_answer_not_valid`, a la respuesta le falta algo. También ocurre si una carpeta del expediente tiene 1.000 ficheros o más, porque GitHub corta la lista.
- `configuration_not_read`, `history_altered`, `history_not_read` y `history_incomplete` se explican en [froga status](../status/how-to.md), y `engine_version_mismatch` en [el cambio de versión](#cambia-la-versión-del-motor).

Los demás motivos son los de [froga init](../init/how-to.md).

---

[Describir el producto](tutorial.md) · [Referencia de froga propose](reference.md) · [Por qué se describe primero el producto](explanation.md) · [English](../../en/propose/how-to.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
