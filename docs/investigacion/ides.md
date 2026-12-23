# Interfaces de Gemini, Antigravity, VS Code, JetBrains y Kiro

Consultado el 2026-12-23. Se leyó documentación; no se probó ninguna app.

**Marcas:** **O** = oficial, **T** = de terceros, **I** = inferido. El número entre corchetes es el enlace, al final. Las páginas se leyeron con una herramienta que las resume: antes de copiar un texto exacto a la interfaz, abrir la fuente. «Sin confirmar» = no se encontró, no significa que no exista.

## «Kiro Crew» o «Kiro Team»

- El producto es **Kiro Crew** (O [k1]): un agente persistente, de código abierto, que corre en tu máquina o en un servidor propio, con panel web en `localhost:5476`, app de escritorio, CLI, móvil, Slack y Discord.
- Desde el 30-nov-2026 existe **Shared Kiro Crew**: un Crew compartido por un equipo (O [k2]; la versión 0.14.0 lleva la misma fecha, O [k3]).
- Dentro de Crew hay **Bots** (agentes con nombre, memoria y meta propia, O [k4]) y **Crewmate Teams**, que solo agrupa compañeros en la lista (O [k5]).
- **No existe un producto llamado «Kiro Team».** El recuerdo probablemente mezcla «Kiro Crew», «Crew compartido para equipos» y «Crewmate Teams» (I).
- Ojo: Crew ya permite elegir el motor entre Kiro CLI, Claude Code, Codex, OpenCode, goose y otros (O [k6]). Es lo más parecido a Malacate de este grupo.

## 1. Distribución

| App | Siempre a la vista | Se esconde o es opcional |
|---|---|---|
| Gemini web | Menú lateral con «Agente» y «Personalizar»; caja de chat con el modelo abajo (O [g2][g3]) | El rediseño «Neural Expressive» puso el cajón de navegación a pantalla completa; se citó sobre todo en móvil (T [g5]). Ancho y paneles web: sin confirmar |
| Antigravity (app) | Barra lateral con conversaciones agrupadas por estado, fijables (O [a1]); conversación; panel «Overview» arriba a la derecha: Review, Files, Terminal, Plugins, Subagents, Artifacts, Pull Requests… (O [a2]) | Panel lateral con pestañas (artefacto, diff, terminal, subagente, web); se puede maximizar o dividir en dos conversaciones. Overview se oculta si falta espacio; secciones vacías no salen (O [a2]) |
| Antigravity (editor) | Extensiones para VS Code y Visual Studio (estables) y JetBrains, Zed y Xcode (preview) (O [a3]) | La distribución del IDE propio no se revisó |
| `agy` (CLI) | Conversación en terminal; línea de estado configurable (O [a4]) | `/diff`, `/agents`, `/context` abren vistas (O [a5]) |
| VS Code (ventana de agentes) | Barra izquierda: sesiones de todos los proyectos, Automations, Customizations; centro: sesión (O [v1]) | Barra derecha: Files, Changes, Search, Browser, Canvases. Terminal de la sesión. Varias sesiones en rejilla (O [v1]) |
| JetBrains (Air en el IDE) | Ventana «Agent Sessions»: botón New Session y lista (O [j1]) | Se abre desde View > Tool Windows; los pasos del agente quedan plegados bajo «Worked for» (O [j1][j2]) |
| Kiro Crew | Panel con pestañas de chat, Projects y Schedule (O [k1]); además archivos, aprobaciones, memoria, apps y ajustes (O [k7]) | Cada bot tiene su tablero personalizable (O [k4]). Disposición exacta: sin confirmar |

## 2. Modelo, esfuerzo y modo

