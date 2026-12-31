# Clasifica el producto y firma la clase

En este tutorial vas a dejar escrito qué clase tiene el quiosco del museo según el Reglamento de IA, la ley europea sobre inteligencia artificial. `Luis` propone la clase. `Ana` la lee, la firma con su propia clave y la fusiona. Al final, el expediente dice qué clase tiene el producto, por qué, y que la clave de `Ana` firmó justo eso.

**La clase de esta página es sólo un ejemplo.** No es asesoramiento legal, y tu producto puede tener otra. froga guarda la clase que decide el equipo, y no comprueba si es la correcta.

Parte del repositorio del [tutorial anterior](../propose/tutorial.md), cuando `froga status` dice `recorded`. Hacen falta dos terminales, cada una con su copia del repositorio y con el token de una persona en `GITHUB_TOKEN`: una de `Luis` y otra de `Ana`. No uses el token de otra persona.

Después de cada propuesta, `Ana` la fusiona con **Create a merge commit**. Esperad al registro de fusión, y ejecutad los dos `git pull` en la rama principal antes del paso siguiente.

## 1. Luis reparte las letras de la clasificación

Clasificar es un tipo de acto que aún no tiene letras: nadie puede proponerlo ni aprobarlo. Guarda este fichero como `act.json`, fuera del repositorio. Lleva todas las letras, porque sustituye a las anteriores. Cambia los nombres por vuestras cuentas de GitHub.

```json
{
  "type": "froga/base:raci_assignment",
  "raci": {
    "froga/base:raci_assignment": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:package_activation": { "R": ["luis-gh"], "A": ["ana-gh"] },
    "froga/base:product_description": { "R": ["luis-gh"], "A": ["ana-gh"], "C": ["ana-gh"] },
    "froga/ai-act:classification": { "R": ["luis-gh"], "A": ["ana-gh"] }
  }
}
```

Propón el cambio:

```sh
froga propose act.json
```

## 2. Ana da de alta su clave

