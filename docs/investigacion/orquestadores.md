# Orquestadores de agentes de código: cómo resuelven lo que Malacate necesita

Consultado el 23 de diciembre de 2026. Solo documentación, repositorios e issues; no se instaló ni se probó ninguna app.

**Cómo leer las marcas**

- **Oficial**: lo dice la documentación, el README o las notas de versión del producto.
- **De terceros**: lo dice un usuario (issue, foro) o una página ajena. Es un reporte, no un hecho comprobado.
- **Inferido**: conclusión mía a partir de lo anterior.

Palabras: un **worktree** es una copia aparte de la carpeta del proyecto, con su propia rama, para que dos IAs no se pisen. Un **pull request (PR)** es la propuesta de unir esos cambios. Los **checks** son las pruebas automáticas que GitHub corre sobre el PR.

## Las apps

| App | Qué es | Dato útil | Marca y enlace |
|---|---|---|---|
| Orca | App de escritorio y móvil, un worktree por tarea, decenas de agentes | La más completa; publica versiones casi a diario | Oficial: [README](https://github.com/stablyai/orca), [versiones](https://github.com/stablyai/orca/releases) |
| oxi | App nativa en Rust; cambiar de IA a media conversación, equipos y enrutador | La más parecida a la idea de «motores intercambiables» | Oficial: [README](https://github.com/maziluiosif/oxi) |
| Noyce | Worktrees, PR, uso y límites, relevo al agotarse una IA | Casi el mismo problema que Malacate; proyecto nuevo y pequeño | Oficial: [README](https://github.com/NoyceDev/noyce) |
| T3 Code | Escritorio, web y móvil; subagentes de otra IA | Buena referencia de uso, permisos y varios repos | Oficial: [documentación](https://github.com/pingdotgg/t3code/tree/main/docs/user) |
| Conductor | App de Mac (y nube), workspaces con pestaña Checks | Referencia de «listo para unir» | Oficial: [documentación](https://www.conductor.build/docs) |
| Paradev (antes Superset) | Worktrees paralelos, navegador, PR | Superset cambió de nombre | Oficial: [README](https://github.com/ParadevAI/Paradev) |
| Codex (dentro de ChatGPT de escritorio) | App de un fabricante | Mejor cuidado de worktrees y revisión de PR | Oficial: [worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees.md), [revisión](https://learn.chatgpt.com/docs/code-review?surface=app) |
| Claude Code Desktop | App de un fabricante | Navegador, permisos y auto-archivo bien documentados | Oficial: [documentación](https://code.claude.com/docs/en/desktop) |
| Antigravity | App de un fabricante (Google) | Referencia de su propia cuota y permisos | Oficial: [documentación](https://antigravity.google/docs/overview/) |
| GitKraken, GitHub Desktop, GitHub web | Herramientas de Git | Solo ramas, worktrees y PR | Ver temas 1 a 3 |

Aparte: Vibe Kanban anunció que cierra (oficial: [README](https://github.com/BloopAI/vibe-kanban)). Emdash y cmux se miraron por encima y no aportan nada distinto para este informe (inferido).

## 1. Worktrees visuales

| App | Cómo se ven y su estado | Limpieza | Marca y enlace |
|---|---|---|---|
| Orca | Tarjetas en la barra lateral, anidables (padre e hijos), progreso al crear | Borrar quita carpeta y rama con confirmación; hay «Force Delete» y opción de forzar siempre | Oficial: [worktrees](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/model/worktrees.mdx) |
| Codex | Se elige «Worktree» al empezar el chat; «Hand off» lo pasa a la carpeta local | Guarda 15; borra al archivar o al pasar el límite; **guarda una copia antes de borrar y ofrece restaurar** | Oficial: [worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees.md) |
| Claude Code Desktop | Casilla al crear la sesión; desactivado por defecto | Auto-archiva al unir o cerrar el PR; «Archive anyway» descarta cambios sin guardar; borra a los 30 días si está limpio | Oficial: [escritorio](https://code.claude.com/docs/en/desktop) |
| Conductor | Un workspace por tarea; título del PR o nombre de rama | Archivar y restaurar desde «History»; puede archivar solo al unir el PR | Oficial: [documentación completa](https://www.conductor.build/llms-full.txt) |
| Antigravity | «New Worktree» por conversación, también en varios repos | El agente limpia los de sus subagentes | Oficial: [projects](https://antigravity.google/docs/projects/), [blog](https://antigravity.google/blog/google-io-2026-feature-deep-dive/) |
| GitKraken | Fila «WIP» (trabajo sin guardar) por worktree **sobre el grafo**, con el logo del agente y su estado; etiqueta «PR unido» = se puede borrar | Quitar, o quitar y borrar rama (no se puede deshacer) | Oficial: [worktrees](https://help.gitkraken.com/gitkraken-desktop/worktrees/) |
| GitHub Desktop 3.6 | Menú «Worktree» entre repositorio y rama | Confirma; si hay cambios sin guardar ofrece borrar a la fuerza | Oficial: [documentación](https://docs.github.com/en/desktop/making-changes-in-a-branch/managing-worktrees-in-github-desktop) |

| Qué falla según usuarios (de terceros) | Enlace |
|---|---|
| Codex: la limpieza automática borró a la fuerza worktrees de chats activos (Windows, abierto) | [openai/codex#62410](https://github.com/openai/codex/issues/62410) |
| Codex CLI: borrar un worktree puede perder archivos nuevos con cierta configuración de Git (abierto) | [openai/codex#66097](https://github.com/openai/codex/issues/66097) |
| Claude Code: worktrees abandonados tras un cierre inesperado nunca se limpian (abierto) | [claude-code#26725](https://github.com/anthropics/claude-code/issues/26725) |
| Orca: no se puede archivar, solo borrar o «dormir»; se acumulan | [orca#19673](https://github.com/stablyai/orca/issues/19673) |
| Orca: ocupan disco y piden poder no crearlos | [orca#13846](https://github.com/stablyai/orca/issues/13846) |
| T3 Code: la limpieza no quitaba worktrees cuya rama cambió de nombre (cerrado) | [t3code#17813](https://github.com/pingdotgg/t3code/issues/17813) |
| Vibe Kanban: piden limpieza automática configurable | [vibe-kanban#765](https://github.com/BloopAI/vibe-kanban/issues/765) |

Inferido: ninguna de las revisadas documenta un aviso del tipo «este trabajo lleva días parado con archivos sin guardar». Malacate ya lo tiene dibujado en la pantalla Cambios.

## 2. Proyectos Git: varios repos, ramas y grafo

| App | Varios repos | Ramas y grafo | Marca y enlace |
|---|---|---|---|
| T3 Code | Un proyecto puede tener varios repos; los detecta solos | Diff, commit, push y PR con un botón | Oficial: [varios repos](https://github.com/pingdotgg/t3code/blob/main/docs/user/multi-repo-projects.md) |
| Antigravity | Un proyecto con varios repos; worktree en cada uno | No confirmado | Oficial: [projects](https://antigravity.google/docs/projects/) |
| Orca | Proyectos multi-repo | Tiene «Git Graph» (según sus issues); usuarios reportan columnas cortadas y fechas truncadas | Oficial: [multi-repo](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/model/multi-repo-projects.mdx). De terceros: [#50801](https://github.com/stablyai/orca/issues/50801), [#78416](https://github.com/stablyai/orca/issues/78416) |
| GitKraken | Un grafo por repo (inferido) | Grafo de commits con worktrees, agentes y PR en la misma vista | Oficial: [anuncio 12.4](https://www.gitkraken.com/blog/gitkraken-desktop-12-4-see-every-agent-approve-every-change) |
| GitHub web | No aplica | Ramas en pestañas «Yours, Active, Stale, All»; «Stale» = 3 meses sin cambios, sirve para decidir qué borrar | Oficial: [ramas](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-branches-in-your-repository/viewing-branches-in-your-repository) |

Inferido: el grafo de commits es útil para quien sabe Git. Para el dueño, lo que responde «¿qué falta por unir?» es una lista por estado, como las pestañas de GitHub, no el grafo.

## 3. GitHub dentro de la app

| App | ¿Vista propia o página web? | Qué permite | Marca y enlace |
|---|---|---|---|
| Codex | **Propia** («Code Review») | Resumen (descripción, actividad, comentarios, checks) y Cambios; marcar visto; «Submit review». Ojo: los comentarios de línea se publican al instante | Oficial: [revisión](https://learn.chatgpt.com/docs/code-review?surface=app) |
| Orca | Propia, con botón para abrir en navegador | Checks, revisiones, comentarios e issues; enviar fallos al agente. Para enviar la revisión abre GitHub | Oficial: [github](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/review/github.mdx) |
| Conductor | Propia (pestaña «Checks») | Estado de Git, CI, despliegues, comentarios y pendientes; puede frenar la unión si algo falta | Oficial: [checks](https://www.conductor.build/docs/reference/checks) |
| Claude Code Desktop | Propia, resumida | Estado de CI; «Auto-fix» de fallos y comentarios; «Merge when ready» | Oficial: [escritorio](https://code.claude.com/docs/en/desktop) |
| T3 Code, Noyce, Paradev | Propia | Revisar y unir PR; T3 y Noyce incluyen issues | Oficial: [T3](https://github.com/pingdotgg/t3code/blob/main/docs/user/source-control.md), [Noyce](https://github.com/NoyceDev/noyce), [Paradev](https://github.com/ParadevAI/Paradev) |
| GitKraken | **Web aparte** (gitkraken.dev) | Revisar, archivos vistos, resumen con IA | Oficial: [anuncio 12.4](https://www.gitkraken.com/blog/gitkraken-desktop-12-4-see-every-agent-approve-every-change) |
| GitHub web | Es la referencia | Pestaña de checks, «Viewed» por archivo, revisión Comentar / Aprobar / Pedir cambios | Oficial: [revisar](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/reviewing-proposed-changes-in-a-pull-request), [checks](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/about-status-checks) |

Dos trampas de GitHub que la app debe explicar (oficial, mismos enlaces): un check «omitido» cuenta como aprobado, y «Pedir cambios» no impide unir si el repo no exige revisiones.

## 4. Navegador dentro de la app

| App | Señalar un elemento para la IA | Sesiones | Marca y enlace |
|---|---|---|---|
| Orca | «Design Mode»: manda HTML, estilos, recorte de imagen y archivo de origen si se conoce; varias notas; dibujar sobre la captura | Perfiles; importa cookies de Chrome | Oficial: [design mode](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/browser/design-mode.mdx), [perfiles](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/browser/profiles.mdx) |
| Codex | «Annotate»: clic o arrastrar área; «Adjust» cambia fuente, espacio y color con vista previa | Perfil separado del navegador personal | Oficial: [navegador](https://learn.chatgpt.com/docs/browser?surface=app) |
| Claude Code Desktop | Selector de elemento; verifica solo sus cambios | «Keep cookies» opcional; pide permiso para sitios externos fuera de Auto | Oficial: [escritorio](https://code.claude.com/docs/en/desktop) |
| T3 Code | Selector, anotaciones y grabación; el agente maneja las pestañas | Perfiles; copia cookies de Chrome, Safari, Firefox | Oficial: [browser](https://github.com/pingdotgg/t3code/blob/main/docs/user/browser.md) |
| oxi | Navegador compartido con el agente, con errores de consola y red | No confirmado | Oficial: [README](https://github.com/maziluiosif/oxi) |

| Qué falla (de terceros) | Enlace |
|---|---|
| Codex: desde la segunda anotación ya no llega al chat (abierto) | [codex#29407](https://github.com/openai/codex/issues/29407) |
| T3: el agente y el panel mostraban páginas distintas en la misma pestaña (cerrado) | [t3code#16901](https://github.com/pingdotgg/t3code/issues/16901) |
| T3: un inicio de sesión que en Chrome funciona no termina en el navegador interno (cerrado) | [t3code#37739](https://github.com/pingdotgg/t3code/issues/37739) |
| Paradev: piden abrir enlaces en el navegador del sistema | [paradev#4284](https://github.com/ParadevAI/Paradev/issues/4284) |

## 5. Uso y límites de cada IA

| Fuente | Qué existe de verdad | Marca y enlace |
|---|---|---|
| Antigravity | Cuota **por grupo de modelos** (Gemini Flash, Gemini Pro, Claude y GPT); cada grupo tiene límite de **5 horas y semanal**, con hora de reinicio (`agy usage`) | Oficial: [usage](https://antigravity.google/docs/cli/commands/usage/) |
| Claude | Ventanas de sesión y semanal; además límites por modelo (Opus, Sonnet). Claude Code entrega 5 horas y semana a la línea de estado | Oficial: [costos](https://code.claude.com/docs/en/costs), [statusline](https://code.claude.com/docs/en/statusline#rate-limit-usage) |
| Orca | 5 horas, día, semana; aviso al pasar 80 %; «no disponible» distinto de cero | Oficial: [usage tracking](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/agents/usage-tracking.mdx) |
| T3 Code | Muestra lo **restante**, reinicio y hora de la última consulta; pide permiso para leer la cuenta de cada IA | Oficial: [usage](https://github.com/pingdotgg/t3code/blob/main/docs/user/usage.md) |
| Noyce | Cada número lleva etiqueta de confianza: una estimación nunca parece exacta | Oficial: [README](https://github.com/NoyceDev/noyce) |

| Qué falla (de terceros salvo nota) | Enlace |
|---|---|
| T3: cuota de Antigravity desaparece, se duplica o pide iniciar sesión ya iniciada | [#41973](https://github.com/pingdotgg/t3code/issues/41973), [#47957](https://github.com/pingdotgg/t3code/issues/47957), [#50247](https://github.com/pingdotgg/t3code/issues/50247) |
| Orca: la cuota de Antigravity no aparecía en Windows | [#51717](https://github.com/stablyai/orca/issues/51717) |
| Noyce: avisaba «límite alcanzado» solo porque la frase salía en un texto (corregido en 2.4.3, oficial) | [versiones](https://github.com/NoyceDev/noyce/releases) |
| Claude: se agota el límite mucho antes de lo esperado | [#16157](https://github.com/anthropics/claude-code/issues/16157), [#38335](https://github.com/anthropics/claude-code/issues/38335) |
| Codex: el consumo por mensaje cambió de golpe (cerrado) | [#28879](https://github.com/openai/codex/issues/28879) |

**Choque con nuestro diseño:** la pantalla Motores muestra para Antigravity un solo medidor «Día», «estimado», que «se reinicia a medianoche». Según la documentación oficial eso no es así: hay 5 horas y semana, por grupo de modelos.

## 6. Varios agentes y mezcla de IAs: quién decide

| App | Cómo mezcla | Quién decide la IA | Marca y enlace |
|---|---|---|---|
| oxi | Orquestador con líder y trabajadores de varios proveedores; enrutador por turno | El enrutador (prefiere modelos con estrella y con cuota) o tú en el chat: «usa Codex para esto» | Oficial: [README](https://github.com/maziluiosif/oxi) |
| T3 Code | Cambiar de modelo a media conversación; delegar a otra IA; aprobaciones del subagente suben al padre | El agente padre o tú | Oficial: [subagentes](https://github.com/pingdotgg/t3code/blob/main/docs/user/subagents.md), [relevo](https://github.com/pingdotgg/t3code/blob/main/docs/user/portable-handoffs.md) |
| Noyce | Un clic pasa el chat a otra IA con un resumen **que puedes leer y editar** | Tú | Oficial: [README](https://github.com/NoyceDev/noyce) |
| Orca | Un agente reparte a trabajadores en sus worktrees (experimental) | El agente coordinador o tú (`--agent`) | Oficial: [orchestration](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/cli/orchestration.mdx) |
| Conductor | Varios agentes en un workspace o en separados | Tú | Oficial: [documentación](https://www.conductor.build/docs) |

Lo que piden los usuarios (de terceros): cambio automático de cuenta al topar el límite ([orca#20512](https://github.com/stablyai/orca/issues/20512)) y una **regla configurable** que elija agente según cuota ([orca#21747](https://github.com/stablyai/orca/issues/21747)).

Qué no viaja en un relevo (oficial, T3): razonamiento, estado de herramientas y adjuntos; el historial se recorta. Conviene que la app diga qué se quedó fuera.

## 7. Permisos y modo automático

| App o motor | Modos | Por defecto | Marca y enlace |
|---|---|---|---|
| Claude Code | Manual, aceptar ediciones, plan, **Auto** (un clasificador revisa), saltar todo | Se recuerda por carpeta; Auto exige ciertos modelos | Oficial: [escritorio](https://code.claude.com/docs/en/desktop) |
| Codex | «Ask for approval», **«Approve for me»** (revisión automática), acceso total | La documentación recomienda empezar preguntando | Oficial, visto solo en el resumen del buscador: [documentación](https://developers.openai.com/codex/) |
| Antigravity | «Request Review», **«Auto»** (con aislamiento), «Turbo» (sin él); listas negar > preguntar > permitir | App: Request Review. CLI: auto desde 1.5.7 | Oficial: [permissions](https://antigravity.google/docs/permissions) |
| Orca | «Yolo» o manual | **Arranca saltándose los permisos** | Oficial: [agentes](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/agents/supported.mdx) |
| T3 Code | Supervisado, aceptar ediciones, Auto, acceso total | **Acceso total** | Oficial: [permisos](https://github.com/pingdotgg/t3code/blob/main/docs/user/permission-modes.md) |
| Noyce | Preguntar, confiar en ediciones, confiar del todo, saltar todo; **por proyecto**, con advertencia | Pregunta al crear | Oficial: [README](https://github.com/NoyceDev/noyce) |

| Qué falla (de terceros) | Enlace |
|---|---|
| Orca solo ofrecía todo o nada; pidieron los modos intermedios (cerrado) | [orca#13081](https://github.com/stablyai/orca/issues/13081) |
| Noyce: reanudar o reiniciar podía reabrir con «saltar todos los permisos» (cerrado) | [#742](https://github.com/NoyceDev/noyce/issues/742), [#753](https://github.com/NoyceDev/noyce/issues/753) |
| Paradev: el modo «aceptar ediciones» de Antigravity volvía a «saltar permisos» (cerrado) | [paradev#10290](https://github.com/ParadevAI/Paradev/issues/10290) |
| T3: un permiso se descartaba sin mostrarse y la tarea se abortaba (cerrado) | [t3code#4795](https://github.com/pingdotgg/t3code/issues/4795) |

Aviso: un worktree separa archivos, **no** es una caja de seguridad (oficial: [Orca](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/agents/supported.mdx), [Paradev](https://github.com/ParadevAI/Paradev)).

## 8. Ajustes y movimiento

| App | Qué ofrece | Marca y enlace |
|---|---|---|
| Orca | Ajustes con buscador, archivo editable y sincronizable; sonidos y avisos por tipo | Oficial: [settings](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/settings.mdx) |
| T3 Code | Paneles sin animación por defecto; 0 a 400 ms si la activas, salvo que el sistema pida reducir movimiento | Oficial: [appearance](https://github.com/pingdotgg/t3code/blob/main/docs/user/appearance.md) |
| Conductor | Ajustes de usuario, y por repositorio que los sustituyen | Oficial: [documentación](https://www.conductor.build/llms-full.txt) |
| oxi | Temas; línea de estado con fase y tiempo, brillo en el borde mientras trabaja | Oficial: [README](https://github.com/maziluiosif/oxi) |

Qué falla (de terceros): animaciones que van muy lentas por escritorio remoto ([orca#23315](https://github.com/stablyai/orca/issues/23315)); el panel derecho pierde cuadros al animar su ancho en conversaciones largas ([t3code#50941](https://github.com/pingdotgg/t3code/issues/50941)); el desplazamiento seguía animado con «reducir movimiento» ([t3code#15953](https://github.com/pingdotgg/t3code/issues/15953)).

## Qué adoptar en Malacate

1. **Copia de seguridad antes de borrar un worktree, con «Restaurar».** Es lo que hace Codex, y los fallos de borrado son el daño más grave que se reporta.
2. **Tres acciones separadas: Pausar, Archivar (recuperable) y Borrar.** En Orca la falta de «archivar» acumula basura o empuja a borrar.
3. **Nunca limpiar solo un trabajo activo, fijado o con archivos sin guardar**, contando también los archivos nuevos. Hay reportes de pérdida por cada caso.
4. **Vista propia de PR con un veredicto en palabras** («Listo para unir» o «Falta: 1 prueba, 1 comentario»), como la pestaña Checks de Conductor, más «Abrir en GitHub». El dueño necesita la respuesta, no la página completa.
5. **Uso real: 5 horas y semana por motor y por grupo de modelos, con hora de reinicio, antigüedad del dato y «no disponible» distinto de 0 %.** Corrige además la pantalla de Antigravity.
6. **Modo automático propio de cada IA por defecto** (Auto en Claude, «Approve for me» en Codex, Auto en Antigravity), nunca «saltar todo», y que no cambie al reanudar o relevar. Es lo que pide el dueño y evita los fallos de Noyce y Paradev.
7. **Relevo con resumen visible y editable, que diga qué no viajó.** Noyce y T3 muestran que es viable; nuestro nudo es el lugar natural.
8. **Reglas de reparto en lenguaje llano y editables** («Codex para pruebas; si Claude pasa de 80 %, seguir con Codex»), y cada decisión explicada en el nudo. Los usuarios de Orca lo están pidiendo.
9. **Señalar en la vista previa: elemento, recorte y nota, varias notas antes de enviar**, con la opción de abrir en el navegador del sistema. Las notas no deben perderse al recargar.
10. **Proyecto con varios repos desde el modelo de datos.** T3 y Antigravity ya lo hacen; cambiarlo después es caro (inferido).

## Qué evitar

- Arrancar con todos los permisos saltados (Orca, T3 Code).
- Botones «forzar siempre» o «archivar de todos modos» que descartan trabajo sin copia.
- Un número de cuota estimado presentado como exacto, o deducir el límite leyendo texto de la conversación.
- Publicar en GitHub un comentario sin que se note que es público e inmediato.
- Hacer del grafo de commits la pantalla principal (inferido: no responde qué decidir).
- Importar las cookies del navegador personal por defecto.
- Animar el ancho de paneles con conversaciones largas, o ignorar «reducir movimiento».
- Dar por hecho que un worktree protege el equipo.

## Huecos que nadie cubre

Todo este apartado es **inferido**: significa «no lo encontré en lo revisado», no que no exista.

- **Git explicado para quien no programa.** Todas hablan de ramas, commits y checks. Ninguna revisada ofrece un resumen del cambio en lenguaje de negocio como pantalla principal (GitKraken y Codex resumen para programadores).
- **Trabajo atascado.** Avisar «3 archivos sin guardar desde el día 19 y nadie lo atiende», con «Retomar» y «Ver qué tiene».
- **Una sola bandeja de «te necesita»** que junte permisos, revisiones, conflictos, checks fallidos y cuota agotada de todas las IAs. Hay avisos y paneles parciales, no esa bandeja en lenguaje llano.
- **Memoria del proyecto compartida y visible** («lo que todas las IAs saben»).
- **El porqué del reparto**: hay enrutadores, pero no se documenta que expliquen cada elección de forma entendible.
- **Un permiso traducido a consecuencias** («descarga código de internet y cambia 2 archivos»), igual para las tres IAs.

## Sin confirmar

- Nada se probó en ejecución: los fallos son reportes y los «cerrados» no se verificaron corregidos.
- Ninguna fuente confirmó cómo muestra la app de Codex el porcentaje de 5 horas y semana.
- Conductor: no encontré documentación sobre navegador ni límites; solo leí parte de su archivo de documentación.
- Claude Code Desktop: el fragmento leído confirma el medidor de uso del plan, no el detalle de sus ventanas.
- Grafo de commits en oxi, Noyce, Conductor, Codex y Antigravity: no confirmado.
- GitHub web: la página de ramas consultada no dice si muestra adelante/atrás, checks o PR; no investigué su grafo de red.
- Cursor y VS Code quedaron fuera.
