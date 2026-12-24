# Qué es froga y cómo se aprueba una versión

froga es una herramienta de aseguramiento de la calidad para quienes desarrollan productos regulados con inteligencia artificial de alto riesgo.

Está diseñada para guiar al equipo desde la identificación de los riesgos hasta la aprobación de cada versión. En cada paso, froga indica qué requisitos se aplican, qué pruebas faltan y quién debe decidir. Si falta una prueba o una aprobación obligatoria, impide avanzar.

## Quién decide y qué queda en el expediente

Las personas responsables firman sus decisiones en Git. El **expediente** de cada versión vincula esas decisiones con los riesgos, los requisitos y las pruebas. Quien lo recibe puede comprobarlo sin instalar froga.

La alfa local solo muestra qué falta para configurar el proyecto. El ejemplo siguiente ilustra el proceso previsto para el producto completo.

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

La salida 0 significa que la consulta pudo describir el punto de partida. El ejemplo de la alerta ilustra el recorrido previsto en la [hoja de ruta](https://github.com/Venturalitica/froga/issues/1). Esta versión todavía no registra ni aprueba esas decisiones.

La licencia de la definición, la obligación de obtener una licencia de uso y la aprobación atestada son datos distintos. Un valor falso es una declaración explícita. Si falta uno de esos datos, la compilación se detiene.

## Qué demuestra la instalación

TestPyPI sirve para ensayar la distribución. PyPI es el canal previsto para instalar una versión publicada. Ambos son públicos. Este ensayo usa archivos locales y no acredita que ya se puedan descargar de esos índices.

Validar los archivos de froga permite repetir pruebas de la herramienta. Verificar el expediente de un producto es otra tarea. Esta versión todavía no lo hace.

---

[Primeros pasos](tutorial.md) · [Retirar froga](how-to.md) · [Referencia de la orden](reference.md) · [English](../../en/status/explanation.md)

C-493 · C-540 · C-1275 · C-1292 · C-1427 · C-332 · C-541 · C-647 · C-779 · C-1274 · C-1383 · C-1407
