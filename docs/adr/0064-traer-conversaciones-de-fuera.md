# 0064: Las conversaciones de fuera entran como hilos, cada una solo a su proyecto

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que no se crucen entre proyectos, que cada una sea un hilo aparte y que él marque cuáles; [Claude] cómo
- Afecta a: motores 0.13.0, hilos 0.31.0, pantalla «Trabajo»

## Contexto y problema

La persona lleva meses hablando con Claude Code, Codex, OpenCode o Copilot. Eso queda en los registros de cada CLI, de todos sus proyectos revueltos. En Malacate todo es por proyecto: traer una donde no va enseñaría a una IA código y decisiones de otro trabajo.

## Opciones consideradas

1. **Retomar la sesión original** con `--resume`. Claude no la encuentra desde otra carpeta, y seguirla cambiaría la de la persona.
2. **Meter todo en el chat del proyecto.** Mezcla conversaciones que no tenían que ver y llena el contexto.
3. **Copiar cada una a un hilo aparte**, de solo lectura hasta que se le escriba.

## Decisión

La 3.

**De quién es cada una.** Lo deciden las carpetas en que se trabajó, que cada CLI anota. Se busca la más honda que sea de un proyecto, o una copia de trabajo suya.

| Sus carpetas | Qué pasa |
|---|---|
| Todas de este proyecto | Se ofrece |
| De ningún proyecto | Se ofrece aparte, con su carpeta: la persona dice si es de aquí |
| De este y de otro | Igual, y dice de cuál más |
| De otro proyecto | No se enseña. Solo se cuenta cuántas hay |

Se vuelve a revisar al traerla, no solo al listarla. Una que ya entró a un proyecto no se ofrece en los demás.

**Qué entra.** Lo que la persona escribió, lo que la IA contestó y qué hizo. Lo que respondieron sus comandos no: ahí suelen estar las claves y pesa más que todo lo demás. Los secretos se tapan igual que en un mensaje. De más de 1,000 mensajes entran los últimos.

**Cómo sigue.** Entra como `Traido`: sin copia del código, para que traer treinta no cree treinta carpetas. Al escribirle nace su copia, y la IA que se elija recibe el paquete con lo de antes y puede leerlo completo (ADR 0059).

**Cómo se lee cada CLI.** Solo lectura, sin abrir el proyecto ni enviar mensajes.

| CLI | De dónde |
|---|---|
| Claude Code | `~/.claude/projects`. Si la persona volvió atrás, cuenta el camino en que quedó |
| Codex | Su `app-server`: `thread/list` y `thread/read` |
| OpenCode | Su base de datos, abierta solo para leer. Su comando lista solo las de una carpeta |
| Copilot | `~/.copilot/session-state` |
| Antigravity | No se ofrece: guarda las suyas en un formato sin publicar |

**Las de Malacate no salen.** Se anota toda sesión que abre, aunque después empiece otra.

## Consecuencias

- Esos registros cambian sin aviso. Si una versión nueva los cambia, esa IA dice que no se pudieron leer y las demás siguen.
- Las de claude.ai y ChatGPT en la web no están en el equipo: no se pueden traer.
- Quitarla de Malacate no toca la original, y se puede traer otra vez.
- Las sesiones que Malacate abrió antes de esta versión y ya reemplazó por otra pueden aparecer en la lista.
