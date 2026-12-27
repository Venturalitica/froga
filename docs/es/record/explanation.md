# Qué demuestra una fusión y qué no

En froga, una persona aprueba un acto cuando fusiona su petición. GitHub sabe quién lo hizo, pero los ficheros del repositorio no. Si el repositorio cambiase de servidor, esa respuesta se perdería. `froga record` la escribe junto al acto.

## Por qué lo escribe un programa

Nadie debería tener que acordarse, y nadie debería escribir a mano su propia aprobación. El flujo pregunta a GitHub quién fusionó y no se fía del mensaje que lo puso en marcha. También comprueba que la petición añadió ese acto, así que una rama con un nombre prestado no aprueba nada.

## Por qué la aprobación dice que está sin atestar

Una fusión demuestra que alguien usó una cuenta. No demuestra que su titular estuviera delante: una sesión puede quedar abierta y un programa puede tener un token. Una atestación sellada añade una comprobación de la persona en el momento de aprobar. La añadirá el plano de control, un servicio aparte. Sin él, froga funciona igual y dice `attested: false`, para que nadie confunda una aprobación con la otra.

## Quién puede aprobar

Antes del primer acto no hay letras, así que lo aprueba quien tiene la propiedad de la organización. Después, la persona con la `A`. Si fusiona otra, froga también lo escribe, y `froga status` no admite el expediente. Ocultar el error sería peor que mostrarlo.

## Qué no hace esta versión

- Quien puede cambiar la rama principal sin un acto podría editar cualquier fichero de `.froga`: un registro de fusión, las letras, las cuentas o la propiedad. Los ficheros no van firmados ni encadenados, y `froga status` juzga lo que encuentra. Protege esa rama.
- No distingue las cuentas de personas de las que usa un programa.
- No comprueba que quien propuso y quien fusionó sean personas distintas, ni qué protecciones exigía GitHub.
- No permite cambiar las letras después de la asignación inicial.
- Si `froga.yaml` declara el plano de control, `froga status` lo dice, y todavía no exige atestaciones selladas.

---

[Registrar quién fusiona](tutorial.md) · [Completar o corregir un registro](how-to.md) · [Referencia de froga record](reference.md) · [English](../../en/record/explanation.md)

C-6 · C-278 · C-1422
