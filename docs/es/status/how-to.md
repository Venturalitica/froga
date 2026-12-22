# Detectar un directorio sin preparar

Para comprobar un directorio en CI, ejecuta `froga status` dentro de él. Con el ejecutable y jq en el PATH, este ejemplo sólo continúa si reconoce el resultado esperado.

```sh
result=$(froga status) || exit 2
printf '%s\n' "$result" | jq -e '.format_version == "1.0" and .state == "unconfigured"'
```

Si recibes `configuration_not_read`, conserva el fichero y comprueba su ubicación. Esta versión no lo interpreta. No lo borres para obtener una salida 0.

Si falla la verificación del paquete, comprueba que la firma corresponde al archivo exacto y que el firmante figura en tu lista de confianza. No añadas una clave que venga con un paquete sin verificar.

---

[Primeros pasos](tutorial.md) · [Referencia de la orden](reference.md) · [Qué es un expediente y por qué empieza con responsables](explanation.md) · [English](../../en/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
