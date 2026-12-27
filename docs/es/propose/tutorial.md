# Describe el producto y proponlo

En este tutorial vas a decir para qué sirve un producto y qué usos indebidos esperas. froga comprueba que no falta nada y abre la petición de fusión que otra persona revisará. El producto del ejemplo es un quiosco que orienta a quien visita un museo.

Parte del repositorio del [tutorial anterior](../record/tutorial.md), cuando `froga status` dice `recorded`. También necesitas un token como el del [primer acto](../init/tutorial.md), en `GITHUB_TOKEN`. Esta vez su cuenta tiene que ser de una persona con la `R`: `Luis` en el ejemplo. Esta versión funciona con GitHub, y no con otras forjas. Esa cuenta necesita permiso de escritura en el repositorio.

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
{"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","branch":"froga/act/019b5c8a-1f20-7001-a46c-7d1e90b3f258","format_version":"1.1","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"}],"protocol_version":1,"pull_request":"https://github.com/acme/kiosk/pull/9","revision":"b2","state":"proposed"}
```

Si has guardado el fichero fuera del repositorio, escribe su ruta en lugar de `act.json`.

Pide a la persona con la `A`, `Ana` en el ejemplo, que abra la dirección de `pull_request` y la fusione. El flujo añade el registro de fusión en unos minutos. Después actualiza tu copia con `git pull`.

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
{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","branch":"froga/act/019b5d02-6b80-7001-8c97-2ea4f05d613b","format_version":"1.1","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":1,"pull_request":"https://github.com/acme/kiosk/pull/11","revision":"d2","state":"proposed"}
```

Si falta algo, froga dice `rejected`, nombra cada campo y no escribe nada en GitHub.

`revision` es el commit que lleva tu descripción. Abre la dirección de `pull_request`: su texto enseña lo que has escrito. La ha abierto tu cuenta.

## 4. Mira la descripción aprobada

Pide a la persona con la `A` que la fusione, espera al registro de fusión y ejecuta `git pull`. Después:

```console
$ froga status
{"approvals":[{"account":{"id":11,"login":"ana-gh"},"act":"019b5c1e-7a40-7001-9d3b-5f0c2a7e4b16","attested":false,"merged_head":"f7","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"7"},{"account":{"id":11,"login":"ana-gh"},"act":"019b5c8a-1f20-7001-a46c-7d1e90b3f258","attested":false,"merged_head":"b2","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"9"},{"account":{"id":11,"login":"ana-gh"},"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","attested":false,"merged_head":"d2","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","request":"11"}],"awaiting":[],"control_plane":false,"format_version":"1.1","missing":[],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"product_description":{"act":"019b5d02-6b80-7001-8c97-2ea4f05d613b","facts":[{"id":"froga/base:contains_ai_system","state":"gathered","value":true},{"id":"froga/guidance:intended_purpose","state":"gathered","value":"Show visitors the way in a museum."},{"id":"froga/guidance:foreseeable_misuses","state":"gathered","value":[{"id":"emergency_exit","text":"A visitor follows it to leave the building in an emergency."},{"id":"step_free_route","text":"Somebody trusts it to find a route without steps."}]},{"id":"froga/guidance:intended_input","state":"not_gathered"},{"id":"froga/guidance:intended_user","state":"not_gathered"},{"id":"froga/guidance:population","state":"not_gathered"}]},"protocol_version":1,"state":"recorded","system":"kiosk"}
```

`product_description` da la descripción aprobada. `not_gathered` marca los datos que nadie ha dado: la entrada, el usuario y la población son opcionales.

---

[Corregir o repetir una propuesta](how-to.md) · [Referencia de froga propose](reference.md) · [Por qué se describe primero el producto](explanation.md) · [English](../../en/propose/tutorial.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
