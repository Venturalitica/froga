# Por qué el primer acto asigna responsabilidades

`froga init` no crea una plantilla vacía. Propone una decisión, porque de ella dependen todas las demás.

## Antes de la primera decisión

Para saber si una aprobación vale, froga tiene que saber quién podía darla. Por eso el primer acto de un sistema asigna las letras RACI: quién prepara cada acto (`R`), quién lo aprueba (`A`), a quién se consulta (`C`) y a quién se informa (`I`). Si un expediente empieza por otra cosa, el motor no lo admite.

Cada tipo de acto tiene una sola `A`. Con dos, nadie podría decir de quién fue la decisión. Toda persona con una letra necesita una cuenta de GitHub, porque la cuenta identifica a quien propone y a quien fusiona.

## Por qué es una petición de fusión

froga propone y una persona aprueba. La orden escribe una rama y se detiene ahí. La rama principal sólo cambia cuando alguien la fusiona. La petición contiene un solo acto, así que su aprobación dice una sola cosa.

Este primer acto lo fusiona quien tiene la propiedad de la organización. Antes de él no hay letras, así que no hay nadie más a quien pedir la aprobación.

## Por qué sólo se hace una vez

Una segunda asignación inicial cambiaría el origen de todas las decisiones posteriores sin decirlo. Por eso froga rechaza la orden si el repositorio tiene una configuración, un expediente o una petición abierta con sus letras. Dos personas que la ejecuten en el mismo momento aún pueden abrir dos peticiones. Fusiona una y cierra la otra.

## Cuando una persona propone y aprueba

Un equipo pequeño puede tener una sola persona para todo, así que froga permite que la misma tenga la `R` y la `A`. El expediente dice si una persona hizo las dos cosas. Una organización que quiere dos personas lo dice con `segregation_of_duties`, y entonces froga no admite un acto que abrió y fusionó la misma. Una misma persona aún puede tener las dos letras si otra tiene también la `R`, y es esa otra quien propone.

## Por qué nunca pregunta

froga también se ejecuta en la CI y desde otros programas. Una orden que espera una respuesta los detendría. Cuando falta algo, froga lo enumera y termina con el código 4.

## Qué no hace esta versión

Sólo funciona con GitHub. Después de este acto no puede cambiar quién tiene la propiedad de la organización, ni si la organización separa las dos funciones.

---

[Preparar un repositorio](tutorial.md) · [Corregir o repetir froga init](how-to.md) · [Referencia de froga init](reference.md) · [English](../../en/init/explanation.md)

C-23 · C-72 · C-191 · C-277 · C-282 · C-552 · C-1429 · C-1458 · C-1459 · C-22 · C-1461 · C-1477
