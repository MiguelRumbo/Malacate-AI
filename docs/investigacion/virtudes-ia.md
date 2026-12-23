# En qué es buena cada IA y cómo repartir el trabajo

Consultado el 2026-12-23. Sirve para las reglas de fábrica del módulo [`reparto`](../modulos/reparto.md).

## Cómo leer esto

- **Lo investigó un modelo de Anthropic.** Conviene que otra IA revise las filas donde gana Claude.
- **La evidencia envejece en semanas.** Opus 5.6 y Sonnet 5.6 salieron hacia el 21 de diciembre. «**Vieja**» significa que se midió una versión anterior a la actual.
- **Las páginas se leyeron con un extractor automático.** Antes de publicar una cifra, ábrela en su enlace.
- **Confianza.** Alta: dos mediciones recientes, de quienes no fabrican el modelo, coinciden. Media: una sola, o varias que coinciden solo en parte. Baja: no hay medición directa, es vieja o se contradice.
- **Una misma prueba cambia según el programa que maneja al modelo.** El mismo modelo sacó 21,8 % con uno y 41,2 % con otro en [SWE-Bench ProMax](https://arxiv.org/html/2608.09802v1) (vieja). Casi ninguna cifra de abajo se midió dentro de Claude Code, Codex y Antigravity a la vez.

## Qué ofrece cada una

### Claude Code (Anthropic)

| Modelo | Nombre exacto | Contexto | Para qué lo recomienda Anthropic |
|---|---|---|---|
| Fable 5.2 | `claude-fable-5-2` | 1M | Razonamiento exigente y trabajos muy largos |
| Opus 5.6 | `claude-opus-5-6` | 1M | Programación larga y trabajo de conocimiento; punto de partida sugerido |
| Sonnet 5.6 | `claude-sonnet-5-6` | 1M | Equilibrio entre velocidad e inteligencia; tareas acotadas |
| Haiku 5.5 | `claude-haiku-5-5` | 1M | Gran volumen: clasificar, extraer, enrutar |

Fuentes: [modelos](https://platform.claude.com/docs/en/models/overview), [configuración de Claude Code](https://code.claude.com/docs/en/model-config).

- En Claude Code, la conversación se compacta [cerca de 400K](https://code.claude.com/docs/en/model-config) salvo que se cambie el ajuste.
- El modo `opusplan` [planea con Opus y ejecuta con Sonnet](https://code.claude.com/docs/en/model-config).

### Codex (OpenAI)

| Modelo | Nombre exacto | Contexto por defecto | Para qué lo recomienda OpenAI |
|---|---|---|---|
| GPT-6.3 Astra | `gpt-6.3-astra` | 272K (ampliable a 872K) | Trabajo exigente en código, apps o investigación |
| GPT-6.2 Sol | `gpt-6.2-sol` | 500K (ampliable a 872K) | Programación y escritura diarias, trabajo con varias fuentes |
| GPT-6.1 Terra | `gpt-6.1-terra` | no publicado | Rápido: escritura clara, entender imágenes, usar la computadora |
| GPT-6 Luna | `gpt-6-luna` | no publicado | Volumen: resumir, extraer, código acotado |

Siguen disponibles `gpt-6.2-astra`, `gpt-6.1-sol` y `gpt-6-astra`. Fuente: [modelos de Codex](https://learn.chatgpt.com/docs/models).

### Antigravity (Google, con Claude incluido)

| Modelo | Nombre exacto | Para qué lo recomienda Google |
|---|---|---|
| Orchestrator | `gemini-pro-orchestrator` | Opción recomendada para el desarrollo diario: uno planea y otro ejecuta |
| Gemini 4 Neon | `gemini-4-neon` | Máximo razonamiento: diseño de sistemas, migraciones entre repos |
| Gemini 4 Carbon | `gemini-4-carbon` | Igual que Neon |
| Gemini Helium | `gemini-helium` | Ejecución enfocada, alta frecuencia, subagentes en paralelo |
| Gemini 4 Hydrogen | `gemini-4-hydrogen` | Tareas rápidas del día a día |
| Claude Sonnet 5.5 y Opus 5.5 | `claude-sonnet-5-5-<nivel>`, `claude-opus-5-5-<nivel>` | sin recomendación publicada |

Fuentes: [planes individuales](https://antigravity.google/docs/models), [identificadores](https://antigravity.google/docs/business/models/).

- La documentación para planes individuales dice «hasta 512K» de contexto para Neon y Helium, y no da cifra de los demás. La API de Neon se anuncia con [1M](https://zerohour.day/item/b898a1b2127c5756e1c018cc6a81581a6294cda6) (fuente secundaria).
- Gratis y AI Plus: solo Helium y Hydrogen. Claude exige Pro pagado o Ultra. Argon y 3.8 Flash son solo para empresas.
- **Ojo:** Antigravity también ofrece Claude. «Que revise otra empresa» tiene que mirar quién hizo el modelo, no qué programa lo abre.

## Las mediciones principales

| Prueba | Qué mide | Quién midió, fecha | Resultado |
|---|---|---|---|
| [Terminal-Bench 4.1](https://www.vals.ai/benchmarks/terminal-bench-4-1) | Tareas en terminal (66) | Vals AI, 22 dic | GPT-6.3 Astra 71,7 · Opus 5.6 67,2 · Fable 5.2 66,2 · Gemini 4 Carbon 64,1 · Neon 63,6 · Sonnet 5.6 62,6 · GPT-6.2 Sol 58,1 · Hydrogen 53,5 · Helium 47,0 · Haiku 5.5 35,9 |
| [Terminal-Bench 4.1](https://artificialanalysis.ai/models/claude-opus-5-6) | La misma, otra medición | Artificial Analysis, dic | Opus 5.6 73,2 (en Vals queda segundo; aquí supera lo que se reporta de [Astra, 66,7](https://www.benchleader.com/benchmarks/aa_terminalbench_41)) |
| [FrontierCode 2.0](https://cognition.com/frontiercode) | Código que un mantenedor aceptaría | Cognition (vende un agente de código), 20 dic | Opus 5.6 57,6 · Sonnet 5.6 52,1 · Fable 5.2 50,2 · Gemini 4 Neon 46,2 · GPT-6.3 Astra 44,1 |
| [Vibe Code](https://www.vals.ai/benchmarks/vibe-code) | Construir apps web completas | Vals AI, 22 dic | GPT-6.3 Astra 85,2 · Fable 5.2 83,5 · Sonnet 5.6 83,3 · Opus 5.6 80,5 · Neon 80,2 · GPT-6.2 Sol 79,5 · Haiku 5.5 76,6 |
| [WebDev Arena](https://arena.ai/leaderboard/code/webdev) | Preferencia de personas sobre webs generadas | Arena, 23 dic | GPT-6.3 Astra 1938 · Opus 5.6 1853 · Fable 5.2 1815 · Sonnet 5.5 1771 · Neon 1762 |
| [Web a partir de una referencia](https://arena.ai/leaderboard/code/webdev/reference-based-design) | Igual, imitando un diseño dado | Arena, 23 dic | GPT-6.3 Astra 1983 · Opus 5.6 1871 · Neon y Carbon 1805 |
| [Revisión de código](https://kodus.io/en/best-llms-for-code-review/) | 250 errores conocidos en 30 PR reales | Kodus (vende revisión), 21 dic | Astra 6.3: encuentra 57,6 %, acierta 74,2 % · Fable 5.2: 45,2 / 82,5 · GPT-6.1 Sol: 30,8 / 92,8 · Opus 5.5: 29,2 / 75,3 (vieja) · Sonnet 5.5: 26,4 / 83,5 (vieja) · Gemini 3.8 Flash: 10,4 / 68,4 (vieja) |

Sobre la revisión: Claude Opus 5.5 escribió la primera versión de las respuestas correctas y también hizo de juez, lo que puede sesgar. No hay dato de Opus 5.6, Sonnet 5.6, GPT-6.2 Sol ni Gemini 4. Las diferencias pequeñas no son fiables (el propio autor da unos 20 puntos de variación al remuestrear).

## Ficha por IA

### Claude Code

**Virtudes**
- Código que se puede fusionar: primero y segundo en [FrontierCode](https://cognition.com/frontiercode) (también en la [medición de Artificial Analysis](https://www.benchleader.com/benchmarks/aa_frontiercode_20)). Confianza media.
- Buena relación resultado/costo de API en Sonnet 5.6: 83,3 en [Vibe Code](https://www.vals.ai/benchmarks/vibe-code) en 14 minutos. Confianza media.
- 1M de contexto de fábrica en toda la familia. Confianza alta en la capacidad; la calidad con contextos enormes tiene [poca medición](https://www.benchleader.com/benchmarks).

**Desventajas**
- **Pierde en web y diseño visual** frente a GPT-6.3 Astra por 85 a 112 puntos en [Arena](https://arena.ai/leaderboard/code/webdev/reference-based-design).
- **Haiku 5.5 es flojo en terminal:** 35,9 en [Vals](https://www.vals.ai/benchmarks/terminal-bench-4-1), por debajo de los modelos ligeros de Google.
- Opus 5.6: quienes lo probaron reportan que [pide permiso de más, se desvía, a veces tarda mucho y explica confuso](https://www.mindstudio.ai/blog/claude-opus-5-6-hands-on-review); Anthropic reconoce [exceso de cautela](https://giallostudio.it/en/blog/claude-opus-5-6-system-card-risks-limits). Fuentes secundarias, confianza baja.
- Revisando código, Opus y Sonnet 5.5 (viejas) encontraron la mitad que Astra.
- Gasta cuota: Opus consume [varias veces más que Sonnet](https://support.claude.com/en/articles/14552983-models-usage-limits-in-claude-code). En Pro, Fable [se paga aparte](https://support.claude.com/en/articles/11145838-use-claude-code-with-your-pro-max-or-ultra-plan).

**Elegirla** para implementar cambios que van a la rama principal y para leer mucho de golpe. **No elegirla** como primera opción para el aspecto visual, ni Haiku para automatizar la terminal.

### Codex

**Virtudes**
- GPT-6.3 Astra: primero en [Terminal-Bench de Vals](https://www.vals.ai/benchmarks/terminal-bench-4-1), [Vibe Code](https://www.vals.ai/benchmarks/vibe-code) y [WebDev Arena](https://arena.ai/leaderboard/code/webdev). Confianza alta en web, media en lo demás.
- Encuentra más errores al revisar ([Kodus](https://kodus.io/en/best-llms-for-code-review/)). Sol señala menos, pero casi todo lo que señala es real. Confianza media.
- Luna rinde muchísimos mensajes: [350 a 3.000 cada 5 horas en Plus](https://learn.chatgpt.com/docs/pricing.md).

**Desventajas**
- En código que un mantenedor aceptaría, Astra queda [séptimo](https://cognition.com/frontiercode), 13 puntos bajo Opus 5.6.
- Astra genera errores de hecho: se reporta que entre sus respuestas no correctas de AA-Omniscience [la mayoría eran inventadas](https://dev.to/hamzaahmadaslam/gpt-63-astra-review-openais-comeback-model-and-where-it-still-falls-short-3flk), y que a veces asume tareas que nadie pidió. Fuente secundaria.
- Menos contexto de fábrica (272K en Astra).
- Lento en terminal: 32 minutos por tarea contra 20 de Opus 5.6 en [Vals](https://www.vals.ai/benchmarks/terminal-bench-4-1).

**Elegirla** para frontend, automatización y como revisora. **No elegirla** para preguntas donde un dato inventado cuesta caro sin verificación, ni Astra para volumen.

### Antigravity

**Virtudes**
- Helium es el más rápido de los medidos: 8 minutos por tarea en [Vals](https://www.vals.ai/benchmarks/terminal-bench-4-1) (a cambio acierta 47 %).
- Gemini 4 queda cerca de la cabeza en [investigación web agregada](https://benchlm.ai/leaderboards/search) (Neon segundo) y en [escritura creativa](https://arena.ai/leaderboard/text/creative-writing) (Carbon a 2 puntos del primero).
- Medidores de cuota [separados para Gemini y para Claude](https://antigravity.google/docs/models): sirve de respaldo.

**Desventajas**
- No es primera en ninguna de las pruebas de código de la tabla.
- Sin medición de revisión de código para Gemini 4.
- Hydrogen y Helium aciertan menos que Sonnet 5.6 y GPT-6.2 Sol en terminal.
- No publica cuántos mensajes da la cuota: dice que [depende del trabajo y de la capacidad](https://antigravity.google/docs/plans).
- Su Claude es 5.5, una versión atrás.

**Elegirla** para subagentes rápidos y baratos, como tercera opinión y cuando las otras dos se agoten. **No elegirla** para el cambio más delicado.

Confianza general de esta ficha: baja.

## Tabla tarea → IA

«Alternativa» es qué usar sin cuota en la primera. «Empate» significa que la evidencia no alcanza para elegir.

| Tarea | Primera opción | Alternativa | Motivo | Confianza |
|---|---|---|---|---|
| Planear | Empate: Opus 5.6 / GPT-6.3 Astra | Gemini 4 Neon o Carbon | No hay prueba que mida planear por separado | Baja |
| Implementar | Claude (Opus 5.6 o Sonnet 5.6) | GPT-6.3 Astra | [FrontierCode](https://cognition.com/frontiercode) | Media |
| Refactor grande | Empate | La que tenga más cuota | Las pruebas grandes son viejas: en [SWE Refactor Bench](https://arxiv.org/pdf/2608.23564) solo 5,4 % de los intentos pasó todo (mejor: Opus 5, vieja) y [ProMax](https://arxiv.org/html/2608.09802v1) daba ventaja a GPT-5.2 (vieja) | Baja |
| Depurar | Empate | La que no escribió el código | No se halló comparación de los modelos actuales | Baja |
| Revisar código | GPT-6.3 Astra si construyó otra; Claude Fable 5.2 u Opus si construyó Codex | GPT-6.2 Sol | [Kodus](https://kodus.io/en/best-llms-for-code-review/), [estudio cruzado](https://arxiv.org/abs/2607.21656) (viejo) | Media |
| Frontend y diseño visual | GPT-6.3 Astra | Opus 5.6 | [Arena](https://arena.ai/leaderboard/code/webdev/reference-based-design) y [Vibe Code](https://www.vals.ai/benchmarks/vibe-code). Miden webs generadas, no diseño en un lienzo | Media-alta |
| Terminal y automatización | Empate: Astra / Opus 5.6 | Sonnet 5.6 | Vals y Artificial Analysis no coinciden en el primero | Media |
| Investigación web | GPT-6.3 Astra | Gemini 4 Neon | [BenchLM](https://benchlm.ai/leaderboards/search) mezcla varias pruebas; la [Search Arena](https://arena.ai/leaderboard/search) va atrasada (20 nov, sin estos modelos) | Baja |
| Contexto muy largo | Claude | Gemini 4 Neon; Sol ampliado a 872K | Capacidad: [1M de fábrica](https://platform.claude.com/docs/en/models/overview). No es una medida de calidad | Media |
| Imágenes y capturas | Empate | Cualquiera | [Vision Arena](https://arena.ai/leaderboard/vision): los 15 primeros a 19 puntos. En [MMMU-Pro](https://www.benchleader.com/benchmarks), Fable 5.1 90,6 y GPT-6.2 Astra 89,5 los midieron laboratorios distintos (viejas) | Baja |
| Documentación | Empate | Cualquiera | No hay prueba de documentación técnica; [escritura creativa](https://arena.ai/leaderboard/text/creative-writing) empata y no es lo mismo | Baja |
| Simple y barata | GPT-6 Luna (resumir, extraer) | Haiku 5.5 o Gemini Hydrogen | [Cuota de Luna](https://learn.chatgpt.com/docs/pricing.md). Para código barato: Sonnet 5.6 o GPT-6.2 Sol | Media en cuota, baja en calidad |

## Velocidad y cuota

**Por tarea de terminal**, según [Vals](https://www.vals.ai/benchmarks/terminal-bench-4-1) (costo de API, no cuota de suscripción):

| Modelo | Minutos | Dólares |
|---|---|---|
| Helium | 8 | 1,27 |
| Opus 5.6 | 20 | 2,56 |
| GPT-6.2 Sol | 23 | 1,13 |
| Sonnet 5.6 | 30 | 1,85 |
| Hydrogen | 31 | 7,56 |
| GPT-6.3 Astra | 33 | 5,53 |
| Neon | 36 | 6,42 |
| Haiku 5.5 | 52 | 3,12 |
| Fable 5.2 | 55 | 14,56 |

Barato por palabra no es barato por tarea: un modelo débil reintenta más.

**Esfuerzo:** en Opus 5.6, [Artificial Analysis](https://artificialanalysis.ai/models/claude-opus-5-6) mide 4,6 minutos por tarea en medio y 26,1 en máximo, con 59-62 puntos de inteligencia en niveles bajos contra 65 en el máximo.

**Cuota**
- Claude: límite de 5 horas y semanal, compartido con la app de chat. Max incluye Fable [hasta la mitad del límite semanal](https://support.claude.com/en/articles/11145838-use-claude-code-with-your-pro-max-or-ultra-plan).
- **Promoción temporal:** del 21 de diciembre al 3 de enero el consumo de Claude [cuenta la mitad](https://support.claude.com/en/articles/19096155-holiday-2026-usage-promotion). No calibrar nada con datos de esas fechas.
- Codex, mensajes estimados cada 5 horas en Plus ([OpenAI](https://learn.chatgpt.com/docs/pricing.md)): Astra 6.3 18-150 · Sol 6.2 17-180 · Terra 35-285 · Luna 350-3.000. Puede haber límite semanal; Pro no tiene el de 5 horas.
- Antigravity: ventanas [de 5 horas y semanal](https://antigravity.google/docs/plans) en Pro y Ultra, solo semanal en Gratis y Plus. Sin cifras.

## Qué dicen los estudios sobre mezclar modelos

**Revisión cruzada**
- Claude revisando a Codex subió el acierto de 71,6 % a 89,7 %. Codex revisando a Claude **lo bajó** de 91,4 % a 82,8 %. 116 problemas de concurso, sin ejecutar pruebas, [julio 2026](https://arxiv.org/abs/2607.21656) (vieja). Revisar a otro no siempre ayuda: depende de quién es más fuerte.
- Un revisor fuerte de otra empresa [no superó claramente](https://arxiv.org/abs/2610.01471) al mismo modelo en una sesión nueva, pero encontraba errores distintos (solo 41 % de coincidencia). Un revisor ligero de otra empresa no aportó.
- Los agentes aciertan [53 %](https://arxiv.org/abs/2611.02207) al juzgar si su propio código está bien. Una señal externa subió las cadenas completadas de 51 % a 59 %. Lo que más vale es una comprobación que se pueda ejecutar.

**Planear con uno y construir con otro**
- Equipos mezclados: [hasta 44 % más de acierto al mismo costo](https://arxiv.org/abs/2606.20629) (mayo 2026, el resumen no nombra modelos). Qué rol pesa más cambia según el dominio.
- En una prueba de un solo autor, con [una sola tarea y modelos viejos](https://akitaonrails.com/en/2026/04/25/llm-benchmarks-vale-a-pena-misturar-2-modelos/), ninguna mezcla superó en calidad al mejor modelo solo; el planificador escondía buena parte del costo.
- GitHub [reporta](https://blog.github.com/ai-and-ml/copilot-fusion-1-among-coding-agents-at-one-third-the-cost/) que decidir en cada turno (uno solo, barato con juez, o borrador con críticos de otra familia) cuesta 67 % menos por tarea que Claude Code con Opus 5.5 al máximo. Es el fabricante hablando de su producto. Aun así, la mayoría de turnos los resuelve un solo modelo, y en conversaciones largas ninguna mezcla ganó.

**Cuándo mezclar empeora**
- Pasar una tarea a medias de un modelo débil a uno fuerte recupera [menos de la mitad de la diferencia](https://arxiv.org/abs/2608.24358) y sale caro. Bajar de fuerte a débil funciona mejor. Afecta al relevo por cuota.
- Los equipos [gastan bastante más](https://code.claude.com/docs/en/agent-teams) y rinden peor en tareas en secuencia, sobre el mismo archivo o con muchas dependencias.

**Reglas o un modelo que decida**
- No se halló una comparación limpia. En [TwinRouterBench](https://arxiv.org/html/2605.18859v1), un enrutador por reglas ahorraba mucho pero rompía tareas de reparación, y uno entrenado lo hacía mejor. Ningún enrutador [gana siempre](https://arxiv.org/pdf/2608.06867).
- Para Malacate: empezar con reglas. Se leen, se cambian y se prueban con una tabla. Revisarlo cuando haya datos propios.

## Cómo expresan el reparto otras herramientas

| Herramienta | Cómo se escribe |
|---|---|
| [Subagentes de Claude Code](https://code.claude.com/docs/en/sub-agents) | Archivo por agente con descripción, `model` y `effort`. La IA principal delega leyendo la descripción. Orden: pedido puntual, definición, valor global, modelo principal |
| [Equipos de Claude Code](https://code.claude.com/docs/en/agent-teams) | En lenguaje natural («usa Sonnet para cada uno»). Experimental |
| [Subagentes de Codex](https://learn.chatgpt.com/docs/agent-configuration/subagents) | Un archivo TOML por agente con modelo y esfuerzo. Solo delega si se le pide o si `AGENTS.md` lo indica |
| [OpenCode](https://opencode.ai/docs/agents/) | Markdown con `proveedor/modelo`, descripción y permisos; gana la última regla que coincide |
| [Aider](https://aider.chat/docs/usage/modes.html) | Dos puestos: arquitecto y editor |
| [Antigravity Orchestrator](https://antigravity.google/docs/business/models/) | Dos puestos, planificador y ejecutor, con suplente |
| [claude-code-router](https://www.morphllm.com/claude-code-router) | Reglas sobre la petición; gana la primera que coincide (fuente secundaria) |
| [Copilot Fusion](https://blog.github.com/ai-and-ml/copilot-fusion-1-among-coding-agents-at-one-third-the-cost/) | Elige solo entre uno, cascada o crítica; la persona fija el nivel de esfuerzo |

Lo común: un puesto con nombre, una descripción en palabras, un modelo con suplente y un esfuerzo.

## Reglas de fábrica propuestas

1. **Por defecto, trabaja una sola IA.** Se crean ayudantes solo cuando las partes son independientes o hace falta otra opinión.
2. **Quien construye no se aprueba.** La revisión la hace un modelo de otra empresa, igual de capaz; nunca uno ligero.
3. **Antes de pedir opiniones, comprobar.** Si hay pruebas o compilación, se ejecutan primero; la revisión no las sustituye.
4. **El código que va a la rama principal lo escribe Claude** (Opus para lo difícil, Sonnet para lo acotado). Sin cuota, Codex.
5. **El diseño visual y el frontend van a Codex** (Astra). Sin cuota, Claude Opus.
6. **Resumir, buscar y clasificar van a un modelo barato** (Luna, Haiku o Hydrogen).
7. **Haiku no automatiza la terminal.**
8. **El modelo más caro (Fable, Astra) solo cuando el normal ya falló o el error saldría caro.** Si cuesta dinero aparte, preguntar antes.
9. **Esfuerzo medio por defecto**; subirlo tras un fallo.
10. **No cambiar de IA a media tarea** salvo por falta de cuota o dos fallos seguidos. Al cambiar, entregar un resumen corto y el estado de los archivos, no toda la conversación.
11. **Si solo quedan modelos débiles para algo delicado, esperar el reinicio** o preguntar.
12. **Máximo tres ayudantes a la vez y nunca dos escribiendo el mismo archivo.** El tres es prudencia; [Claude Code sugiere 3 a 5](https://code.claude.com/docs/en/agent-teams).

Si dos reglas chocan, gana la más específica (la 5 sobre la 4). Cada regla debe poder apagarse o editarse, y la app debe decir cuál aplicó.

### Lo que estas reglas le piden al diseño

El contrato actual de `relevo` elige una **IA** según preferencia y cuota. Para estas reglas faltaría:
- Recibir el **tipo de tarea** y quién construyó.
- Devolver **IA, modelo y esfuerzo**.
- Guardar la cuota por **grupo de modelos**, no solo por cuenta y ventana: Antigravity separa Gemini de Claude y Claude pone un tope aparte a Fable.
- Saber la **empresa** de cada modelo (por el Claude de Antigravity).

Además, según su documentación, cada programa lanza subagentes propios; los de otra IA los tendría que lanzar Malacate.

## Qué medir en Malacate para corregir las reglas

Por cada turno o ayudante, en la base local:

| Dato | Para qué regla |
|---|---|
| Tipo de tarea, IA, modelo, versión, esfuerzo, programa | Todas |
| ¿Pasaron las pruebas al primer intento? | 4, 7, 9 |
| ¿La persona aceptó, corrigió o deshizo el cambio? (Git lo dice) | 4, 5 |
| Hallazgos de revisión: cuántos se aceptaron y cuántos eran falsos, por pareja constructor-revisor | 2 |
| Errores que aparecieron después, pese a la revisión | 2, 3 |
| Duración y cuota gastada (antes y después), marcando si es informada, estimada o desconocida | 6, 8, 12 |
| Éxito y gasto tras un relevo a media tarea, contra tareas sin relevo | 10 |
| Veces que la persona cambió a mano la IA elegida | Todas |
| Tareas resueltas solas contra con ayudantes | 1 |

- No concluir nada con menos de unas 30 tareas parecidas; aun así es orientativo, porque no todas son igual de difíciles.
- Reiniciar la cuenta cuando cambia la versión de un modelo.
- De vez en cuando, y con permiso, dar la misma tarea a dos IAs en worktrees separados: es la única comparación justa.

## Dónde la evidencia es débil

- Planear, depurar, refactor, documentación e imágenes: no hay base para elegir.
- Revisión de código: una sola empresa, que vende esa herramienta, y sin Gemini 4 ni Claude 5.6.
- Todo lo de Opus 5.6 y Sonnet 5.6 tiene días de publicado.
- No hay mediciones de calidad en diseño sobre lienzo (OpenPencil o similares).
- Las pruebas de API no son lo mismo que usar la suscripción dentro de cada programa.
