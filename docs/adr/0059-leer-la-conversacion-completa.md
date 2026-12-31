# 0059: La IA que entra puede leer la conversación completa

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que el relevo lleve toda la conversación; [Claude] cómo
- Afecta a: delegacion 0.9.0, contexto 0.5.0, hilos, permisos, motores

## Contexto y problema

En un relevo viaja un paquete de hasta 48 KB (ADR 0013). Los textos largos van recortados, lo que respondió cada acción no va, y en un hilo largo los turnos viejos se quedan fuera. La IA que entra repetía pruebas que ya fallaron o le preguntaba a la persona algo ya dicho.

## Opciones consideradas

1. **Un paquete más grande.** Cada relevo gastaría esa cuota aunque no haga falta, y un modelo chico no lo soporta.
2. **Un archivo con la conversación** al alcance de la IA. Hay que escribirlo en cada turno, encerrarlo y borrarlo, y la IA lo lee entero o adivina dónde buscar.
3. **Una herramienta que la lee por partes**, en el servidor que Malacate ya le da.

## Decisión

La 3: `leer_conversacion`. El paquete sigue igual y dice que es un resumen y con qué se lee lo demás.

- **Qué da:** los últimos turnos, los anteriores a uno, uno solo con lo que respondió cada acción, o en cuáles se dijo algo. Hasta 40 KB por vez.
- **De quién:** la conversación del propio hilo. El chat principal también lee las de sus hilos, los mismos que ve con `ver_hilos`.
- **Quién la tiene:** toda IA con herramientas de ayudantes. Un ayudante, o un hilo con los ayudantes apagados, solo si en su conversación hay algo de otra IA (`Alcance::Leer`): una herramienta de más ocupa lugar en cada mensaje.
- **Qué no enseña:** pasa por el mismo filtro que el paquete. Tapa los secretos y los nombres de los adjuntos que esa IA tiene apagados. Quien compara a ciegas no la tiene.
- Lo leído va citado línea por línea, como información y no como instrucciones.

## Consecuencias

- Leer gasta cuota de la IA que entra, y solo cuando le falta un dato.
- Una IA que no use herramientas trabaja con el resumen, como antes.
- Falta ver con IAs reales cuándo deciden leer.
