# Retira froga sin cambiar tu proyecto

En la misma terminal del [tutorial](tutorial.md), confirma que la ruta de herramientas sigue apuntando a la instalación temporal. Si cerraste la sesión, no desinstales una copia distinta de froga.

```sh
test -n "$UV_TOOL_DIR" && test -n "$UV_TOOL_BIN_DIR" &&
uv --offline tool uninstall froga
```

Cierra la terminal para recuperar las rutas habituales. Esta orden solo retira la herramienta. El [expediente de cada versión](explanation.md) se guarda en el repositorio Git del producto. Tanto el repositorio como las descargas se conservan.

## Si la verificación falla

Comprueba que el wheel, el ZIP y SHA256SUMS proceden de la misma versión. Si una huella difiere, conserva los archivos para investigar y no ejecutes el binario.

## Detecta un directorio sin preparar

Para comprobar un directorio en CI, ejecuta `froga status` dentro de él. Con el ejecutable y jq en el PATH, este ejemplo sólo continúa si reconoce el resultado esperado.

```sh
result=$(froga status) || exit 2
printf '%s\n' "$result" | jq -e '.format_version == "1.1" and .state == "unconfigured"'
```

Si recibes `configuration_not_read`, conserva el fichero y comprueba su ubicación. Tiene que ser texto legible con una línea que empiece por `system:`. Escribe el nombre entre comillas dobles si lleva dos puntos o una almohadilla. Si menciona `control_plane`, esa línea tiene que ser exactamente `control_plane: true` o `control_plane: false`, y aparecer una vez. Los ficheros de `.froga` tienen que ser JSON legible, y ni los ficheros ni sus carpetas pueden ser enlaces. No los borres para obtener una salida 0.

## froga no admite un paquete

`rejection` da el acto, y el paquete o el tipo.

| Motivo | Qué hacer |
|---|---|
| `package_not_carried` | Este ejecutable no lleva ese paquete en esa versión. Comprueba los dos datos o usa la versión de froga que lo lleva. |
| `package_not_loaded` | El paquete tiene un defecto. Busca `defect` en la [referencia](reference.md) y avisa a quien publica el paquete. |
| `dependency_not_active` | Si un acto anterior ya activa cada paquete del que depende y está fusionado, falta un registro de fusión: el de ese acto o el del primero. [Complétalo](../record/how-to.md) y no propongas nada de nuevo. Si no, activa antes los paquetes de los que depende. Espera a que sus registros de fusión estén en la rama principal. Después propón otra vez esta activación como un acto nuevo, porque froga sólo mira las activaciones anteriores. Si ya está fusionada, deshazla antes. |
| `act_content_not_valid` | Al acto le falta un campo, o lleva uno que no es válido o no se conoce. `defects` nombra cada uno, y [la guía para corregir una propuesta](../propose/how-to.md) dice qué hacer. Si no se conoce un campo y la activación de su paquete está fusionada, falta un registro de fusión: [complétalo](../record/how-to.md) y no propongas nada de nuevo. Si no, y el acto está fusionado, deshazlo y vuelve a proponerlo. |
| `act_type_not_active` | Ningún paquete activo declara actos de ese tipo. Si un acto anterior ya activa su paquete y está fusionado, falta un registro de fusión: el de ese acto o el del primero. [Complétalo](../record/how-to.md) y no propongas nada de nuevo. Si no, activa antes su paquete y propón otra vez el acto, o corrige el `type`. |

Para deshacer una activación ya fusionada, sigue [los pasos para deshacer un acto](../record/how-to.md). Deshaz antes los actos posteriores que usan ese paquete, empezando por el último.

## Si una firma no es válida

Si falla la verificación del paquete, comprueba que la firma corresponde al archivo exacto y que el firmante figura en tu lista de confianza. No añadas una clave que venga con un paquete sin verificar.

---

[Primeros pasos](tutorial.md) · [Referencia de la orden](reference.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1457