| App | Modelo | Esfuerzo | Modo | Dónde |
|---|---|---|---|---|
| Gemini web | Auto, Helium, Neon, Carbon (O [g3]) | Low, Medium, High; si eliges modelo a mano arranca en Low (O [g3]) | No hay modos de permiso; «Agent» es una sección aparte (O [g4]) | Abajo en la caja de chat (O [g3], página de Android que incluye la web) |
| Antigravity app | Gemini (Helium, Neon, Carbon, Hydrogen, Argon…), Claude Sonnet 5.5 y Opus 5.5 en planes de pago, y «Orchestrator» (planea con uno, ejecuta con otro) (O [a6]) | Low, Medium, High; Extra (`xhigh`) en algunos (O [a6]) | Preajustes: Request Review, Auto, Turbo, Inherit Global (O [a7]) | Modelo bajo la caja; preajuste también desde la caja (O [a6][a8]) |
| `agy` | `/model` (O [a6]) | Incluido en el modelo | `default`, `accept-edits`, `auto`, `plan`; Shift+Tab cambia (O [a9]) | Comando o teclado |
| VS Code | Selector que separa modelos de Copilot y los de clave propia (T [v7]) | Niveles de razonamiento y tamaño de contexto en el detalle del modelo (T [v7]) | Por motor. Copilot: Manual, Assisted, Allow all. Claude: Ask Before Edits, Edit Automatically, Plan Mode, Auto Mode, Bypass Permissions. Codex: Default Permissions, Auto-Review, Full Access (O [v2]) | En la caja: motor («harness»), agente, modelo y permisos (O [v1][v2]) |
| JetBrains Air | Según el agente; se cambia a media tarea, el agente no (O [j3]) | «Effort», al final del menú de modelo (O [j3]) | Claude: Plan, Ask Permission, Auto-Edit, Full Access. Codex: Chat, Agent, Full Access (O [j5]) | Bajo la caja, junto al modelo (O [j5]) |
| Kiro IDE | Auto y modelos de Claude, entre otros, con multiplicador de créditos (O [k8]) | Aparece «xhigh» en una captura de la web (O [k9]); sin documentar | Supervised, Accept file changes (antes Autopilot), Approve for me (O [k10]) | Menú de permisos en el chat (O [k10]) |
| Kiro Crew | Modelo por agente y por bot; el bot puede usar otro para sus ayudantes (O [k4]) | Sin confirmar | `approval_mode`, por defecto «auto» (O [k11]) | Panel; motor en Settings > Agent Harness (O [k6]) |

## 3. Cuota, créditos y contexto

| App | Cuota y créditos | Contexto |
|---|---|---|
| Gemini | Límite por cómputo que se renueva cada 5 horas hasta un tope semanal; en Settings > Usage Limits; avisa al acercarse; Pro y Ultra compran créditos (O [g1]) | Ventana según plan (32k, 128k, 1M) (O [g1]). Medidor: sin confirmar |
| Antigravity | Grupos separados (Gemini y Claude), cada uno con límite de 5 horas y semanal (O [a6]). Tarjetas con hora de reinicio en Settings > Usage; «View Usage» desde el selector; `/usage` y `agy usage --json`. Interruptor «Enable AI credit overages» (O [a10]). Resalta lo que tenga 20 % o menos (O [a11]) | Indicador opcional de contexto y cuota junto al chat (O [a10]); `/context` (O [a5]) |
| VS Code | % mensual de créditos en el panel de Copilot de la barra de estado; costo por respuesta y por sesión (O [v3]) | Indicador en la caja: desglose de tokens al pasar el cursor y compactar al pulsar (O [v3]) |
| JetBrains Air | Créditos de IA según agente y modelo; Copilot usa tu propia suscripción (O [j3]). `/stats` en Junie (O [j6]). Medidor de cuota: sin confirmar | Indicador tras el primer mensaje, con detalle al pasar el cursor (O [j2]) |
| Kiro | Créditos mensuales con decimales, usados y restantes en el panel de suscripción; medidor en la barra de estado y gasto por mensaje (O [k12]) | IDE: sin confirmar. Crew: compacta solo al 70 % (O [k11]) |

## 4. Varios agentes a la vez

| App | Cómo se ven | Cómo se reparte | ¿Mezcla empresas? |
|---|---|---|---|
| Gemini | Una sola conversación continua de agente, con «Activity» para ver el progreso (O [g4]) | Varias peticiones en paralelo desde Gemini Live (O [g4]) | No se documenta |
| Antigravity | Lista por estado; sección Subagents; `/swarm board` (O [a1][a2][a11]) | Subagentes aislados; `/teamwork` (hitos en paralelo con roles verificadores); `/boost`; `/swarm` (coordinador, tablón común y @menciones) (O [a12]) | Ofrece Gemini y Claude (O [a6]); el subagente solo elige `inherit`, `flash` o `pro` (O [a12]) |
| VS Code | Lista agrupada por espacio de trabajo, «Inbox mode» para lo que pide atención, grupos propios y vista «Done» (O [v4]) | Subagentes en paralelo; la sesión principal junta resultados (O [v5]) | Sesiones con Copilot, Claude o Codex; mezclar motores en una sesión es opcional y viene apagado (O [v6]). No se documenta un agente que delegue en otra empresa (O [v5]) |
| JetBrains Air | Lista que distingue en curso, espera respuesta y resultado sin leer (O [j7]) | Una sesión por tarea; subagentes visibles y detenibles; cola de mensajes reordenable (O [j2]) | Claude, Codex, Copilot, Junie y otros por sesión (O [j3]); la revisión puede usar otro agente y modelo (O [j8]) |
| Kiro Crew | Pestañas, bots con tablero, panel de actividad de subagentes (O [k7][k13]) | Un «conductor» parte la meta, abre una sesión por pieza y comprueba criterios (O [k14]) | Motor por sesión (O [k6]). Motor distinto por compañero es solo una petición abierta (T [k15]) |

