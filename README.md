<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Venturalitica/froga/v0.5.0-alpha.4/.github/assets/froga-logo-white.svg">
    <img src="https://raw.githubusercontent.com/Venturalitica/froga/v0.5.0-alpha.4/.github/assets/froga-logo.svg" alt="froga" width="320">
  </picture>
</p>

<p align="center"><strong>Pruebas, no promesas.</strong></p>

<p align="center">
  <a href="https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/LICENSE"><img src="https://img.shields.io/badge/licencia-EUPL--1.2-1f6feb" alt="Licencia EUPL-1.2"></a>
</p>

[Castellano](#qué-es-froga) · [English](#what-is-froga) · [Hoja de ruta · Roadmap](https://github.com/Venturalitica/froga/issues/1)

## Qué es froga

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

Está diseñada para guiar al equipo desde la identificación de los riesgos hasta la aprobación de cada versión. En cada paso, froga indica qué requisitos se aplican, qué pruebas faltan y quién debe decidir. Si falta una prueba o una aprobación obligatoria, impide avanzar.

El objetivo es que las personas responsables firmen sus decisiones en Git y que el expediente de cada versión las vincule con los riesgos, los requisitos y las pruebas. Quien lo reciba podrá comprobarlo sin instalar froga.

### Qué puedes probar hoy

Puedes instalar la alfa `0.5.0a4` con uv en Linux x86-64, con glibc 2.28 o posterior y Python 3.11 o posterior.

```sh
uv tool install froga==0.5.0a4
froga status
```

Con esta alfa y un repositorio en GitHub puedes hacer siete cosas:

1. [Decir quién responde de cada decisión](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/init/tutorial.md), con `froga init`.
2. [Dejar constancia de quién aprobó](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/record/tutorial.md), con `froga record` en la integración continua.
3. [Describir el producto y proponerlo](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/propose/tutorial.md), con `froga propose`: para qué sirve, qué usos indebidos esperas y si contiene IA.
4. [Clasificar el producto según el Reglamento de IA](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/approve/tutorial.md), con `froga propose`. froga comprueba que la clase existe, no que sea la correcta.
5. [Firmar una aprobación con tu propia clave](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/approve/tutorial.md), con `froga approve`.
6. [Comprobar quién firmó](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/verify/tutorial.md), con `froga verify`, en otro equipo y sin cuenta en GitHub.
7. Consultar el expediente, con `froga status`.

Una aprobación cuenta cuando se fusiona en GitHub, con firma o sin ella, y froga la muestra como no atestada. Esta alfa todavía no trata riesgos, requisitos ni pruebas, y no dice si un producto es conforme.

[Comprobar los archivos antes de instalar](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/tutorial.md) · [Retirar froga](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/how-to.md) · [Referencia](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/reference.md) · [Qué es froga y cómo se aprueba una versión](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/explanation.md) · [Próximos pasos](https://github.com/Venturalitica/froga/issues/1#castellano)

## What is froga?

froga is a quality assurance tool for teams developing regulated products that use high-risk artificial intelligence.

It is designed to guide teams from identifying risks to approving each release. At each step, froga shows which requirements apply, which tests are missing and who needs to decide. It blocks the next step if a required test or approval is missing.

The aim is for the people responsible to sign their decisions in Git, and for the dossier of each release to link them to risks, requirements and tests. Anyone who receives the dossier will be able to verify it without installing froga.

### What you can try today

You can install alpha `0.5.0a4` with uv on Linux x86-64, with glibc 2.28 or later and Python 3.11 or later.

```sh
uv tool install froga==0.5.0a4
froga status
```

With this alpha and a repository on GitHub you can do seven things:

1. [Say who answers for each decision](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/init/tutorial.md), with `froga init`.
2. [Record who approved](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/record/tutorial.md), with `froga record` in continuous integration.
3. [Describe the product and propose it](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/propose/tutorial.md), with `froga propose`: what it is for, which misuses you expect and whether it contains AI.
4. [Classify the product under the AI Act](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/approve/tutorial.md), with `froga propose`. froga checks that the class exists, not that it is the right one.
5. [Sign an approval with your own key](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/approve/tutorial.md), with `froga approve`.
6. [Check who signed](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/verify/tutorial.md), with `froga verify`, on another machine and with no GitHub account.
7. Read the dossier, with `froga status`.

An approval counts when it is merged on GitHub, signed or not, and froga shows it as not attested. This alpha does not cover risks, requirements or tests yet, and does not say whether a product conforms.

[Check the files before installing](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/tutorial.md) · [Remove froga](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/how-to.md) · [Reference](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/reference.md) · [What froga is and how a release is approved](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/explanation.md) · [Next steps](https://github.com/Venturalitica/froga/issues/1#english)

## Compilar y probar · Build and try

Linux x86-64 · Rust 1.95.0 · Python 3.11+ · C compiler · OpenSSH 8.9+ · OpenSSL · Git · jsonschema 4.x (tests)

La primera orden compila y prueba con una firma temporal. Para conservar el ejecutable, usa un archivo con la firma de cada paquete de `packages/`, una detrás de otra y en el orden de los nombres de archivo, y el archivo de firmantes de confianza que recibiste por separado.

The first command builds and tests with a temporary signature. To keep the executable, use one file with the signature of each package in `packages/`, one after another in the order of the file names, and an independently trusted allowed signers file.

```sh
python3 -I tests/product.py -v
python3 -I build.py --signature "$SIGNATURE" --signers "$SIGNERS"
./froga status
```

[Formato y firma](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/reference.md) · [Format and signature](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/reference.md) · [JSON Schema](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/schemas/status-1.2.json)

[Primeros pasos](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/es/status/tutorial.md) · [Get started](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/docs/en/status/tutorial.md) · [EUPL-1.2](https://github.com/Venturalitica/froga/blob/v0.5.0-alpha.4/LICENSE)
