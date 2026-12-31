# Comprobar quién firmó una aprobación

En este tutorial haces de alguien de fuera, por ejemplo de quien audita el producto. Vas a comprobar, en tu propio equipo, que `Ana` firmó la clase del quiosco del [tutorial anterior](../approve/tutorial.md). No necesitas cuenta en GitHub, ni token, ni clave privada, ni red. Sobre la firma, no tienes que fiarte de quien te da el expediente. Las cuentas de GitHub y quién abrió la petición son sólo lo que dice el expediente.

En esta página aparecen estas palabras:

- **Expediente**: los ficheros donde froga guarda las decisiones sobre un producto, dentro de un repositorio de git.
- **Acto**: una de esas decisiones, por ejemplo la clase del producto según una ley.
- **Fusión**: el paso en GitHub que acepta un acto. El **registro de fusión** es el fichero que dice quién lo hizo.
- **Commit**: un cambio guardado en la historia del repositorio. Su nombre sale de lo que contiene.

Pide tres cosas a la organización:

- **Una copia completa del repositorio**, con su historia. No basta con una copia de los ficheros.
- **La identidad del acto** que quieres comprobar. `froga status` los enumera todos en `approvals`.
- **La huella de la clave** de la persona que tenía que aprobar. Pídela por otra vía: en una carta firmada, en una reunión o llamando a un número que ya tenías. [Lee por qué](explanation.md#por-qué-la-huella-tiene-que-venir-de-fuera).

También necesitas `git`, y froga en la versión que dice `.froga/engine.json`. [Instálalo](../status/tutorial.md) desde su dirección pública, y no desde la copia que estás comprobando.

## 1. Entra en la copia

Haz siempre la copia con `git clone`. Si tienes la dirección del repositorio, clónala. Si te dieron un fichero hecho con `git bundle`, clona ese fichero:

```sh
git clone kiosk.bundle kiosk
cd kiosk
```

No uses una carpeta que te llegue hecha, por ejemplo en un ZIP. Puede traer ajustes de git que ponen en marcha programas en tu equipo. `git clone` no copia esos ajustes. Pide la dirección o un fichero de `git bundle`.

## 2. Comprueba la firma

Escribe la identidad del acto y la huella que recibiste:

```console
$ froga verify 019b5e47-2c10-7001-b3a9-61f0d84e72c5 --fingerprint SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY
{"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","approval":{"account":{"id":11,"login":"ana-gh"},"act":"019b5e47-2c10-7001-b3a9-61f0d84e72c5","attested":false,"merged_head":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","opened_by":{"id":12,"login":"luis-gh","person":"019b5c1e-7a40-7003-b126-90fae3d8472c"},"person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8","personal_signature":{"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","proves":"possession","state":"signed"},"request":"19","self_approved":false},"approved_revision":"46d05f0fdab4e83d7c7464af0bb54642cec39713","content":{"engine_version":"0.5.0-alpha.4","form_version":"1.0","froga/ai-act:generates_synthetic_content":false,"froga/ai-act:interacts_with_people":true,"froga/ai-act:prohibited_practices_check":"We read each point of Article 5. The kiosk does none of those things.","froga/ai-act:reasoning":"The Regulation applies: the museum offers the kiosk to its visitors. The kiosk only shows the way. No law of Annex I asks an external body to assess it, and nobody's safety depends on it: the museum has its own emergency signs. Annex III does not list this use.","regulatory_class":"froga/ai-act:not_high_risk","type":"froga/ai-act:classification"},"fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","format_version":"1.2","packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.3.0-dev"},{"id":"froga/ai-act","requires":[],"version":"0.1.0-dev"},{"id":"froga/guidance","requires":[],"version":"0.1.0-dev"}],"protocol_version":2,"revision":"cb4efe99d7267747e13ac13d126f71d8bc4bbce4","signer":{"account":{"id":11,"login":"ana-gh"},"act":"019b5da1-88f2-7001-b0d6-43a97be5120c","fingerprint":"SHA256:MZrdZkXMY9wtvgjIcpsgXHwFbNhx90Fp7GrJMWI8quY","person":"019b5c1e-7a40-7002-8e51-c4d7903ab2f8"},"state":"verified"}
```

`verified` dice que la clave con esa huella firmó esta aprobación, y que nadie ha cambiado el acto desde entonces. froga no cambia nada en la copia.

## 3. Lee qué se aprobó

- **`content`** es lo que dice el acto: aquí, la clase y sus razones. Léelo: es lo que firmó esa persona. froga no dice si la clase es la correcta.
- **`revision`** es el commit con la firma. **`approved_revision`** es el anterior, con los mismos ficheros.
- **`signer`** es la persona que tiene esa clave en el expediente, y la cuenta de la que vino la clave.
- **`approval`** separa tres cosas: la firma en `personal_signature`, la cuenta que fusionó en `account` y el sello en `attested`. En esta versión, `attested` siempre es falso.

## 4. Mira cómo falla

Cambia un carácter de la huella y repite. froga responde `rejected`, con el código `fingerprint_does_not_match`. Es la misma respuesta que tendrías si alguien hubiera escrito el expediente entero otra vez con una clave suya.

---

[Resolver una comprobación que falla](how-to.md) · [Referencia de froga verify](reference.md) · [Qué prueba la comprobación](explanation.md) · [English](../../en/verify/tutorial.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
