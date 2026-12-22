# Primeros pasos

En este tutorial vas a comprobar qué necesita froga antes de empezar a reunir las decisiones y pruebas de una versión. Si es tu primera visita, puedes leer [qué es un expediente](explanation.md).

Consulta un directorio recién creado. Compila el ejecutable como indica el [README](../../../README.md) y ejecuta estos pasos desde la raíz del código.

```sh
export PATH="$PWD:$PATH"
mkdir -p ejemplo-vacio
cd ejemplo-vacio
```

```console
$ froga status
{"format_version":"1.0","protocol_version":0,"state":"unconfigured","packages":[{"id":"froga/base","version":"0.1.0-dev","requires":["acts","signatures","raci"]}],"missing":["froga.yaml","initial_raci"]}
```

Busca `froga/base` en la lista de paquetes. Ya está disponible sin activar nada. El campo `missing` indica que faltan la configuración y una primera asignación de responsabilidades. Ejecuta `ls -a` para comprobar que la consulta no creó ningún fichero.

Comprueba que aparece una sola entrada para `froga/base`. Su versión identifica las reglas que se integraron al compilar.

---

[Detectar un directorio sin preparar](how-to.md) · [Referencia de la orden](reference.md) · [Qué es un expediente y por qué empieza con responsables](explanation.md) · [English](../../en/status/tutorial.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
