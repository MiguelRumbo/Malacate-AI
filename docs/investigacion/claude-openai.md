# Interfaces de Claude y OpenAI: qué hacen hoy

- Consultado el 23 de diciembre de 2026. Son productos que cambian cada semana: revisar antes de copiar un nombre.
- Marcas: **oficial** (documentación o notas del fabricante), **de terceros** (blogs, guías), **inferido** (deducción nuestra).
- No se probó ninguna app: todo sale de páginas leídas. Varias páginas largas se leyeron solo en parte.

## Fuentes

| Clave | Fuente |
|---|---|
| CD | [Claude Code, escritorio](https://code.claude.com/docs/en/desktop) |
| CP | [Claude Code, Proyectos](https://code.claude.com/docs/en/claude-projects) |
| CPA | [Anuncio de Proyectos](https://claude.com/resources/articles/projects-redesigned) |
| CM | [Modos de permiso](https://code.claude.com/docs/en/permission-modes) |
| CI | [Terminal, modo interactivo](https://code.claude.com/docs/en/interactive-mode) |
| CC | [Comandos](https://code.claude.com/docs/en/commands) |
| CW | [Claude Code en la nube](https://code.claude.com/docs/en/claude-code-on-the-web) |
| CV | [Vista de agentes](https://code.claude.com/docs/en/agent-view) |
| CS | [Ajustes de Claude Code](https://code.claude.com/docs/en/settings) y [referencia](https://code.claude.com/docs/en/settings-reference) |
| CU | [Claude unificado (web)](https://claude.com/docs/cowork/overview) |
| CL | [Notas de Claude Desktop](https://claude.com/docs/cowork/changelog) |
| CH | [Ayuda: límites](https://support.claude.com/en/articles/11647753-how-do-usage-and-length-limits-work) |
| GN | [Notas de ChatGPT](https://help.openai.com/en/articles/6825453-chatgpt-release-notes) |
| XL | [Notas de ChatGPT y Codex](https://learn.chatgpt.com/docs/changelog) |
| XA | [App de escritorio](https://learn.chatgpt.com/docs/app) · [atajos](https://learn.chatgpt.com/docs/reference/commands.md) · [ajustes](https://learn.chatgpt.com/docs/reference/settings.md) |
| XP | [Permisos](https://learn.chatgpt.com/docs/permission-modes.md) · [revisión automática](https://learn.chatgpt.com/docs/sandboxing/auto-review.md) |
| XS | [Subagentes](https://learn.chatgpt.com/docs/agent-configuration/subagents.md) |
| XR | [Revisión de código](https://learn.chatgpt.com/docs/code-review.md) · [worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees.md) · [navegador](https://learn.chatgpt.com/docs/browser.md) · [nube](https://learn.chatgpt.com/docs/cloud.md) |
| XC | [Codex CLI, comandos](https://learn.chatgpt.com/docs/developer-commands.md?surface=cli) |
| XU | [Precios y límites](https://learn.chatgpt.com/docs/pricing.md) |

## 1. Distribución

| App | Siempre a la vista | Se abre o se esconde | Marca y fuente |
|---|---|---|---|
| Claude web | Barra lateral con Recientes, Proyectos, Personalizar; caja de escribir abajo | Archivos creados aparecen junto a la conversación. En la experiencia unificada ya no se elige entre Chat y Cowork | oficial (CU) |
| Claude Code escritorio | Barra lateral de sesiones (**+ New**, agrupar, archivadas) y chat | Paneles **Changes, Browser, Terminal, Files, Plan, Background tasks**, subagente; tarjetas **Environment, Changes, Context** que se ocultan | oficial (CD) |
| Proyectos de Claude Code | Conversación principal (coordinador) | Panel **Overview** al lado, con pestañas **Threads** y **Context**; con el panel cerrado, su botón muestra un punto si un hilo espera | oficial (CP) |
| Claude Code en la nube | Sesiones en la barra lateral | Panel con tarjeta **Changes** (+42 −18) que abre las diferencias | oficial (CW) |
| Claude Code terminal | Una columna: conversación, caja y línea de estado con el modo | `/diff`, `/tasks`, lista de pendientes (Ctrl+T) | oficial (CI, CC, CM) |
| ChatGPT web | Barra lateral con chats y proyectos; **Space** sustituyó a Library | Desde el 14 dic ya no hay pestañas Chat y Work separadas | oficial (GN) |
| Codex escritorio (dentro de la app de ChatGPT) | Barra lateral (Ctrl+B) y chat | Panel inferior (Ctrl+J), terminal, árbol de archivos, pestaña de revisión, navegador; vista completa o dividida | oficial (XA) |
| Codex web/nube | Se elige **Work in > Cloud** al iniciar el chat | Archivos cambiados, commit o PR | oficial (XR). Distribución exacta: sin confirmar |
| Codex CLI | Una columna y línea de estado configurable (`/statusline`) | Barra lateral propia; Ctrl+X y `o` oculta ambas | oficial (XC, XL) |

### Proyectos de Claude Code, lo más cercano a Malacate

| Aspecto | Cómo es | Marca |
|---|---|---|
| Reparto | La conversación contesta lo rápido, manda lo nuevo a un hilo nuevo o existente, y a veces solo propone (**Suggested threads**, con flecha para iniciar cada uno y botón para todos) | oficial (CP) |
| Estados de hilo | **Ready for review, Waiting on you, Working, Landing, Idle, Resolved** | oficial (CP) |
| Abrir y detener | Clic en el hilo lo abre en el panel, con caja propia. **Stop** ocupa el lugar de enviar. **Pause** detiene todo el proyecto | oficial (CP) |
| Permisos | El aviso vive dentro del hilo; decir «adelante» en la conversación principal no lo destraba | oficial (CP) |
| Ajustes del proyecto | **General, Environment, Usage, Memory, Advanced**; modelo del coordinador aparte del modelo y esfuerzo de los hilos | oficial (CP) |

## 2. Caja de escribir

| App | Modelo y esfuerzo | Modo | Adjuntos, `/`, `@` | Marca |
|---|---|---|---|---|
| Claude web | Selector de modelo (sigue «en el mismo lugar») | **Manual / Auto** abajo de la caja | **+** abre adjuntos, conectores, **Research** | oficial (CU). Posición exacta del selector: sin confirmar |
| Claude Code escritorio | Un menú de modelo con sección **Effort** (Ctrl+Shift+I, Ctrl+Shift+E). Fila bajo la caja: modo, modelo y esfuerzo, anillo de uso; **+** y micrófono dentro de la caja | **Manual, Accept edits, Plan, Auto, Bypass permissions** (Ctrl+Shift+M) | **+**: **Add files or photos, Slash commands, Permission mode, Add folder, Connectors, Plugins**; `@` archivos; Tab acepta la sugerencia gris | oficial (CD; el cambio de fila del 22 dic se vio en un resumen de CL) |
| Claude Code terminal | `/model` (flechas cambian el esfuerzo), `/effort` de `low` a `max` | Shift+Tab rota; `⏵⏵ auto mode on`, `⏸ plan mode on` | `/`, `@` archivos, `!` comando; Enter encola, Esc interrumpe | oficial (CC, CM, CI) |
| Claude Code nube | `/model` y `/effort` con argumento | **Accept edits, Plan, Auto** | comandos de texto | oficial (CM, CW) |
| ChatGPT web | El nombre del modelo en la caja abre un deslizador; niveles **Medium, High, Extra High** | no aplica en chat | Tab acepta la sugerencia (Pro) | oficial (GN) |
| Codex escritorio | Control de modelo y esfuerzo bajo la caja | Bajo la caja: **Approve for me / Ask for approval** (y **Full access**); **Worktree** se elige ahí mismo al crear el chat | ajuste: un mensaje durante la tarea la dirige o espera turno | oficial (XP, XA, XR) |
| Codex CLI | `/model` | `/permissions`, `/plan` | `@` archivos, `!` comando; Enter dirige el turno, Tab encola | oficial (XC) |

## 3. Límites y contexto

| App | 5 horas y semana | Contexto | Al agotarse | Marca |
|---|---|---|---|---|
| Claude (web, escritorio) | **Settings > Usage**: barras de sesión de 5 h y semanal, tiempo restante, hora de reinicio semanal; en Max y Ultra, semana aparte para Fable. Uso compartido entre web, escritorio y Code | Medidor bajo la caja, desglosado por categoría; anillo para el uso del plan | Con créditos activos se sigue pagando (**Now using credits**) | oficial (CH, CD) |
| Claude Code terminal | `/usage` | `/context`: cuadrícula de colores con sugerencias | `Usage limit reached · limit resets 3:45pm`; puede cerrar el paso en curso (`wrapping up`) y **continúa solo** al reiniciarse, se puede cancelar | oficial (CC, CI) |
| Proyectos | **Usage** en ajustes: tokens por hilo y de la conversación | Cada hilo se compacta solo | El hilo espera y sigue solo; interruptor **Continue threads automatically when usage limits reset**, encendido de fábrica | oficial (CP) |
| ChatGPT | **Settings > Usage**, una sola bolsa para Chat y Codex desde el 14 dic | sin confirmar | Se puede seguir en texto con Instant | oficial (GN, XU) |
| Codex | Panel en chatgpt.com/codex/settings/usage, `/status`, `/usage`. Plus y Business: ventana de 5 h y posible semanal; **Pro hoy no tiene ventana de 5 h** | `/status` muestra tokens usados; en la app de escritorio, sin confirmar | El panel dice cuándo reinicia; créditos o reinicio ganado | oficial (XU, XC). Aviso sobre la caja con opciones: de terceros ([guía](https://www.testmuai.com/blog/codex-usage/)) |

## 4. Agentes en paralelo

| App | Cómo se ven | Abrir y detener | Marca |
|---|---|---|---|
| Claude Code escritorio | Panel **Background tasks** (subagentes, comandos, flujos); sesiones en vista dividida o ventana nueva | Clic abre su salida o lo detiene | oficial (CD) |
| Proyectos | Tarjeta en la conversación y fila agrupada por estado | Ver sección 1 | oficial (CP) |
| `claude agents` (terminal) | Una lista por estado; icono animado = trabaja, amarillo = te espera, verde = terminó, rojo = falló, gris = detenido | Espacio asoma y responde sin entrar; Enter entra; Ctrl+X detiene y otra vez borra | oficial (CV) |
| Codex escritorio | Actividad en el chat y panel **Subagents** con estado | Se abre el hilo del subagente; para detenerlo se le pide a Codex (la documentación no describe botón) | oficial (XS) |
| Codex CLI | `/subagents`, `/agents` (centro de mando) | El aviso de permiso dice de qué hilo viene; `o` lo abre | oficial (XS, XC) |

## 5. Permisos

| App | Cómo pide | Modo automático | Marca |
|---|---|---|---|
| Claude web | Conectores: **Needs approval / Always allow / Always ask** | **Auto** revisa antes de actuar; puede ser el valor inicial en Pro, Max, Ultra y Team | oficial (CU) |
| Claude Code | Tarjeta con botones; en navegador **Allow once, Allow for this session, Always allow, Deny**. Entre proyectos: **Allow once, Always allow, Deny** | Un clasificador revisa cada acción y frena lo riesgoso (`curl \| bash`, `push --force`, despliegues). Lo frenado queda en **Recently blocked** de `/permissions`. 3 frenos seguidos o 20 en total pausan el modo y vuelve a preguntar. Hilos de proyecto corren en auto | oficial (CM, CD, CP) |
| Codex | Controles bajo la caja; **Yes, allow / Cancel** para activar la revisión | **Approve for me**: un revisor aparte aprueba o niega; el chat muestra **Auto-review approved / denied**. 3 negaciones seguidas detienen el turno. Valor inicial en escritorio | oficial (XP). Etiquetas de los botones de cada aviso: sin confirmar |

## 6. Cambios, navegador, terminal y vista previa

| Tema | Claude Code | Codex | Marca |
|---|---|---|---|
| Diferencias | Se abren desde el conteo `+12 −1`; comentar línea con **+** | Alcances **Unstaged, Staged, Commit, Branch, Last turn**; preparar o revertir por todo, archivo o bloque; comentar línea | oficial (CD, XR) |
| PR | Menú con **Auto-fix, Merge when ready** | Descripción, archivos, comentarios y revisiones; **Comment, Approve, Request changes** | oficial (CD, XR) |
| Navegador | Panel con servidores de desarrollo, seleccionar un elemento, **Auto-verify changes** | **Annotate**: clic o área, se escribe el comentario; **Adjust** previsualiza color, texto, espacio | oficial (CD, XR) |
| Terminal | Panel con pestañas (Ctrl+`) | Panel (Ctrl+`) | oficial (CD, XA) |
| Worktrees | Carpeta y prefijo de rama en ajustes | **Hand off** entre local y worktree, **Create branch here**; guarda los 15 más recientes y toma una copia antes de borrar | oficial (CD, XR) |

## 7. Ajustes

| App | Secciones | Marca |
|---|---|---|
| Claude web | **Usage, Capabilities, Your Claude** (instrucciones); Personalizar (conectores, skills, plugins) va en la barra lateral. Lista completa: sin confirmar | oficial (CU, CH) |
| Claude Code escritorio | **Settings > Code**: sugerencias, permitir bypass, navegador, archivado automático, carpeta de worktrees, prefijo de rama, control remoto | oficial (CD) |
| Codex / ChatGPT escritorio | **General, Profile, Keyboard Shortcuts, Notifications, Appearance, Pets, Browser, Computer Use, Personalization, Suggested prompts, Archived chats** | oficial (XA) |

## 8. Movimiento

Ninguna fuente oficial publica duraciones ni curvas de estas apps. Los números que circulan son de clones hechos por terceros y no se incluyen.

| Qué se mueve | Dato | Marca |
|---|---|---|
| Claude Code terminal | Indicador giratorio con verbos cambiantes y un consejo debajo; brillo que recorre el texto y destellos. **Reduce motion** (`prefersReducedMotion`) los reduce o apaga | oficial (CS) |
| Agentes | Solo el icono de «trabajando» se anima | oficial (CV) |
| Codex CLI | Sin redibujo del cronómetro si las animaciones están apagadas; cada grupo de herramientas muestra solo la última etiqueta | oficial (XL) |
| ChatGPT | El contenido interactivo aparece por partes; la respuesta puede empezar antes de terminar de pensar | oficial (GN) |
| Texto que llega, «pensando», apertura de paneles en web y escritorio | Sin confirmar | sin fuente |

## Qué adoptar en Malacate

1. **Fila de control en la caja: IA y modelo, esfuerzo, modo, y anillo de uso.** Ambas familias la pusieron ahí; hoy nuestra caja solo tiene la IA. El esfuerzo va en el mismo menú que el modelo, con los niveles que dé cada motor.
2. **Tres modos con nombre propio: Auto, Preguntar, Plan**, con Auto de inicio y cada adaptador traduciendo al de su CLI. Choca con RNF-03 y con `permisos` («sin regla, pregunta»): hay que decidirlo y anotarlo antes de construir.
3. **«Frenado» como estado visible en Auto**: lista de lo bloqueado con «permitir una vez», y pausa del modo tras varios frenos. Así Auto no es una caja negra para quien no programa.
4. **Uso por motor con las ventanas que de verdad tenga** (sesión, semana, modelo aparte, o ninguna) y su hora de reinicio; nunca dos barras fijas. Codex Pro no tiene la de 5 horas.
5. **Contexto usado, separado de la cuota**: un medidor pequeño en la caja del hilo que se abre en desglose. Hoy no está en el diseño.
6. **Lista de hilos agrupada por estado** (Te necesita, Listo para revisar, Trabajando, En pausa, Terminado) como panel que se oculta, con punto grana en su botón. Acompaña a «Te necesita» sin sustituirlo.
7. **Abrir un hilo al lado, con su propia caja y «Detener» en el lugar de «Enviar»**; además un «Pausar proyecto» que detenga todo.
8. **Seguir solo al reiniciarse la cuota, visible y cancelable** («Sigue a las 18:40 · cancelar»), con interruptor por proyecto. Ya está en «Cuando algo se detiene»; falta el cancelar.
9. **Cambios con alcances** (último turno, sin guardar, toda la rama) y comentario sobre una línea o sobre un elemento de la vista previa que se manda como siguiente mensaje.
10. **Movimiento mínimo y con interruptor**: solo se anima lo que está trabajando (la punta del hilo), y «reducir movimiento» lo deja quieto. Las duraciones las decidimos nosotros.

## Qué evitar

- **Tres lugares distintos para el uso** (anillo, ajustes, línea de estado) y que el anillo cambie de significado entre versiones: en Claude Code escritorio, según la distribución, muestra plan o contexto (oficial, CD).
- **Cinco o seis modos de permiso con nombres técnicos** (`dontAsk`, `bypassPermissions`). Para nuestro público, tres.
- **Permiso escondido dentro de un hilo** sin poder contestarlo desde arriba, como en Proyectos. Nuestra lista «Te necesita» ya lo resuelve.
- **Topes que son solo una petición**: en Proyectos, «máximo dos hilos» dicho en el chat no es un límite real. El nuestro (RF-32) debe cumplirlo la app.
- **Borrar un worktree al borrar su fila**: `claude agents` lo hace aun con cambios sin guardar (oficial, CV). RF-36 lo prohíbe.
- **Subagentes sin botón de detener**, donde hay que pedírselo a la IA.
- **Muchos paneles a la vez**. Uno al lado de la conversación basta para «una pantalla, un foco».