## 5. Permisos y modo automático

| App | Cómo funciona |
|---|---|
| Gemini | Pide permiso con un toque o voz antes de enviar mensajes o comprar (O [g4]) |
| Antigravity | **Request Review** (predeterminado en la app): dentro del aislamiento corre sin preguntar. **Auto**: evalúa lo que sale del aislamiento; pasa lo seguro y reversible, pausa lo riesgoso. **Turbo**: todo, sin aislamiento. Las reglas allow/deny/ask ganan siempre (O [a8]). En `agy`, `auto` es el predeterminado donde está disponible (O [a9]) |
| VS Code | Manual es el predeterminado; «Assisted» deja que un modelo evalúe; «Allow all» no pregunta ni en acciones destructivas; el aislamiento es un ajuste aparte (O [v2][v8]) |
| JetBrains Air | Cuatro modos para Claude, tres para Codex; el predeterminado no se publica (O [j5]) |
| Kiro | «Approve for me»: primero tus reglas; lo no cubierto lo juzga un modelo (aprueba, bloquea o pregunta) (O [k10]). En Crew compartido cada aprobación queda a nombre de quien la dio (O [k2]) |

## 6. Worktrees, Git, GitHub, diferencias, terminal y navegador

| App | Worktrees | Git, ramas y diferencias | GitHub | Terminal y navegador |
|---|---|---|---|---|
| Gemini | No | No | No | El agente navega y puedes tomar la pantalla (O [g4]) |
| Antigravity | Modo «New worktree» y subagentes en `branch` (O [a12][a13]) | Fila «Review» con conteo de líneas; diffs en pestañas (O [a2]) | Sección Pull Requests e insignia opcional (O [a1][a2]) | Terminal y navegador propios; pide aprobar descargas (O [a2][a11]) |
| VS Code | Desplegable sobre la caja: **Branch** o **New Worktree** (O [v1]) | «Changes»: Branch, Uncommitted, Session, Last Turn (O [v1]). **Source Control Graph** con commits, ramas, entrantes y salientes (O [v9]) | «Create PR» y «Agent merge» en la barra de título (O [v1]); PR e issues con extensión (O [v9]) | Terminal de la sesión y navegador integrado (O [v1]) |
| JetBrains | «New Local Worktree» con rama base; tras el commit, «Cherry-Pick» (O [j1]). Aplica sobre la rama activa, no la base (O [j9]) | **Log**: ramas a la izquierda, grafo al centro, archivos y detalle a la derecha; ordenar, ocultar merges, colapsar ramas lineales, filtrar por rama, autor, fecha y ruta (O [j10]). Pestaña Worktrees (O [j11]). Comentarios por línea que vuelven al agente (O [j8]) | En Air: sin confirmar | Herramienta Terminal (O [j9]). Navegador en el IDE: sin confirmar |
| Kiro | Sin confirmar en la interfaz | Archivos en el panel (O [k7]). Grafo: sin confirmar | Los bots comentan PR pero no aprueban ni fusionan (O [k4]) | Sin confirmar |

## 7. Ajustes

| App | Secciones confirmadas |
|---|---|
| Gemini | «Usage Limits» (O [g1]), «Notifications» (T [g6]), «Personalizar» en el menú (O [g2]). Lista completa: sin confirmar |
| Antigravity | General, Appearance, Voice, Keyboard Shortcuts, Notifications · Models, Usage, Permissions, Browser · Environments · Account, Feedback · ajustes por proyecto (O [a7]) |
| VS Code | «Customizations» en la ventana de agentes (O [v1]); el resto es el editor de ajustes general. Árbol de secciones: sin confirmar |
| JetBrains | AI > Air > Worktrees (carpeta, límite, borrar), AI > Air > Advanced, AI > Review (O [j2][j9]). Lista completa: sin confirmar |
| Kiro Crew | Account & Settings, Agent Harness, Memory, Chat > Sessions, Secrets (O [k3][k6]) |

