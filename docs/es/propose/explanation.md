# Por qué se describe primero el producto

Todo lo que viene después se juzga según para qué sirve el producto. El mismo error puede ser inofensivo en un museo y grave en un hospital. Si cambia la finalidad, hay que volver a mirar los riesgos y las pruebas.

## Por qué froga pregunta por los usos indebidos previsibles

La gente también usa un producto para lo que no está hecho. Alguien podría seguir el quiosco de un museo para salir del edificio en una emergencia. Si el equipo nombra pronto ese uso, el análisis de riesgos puede tratarlo. Cada uso tiene su propio nombre, para que un riesgo pueda señalarlo.

## Por qué siempre pregunta por la IA

Que el producto contenga un sistema de IA decide qué reglas se le pueden aplicar. La respuesta puede ser que no, pero tiene que estar. Una respuesta que falta no se distingue de una olvidada.

## Quién pide cada cosa

El paquete base sólo pregunta por la IA. La finalidad y los usos indebidos los pide el paquete de orientación de froga, que es una recomendación. Tú decides si lo activas, y esa decisión también es un acto. Una norma puede pedir más datos. froga enseña como no reunido un dato opcional que nadie ha dado, en vez de esconderlo.

## Por qué la propuesta lleva tu cuenta

Una persona propone y otra aprueba. Si un programa abriera todas las peticiones con su propia cuenta, nadie vería en GitHub quién propuso. Por eso froga usa el token de la persona que propone, y comprueba que esa persona tiene la `R`.

## Qué no hace esta versión

- No dice si la finalidad está clara ni si falta un uso indebido. Eso lo juzga quien aprueba.
- No elige las reglas que se aplican a tu producto.
- No exige que quien propone y quien aprueba sean personas distintas, aunque `segregation_of_duties` sea verdadero.
- No escribe en el expediente quién propuso. Lo sabe GitHub. El expediente dice quién fusionó.
- No puede parar a dos personas que proponen en el mismo momento. Si un acto rompe el otro, `froga status` lo dice después de la fusión.
- No comprueba la aprobación más allá de la fusión: ni firma, ni atestación, ni con qué cuidado revisó nadie.
- El paquete base y el paquete de orientación de froga los ha escrito y aprobado la misma persona. La [referencia](../status/reference.md) dice quién.
- Sólo funciona con GitHub.
- No comprueba una exigencia que sólo se aplica con una condición.

---

[Describir el producto](tutorial.md) · [Corregir o repetir una propuesta](how-to.md) · [Referencia de froga propose](reference.md) · [English](../../en/propose/explanation.md)

C-277 · C-517 · C-541 · C-779 · C-1094 · C-1096 · C-1098 · C-1099 · C-1267 · C-1408 · C-1409 · C-1410 · C-1424 · C-1425 · C-1427 · C-1429
