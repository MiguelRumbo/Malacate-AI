# 0062: Lo que la persona escribe llega a la IA que trabaja, sin cortarla

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que la conversación no se pare ni haya que mandar a cola; [Claude] cómo
- Afecta a: motores 0.12.0, hilos 0.29.0, ajustes 0.16.0, pantalla del hilo

## Contexto y problema

El chat principal ya queda libre después de abrir hilos: la persona escribe y él contesta mientras trabajan. Faltaban dos cosas. Un mensaje escrito con la IA a media respuesta esperaba a que acabara. Y el principal contaba lo que hicieron los hilos solo cuando acababan todos.

## Opciones consideradas

1. **Cortar el turno y empezar otro.** Pierde lo que iba haciendo.
2. **Abrir otra sesión de la IA en paralelo para el chat.** Dos sesiones no saben lo que hizo la otra, y gasta el doble.
3. **Agregar el mensaje al turno en marcha**, donde la CLI lo permite.

## Decisión

La 3, y que el principal cuente cada hilo conforme acaba.

- `Sesion::agregar` manda un mensaje al turno en marcha. La IA contesta `Agregado` cuando ya lo tiene; hasta entonces sigue en la cola. Así no se pierde ni llega dos veces.
- **Claude Code:** por la misma entrada, y avisa con `--replay-user-messages`. Lo toma al acabar la acción en que va. Si ya no le quedaba ninguna, sigue con él en el mismo proceso.
- **Codex:** `turn/steer`.
- **OpenCode, Copilot y Antigravity** no lo reciben a media tarea: les llega al acabar, como antes.
- **Solo viaja así lo que cabe en ese turno:** de la persona, mismo modo, misma IA y modelo, sin imágenes y sin una orden que empiece con `/`. Lo demás es otro turno.
- Es el mismo turno: gasta menos que abrir otro.
- **El principal cuenta cada hilo que acaba** en una o dos frases. Se juntan los que acaban a la vez o mientras él contesta. Sigue el tope de 5 avisos por cada cosa que se le pide, y el último se guarda para el final. Se apaga en Ajustes.

## Consecuencias

- Al detener, lo que la IA no alcanzó a tomar sigue en la cola.
- Lo que la IA ya recibió no se puede retirar.
- Se comprobó con Claude Code 2.1.358 y Codex 0.180.0 instalados y un modelo de mentira. Hay que repetirlo al subir de versión: `cargo test -p motores -- --ignored la_cli_de_verdad_toma_lo_agregado`.