## 8. Movimiento

| App | Qué se anima | Duraciones publicadas |
|---|---|---|
| Gemini | Rediseño «Neural Expressive»; la voz pasó a una onda dentro de la caja (T [g5]) | Ninguna encontrada |
| Antigravity | Abejas en `/swarm board` (O [a11]) | Ninguna encontrada |
| VS Code | Ajuste `workbench.reduceMotion` (on, off, auto) que respeta el sistema (O [v10], nota de 2022) | Ninguna encontrada |
| JetBrains | Sin confirmar | Ninguna encontrada |
| Kiro | Sin confirmar | Ninguna encontrada |

## Qué adoptar en Malacate

1. **5 horas y semana por IA, con hora de reinicio.** Gemini y Antigravity ya enseñan así la cuota; es lo que la persona necesita para decidir. En la barra lateral, mostrar la ventana más apretada; en Motores, ambas.
2. **Marcar el origen de cada dato de cuota** (informado o estimado) y admitir «no disponible». La pantalla Motores ya lo hace y muestra Antigravity con un límite «Día»; lo documentado es 5 horas y semana por grupo (Gemini y Claude): corregir la maqueta.
3. **Modelo, esfuerzo y modo juntos bajo la caja**, un solo control por motor, con los nombres propios de cada IA. Así lo hacen Air, VS Code y Antigravity, y evita traducir mal un permiso.
4. **Automático por defecto, con tres resultados: permite, bloquea o te pregunta.** Es el patrón de Kiro «Approve for me»; Antigravity Auto permite o pausa. El bloque grana queda solo para «te pregunta»; las reglas propias ganan siempre.
5. **Anillo de contexto en la caja**, con desglose al pasar el cursor y compactar al pulsar (VS Code, Air). Es pequeño y no compite con el hilo.
6. **Tres estados en la lista de hilos: trabajando, te necesita, listo sin ver**, más «hecho» para archivar (Air, VS Code Inbox). «Te necesita» ya existe: falta el «sin ver».
7. **Panel lateral con pestañas** para diff, terminal, navegador y GitHub, abiertas desde una lista tipo Overview que oculta lo vacío (Antigravity, VS Code). Cubre lo pedido sin añadir pantallas fijas y respeta «una pantalla, un foco».
8. **Vista de ramas y worktrees como el Log de JetBrains, simplificada:** un hilo por rama, con su color de IA, colapsando tramos lineales. Encaja con la idea del hilo que se bifurca.
9. **Comentar una línea del diff y devolverlo al hilo**, con opción de que revise otra IA (Air). Sirve a quien no programa y aprovecha que hay varios motores.
10. **Reparto visible y con reglas editables:** cada subagente muestra IA, modelo y motivo. Nadie en este grupo documenta que un agente delegue solo en otra empresa dentro de una tarea: ahí está el hueco de Malacate (I, según lo revisado; no es una búsqueda de todo el mercado).

## Qué evitar

- **Nombres de modo que no dicen qué pasa** (Turbo, Full Access, Allow all, Bypass). Decir «sin preguntar nada».
- **Un selector que mezcla modelo, motor, agente, arnés y preajuste.** VS Code separa cuatro cosas que una persona sin código no distingue.
- **Cambiar el modelo por detrás.** En Gemini hay quejas de que Auto pisa la elección manual (T [g7]). Todo relevo lleva nudo.
- **Créditos como moneda principal.** Obligan a calcular; mejor % y hora de regreso.
- **Varias formas de paralelismo con nombres distintos** (`/teamwork`, `/boost`, `/swarm`, workflows, subagentes). En Malacate basta hilo y ayudante.
- **Aislamiento aparente:** en VS Code, sesiones separadas sobre la misma carpeta pueden pisarse (O [v6]). Cada hilo que edite, en su worktree.
- **Traer cambios a la rama equivocada:** el cherry-pick de Air usa la rama activa (O [j9]). Decir siempre a qué rama va.
- **Animaciones decorativas.** No hay duraciones que copiar; animar solo el hilo, el nudo y la bifurcación, y respetar «reducir movimiento».

## Sin confirmar

