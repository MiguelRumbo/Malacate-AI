# 0014: Contexto, reglas y rescate de copias

- Estado: propuesto por [Claude], 2026-12-23. MiguelRumbo pidió construir el corte 1C; lo que sigue es cómo
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo] qué entra en el corte, en el plan de la etapa 1; [Claude] el resto
- Afecta a: contratos de git 0.2.0, hilos 0.4.0, contexto 0.2.0, permisos 0.5.0, motores 0.4.0 y ajustes 0.1.0

## Contexto y problema

El corte 1C deja retomar trabajo a medias, dar archivos a las IAs, ver qué ocupa la conversación, guardar reglas y cambiar ajustes. Varias de esas cosas piden que un proyecto tenga más de un hilo y que `contexto` y `permisos` sepan más de lo que saben hoy.

## Decisión

1. **Retomar una copia abre un hilo propio.** El chat principal sigue en la carpeta del proyecto. Hay un solo hilo por copia, así que Malacate nunca pone dos turnos en la misma.
2. **Una copia vale si la carpeta y Git se reconocen el uno al otro**, sin enlaces de por medio. Se comprueba al abrir el hilo y antes de cada turno. Una copia dentro de otro proyecto se rechaza: se saltaría su lista de IAs.
3. **La primera IA de una copia recibe el estado de Git**, con el mismo paquete del relevo. No recibe la conversación del chat principal.
4. **Un archivo adjunto se copia; una carpeta se vincula; un enlace es solo texto.** La copia vive en los datos de Malacate y quitarla no toca el original. Malacate no abre enlaces: la IA pide permiso para hacerlo.
5. **Cada adjunto dice qué IAs no lo reciben.** Esa IA no lo puede leer y su nombre y su ruta se tapan en la conversación que hereda. Lo que ya leyó antes de apagarla no se puede borrar de su sesión.
6. **Lo adjunto se lee fuera de la copia, y nada más.** Pasa por el mismo freno: leer un archivo o usar un programa que solo lee (`cat`, `grep`, `ls`…). Escribir ahí, trabajar desde ahí o usarlo con cualquier otro programa pregunta. Las contraseñas siguen fuera.
7. **Fijar es enviar el texto completo en cada sesión nueva de una IA**, con un tope de 64 KB entre todo lo fijado. Lo demás solo se anuncia.
8. **Liberar espacio es empezar otra sesión con un paquete.** No se borra nada de la conversación guardada ni se le pide a la IA que resuma. Se hace solo cuando la persona lo pide y sin un turno en marcha.
9. **El desglose es de `hilos`, no de `contexto`**, porque se calcula con los eventos guardados. Lo que no informa la IA se marca como estimado.
10. **Un permiso recordado es un comando exacto**, no un patrón, y solo si nada en él apunta a la lista fija del [ADR 0006](0006-permisos-automaticos.md). Un freno propio es un texto que se busca, y gana sobre todo permiso.
11. **Sin freno es el modo del proyecto**, no de un mensaje. Un mensaje no puede traerlo si el proyecto no lo tiene encendido; si se apaga, lo que estaba en cola sale con el modo nuevo. Antigravity no lo ofrece, porque sigue encerrada.
12. **Los ajustes de toda la app viven en `nucleo`**; los de un proyecto, en su módulo. El tema se cambia en la ventana entera, así los colores siguen saliendo de un solo lugar.
13. **Un archivo es de la IA en cuyo turno apareció.** Se compara la lista de Git antes y después del turno, en vez de creerle a la IA o interpretar sus comandos: así cuenta también lo que crea un programa. Sin Git, o si la IA cambia de rama, no se anota nada. Lo que Git ignora tampoco cuenta.

## Opciones descartadas

- Que el chat principal cambie de carpeta para trabajar en la copia: mezclaría dos trabajos en una conversación.
- `git worktree list`: con nombres de carpeta raros necesita una versión de Git más nueva que la mínima (2.36). Los archivos que lee están documentados.
- Dejar que una IA lea un adjunto copiándolo dentro del proyecto: aparecería como un cambio en Git.
- Enviar los adjuntos por el mensaje de cada CLI: cada una acepta tipos distintos y gastarían espacio siempre.
- Usar el resumen propio de cada CLI (`/compact`): gasta cuota, cada una lo hace a su modo y no se ve qué conservó.
- Recordar por patrón («todo `npm run`»): con un comodín, algo de la lista fija podría colarse.

## Consecuencias

- La tabla `hilos` se rehace una vez al actualizar, porque SQLite no quita una regla de unicidad. Todo pasa en una sola transacción.
- Los tokens de un archivo son una estimación (4 bytes por token). De una imagen o un PDF no se estima nada.
- Malacate no puede saber si otra app trabaja en esa copia. La pantalla lo advierte.

## Enlaces

- [git](../modulos/git.md), [hilos](../modulos/hilos.md), [contexto](../modulos/contexto.md), [permisos](../modulos/permisos.md)
