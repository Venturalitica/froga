# Qué es froga y cómo se aprueba una versión

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

Está diseñada para guiar al equipo desde la identificación de los riesgos hasta la aprobación de cada versión. En cada paso, froga indica qué requisitos se aplican, qué pruebas faltan y quién debe decidir. Si falta una prueba o una aprobación obligatoria, impide avanzar.

## Quién decide y qué queda en el expediente

El objetivo es que las personas responsables firmen sus decisiones en Git y que el **expediente** de cada versión las vincule con los riesgos, los requisitos y las pruebas. Quien lo reciba podrá comprobarlo sin instalar froga.

La alfa propone quién responde de qué, los paquetes que se usan, la descripción del producto y su clase. También firma una aprobación con la clave de quien aprueba, y muestra si se admite el expediente. El ejemplo siguiente ilustra el proceso previsto para el producto completo.

## Del riesgo a la prueba

Imagina una aplicación que avisa cuando una medición alcanza un umbral. Si el umbral es demasiado alto, una alerta importante puede llegar tarde. El equipo decide que la aplicación debe avisar a partir de 80 unidades, incluido el valor 80.

Para justificar la decisión, el equipo necesita encontrar tres datos de la misma versión.

- El riesgo de que la alerta llegue tarde y la razón para elegir ese umbral.
- El requisito de avisar a partir de 80 y el resultado de probar con 79, 80 y 81.
- Quién propuso el cambio y quién lo aprobó.

Si el umbral cambia después, la versión anterior debe conservar sus propios motivos y resultados.

## Qué muestra la primera consulta

Al ejecutar `froga status` en un directorio sin configurar, aparece `froga/base`. Es el **paquete base**, el conjunto de reglas comunes para registrar decisiones, firmarlas y asignar responsabilidades. No selecciona ninguna legislación.

El campo `missing` enumera dos elementos pendientes. El fichero `froga.yaml` identifica la configuración del producto. La asignación inicial de responsabilidades, `initial_raci`, indica quién prepara cada decisión, quién la aprueba, a quién se consulta y a quién se informa. En el ejemplo, permite distinguir a quien propone el umbral de quien autoriza el cambio.

La salida 0 significa que la consulta pudo describir el punto de partida. El ejemplo de la alerta ilustra el recorrido previsto en la [hoja de ruta](https://github.com/Venturalitica/froga/issues/1). Esta versión todavía no registra el umbral, su riesgo ni sus pruebas.

La licencia de la definición, la obligación de obtener una licencia de uso y la aprobación atestada son datos distintos. Un valor falso es una declaración explícita. Si falta uno de esos datos, la compilación se detiene.

## Por qué las exigencias llegan en paquetes

No todos los productos tienen que cumplir las mismas exigencias. froga las guarda fuera del programa, en paquetes. Añadir una guía, una norma o las clases de una legislación no cambia el motor, y cada exigencia dice de dónde sale.

Un paquete sólo cuenta después de su activación, que es un acto que alguien propone y otra persona puede revisar. froga no activa nada por su cuenta, y dice que no si el paquete está mal formado. Así nadie descubre más tarde que se ignoró media guía.

Cada exigencia declara su fuerza legal. Un consejo de froga es orientación, y no debe parecer una obligación legal. Sin plano de control, la fusión en GitHub y su registro bastan para activar un paquete, y `froga status` muestra que esa aprobación no está atestada.

## Por qué una clase no activa nada

Una legislación puede dar a tu producto una de varias clases regulatorias, y una clase puede llevar a otros paquetes. froga enumera esos paquetes como pendientes. No los activa, porque lo decide una persona y otra puede revisarlo. Así ninguna obligación llega sin que alguien la vea.

Al revés funciona igual. Un paquete sólo deja de estar activo por un acto, y alguien puede descartar uno pendiente, con un motivo. Si el paquete viene de una legislación de producto regulado, esa decisión necesita una **aprobación atestada**: la que confirma un servicio ajeno al repositorio. froga todavía no puede darla. Mientras tanto, conserva el paquete en la lista y dice qué actos esperan esa aprobación. Así ninguna obligación desaparece porque alguien cambió una clase.

El paquete de la legislación tiene las clases, cada una con la cita que la sostiene. froga comprueba que la clase existe. No comprueba que sea la correcta para tu producto.

## Qué demuestra la instalación

TestPyPI sirve para ensayar la distribución. PyPI es el canal para instalar una versión publicada. Ambos son públicos. El mismo wheel pasa primero por TestPyPI y después por PyPI.

Validar los archivos de froga permite repetir pruebas de la herramienta. Verificar el expediente de un producto es otra tarea. Esta versión sólo hace una parte: [comprueba la firma de una aprobación](../verify/explanation.md).

---

[Primeros pasos](tutorial.md) · [Retirar froga](how-to.md) · [Referencia de la orden](reference.md) · [English](../../en/status/explanation.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407 · C-301 · C-1088 · C-1089 · C-518 · C-718 · C-1399 · C-1400 · C-359 · C-569 · C-1265 · C-1277 · C-1282 · C-1283 · C-1284 · C-1288 · C-1299 · C-1310 · C-1332 · C-1393 · C-1438 · C-1449 · C-1455 · C-1457 · C-579 · C-15 · C-154 · C-343 · C-709 · C-711 · C-1311 · C-527 · C-530 · C-665 · C-678 · C-2 · C-11 · C-16 · C-56 · C-510 · C-511 · C-619 · C-621 · C-622 · C-1454 · C-358 · C-357 · C-360 · C-361 · C-1041 · C-1278 · C-354 · C-1276 · C-1370 · C-1450 · C-1451 · C-1475 · C-1476 · C-676