Sigue los pasos de [Da de alta tu clave](../propose/how-to.md#da-de-alta-tu-clave), con tu cuenta y tu token. En el ejemplo, `Ana` tiene la propiedad de la organización, así que su primera clave no necesita la firma de nadie más.

## 3. Comprobad que el Reglamento se aplica

Hacedlo antes de activar el paquete del Reglamento, porque esta versión de froga no puede quitarlo del todo después. Leed los dos primeros pasos de [Elige una clase](../propose/how-to.md#elige-una-clase-del-reglamento-de-ia):

- **Ámbito de aplicación.** Si el Reglamento no se aplica al producto, no sigáis.
- **Prácticas prohibidas.** Si el artículo 5 prohíbe el sistema, no sigáis. Ninguna clase lo hace lícito.

## 4. Luis escribe la clase

Guarda este fichero como `class.json`, fuera del repositorio. Dice la clase, cómo se han comprobado las prácticas prohibidas, si el sistema trata con personas o genera contenido, y por qué se ha elegido esa clase:

```json
{
  "type": "froga/ai-act:classification",
  "regulatory_class": "froga/ai-act:not_high_risk",
  "froga/ai-act:prohibited_practices_check": "We read each point of Article 5. The kiosk does none of those things.",
  "froga/ai-act:interacts_with_people": true,
  "froga/ai-act:generates_synthetic_content": false,
  "froga/ai-act:reasoning": "The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use."
}
```

Propónla ya, antes de activar el paquete, para ver qué pasa cuando falta un paso:

```console
$ froga propose class.json
{"format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"rejection":{"code":"act_type_not_active","missing":[],"needs":[{"act":null,"lacks":"approval","package":"froga/ai-act","type":"froga/base:package_activation"}],"type":"froga/ai-act:classification"},"state":"rejected"}
```

`needs` nombra lo que falta: la activación aprobada del paquete `froga/ai-act`. froga no ha escrito nada en GitHub. Si alguien abriera la petición a mano, `froga approve` tampoco la firmaría, por el mismo motivo.

## 5. Luis activa el paquete

Cambia el contenido de `act.json`:

```json
{
  "type": "froga/base:package_activation",
  "package": "froga/ai-act",
  "version": "0.1.0-dev"
}
```

```console
$ froga propose act.json
{"act":"019b5e10-5d38-7001-8af3-1c62d97e04b5","branch":"froga/act/019b5e10-5d38-7001-8af3-1c62d97e04b5","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/17","revision":"26f1b0fbf37adc788ed8090a7568caded44c261b","state":"proposed"}
```

`Ana` fusiona la petición. Esperad a su registro de fusión y ejecutad `git pull`.

## 6. Luis propone la clase

```console
$ froga propose class.json
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","branch":"froga/act/019b5e47-2c10-7001-b3a9-61f0d84e72c5","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/19","revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","state":"proposed"}
```

## 7. Ana lee la clase y la firma

Abre la petición de fusión en GitHub. En **Commits**, abre el último y lee el fichero del acto. Su dirección acaba con el nombre completo del commit, que tiene 40 signos. Cópialo: esa es la revisión que vas a firmar. Si no estás de acuerdo con la clase, no la firmes y cierra la petición.

En tu copia de la rama principal, escribe esa revisión y la ruta de tu clave privada:

```console
$ froga approve 46d05f0fdab4e83d7c7464af0bb54642cec39713 --key ~/.ssh/id_ed25519
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","approved_revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","branch":"froga/act/019b5e47-2c10-7001-b3a9-61f0d84e72c5","content":{"engine_version":"0.5.0-alpha.4","form_version":"1.0","froga/ai-act:generates_synthetic_content":false,"froga/ai-act:interacts_with_people":true,"froga/ai-act:prohibited_practices_check":"We read each point of Article 5. The kiosk does none of those things.","froga/ai-act:reasoning":"The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use.","regulatory_class":"froga/ai-act:not_high_risk","type":"froga/ai-act:classification"},"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","protocol_version":2,"proves":"possession","pull_request":"https://github.com/acme/kiosk/pull/19","revision":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","state":"signed"}
```

Si tu clave tiene contraseña, OpenSSH te la pide. froga no la ve. `content` enseña lo que has firmado. Comprueba que es lo que leíste. froga ha añadido un commit vacío a la rama del acto: `revision`, con tu firma. No ha fusionado nada.

Si alguien cambia la propuesta mientras la lees, froga dice `revision_not_proposed` y no firma nada. Lee la revisión nueva.

## 8. Ana fusiona la clase

Abre la dirección de `pull_request`. Comprueba que el último commit es el de `revision`, y fusiona con **Create a merge commit**. Tu firma tiene que ser el último commit. Si hay otro después, firma otra vez. GitHub lo enseña como **Unverified**. Es lo esperado, y [la explicación](explanation.md#por-qué-github-dice-unverified) dice por qué.

## 9. Mirad la clase firmada

Esperad al registro de fusión, y ejecutad `git pull` y `froga status`. La respuesta contiene esto, entre otras cosas:

```json
{
  "approvals": [
    {
      "account": {
        "id": 11,
        "login": "ana-gh"
      },
      "act": "019b5e47-2c10-7001-b3a9-61f0d84e72c5",
      "attested": false,
      "merged_head": "cb4efe99d7267747e13ac13d126f71d8bc4bbce4",
      "opened_by": {
        "id": 12,
        "login": "luis-gh",
        "person": "019b5c1e-7a40-7003-b126-90fae3d8472c"
      },
      "person": "019b5c1e-7a40-7002-8e51-c4d7903ab2f8",
      "personal_signature": {
        "fingerprint": "SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY",
        "proves": "possession",
        "state": "signed"
      },
      "request": "19",
      "self_approved": false
    }
  ],
  "classifications": [
    {
      "act": "019b5e47-2c10-7001-b3a9-61f0d84e72c5",
      "package": "froga/ai-act",
      "regulated_product_legislation": true,
      "regulatory_class": "froga/ai-act:not_high_risk"
    }
  ]
}
```

- **`classifications`** da la clase vigente y el acto que la aprobó.
- **`personal_signature`** dice que la clave con esa huella firmó la aprobación.
- **`attested`** es falso: ningún servicio aparte ha comprobado quién aprobó. Esta versión todavía no puede hacerlo. [Lee qué prueba cada cosa](explanation.md).

Que un sistema no sea de alto riesgo no quiere decir que no tenga obligaciones. Por ejemplo, este quiosco trata con personas, y el artículo 50 puede pedir que se les avise. froga todavía no enumera esas obligaciones.

En [el tutorial siguiente](../verify/tutorial.md), alguien de fuera comprueba la firma sin pedirle nada a GitHub.

---

[Corregir o repetir una aprobación](how-to.md) · [Referencia de froga approve](reference.md) · [Qué prueba tu firma](explanation.md) · [English](../../en/approve/tutorial.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
