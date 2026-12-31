# Qué demuestra una fusión y qué no

En froga, una persona aprueba un acto cuando fusiona su petición. GitHub sabe quién lo hizo, pero los ficheros del repositorio no. Si el repositorio cambiase de servidor, esa respuesta se perdería. `froga record` la escribe junto al acto.

## Por qué lo escribe un programa

Nadie debería tener que acordarse, y nadie debería escribir a mano su propia aprobación. El flujo pregunta a GitHub quién fusionó y no se fía del mensaje que lo puso en marcha. También comprueba que la petición añadió ese acto, así que una rama con un nombre prestado no aprueba nada.

## Por qué la aprobación dice que está sin atestar

Una fusión demuestra que alguien usó una cuenta. No demuestra que su titular estuviera delante: una sesión puede quedar abierta y un programa puede tener un token. Una atestación sellada añade una comprobación de la persona en el momento de aprobar. La añadirá el plano de control, un servicio aparte. Sin él, froga funciona igual y dice `attested: false`, para que nadie confunda una aprobación con la otra.

## Quién puede aprobar

Antes del primer acto no hay letras, así que lo aprueba quien tiene la propiedad de la organización. Después, la persona con la `A`. Si fusiona otra, froga también lo escribe, y `froga status` no admite el expediente. Ocultar el error sería peor que mostrarlo.

## Quién la abrió y quién la fusionó

Cuatro ojos ven más que dos. El registro dice quién abrió la petición y quién la fusionó, y `froga status` dice con `self_approved` si una persona hizo las dos cosas. Está permitido, salvo que la organización haya pedido dos personas. En ese caso, froga no admite el expediente.

## Qué letras cuentan

Las letras pueden cambiar. Cada acto se juzga con las letras vigentes cuando se fusionó, así que unas letras nuevas no cambian las aprobaciones anteriores. Un cambio de letras se aprueba con las antiguas: nadie puede darse la `A` y usarla para aprobar ese mismo cambio.

## Qué no hace esta versión

- Quien puede cambiar la rama principal sin un acto podría editar cualquier fichero de `.froga`: un registro de fusión, las letras, las cuentas o la propiedad. Los ficheros no van firmados ni encadenados, y `froga status` juzga lo que encuentra. Protege esa rama.
- Sólo sabe que una cuenta la usa un programa si GitHub la marca así. Un programa con el token de una persona parece esa persona.
- Sólo sabe que dos cuentas son de la misma persona si el expediente liga las dos. Si el expediente no conoce la cuenta que abrió la petición, froga dice que no sabe si una persona hizo las dos cosas.
- No comprueba que quien abrió la petición tuviera la `R`, ni quién escribió cada commit. `froga propose` comprueba la `R`, y una petición también se puede abrir a mano. Lee lo que apruebas.
- Escribe las protecciones que ha podido leer. No exige ninguna.
- Si `froga.yaml` declara el plano de control, `froga status` lo dice, y todavía no exige atestaciones selladas.

---

[Registrar quién fusiona](tutorial.md) · [Completar o corregir un registro](how-to.md) · [Referencia de froga record](reference.md) · [English](../../en/record/explanation.md)

C-6 · C-278 · C-1422 · C-15 · C-17 · C-1431 · C-1460 · C-1461 · C-1430 · C-1432 · C-1433 · C-518 · C-527 · C-530 · C-665 · C-678 · C-579
