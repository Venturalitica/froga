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
printf '%s\n' "$result" | jq -e '.format_version == "1.2" and .state == "unconfigured"'
```

Si recibes `configuration_not_read`, conserva el fichero y comprueba su ubicación. Tiene que ser texto legible con una línea que empiece por `system:`. Escribe el nombre entre comillas dobles si lleva dos puntos o una almohadilla. Si menciona `control_plane`, esa línea tiene que ser exactamente `control_plane: true` o `control_plane: false`, y aparecer una vez. Los ficheros de `.froga` tienen que ser JSON legible, y ni los ficheros ni sus carpetas pueden ser enlaces. No los borres para obtener una salida 0.

## froga no admite un paquete

`rejection` da el acto, y el paquete o el tipo.

| Motivo | Qué hacer |
|---|---|
| `package_not_carried` | Este ejecutable no lleva ese paquete en esa versión. Comprueba los dos datos o usa la versión de froga que lo lleva. |
| `package_not_loaded` | El paquete tiene un defecto. Busca `defect` en la [referencia](reference.md) y avisa a quien publica el paquete. |
| `earlier_step_missing` | Esta activación o clasificación necesita antes otros actos aprobados. `needs` nombra cada uno. [Complétalos](#completa-los-pasos-anteriores). |
| `act_content_not_valid` | Si una descripción del producto anterior está fusionada sin su registro de fusión, [complétalo](../record/how-to.md) antes y ejecuta otra vez `froga status`: puede cambiar los campos que froga pide. Al acto le falta un campo, o lleva uno que no es válido o no se conoce. `defects` nombra cada uno, y [la guía para corregir una propuesta](../propose/how-to.md) dice qué hacer. Si no se conoce un campo y la activación de su paquete está fusionada, falta un registro de fusión: [complétalo](../record/how-to.md) y no propongas nada de nuevo. Si no, y el acto está fusionado, deshazlo y vuelve a proponerlo. |
| `act_type_not_active` | Ningún paquete activo declara actos de ese tipo. `needs` nombra los pasos que llevan a él. [Complétalos](#completa-los-pasos-anteriores). |
| `package_not_active` | El acto desactiva un paquete que no está activo. Cierra su petición, o deshazlo si está fusionado. |
| `package_still_needed` | Otro paquete activo se apoya en éste. `needed_by` nombra cada uno. Si el acto está fusionado, deshazlo. Después [desactívalos](../propose/how-to.md#desactiva-un-paquete) antes. |
| `package_always_active` | Nadie puede desactivar el paquete base. Cierra la petición, o deshaz el acto si está fusionado. |
| `activation_not_pending` | El acto descarta una activación que no estaba pendiente cuando se fusionó el acto. Mira `pending_activations`. Cierra la petición, o deshaz el acto si está fusionado. |
| `approved_act_removed` | Un acto aprobado sobre paquetes, o su registro de fusión, ya no está en la rama principal o en esta copia. [Restáuralo](#alguien-cambió-el-expediente-a-mano). |
| `act_changed_after_its_merge` | Un acto no dice lo que decía cuando se fusionó. [Restáuralo](#alguien-cambió-el-expediente-a-mano). |

Si froga no admite una activación ya fusionada, sigue [los pasos para deshacer un acto](../record/how-to.md). Si froga la admitió, no se puede deshacer así: [desactiva el paquete](../propose/how-to.md#desactiva-un-paquete).

## Completa los pasos anteriores

Con `earlier_step_missing` o `act_type_not_active`, `needs` enumera lo que falta, en el orden que hay que seguir. Si la lista está vacía, froga no carga ningún paquete con ese tipo de acto. Comprueba el `type` y busca su paquete en `not_loaded`, en `froga status --catalog`.

Cada entrada da el tipo de acto que necesitas, `type`. `act` es el que froga encontró antes del tuyo, o `null` si no hay ninguno. `lacks` dice qué le falta a ese acto.

1. Si una entrada tiene `approval` y da un `act`, empieza por ella. Ese acto no está aprobado en esta copia. Si está fusionado, sólo falta su registro de fusión: [complétalo](../record/how-to.md) y no propongas nada de nuevo. Si no está fusionado, tiene que aprobarse antes. Ejecuta otra vez `froga status`. Si no falta nada, has terminado.
2. Si tu acto ya está fusionado y quedan otras entradas, [deshazlo](../record/how-to.md). Hasta entonces, froga no acepta ninguna otra propuesta.
3. Si el acto que faltaba ya estaba aprobado, pero después del tuyo, ve al paso 4. Si no, haz lo que diga cada entrada:

   - **`approval`, de una activación.** Propón la activación de `package`. Su versión, `version`, está en `activations`, en `froga status --catalog`.
   - **`approval`, de una descripción del producto.** Propón una descripción que declare el hecho de `fact` con el valor de `equals`, si es cierto en tu producto. Si no lo es, el paquete no se aplica: no lo actives.
   - **`result`.** La última descripción aprobada no declara el hecho de `fact`, o le da otro valor. Si la descripción es correcta, el paquete no se aplica: no lo actives. Si ya está activo, no propongas una clasificación con él. Si la descripción es incorrecta, propón una nueva.

4. Espera a que los registros de fusión estén en la rama principal. Después propón otra vez tu acto, como uno nuevo. froga sólo mira los actos anteriores.

Una descripción nueva sustituye a la anterior. Declara en ella todos los hechos de la lista y conserva lo que decía la anterior.

## Alguien cambió el expediente a mano

Sólo un acto fusionado activa un paquete, lo desactiva, clasifica el producto o descarta una activación. froga compara el expediente con la historia de la rama principal. Si alguien borró uno de esos actos ya aprobado, o su registro de fusión, froga dice `approved_act_removed`. Mientras siga ahí el registro de fusión de un acto borrado, dice `merged_act_missing`. Si alguien cambió cualquier acto después de su fusión, dice `act_changed_after_its_merge`.

1. Ve a la carpeta del sistema, la que tiene `.froga`. Busca ahí el cambio. La primera orden enseña lo que sólo está en tu copia, y la segunda lo que está en la rama principal. Si la respuesta tiene `act`, busca ese nombre:

   ```sh
   git status --short -- .froga
   git log -m --first-parent --stat -- .froga/acts .froga/merges
   ```

2. Si el cambio está en la rama principal, reviértelo con una petición. Si sólo está en tu copia, la orden siguiente restaura las dos carpetas. También borra cualquier otro cambio que no hayas guardado en ellas:

   ```sh
   git restore --source=HEAD --staged --worktree -- .froga/acts .froga/merges
   ```

3. Ejecuta otra vez `froga status`.
4. Si el cambio era correcto, proponlo como un acto: [desactiva el paquete](../propose/how-to.md#desactiva-un-paquete), [descarta la activación](../propose/how-to.md#descarta-una-activación-pendiente) o [clasifica otra vez el producto](../propose/how-to.md#clasifica-el-producto).

froga también dice `approved_act_removed` mientras [vuelves a escribir un registro de fusión antiguo](../record/how-to.md#vuelve-a-escribir-un-registro-antiguo). Deja de decirlo cuando el registro nuevo está en la rama principal.

Sin `git`, o en una copia a la que le falta parte de la historia, froga puede no ver estos cambios. Tampoco los ve en estos casos:

- Antes, alguien hizo que froga dejara de admitir el expediente.
- Alguien movió la carpeta del sistema y borró el acto en el mismo commit.
- Alguien sustituyó la rama principal por otra que no tiene el acto.
- Alguien escribió a mano un registro de fusión.
- Git no guarda los ficheros de `.froga` tal como son, porque los cambia un filtro como Git LFS o git-crypt.

Hay dos casos que no se resuelven restaurando los ficheros:

- **Empiezas otro sistema donde ya hubo uno.** froga sigue buscando los actos del primero, y dice `approved_act_removed`. Da a cada sistema su propia carpeta.
- **Un acto antiguo se fusionó con *rebase*, y su rama tenía varios commits.** Un clon nuevo puede decir `act_changed_after_its_merge`, aunque nadie cambió el acto. Deshaz el acto y proponlo otra vez. `froga record` ya no admite esas fusiones.

## froga no admite una firma

froga sólo da estos motivos si el expediente tiene alguna clave. [Los demás motivos sobre claves](../propose/how-to.md#da-de-alta-tu-clave) están en la guía para darlas de alta.

| Motivo | Qué hacer |
|---|---|
| `act_before_its_key` | El acto lleva la firma de una clave que entró en el expediente más tarde. |
| `key_not_attributable` | El acto lleva la firma de una clave que el expediente no tiene. froga no dice que la firma esté mal. No puede decir de quién es. |
| `signature_not_valid` | La firma no corresponde al commit, o se hizo para algo distinto de git. |
| `presence_not_proven` | La firma es de una llave de seguridad, y nadie la tocó. Da de alta una clave creada sin la opción `no-touch-required`. Hay que proponer el acto otra vez. |
| `signature_algorithm_not_admitted` | Ninguna versión del motor ha admitido ese algoritmo. |
| `act_changed_after_its_merge` | Alguien cambió el fichero del acto después de su fusión. [Restáuralo](#alguien-cambió-el-expediente-a-mano) y averigua quién fue. froga da este motivo también sin claves. |
| `act_commits_not_found` | La rama principal no tiene los commits de la rama del acto. Se fusionó con *squash* o *rebase*, o alguien movió la carpeta del sistema. Desde que hay una clave, esa carpeta no se puede mover. Si se movió, devuélvela a su sitio. |

Con los demás motivos, si el acto está fusionado, [deshazlo](../record/how-to.md) y proponlo otra vez. Si no lo está, cierra su petición de fusión y proponlo otra vez. Una persona cuya clave no está en el expediente tiene que [darla de alta](../propose/how-to.md#da-de-alta-tu-clave) antes de firmar.

## froga no puede leer la historia

- **`history_incomplete`.** La copia no tiene todos los commits. Ejecuta `git fetch --unshallow`. En un flujo de GitHub que ejecuta `froga status`, da `fetch-depth: 0` a `actions/checkout`. `froga record` no lo necesita.
- **`history_altered`.** Lo que contiene un objeto de la historia no corresponde a su nombre. La copia está dañada, o alguien la cambió. Haz otro clon, y averigua qué le pasó a éste.
- **`history_not_read`.** `git` no está instalado, la carpeta no es un repositorio de git, o el repositorio no tiene ningún commit o está dañado. En un contenedor, git también puede rechazar una carpeta que es de otra persona.

## Si una firma no es válida

Si falla la verificación del paquete, comprueba que la firma corresponde al archivo exacto y que el firmante figura en tu lista de confianza. No añadas una clave que venga con un paquete sin verificar.

---

[Primeros pasos](tutorial.md) · [Referencia de la orden](reference.md) · [Qué es froga y cómo se aprueba una versión](explanation.md) · [English](../../en/status/how-to.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
