# 0014: Contexto, reglas y rescate de copias

- Estado: propuesto por [Claude], 2026-12-23. MiguelRumbo pidió construir el corte 1C; lo que sigue es cómo
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] qué entra en el corte, en el plan de la etapa 1; [Claude] el resto
- Afecta a: contratos de git 0.2.0, hilos 0.3.0 y los que se listan en cada punto

## Contexto y problema

El corte 1C deja retomar trabajo a medias, dar archivos a las IAs, ver qué ocupa la conversación, guardar reglas y cambiar ajustes. Varias de esas cosas piden que un proyecto tenga más de un hilo y que `contexto` y `permisos` sepan más de lo que saben hoy.

## Decisión

1. **Retomar una copia abre un hilo propio.** El chat principal sigue en la carpeta del proyecto. Hay un solo hilo por copia, así que Malacate nunca pone dos turnos en la misma.
2. **Una copia vale si la carpeta y Git se reconocen el uno al otro**, sin enlaces de por medio. Se comprueba al abrir el hilo y antes de cada turno. Una copia dentro de otro proyecto se rechaza: se saltaría su lista de IAs.
3. **La primera IA de una copia recibe el estado de Git**, con el mismo paquete del relevo. No recibe la conversación del chat principal.

## Opciones descartadas

- Que el chat principal cambie de carpeta para trabajar en la copia: mezclaría dos trabajos en una conversación.
- `git worktree list`: con nombres de carpeta raros necesita una versión de Git más nueva que la mínima (2.36). Los archivos que lee están documentados.

## Consecuencias

- La tabla `hilos` se rehace una vez al actualizar, porque SQLite no quita una regla de unicidad. Todo pasa en una sola transacción.
- Malacate no puede saber si otra app trabaja en esa copia. La pantalla lo advierte.

## Enlaces

- [git](../modulos/git.md), [hilos](../modulos/hilos.md)
