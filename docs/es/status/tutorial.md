# Instala froga y consulta un directorio vacío

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

En este tutorial vas a comprobar los archivos de la alfa, instalarla y ver qué falta para configurar un proyecto. No necesitas compilar Rust. Puedes leer [cómo se aprueba una versión](explanation.md) para entender dónde encaja esta primera consulta.

## 1. Prepara los archivos

Necesitas Linux x86-64 con glibc 2.28 o posterior, Python 3.11 o posterior, uv, Bash, unzip y sha256sum. Descarga el wheel de [PyPI](https://pypi.org/project/froga/0.5.0a2/#files). Descarga el ZIP de validación y SHA256SUMS de la [versión en GitHub](https://github.com/Venturalitica/froga/releases/tag/v0.5.0-alpha.2). Guarda los tres archivos en una carpeta nueva. Las huellas detectan cambios, pero por sí solas no identifican al autor.

## 2. Comprueba e instala

Abre una terminal en esa carpeta y ejecuta el bloque completo en Bash. Si una comprobación falla, detente. Conserva la misma sesión para los siguientes pasos.

```sh
set -eu
sha256sum --check SHA256SUMS
unzip -q froga-0.5.0a2-validation.zip
bundle="$PWD/validation"
wheel="$PWD/froga-0.5.0a2-py3-none-manylinux_2_28_x86_64.whl"
python3 -I "$bundle/validate.py" --wheel "$wheel"
export UV_TOOL_DIR="$(mktemp -d)"
export UV_TOOL_BIN_DIR="$UV_TOOL_DIR/bin"
export PATH="$UV_TOOL_BIN_DIR:$PATH"
uv --offline --no-cache tool install --no-index "$wheel"
python3 -I "$bundle/validate.py" --binary "$UV_TOOL_BIN_DIR/froga"
cd "$(mktemp -d)"
```

## 3. Consulta el estado

```console
$ froga status
{"format_version":"1.0","protocol_version":0,"state":"unconfigured","packages":[{"id":"froga/base","version":"0.1.0-dev","requires":["acts","signatures","raci"]}],"missing":["froga.yaml","initial_raci"]}
```

Busca `froga/base` en la lista de paquetes. Ya está disponible sin activar nada. El campo `missing` indica que faltan la configuración y una primera asignación de responsabilidades. Ejecuta `ls -a` para comprobar que la consulta no creó ningún fichero.

La salida 0 indica que la consulta se completó. El proyecto aún necesita configuración. [Retira la instalación temporal](how-to.md) cuando termines.

---

[Retirar froga](how-to.md) · [Referencia de la orden](reference.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/tutorial.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
