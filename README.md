<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/froga-logo-white.svg">
    <img src=".github/assets/froga-logo.svg" alt="froga" width="320">
  </picture>
</p>

<p align="center"><strong>Pruebas, no promesas.</strong></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-EUPL--1.2-1f6feb" alt="Licencia EUPL-1.2"></a>
</p>

[Castellano](#qué-es-froga) · [English](#what-is-froga) · [Hoja de ruta · Roadmap](https://github.com/Venturalitica/froga/issues/1)

## Qué es froga

froga es una herramienta de aseguramiento de la calidad en desarrollo para equipos que crean productos regulados, incluidos sistemas de IA de alto riesgo.

Imagina que tu equipo cambia el umbral que dispara una alerta. Seis meses después, alguien pregunta por qué elegisteis ese valor, quién lo aprobó y qué prueba pasó antes de publicar la versión. El objetivo de froga es que puedas seguir ese recorrido en Git, desde el riesgo hasta la prueba y la decisión firmada.

### Qué puedes probar hoy

Puedes compilar froga desde el código fuente. La alfa `0.5.0a1` se prueba con un wheel local para Linux x86-64. La instalación desde PyPI sigue pendiente. La validación de la herramienta no verifica el expediente de tu producto.

La primera consulta, `froga status`, muestra las reglas de partida y qué falta para configurar el directorio. Esta versión preliminar aún no lee expedientes existentes, verifica firmas ni emite un veredicto de conformidad.

[Instalar el wheel local](docs/es/status/tutorial.md) · [Retirar froga](docs/es/status/how-to.md) · [Referencia](docs/es/status/reference.md) · [Qué es un expediente](docs/es/status/explanation.md) · [Próximos pasos](https://github.com/Venturalitica/froga/issues/1#castellano)

## What is froga?

froga is a quality assurance tool under development for teams building regulated products, including high-risk AI systems.

Suppose your team changes the threshold that triggers an alert. Six months later, someone asks why you chose that value, who approved it and which test passed before release. The goal of froga is to let you follow that trail in Git, from the risk to the test and the signed decision.

### What you can try today

You can build froga from source. Alpha `0.5.0a1` is being tested with a local Linux x86-64 wheel. Installation from PyPI is pending. Validating the tool does not verify your product’s evidence record.

The first command, `froga status`, shows the starting rules and what is missing from an unconfigured directory. This preview cannot yet read existing records, verify signatures or issue a conformity verdict.

[Install the local wheel](docs/en/status/tutorial.md) · [Remove froga](docs/en/status/how-to.md) · [Reference](docs/en/status/reference.md) · [What is an evidence record?](docs/en/status/explanation.md) · [Next steps](https://github.com/Venturalitica/froga/issues/1#english)

## Compilar y probar · Build and try

Linux x86-64 · Rust 1.95.0 · Python 3.11+ · OpenSSH 8.8+ · Git · jsonschema 4.x (tests)

La primera orden compila y prueba con una firma temporal. Para conservar el ejecutable, usa una firma separada de [la definición base](packages/base.json) y el archivo de firmantes de confianza que recibiste por separado.

The first command builds and tests with a temporary signature. To keep the executable, use a detached signature of [the base definition](packages/base.json) and an independently trusted allowed signers file.

```sh
python3 -I tests/product.py -v
python3 -I build.py --signature "$SIGNATURE" --signers "$SIGNERS"
./froga status
```

[Formato y firma](docs/es/status/reference.md) · [Format and signature](docs/en/status/reference.md) · [JSON Schema](schemas/status-1.0.json)

[Primeros pasos](docs/es/status/tutorial.md) · [Get started](docs/en/status/tutorial.md) · [EUPL-1.2](LICENSE)
