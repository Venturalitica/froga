# Describe el producto y proponlo

En este tutorial vas a decir para qué sirve un producto y qué usos indebidos esperas. froga comprueba que no falta nada y abre la petición de fusión que otra persona revisará. El producto del ejemplo es un quiosco que orienta a quien visita un museo.

Parte del repositorio del [tutorial anterior](../record/tutorial.md), cuando `froga status` dice `recorded`. También necesitas un token como el del [primer acto](../init/tutorial.md), en `GITHUB_TOKEN`. Su cuenta tiene que ser de una persona con la `R`: `Luis` en el ejemplo. Esta versión funciona con GitHub, y no con otras forjas. Esa cuenta necesita permiso de escritura en el repositorio.

Si el repositorio es de una organización de GitHub, `Luis` tiene que ser miembro, y puede que la organización tenga que aprobar el token. Si es de la cuenta personal de otra persona, GitHub no acepta un token de permisos detallados: crea uno clásico con el permiso `repo`.

## 1. Propón activar el paquete de orientación de froga

El paquete de orientación de froga dice qué lleva una buena descripción. Guarda este fichero como `act.json` fuera del repositorio, o no lo incluyas en ningún commit:

```json
{
  "type": "froga/base:package_activation",
  "package": "froga/guidance",
  "version": "0.1.0-dev"
}
```

Ejecuta la orden en la rama principal actualizada:

```console
$ froga propose act.json
{"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","branch":"froga/act/019b5c8a-1f20-7001-a46c-7d1e90b3f258","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/9","revision":"b2","state":"proposed"}
```

Si has guardado el fichero fuera del repositorio, escribe su ruta en lugar de `act.json`.

Pide a la persona con la `A`, `Ana` en el ejemplo, que abra la dirección de `pull_request` y la fusione con **Create a merge commit**. El flujo añade el registro de fusión en unos minutos. Después actualiza tu copia con `git pull`.

## 2. Describe el producto

Cambia el contenido de `act.json` por la descripción:

```json
{
  "type": "froga/base:product_description",
  "froga/base:contains_ai_system": true,
  "froga/guidance:intended_purpose": "Show visitors the way in a museum.",
  "froga/guidance:foreseeable_misuses": [
    {
      "id": "emergency_exit",
      "text": "A visitor follows it to leave the building in an emergency."
    },
    {
      "id": "step_free_route",
      "text": "Somebody trusts it to find a route without steps."
    }
  ]
}
```

Da a cada uso indebido un nombre corto en `id`. Los riesgos que escribas más adelante podrán señalarlo.

## 3. Propón la descripción

```console
$ froga propose act.json
{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","branch":"froga/act/019b5d02-6b80-7001-8c97-2ea4f05d613b","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"pull_request":"https://github.com/acme/kiosk/pull/11","revision":"d2","state":"proposed"}
```

Si falta algo, froga dice `rejected`, nombra cada campo y no escribe nada en GitHub.

`revision` es el commit que lleva tu descripción. Abre la dirección de `pull_request`: su texto enseña lo que has escrito. La ha abierto tu cuenta.

## 4. Mira la descripción aprobada

Pide a la persona con la `A` que la fusione de la misma forma, espera al registro de fusión y ejecuta `git pull`. Después:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"7","self_approved":false},{"account":{"id":11,"login":"ana-gh"},"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","attested":false,"merged_head":"b2","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"9","self_approved":false},{"account":{"id":11,"login":"ana-gh"},"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","attested":false,"merged_head":"d2","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"state":"unsigned"},"request":"11","self_approved":false}],"attestation_required":[{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","type":"froga/base:product_description"}],"awaiting":[],"control_plane":false,"format_version":"1.2","keys":[],"missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"product_description":{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","facts":[{"id":"froga/base:contains_ai_system","state":"gathered","value":true},{"id":"froga/guidance:intended_purpose","state":"gathered","value":"Show visitors the way in a museum."},{"id":"froga/guidance:foreseeable_misuses","state":"gathered","value":[{"id":"emergency_exit","text":"A visitor follows it to leave the building in an emergency."},{"id":"step_free_route","text":"Somebody trusts it to find a route without steps."}]},{"id":"froga/guidance:intended_input","state":"not_gathered"},{"id":"froga/guidance:intended_user","state":"not_gathered"},{"id":"froga/guidance:population","state":"not_gathered"}]},"protocol_version":2,"signatures":[],"state":"recorded","system":"kiosk"}
```

`product_description` da la descripción aprobada. `not_gathered` marca los datos que nadie ha dado: la entrada, el usuario y la población son opcionales. `attestation_required` dice que la aprobación de esta descripción no está atestada. Esta versión todavía no puede atestarla, y nada te impide seguir. En [el tutorial siguiente](../approve/tutorial.md) vas a clasificar el producto y a firmar la clase.

---

[Corregir o repetir una propuesta](how-to.md) · [Referencia de froga propose](reference.md) · [Por qué se describe primero el producto](explanation.md) · [English](../../en/propose/tutorial.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429 · C-17 · C-72 · C-1461 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-518 · C-527 · C-529 · C-530 · C-665 · C-678 · C-1477 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476
