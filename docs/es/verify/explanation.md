# Qué prueba la comprobación, y qué no

La comprobación de la firma depende de dos cosas: la firma, que nadie puede hacer sin la clave, y la huella, que llega por otra vía. Para la firma, quien audita no tiene que creer a la organización ni a GitHub. El resto de la respuesta es lo que dice el expediente.

## Por qué la huella tiene que venir de fuera

El expediente dice de quién es cada clave. Pero quien puede escribir en el repositorio puede escribirlo todo otra vez: otras claves, otras firmas y los mismos nombres. Esa copia concuerda consigo misma, y `froga status` la admite. Sólo algo que no está en la copia muestra el cambio. Por eso froga no comprueba nada sin una huella, ni sugiere la del expediente.

## Tres hechos que no son lo mismo

- **La firma personal** dice que alguien usó la clave de esa persona sobre ese acto.
- **La cuenta que fusionó** es lo que el registro de fusión dice que dijo GitHub. Esta comprobación no pregunta a GitHub.
- **La atestación** es el sello de un servicio aparte que comprueba quién aprueba. Esta versión no lo hace ni lo comprueba, así que toda aprobación dice `attested: false`, aunque el registro de fusión diga otra cosa.

froga da cada uno en su propio campo. Una firma válida no convierte una aprobación en atestada.

## Por qué froga hace los nombres otra vez

En git, el nombre de cada objeto es un hash: una suma hecha con lo que contiene el objeto. La firma cubre esos nombres. Pero git no repite la suma cada vez que lee. Alguien podría cambiar un acto dentro de la copia y dejarle su nombre, y la firma seguiría siendo válida. froga repite la suma de cada objeto que lee.

## Lo que esta versión no hace

- No prueba cuándo firmó la persona. La fecha del commit sale de su equipo.
- No sabe quién tenía la clave en la mano, ni si la persona leyó el acto.
- No prueba que la clave siguiera siendo buena: un expediente todavía no puede quitar una clave. Pregunta a la organización si se perdió.
- No comprueba los ficheros que no son actos. `git fsck` comprueba la copia entera.
- No dice si un acto posterior sustituyó a éste. Mira los actos que lo siguen en `froga status`.
- No dice que la copia sea la más reciente, ni que no le falte nada.
- Se fía de las sumas que usa git. En la mayoría de los repositorios es SHA-1, que ya no se considera fuerte frente a quien prepara dos ficheros a propósito.
- Nadie de fuera de nuestro equipo la ha puesto a prueba con una copia hecha para engañarla. froga no pone en marcha los programas que nombran los ajustes de una copia, y hay una prueba de ello. Aun así, en esta alfa haz la copia con `git clone`. Si no te fías nada de quien te la da, compruébala en un equipo o una máquina virtual sin nada tuyo.
- No dice nada sobre si el producto cumple una ley.

---

[Comprobar quién firmó una aprobación](tutorial.md) · [Resolver una comprobación que falla](how-to.md) · [Referencia de froga verify](reference.md) · [English](../../en/verify/explanation.md)

C-1404 · C-1427 · C-1467 · C-1468 · C-1469 · C-1470
