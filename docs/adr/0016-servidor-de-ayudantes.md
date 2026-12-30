# 0016: Servidor de ayudantes

- Estado: propuesto por [Claude], 2026-12-24. MiguelRumbo pidió planear y construir el corte 2B; lo que sigue es cómo
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que una IA pida ayuda a otras con reglas modificables ([ADR 0007](0007-reparto-y-delegacion.md)); [Claude] el resto
- El [ADR 0049](0049-el-chat-principal-abre-y-dirige-hilos.md) cambia el punto 7
- Afecta a: contratos de delegacion 0.1.0 (nuevo), reparto 0.2.0, hilos 0.7.0, proyectos 0.3.0, motores y ajustes 0.3.0

## Contexto y problema

La IA de un hilo necesita una herramienta para pedir ayudantes. Las tres CLIs aceptan servidores MCP locales. Ese servidor es una puerta a la app: hay que saber qué hilo llama y que nadie más pueda usarla.

## Decisión

1. **El servidor es el mismo programa de Malacate**, abierto por la CLI con `ayudantes <archivo>`. Solo pasa mensajes: cada línea va a la app por `127.0.0.1`, en un puerto al azar, y vuelve su respuesta. Toda la lógica y los límites están en la app.
2. **La llave son 32 bytes al azar del sistema, nace con cada turno y caduca con él.** Va en un archivo que solo la persona puede leer, dentro de los datos de la app. El [plan](../planes/2026-12-24-etapa-2-hilos.md) decía una variable de entorno; se descartó porque Claude y Codex reciben esa configuración en sus argumentos, que cualquier programa del equipo puede ver.
3. **Quién pide sale de la llave**, nunca de lo que diga la IA.
4. **Un ayudante es un hilo con `padre`.** No recibe servidor, así que no puede delegar; si lo intentara, la app también lo niega.
5. **Su modo es el menor** entre el del padre, el del proyecto y el suyo, y se revisa en cada turno. En Plan usa la carpeta del padre; en otro modo, su propia copia desde el último commit de la copia del padre. Así dos nunca escriben en la misma.
6. **Tres trabajando a la vez por cada padre.** No gastan lugar de los hilos: si esperaran uno, el padre y su ayudante podrían esperarse sin fin.
7. **`proponer_hilos` solo guarda una propuesta** en el chat principal. Los hilos los abre la persona, y cada propuesta se abre una sola vez.
8. **Malacate no une el trabajo de un ayudante.** Lo hace la IA que lo pidió, con Git y con el freno de siempre.
9. **Las reglas de reparto son parte de las reglas del proyecto.** Las que no eligen IA son consejos que recibe la IA junto con la herramienta, y la pantalla lo dice.
10. **`getrandom` pasa a ser dependencia directa** de `delegacion`. Ya estaba en el proyecto a través de otras; no se descarga nada nuevo.

## Consecuencias

- El archivo se borra con el primer mensaje del puente, antes de que la IA empiece a trabajar. Así una prueba o una instalación lanzada por otra IA no encuentra llaves ajenas. Si una CLI abriera el puente dos veces en un turno, la segunda se queda sin ayudantes. Falta comprobarlo con las CLIs reales.
- Otro programa de la misma persona podría leerlo en ese instante, o durante el turno si la CLI nunca abre el puente. Es el mismo alcance que ya tiene sobre todos sus archivos.
- Más ayudantes gastan más cuota. Se apagan en Ajustes, y entonces cada hilo trabaja solo.
- Que las tres IAs reales usen bien la herramienta falta probarlo: gasta cuota y pide permiso.
