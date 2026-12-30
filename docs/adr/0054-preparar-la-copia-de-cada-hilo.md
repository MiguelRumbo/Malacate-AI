# 0054: Un comando deja lista la copia de cada hilo nuevo

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que exista; [Claude] cómo se arma
- Afecta a: proyectos 0.7.0, hilos 0.25.0, nucleo, pipelines

## Contexto y problema

Un hilo nace en una copia de Git, sin librerías instaladas. Cada IA gasta turnos en darse cuenta e instalarlas, o prueba sin ellas y falla.

## Opciones consideradas

1. Copiar `node_modules` y parecidas de la carpeta del proyecto: rápido, pero pesa gigas y muchas guardan rutas absolutas.
2. Que lo haga la IA, explicándoselo: gasta cuota y cada una lo hace distinto.
3. Un comando por proyecto que corre Malacate.

## Decisión

La 3.

- **Lo escribe la persona**, en Equipo › Reparto. Malacate sugiere uno según los archivos del proyecto, pero no lo pone solo; con npm, pnpm y bun, la sugerencia no corre los programas que traen las librerías. Vacío, no corre nada. El botón «Instalar librerías» sigue igual para quien no lo use.
- **Corre una vez**, antes del primer turno, en los hilos nuevos, los que salen de otro camino y los ayudantes que cambian archivos. Si se detiene a la mitad, corre otra vez al continuar.
- **Con el mismo bloqueo que las IAs**, como los comandos de los pipelines: 15 minutos, sin claves a la vista. El que lo corría en `pipelines` pasó a `nucleo` para que los dos usen el mismo.
- **No corre si el hilo nace de un pull request**, ni en lo que salga de él. Instalar librerías ejecuta código de ese repositorio, y ahí es de otra persona.
- **Si falla, el hilo sigue.** Se ve en la conversación y la IA recibe la salida como dato.
- Va antes de contar los archivos del turno: lo que deja no se le atribuye a la IA ni se va al deshacer.

## Consecuencias

- El primer mensaje de un hilo tarda lo que tarde el comando. No gasta cuota.
- En un proyecto Abierto corre sin bloqueo, igual que las IAs.
