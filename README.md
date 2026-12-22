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

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

Está diseñada para guiar al equipo desde la identificación de los riesgos hasta la aprobación de cada versión. En cada paso, froga indica qué requisitos se aplican, qué pruebas faltan y quién debe decidir. Si falta una prueba o una aprobación obligatoria, impide avanzar.

Las personas responsables firman sus decisiones en Git. El expediente de cada versión vincula esas decisiones con los riesgos, los requisitos y las pruebas. Quien lo recibe puede comprobarlo sin instalar froga.

### Qué puedes probar hoy

Puedes compilar froga desde el código fuente. La alfa `0.5.0a1` se prueba con un wheel local para Linux x86-64. La instalación desde PyPI sigue pendiente. La validación de la herramienta no verifica el expediente de tu producto.

La primera consulta, `froga status`, muestra las reglas de partida y qué falta para configurar el directorio. Esta versión preliminar aún no lee expedientes existentes, verifica firmas ni emite un veredicto de conformidad.

[Instalar el wheel local](docs/es/status/tutorial.md) · [Retirar froga](docs/es/status/how-to.md) · [Referencia](docs/es/status/reference.md) · [Qué es froga y cómo se aprueba una versión](docs/es/status/explanation.md) · [Próximos pasos](https://github.com/Venturalitica/froga/issues/1#castellano)

## What is froga?

froga is a quality assurance tool for teams developing regulated products that use high-risk artificial intelligence.

It is designed to guide teams from identifying risks to approving each release. At each step, froga shows which requirements apply, which tests are missing and who needs to decide. It blocks the next step if a required test or approval is missing.

The people responsible sign their decisions in Git. The evidence record for each release links those decisions to risks, requirements and tests. Anyone who receives the record can verify it without installing froga.

### What you can try today

You can build froga from source. Alpha `0.5.0a1` is being tested with a local Linux x86-64 wheel. Installation from PyPI is pending. Validating the tool does not verify your product’s evidence record.

The first command, `froga status`, shows the starting rules and what is missing from an unconfigured directory. This preview cannot yet read existing records, verify signatures or issue a conformity verdict.

[Install the local wheel](docs/en/status/tutorial.md) · [Remove froga](docs/en/status/how-to.md) · [Reference](docs/en/status/reference.md) · [What froga is and how a release is approved](docs/en/status/explanation.md) · [Next steps](https://github.com/Venturalitica/froga/issues/1#english)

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
