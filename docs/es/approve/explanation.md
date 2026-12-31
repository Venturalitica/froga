# Qué prueba tu firma, y qué no

En GitHub, una fusión dice qué cuenta aprobó. La firma añade algo que no depende de GitHub: alguien con tu clave firmó ese acto, con esas palabras.

## Por qué firmas y además fusionas

Cada cosa responde a una pregunta. La firma une tu clave a lo que leíste. La fusión lleva el acto a la rama principal, y GitHub dice qué cuenta la hizo. froga las muestra por separado, y ninguna sustituye a la otra. Una aprobación sólo cuenta como firmada si quien la fusionó es también quien la firmó.

## Por qué tu firma tiene que ser el último commit

Una firma cubre todo lo que va antes, y nada de lo que viene después. Si alguien añade luego un commit, tú no lo has visto. Por eso froga sólo mira el último commit de la rama. Tiene que estar vacío, para que nadie apruebe y cambie el acto en un mismo paso.

## Por qué das la revisión

Lees la propuesta en una pantalla y la firmas en otro sitio. Entre las dos cosas, alguien podría cambiarla. Si dices qué commit leíste, froga firma ese o ninguno.

## Por qué tiene que ser un commit de fusión

GitHub también puede unir una rama con *squash* o con *rebase*. Las dos formas escriben commits nuevos, sin tu firma. El acto llegaría, y la prueba se quedaría atrás. Por eso froga no propone, ni firma, ni registra de esa manera.

## Por qué GitHub dice Unverified

GitHub enseña como **Unverified**, sin verificar, los commits que firma froga. Busca una cuenta con la dirección de correo del commit, y no la encuentra. froga no escribe ahí tu dirección, porque se quedaría para siempre en la historia.

Esa etiqueta no dice que la firma esté mal, y froga no la usa. `froga status` compara tu firma con la clave que el expediente liga a ti. `froga verify` permite que otra persona repita esa comprobación.

## Una clave en un fichero y una llave de seguridad

Una clave en un fichero prueba que alguien pudo usarla. También podría usarla un programa que funciona con tu sesión, sobre todo si la clave no tiene contraseña o tu agente la tiene abierta. Una llave de seguridad no firma hasta que alguien la toca. Por eso froga dice `possession`, posesión, en el primer caso, y `presence`, presencia, en el segundo. El toque no dice de quién era el dedo.

## Por qué sigue diciendo que la aprobación no está atestada

`attested` habla de otra cosa: un servicio aparte que comprueba quién eres en el momento de aprobar. Esta versión no lo tiene. Una firma con tu clave no lo sustituye, y por eso `attested` sigue siendo falso.

## Qué no hace esta versión

- No exige una firma. Una aprobación que no la lleva dice `unsigned`, y sigue contando.
- No prueba cuándo firmaste. La fecha del commit la pone tu ordenador.
- Sólo sabe que dos cuentas son de la misma persona si el expediente liga las dos. Una sola persona con dos cuentas y dos claves podría proponer y aprobar.
- No sabe si leíste el acto, ni con qué cuidado.
- No comprueba que una llave de seguridad sea un dispositivo de verdad. Cree el tipo de la clave y lo que dice la firma. Alguien podría fabricarse una falsa.
- No sabe si una clave en un fichero está protegida, ni si alguien ha robado una clave. No puede quitar una clave del expediente.
- No dice qué clase de firma electrónica es esta según la ley.
- Sólo funciona con GitHub.

---

[Clasificar el producto y firmar la clase](tutorial.md) · [Corregir o repetir una aprobación](how-to.md) · [Referencia de froga approve](reference.md) · [English](../../en/approve/explanation.md)

C-4 · C-279 · C-519 · C-563 · C-1427 · C-1429 · C-1461 · C-1462 · C-1463 · C-1464 · C-1465 · C-1466 · C-343 · C-358 · C-1278
