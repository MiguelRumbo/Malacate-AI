# 0060: Un hilo puede empezar cuando acabe otro, desde lo que dejó

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que los hilos se encadenen; [Claude] cómo
- Afecta a: hilos 0.27.0, delegacion 0.9.0, avisos 0.9.0, pantalla de hilos

## Contexto y problema

El chat principal repartía solo partes independientes. Si una dependía de otra tenía que esperar a que acabaran todas, juntar la persona los cambios y abrir la siguiente. Con un plan de tres pasos eso son tres vueltas con la persona delante.

## Opciones consideradas

1. **Que el principal abra la siguiente al despertar.** Gasta un mensaje suyo por paso y necesita que la persona junte antes, porque un hilo nace de lo guardado en el proyecto.
2. **Un pipeline.** Ya existe, pero lleva un solo trabajo por pasos fijos.
3. **Que cada parte diga a quién espera**, y Malacate la abra.

## Decisión

La 3. `Parte` y `Nuevo` llevan `despues_de`: otra parte del plan, un hilo que ya existe u otro que también espera.

- **Mientras espera no es un hilo.** Se guarda en su propia tabla, con su objetivo. Una fila de `hilos` sin copia sería el chat principal.
- **Cuándo empieza:** todos los que espera terminaron un turno y no tienen nada en cola. Se mira cada vez que un hilo queda quieto y al abrir la app.
- **De dónde nace su copia:** de la rama del primero que esperaba, y las de los demás se le unen. Lo que uno no guardó en Git se guarda en su rama antes, con el mismo commit que hace «Juntar». Lo que ya está en el proyecto no se trae otra vez.
- **Si chocan**, no se abre, no queda una copia a medias y se dice en qué archivos. Malacate no elige cuál vale.
- **Si uno se detiene sin terminar**, el que lo esperaba no empieza, y se dice. Si la persona lo continúa y termina, sigue solo.
- **La IA que sigue** recibe lo último que respondió cada uno, citado como información.
- **El principal** despierta una sola vez, cuando acaba toda la cadena o ya no puede avanzar.
- Dos partes pueden cambiar el mismo archivo si una espera a la otra. Un plan con partes que se esperan entre sí se rechaza entero.
- **La persona** elige «Cuándo empieza» al abrir un hilo, ve los que esperan junto al chat principal y en «En marcha», y puede abrirlos ya o quitarlos. Detener el chat principal también los para.

## Consecuencias

- «Terminó» es que la IA acabó su turno: si acabó con una duda, el siguiente empieza igual. El manual le pide a cada hilo decir qué falta.
- La rama del segundo lleva los commits del primero. Juntar el segundo junta los dos.
- Un hilo que nace de un pull request no se encadena: su código es de otra persona.
