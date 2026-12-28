# Instala froga y consulta un directorio vacío

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

En este tutorial vas a comprobar los archivos de la alfa, instalarla y ver qué falta para configurar un proyecto. No necesitas compilar Rust. Puedes leer [cómo se aprueba una versión](explanation.md) para entender dónde encaja esta primera consulta.

## 1. Prepara los archivos

Necesitas Linux x86-64 con glibc 2.28 o posterior, Python 3.11 o posterior, uv, Bash, unzip, sha256sum y OpenSSL. Descarga el wheel de [PyPI](https://pypi.org/project/froga/0.5.0a3/#files). Descarga el ZIP de validación y SHA256SUMS de la [versión en GitHub](https://github.com/Venturalitica/froga/releases/tag/v0.5.0-alpha.3). Guarda los tres archivos en una carpeta nueva. Las huellas detectan cambios, pero por sí solas no identifican al autor.

## 2. Comprueba e instala

Abre una terminal en esa carpeta y ejecuta el bloque completo en Bash. Si una comprobación falla, detente. Conserva la misma sesión para los siguientes pasos.

```sh
set -eu
sha256sum --check SHA256SUMS
unzip -q froga-0.5.0a3-validation.zip
bundle="$PWD/validation"
wheel="$PWD/froga-0.5.0a3-py3-none-manylinux_2_28_x86_64.whl"
python3 -I "$bundle/validate.py" --wheel "$wheel"
export UV_TOOL_DIR="$(mktemp -d)"
export UV_TOOL_BIN_DIR="$(mktemp -d)"
export PATH="$UV_TOOL_BIN_DIR:$PATH"
uv --offline --no-cache tool install --no-index "$wheel"
python3 -I "$bundle/validate.py" --binary "$UV_TOOL_BIN_DIR/froga"
cd "$(mktemp -d)"
set +eu
```

## 3. Consulta el estado

```console
$ froga status
{"format_version":"1.1","missing":["froga.yaml","initial_raci"],"packages":[{"id":"froga/base","requires":["acts","signatures","raci"],"version":"0.2.0-dev"}],"protocol_version":1,"state":"unconfigured"}
```

Busca `froga/base` en la lista de paquetes. Ya está disponible sin activar nada. El campo `missing` indica que faltan la configuración y una primera asignación de responsabilidades. Ejecuta `ls -a` para comprobar que la consulta no creó ningún fichero.

La salida 0 indica que la consulta se completó. El proyecto aún necesita configuración. [Retira la instalación temporal](how-to.md) cuando termines.

Después, [prepara el repositorio de un producto y di quién responde](../init/tutorial.md). Dos tutoriales más adelante propondrás su descripción.

---

[Retirar froga](how-to.md) · [Referencia de la orden](reference.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/tutorial.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1457