- Duraciones y curvas de animación de todas las apps.
- Gemini web: ancho de la barra, secciones completas de ajustes, medidor de contexto.
- Antigravity: distribución del IDE propio y GitHub más allá de la lista de PR.
- JetBrains: el blog oficial de Air devolvió 403. Se dice que AI Assistant deja de tener soporte el 8-ene-2027 y que Junie vive dentro de Air; las fuentes de terceros se contradicen en la fecha (T [j12]).
- Kiro: medidor de contexto y esfuerzo en el IDE; worktrees, terminal y navegador en Crew.

## Enlaces

- [g1] https://support.google.com/gemini/answer/16275805?hl=en
- [g2] https://gemini.google/release-notes/
- [g3] https://support.google.com/gemini/answer/18648722?hl=en
- [g4] https://blog.google/innovation-and-ai/products/gemini-app/new-gemini-agent/
- [g5] https://9to5google.com/2026/05/19/gemini-app-google-io-2026/
- [g6] https://9to5google.com/2026/07/27/gemini-app-thinking-notifications/
- [g7] https://support.google.com/gemini/thread/482077260/
- [a1] https://antigravity.google/docs/features/
- [a2] https://antigravity.google/docs/side-panel/
- [a3] https://antigravity.google/docs/overview.md
- [a4] https://antigravity.google/docs/cli/statusline/
- [a5] https://antigravity.google/docs/cli/reference/
- [a6] https://antigravity.google/docs/models
- [a7] https://antigravity.google/docs/settings?app=antigravity
- [a8] https://antigravity.google/docs/agent-settings/
- [a9] https://antigravity.google/docs/cli/modes/
- [a10] https://antigravity.google/docs/plans
- [a11] https://antigravity.google/changelog
- [a12] https://antigravity.google/docs/subagents/
- [a13] https://antigravity.google/docs/projects/
- [v1] https://code.visualstudio.com/docs/agents/agents-window
- [v2] https://code.visualstudio.com/docs/agents/run/approvals
- [v3] https://code.visualstudio.com/docs/agents/guides/optimize-usage
- [v4] https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions
- [v5] https://code.visualstudio.com/docs/agents/run/subagents
- [v6] https://code.visualstudio.com/docs/agents/run/agents-window
- [v7] https://visualstudiomagazine.com/articles/2026/10/15/vs-code-1,-d-,142-brings-ai-canvases-tighter-agent-controls-and-a-new-model-picker.aspx
- [v8] https://code.visualstudio.com/docs/agents/run/agent-sandboxing
- [v9] https://code.visualstudio.com/docs/sourcecontrol/overview
- [v10] https://code.visualstudio.com/updates/v1_66
- [j1] https://www.jetbrains.com/help/air/air-in-ides-start-a-session.html
- [j2] https://www.jetbrains.com/help/air/air-in-ides-interact-with-the-agent.html
- [j3] https://www.jetbrains.com/help/air/select-agents-and-models.html
- [j5] https://www.jetbrains.com/help/air/permission-modes.html
- [j6] https://junie.jetbrains.com/docs/junie-in-air.html
- [j7] https://plugins.jetbrains.com/plugin/33314-air
- [j8] https://www.jetbrains.com/help/air/agentic-review.html
- [j9] https://www.jetbrains.com/help/air/review-and-integrate.html
- [j10] https://www.jetbrains.com/help/idea/log-tab.html
- [j11] https://www.jetbrains.com/help/idea/2026.2/use-git-worktrees.html.md/
- [j12] https://shattered.io/jetbrains-air-ide-2026-3-ai-assistant-ends-jan-8-dec-11/
- [k1] https://kiro.dev/docs/crew/
- [k2] https://kiro.dev/blog/crew-for-teams/
- [k3] https://kiro.dev/changelog/crew/0-14/
- [k4] https://kiro.dev/blog/crew-bots/
- [k5] https://kiro.dev/changelog/crew/0-8/
- [k6] https://kiro.dev/docs/crew/features/agent-backends/
- [k7] https://kiro.dev/docs/crew/interfaces/
- [k8] https://kiro.dev/docs/models/available-models/
- [k9] https://kiro.dev/
- [k10] https://kiro.dev/changelog/ide/1-4-154/
- [k11] https://kiro.dev/docs/crew/configuration/
- [k12] https://kiro.dev/blog/new-pricing-plans-and-auto/
- [k13] https://kiro.dev/docs/crew/features/subagents/
- [k14] https://kiro.dev/docs/crew/features/workflows/
- [k15] https://github.com/kirodotdev/KiroCrew/issues/21910
