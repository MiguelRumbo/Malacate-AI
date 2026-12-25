# Telemetría: qué consumo y tiempo puede mostrar Malacate

- Fecha: 2026-12-23
- Equipo: Linux. Claude Code 2.1.354, codex-cli 0.172.0, agy 1.6.3
- Marcas: **comprobado aquí** (ayuda de la CLI, esquema generado o nombres de campos en los registros locales) · **oficial** · **de terceros** · **inferido**
- No se envió ningún mensaje a un modelo. De los registros locales solo se leyeron nombres de campos y se comprobaron reglas de sí/no (por ejemplo «la caché nunca supera la entrada»).

## 0. Resumen para decidir

- **Se puede mostrar con datos reales:** tokens (entrada, caché leída, salida) de las tres, tiempo que trabajó cada IA, modelos, horarios, costo equivalente y ahorro por caché.
- **Depende de la IA:** el desglose de la ventana de contexto (Claude sí; Codex y Antigravity, solo el total dentro de Malacate) y la caché escrita (Antigravity no la informa).
- **No existe:** lo que de verdad pagaste por cada tarea. Con suscripción no hay precio por tarea.

## 1. Tabla métrica × CLI

E = exacto · ~ = estimado o calculado · — = no disponible

| Métrica | Claude | Codex | Antigravity | Marca |
|---|---|---|---|---|
| Entrada sin caché | E | E (se resta) | E | comprobado aquí |
| Caché leída | E | E | E | comprobado aquí |
| Caché escrita | E, separa 5 min y 1 h | E el campo; aquí siempre llegó en 0 | — | comprobado aquí |
| Salida | E (en el resultado, no en cada paso) | E | E | oficial |
| Razonamiento dentro de la salida | E | E | E en vivo; no en el registro en disco | comprobado aquí / inferido (agy) |
| Subagentes | E (`modelUsage`) | ~ hay que sumar sus hilos | ~ hay que sumar sus conversaciones | oficial / inferido |
| Duración del turno | E | E | E (acumulada: restar) | oficial |
| Tiempo de API | E | — | — | oficial |
| Primer token | E (`ttft_ms`) | E en disco; en vivo, medir | ~ medir | comprobado aquí |
| Tiempo de herramientas | E en disco, ~ en vivo | E por acción | E por paso | comprobado aquí / oficial |
| Espera de permiso | ~ Malacate | ~ Malacate (hay señal) | ~ Malacate | inferido |
| Espera de cuota | ~ Malacate | ~ Malacate | ~ Malacate | inferido |
| Modelo | E | E | E si Malacate lo fija | comprobado aquí |
| Esfuerzo | E | E | ~ (el que Malacate pidió; va en el id) | comprobado aquí |
| Contexto: total y usado | E | E | E (`/usage` por ACP) | oficial / comprobado aquí |
| Contexto: por categorías | E | — | — por programa (solo en su pantalla `/context`) | oficial |
| Costo que informa la CLI | ~ `total_cost_usd` | — | ~ solo en la línea de estado de su terminal | oficial |

## 2. Tokens: de dónde salen y qué significan

### 2.1 Claude

- **En vivo (`stream-json`):** el mensaje `result` de cada turno trae `usage`, `modelUsage`, `total_cost_usd`, `duration_ms`, `duration_api_ms`, `ttft_ms`, `num_turns` (oficial, [referencia](https://code.claude.com/docs/en/agent-sdk/typescript)).
- **Trampas** (oficial, [costos](https://code.claude.com/docs/en/agent-sdk/cost-tracking)):
  - `usage` es solo del turno y **no cuenta subagentes**.
  - `modelUsage` y `total_cost_usd` sí los cuentan, pero son **acumulados** de la sesión (también al reanudar) y se reinician con `/clear`. Turno = resta contra el resultado anterior.
  - Una misma respuesta llega en varios mensajes con el mismo `message.id`: contar una vez.
  - El `output_tokens` de los mensajes intermedios es un número provisional.
- **Campos:** `input_tokens` **no** incluye caché; `cache_read_input_tokens`; `cache_creation_input_tokens` = `ephemeral_5m` + `ephemeral_1h`; `output_tokens` incluye `output_tokens_details.thinking_tokens` (comprobado aquí en disco).
- **En disco** (`~/.claude/projects/**.jsonl`, comprobado aquí): `assistant.message.usage`, `.model`, `effort`, `requestId`, `timestamp`; los subagentes van en archivos aparte; hay registros `system/turn_duration` y `cost-state` (costo, duración total, de API y de herramientas por sesión). Ningún id de respuesta apareció en dos archivos aquí, pero a otros les ha pasado (ver §8): deduplicar igual.
- **Sin confirmar:** si la salida guardada en disco es la final o la provisional (etapa 0).

### 2.2 Codex

- **En vivo (`app-server`):** notificación `thread/tokenUsage/updated` con `total`, `last` y `modelContextWindow`; campos `inputTokens`, `cachedInputTokens`, `cacheWriteInputTokens`, `outputTokens`, `reasoningOutputTokens`, `totalTokens` (comprobado aquí, esquema).
- **Significado:** la entrada **ya incluye** la caché leída y la escrita (oficial, [caché](https://developers.openai.com/api/docs/guides/prompt-caching); comprobado aquí). El razonamiento va **dentro** de la salida (oficial, [razonamiento](https://developers.openai.com/api/docs/guides/reasoning); comprobado aquí). `total` = entrada + salida.
- **Trampas:** `total` es acumulado del hilo; `last` es solo la última respuesta del modelo, no el turno (inferido): el turno se obtiene restando `total`.
- **En disco** (`~/.codex/sessions`, comprobado aquí): registros `token_usage_record` con `response_id`, `model`, `usage`, `turn_token_usage` y `thread_token_usage` (lo más limpio), además de `token_count`, `turn_context` (modelo, esfuerzo) y `task_complete` (`duration_ms`, `time_to_first_token_ms`). En este equipo no se repitió ningún `response_id`.
- **Subagentes y bifurcaciones:** son hilos aparte y pueden volver a escribir el historial del padre; sumar sin deduplicar ha inflado cifras hasta 91× (de terceros, [#950](https://github.com/ccusage/ccusage/issues/950), [#897](https://github.com/ccusage/ccusage/issues/897)).

### 2.3 Antigravity (`agy`)

- **En vivo (`stream-json`):** `usage` con `input_tokens`, `output_tokens`, `thinking_tokens`, `cache_read_tokens`, `total_tokens`, por paso y en el resultado, más `duration_seconds` y `num_turns` (oficial, [headless](https://antigravity.google/docs/cli/headless.md)).
- **Significado** (inferido de los ejemplos oficiales, donde siempre `total` = entrada + salida): la entrada **no** incluye la caché; el razonamiento va **dentro** de la salida; `total_tokens` **no suma la caché**, así que no sirve como «total». No hay caché escrita.
- **Trampa:** en una sesión continua, uso, turnos y duración son **acumulados** (oficial).
- **Por ACP** (la conexión recomendada): `/usage` devuelve contexto de la sesión y tokens acumulados sin llamar al modelo (comprobado aquí en el registro de cambios). Si `session/prompt` trae el uso por turno: **sin confirmar**.
- **En disco** (comprobado aquí): `~/.gemini/antigravity-cli/brain/<id>/.system_generated/logs/transcript.jsonl` trae `model`, `input_tokens`, `cache_read_tokens`, `output_tokens`, `created_at`, solo en parte de las líneas. Hay además `transcript_full.jsonl` (contar **uno** de los dos) y bases SQLite con datos binarios sin formato publicado.

### 2.4 Qué skill, plugin o MCP lo gastó

Consultado el 2026-12-25 en documentación oficial; sin comprobar con mensajes reales.

- **Claude** ([costos](https://code.claude.com/docs/en/costs), [SDK](https://code.claude.com/docs/en/agent-sdk/cost-tracking)): cada respuesta trae `message.id` y `usage`. Una skill llega como la herramienta `Skill`; un MCP, como `mcp__servidor__herramienta` o `mcp__plugin_<plugin>_<servidor>__herramienta`; un subagente, como `Agent` o `Task`, y lo suyo lleva `parent_tool_use_id`. La salida de cada respuesta es provisional: la buena viene en `message_delta`, que no llega para los subagentes.
- **Codex** ([app-server](https://learn.chatgpt.com/docs/app-server)): `mcpToolCall` trae `server`, `tool` y `pluginId`. No avisa de las skills: se ven cuando un comando lee `skills/<nombre>/SKILL.md`. Los tokens de una respuesta son la diferencia entre dos `thread/tokenUsage/updated`.
- **Antigravity** (ACP): la llamada trae el servidor y la herramienta, y se ve qué archivos lee. Los tokens solo vienen por turno: no se pueden repartir.
- **Ninguna** dice por turno cuánto ocupan las skills y los MCP solo por estar instalados.

## 3. Una forma común de turno

Una fila por **turno, IA y modelo** (un turno con subagentes en otro modelo genera varias filas).

| Campo | Claude | Codex | Antigravity |
|---|---|---|---|
| `entrada_nueva` | `input_tokens` | `input − cached − cache_write` | `input_tokens` |
| `cache_leida` | `cache_read_input_tokens` | `cachedInputTokens` | `cache_read_tokens` |
| `cache_escrita_corta` / `_larga` | `ephemeral_5m` / `ephemeral_1h` | `cacheWriteInputTokens` / — | — (vacío, no 0) |
| `salida` | `output_tokens` | `outputTokens` | `output_tokens` |
| `razonamiento` (informativo, **no se suma**) | `thinking_tokens` | `reasoningOutputTokens` | `thinking_tokens` |

`tokens_totales = entrada_nueva + cache_leida + cache_escrita + salida`. Así la caché nunca se cuenta dos veces.

Además: proyecto, hilo, tarea, motor, modelo, esfuerzo, modo, inicio y fin (reloj de Malacate), duración que dice la CLI, primer token, ms esperando permiso, ms esperando cuota, origen (`informado` / `estimado` / `no disponible`), id de respuesta (para no duplicar) y versión de la CLI. **Vacío nunca es cero.** Encaja como datos de `EventoMotor` en `motores` y lo guarda `hilos`; quién calcula las pantallas es un cambio de contrato a decidir (ADR).

### 3.1 Tiempo

Malacate mide con su propio reloj, igual para las tres: enviado → primer texto → cada acción (inicio y fin) → pide permiso → respondido → fin.

- **IA trabajando** = turno − espera de permiso − espera de cuota.
- **Permiso:** desde que llega la petición (`can_use_tool`, `requestApproval`, `session/request_permission`) hasta que respondes. Codex además marca `waitingOnApproval` (comprobado aquí).
- **Cuota:** desde el error de límite hasta que el turno sigue.
- La duración que informa cada CLI puede incluir las esperas (**sin confirmar**): guardarla aparte, no mezclarla.
- Acciones en paralelo se cuentan como unión de intervalos, no sumadas.
- **Tiempo sumado** (cada IA por su cuenta) ≠ **tiempo de reloj** (al menos una trabajando). Mostrar los dos.

### 3.2 Modelo y esfuerzo

Guardar lo pedido **y** lo que respondió: puede cambiar solo (`fallback` en Claude; `model/rerouted` en Codex, comprobado aquí). Claude guarda `effort` por respuesta y Codex en `turn_context` (comprobado aquí). En `agy` el nivel va en el nombre del modelo o en la opción pedida.

## 4. Ventana de contexto

| | Total y usado | Categorías | Al llenarse |
|---|---|---|---|
| Claude | Sí | Sí: instrucciones de sistema, herramientas, MCP, agentes, archivos de memoria, skills, mensajes, reserva y libre (petición `get_context_usage`, comprobado que existe en el programa; campos oficiales) | Compacta sola: resume la conversación y vuelve a cargar `CLAUDE.md`, memoria y skills; emite `compact_boundary` con tokens antes (oficial, [contexto](https://code.claude.com/docs/en/context-window)) |
| Codex | Sí (`modelContextWindow` y uso de la última respuesta) | No en el esquema (comprobado aquí) | Compacta sola o con `thread/compact/start`; avisa `ContextCompacted` (comprobado aquí) |
| Antigravity | Sí | Solo en su pantalla `/context`: mensajes, herramientas, sistema, reglas, skills, subagentes, MCP, libre y puntos de control (oficial, [/context](https://antigravity.google/docs/cli/commands/context/)). No hay salida para programas documentada | Compacta sola a partir de un techo configurable (`AGY_CLI_AUTO_COMPACT_OVERRIDE`) |

- «Usado» no es la suma de todos los tokens del hilo: es el tamaño de la **última** petición (entrada + caché).
- Para Codex y `agy`, Malacate puede desglosar **solo lo que él mismo envía** (su paquete), marcado como estimado.
- Sin confirmar: que `get_context_usage` no gaste nada, y el umbral por defecto de cada una con cada modelo.

## 5. Costo

### 5.1 Precios oficiales consultados el 2026-12-23 (USD por millón, tarifa estándar)

| Modelo | Entrada | Lectura de caché | Escritura de caché | Salida |
|---|---|---|---|---|
| Claude Opus 5.6 | 4 | 0,20 | 5 (5 min) · 8 (1 h) | 20 |
| Claude Sonnet 5.6 | 2 | 0,10 | 2,50 · 4 | 10 |
| Claude Fable 5.2 | 8 | 0,20 | 10 · 16 | 40 |
| Claude Haiku 5.5, petición ≤100 mil | 0,10 | 0,01 | 0,125 · 0,20 | 0,50 |
| Claude Haiku 5.5, petición >100 mil | 0,50 | 0,05 | 0,625 · 1 | 2,50 |
| Claude Opus 5.5 (lista de Anthropic) | 4 | 0,20 | 5 · 8 | 20 |
| GPT-6.3 Astra ≤272 mil / >272 mil | 8 / 16 | 0,40 / 0,80 | 10 / 20 (30 min) · 20 / 40 (12 h) | 40 / 60 |
| GPT-6.2 Sol | 2 / 4 | 0,10 / 0,20 | 2,50 / 5 · 5 / 10 | 10 / 15 |
| GPT-6 Luna | 0,10 / 0,20 | 0,01 / 0,02 | 0,125 / 0,25 · 0,25 / 0,50 | 0,50 / 0,75 |
| Gemini 4 Neon | 3 | 0,15 | sin cargo publicado hoy | 15 |
| Gemini 4 Carbon | 4 | 0,20 | sin cargo publicado hoy | 20 |

Fuentes (oficial): [Anthropic](https://platform.claude.com/docs/en/about-claude/pricing) · [OpenAI](https://developers.openai.com/api/docs/pricing) · [Google, Gemini API](https://aistudio.google.com/docs/pricing). La salida incluye razonamiento.

- **Claude Opus 5.5 vía Antigravity:** Antigravity **no publica precio por token**; son cuota del plan y créditos ([precios](https://antigravity.google/pricing), oficial). Google Cloud lista Opus 5.5 a 4 / 20, sin precios de caché en lo leído ([Vertex](https://cloud.google.com/vertex-ai/generative-ai/pricing), oficial). Usar la lista de Anthropic como **referencia**, y decirlo.
- **Cambio anunciado:** desde el 2027-01-12 Gemini 4 cobrará la escritura de caché (1,25× la entrada) y la lectura quedará en 0,05× (oficial).
- **Sin precio:** los modelos «Orchestrator» de `agy` no aparecieron en la parte leída de la página de Google (se leyó parcialmente). Se muestran «sin precio», no 0.
- Quedan fuera: modo rápido, procesamiento solo en EE. UU. (+10 %), búsquedas web (Claude: 10 USD por mil), nivel Priority o Batch.

### 5.2 Fórmulas

Por **cada petición al modelo** (no sobre la suma del mes: los tramos por tamaño son por petición):

```
costo = (entrada_nueva×Pe + cache_leida×Pl + escrita_corta×Pc + escrita_larga×Pg + salida×Ps) / 1 000 000
sin_cache = ((entrada_nueva + cache_leida + escrita_corta + escrita_larga)×Pe + salida×Ps) / 1 000 000
ahorro_neto = sin_cache − costo
            = [cache_leida×(Pe−Pl) − escrita_corta×(Pc−Pe) − escrita_larga×(Pg−Pe)] / 1 000 000
```

El ahorro puede ser **negativo** (escribir caché y no reutilizarla). Si solo se tiene el total del turno, usar el tramo bajo y marcar «estimado».

### 5.3 Por qué esto no es lo que pagaste

Con suscripción pagas una cuota fija con límites; el «equivalente por API» es una comparación hipotética. Además, por API habrías usado otra caché, otros modos y quizá otros modelos; y el número de la propia CLI es un cálculo local que puede diferir de una factura (oficial). Con créditos o API key sí hay cobro real, y lo manda la factura del proveedor. Etiqueta propuesta: **«Si hubieras pagado por API (referencia)»**, nunca «Gastaste».

### 5.4 Conservar el precio de cada fecha

Tabla propia `precios(modelo, vigente_desde, hasta_tokens, entrada, lectura, escritura_corta, escritura_larga, salida, fuente, consultado)`. Cada turno se valora con la fila vigente en su fecha; las filas no se editan, se agregan. Guardar siempre los tokens crudos para poder recalcular. Actualizar la tabla con cada versión de la app, no bajándola sola.

## 6. Historial anterior a Malacate

| CLI | ¿Se puede importar? | Límites |
|---|---|---|
| Claude | Sí: tokens, modelo, esfuerzo, fecha, carpeta, subagentes | Borra transcripciones viejas (`cleanupPeriodDays`, oficial; 30 días por defecto según conocimiento general, sin releer). Formato interno, puede cambiar |
| Codex | Sí: tokens, modelo, esfuerzo, duración | Registros viejos sin `token_usage_record` obligan a restar acumulados; bifurcaciones repiten historial |
| Antigravity | Parcial | Uso solo en algunas líneas, sin caché escrita ni razonamiento; sin formato publicado |

Para todas: no hay espera de permiso ni de cuota, ni hilo o tarea de Malacate (el proyecto se deduce de la carpeta); lo hecho en otra computadora o en la web no está. Es inferido. Importar solo si lo pides, **solo números y metadatos**, marcado «importado», y sin volver a contar las sesiones que abre Malacate (deduplicar por id de respuesta).

## 7. Métricas que vale la pena mostrar

| # | Métrica | Decisión que ayuda a tomar | Fuente | Confianza |
|---|---|---|---|---|
| 1 | Cuota usada por IA y hora de reinicio | A quién dar la siguiente tarea | `cuotas` | Alta |
| 2 | Tiempo de IA trabajando, por hilo e IA | Dónde se va el tiempo | reloj de Malacate | Alta |
| 3 | Tiempo de reloj frente a sumado | Si conviene correr más hilos a la vez | Malacate | Alta |
| 4 | Minutos esperando tu permiso | Cambiar a modo Auto o revisar más seguido | Malacate | Alta |
| 5 | Minutos detenidos por cuota | Repartir distinto o cambiar de plan | Malacate | Media-alta |
| 6 | Turno típico y lento (mediana y percentil 90) | Si esperar o irte a otra cosa | Malacate | Alta |
| 7 | Tokens por tarea terminada, por tipo | Qué trabajos salen caros | tokens + tarea | Media |
| 8 | Equivalente por API por hilo y por función | Qué función costó más; si la suscripción te conviene | tokens + precios | Media |
| 9 | Ahorro neto por caché y % de entrada desde caché | Si conviene seguir el hilo o abrir uno nuevo | tokens + precios | Media |
| 10 | Ventana de contexto llena (y qué la ocupa en Claude) | Cuándo abrir hilo nuevo o quitar skills y MCP | §4 | Alta el total; desglose según IA |
| 11 | Compactaciones por hilo | Hilos demasiado largos que olvidan detalles | eventos | Alta |
| 12 | Reparto por modelo y esfuerzo | Si usas modelos caros en trabajo simple | turnos | Alta |
| 13 | Turnos fallidos, detenidos o rehechos | Qué IA o instrucción da problemas | eventos | Media |
| 14 | Relevos entre IAs y su motivo | Si el reparto funciona | `hilos` | Alta |
| 15 | Mapa de calor día × hora | Planear tareas largas y reinicios de cuota | Malacate | Alta |
| 16 | Tareas terminadas y cambios que siguen en Git | Qué avanzó de verdad | `git` | Media |

### Engañosas: no mostrar (o no solas)

- **Total de tokens sin separar caché:** la lectura de caché suele ser casi todo y vale hasta 40 veces menos.
- **«Ahorraste X»** como dinero real.
- **Clasificación de IAs por tokens, costo o rapidez:** cuentan distinto, usan otros tokenizadores y reciben tareas distintas.
- **Tokens como productividad**, líneas de código, número de mensajes.
- **Sesión como «horas trabajadas»** tuyas: la app abierta no es trabajo. Definirla (actividad con pausas de hasta 30 min).
- **Promedio de duración** (un turno de 40 min lo distorsiona): usar mediana.
- **Porcentaje de razonamiento** como calidad.
- **«Te quedan N tareas»** a partir de la cuota: ninguna CLI lo da.

## 8. Herramientas existentes

- **[ccusage](https://github.com/ryoppippi/ccusage)** (oficial del proyecto): lee registros locales de Claude, Codex, Antigravity, Gemini y otras; día, semana, mes, sesión; caché separada; bloques de 5 horas. Precios de LiteLLM, con modos [auto, calculate, display](https://ccusage.com/guide/cost-modes); marca modelos sin precio y precios estimados.
- **Errores conocidos** (de terceros): duplicados por el mismo id en varios archivos ([#1762](https://github.com/ccusage/ccusage/issues/1762)), Codex bifurcado o con subagentes ([#950](https://github.com/ccusage/ccusage/issues/950), [#988](https://github.com/ryoppippi/ccusage/issues/988)), caché de Codex cobrada dos veces en otra herramienta ([aiusage #73](https://github.com/juliantanx/aiusage/pull/73)), diferencia grande contra la factura de la nube ([#936](https://github.com/ccusage/ccusage/issues/936)). Pueden estar ya corregidos.
- **Ideas que valen:** decir qué modelos quedaron sin precio; marcar lo estimado; vista por bloques de 5 horas; poder corregir un precio a mano; recalcular desde tokens crudos. No hace falta instalar nada: Malacate lee sus propios turnos.

## 9. Riesgos de privacidad

- Los registros de las CLIs contienen conversaciones, rutas y datos de **otros** proyectos. Leer solo campos numéricos y metadatos, con lista de campos permitidos; nunca copiar texto a la base de consumo.
- No abrir archivos de autenticación.
- Horarios y ritmo de trabajo son datos personales: todo local, con pausa y borrado, sin envío.
- Al exportar o compartir un informe, quitar nombres de hilos y rutas por defecto.
- Importar historial es opcional y por proyecto.

## 10. Comprobar en la etapa 0 (gasta cuota: pedir permiso antes)

1. Un turno corto por CLI y guardar la muestra: comparar lo en vivo con lo guardado en disco.
2. Claude: salida en disco final o provisional; si `duration_ms` y `duration_api_ms` son acumulados; qué incluyen al esperar permiso; `get_context_usage` por `stream-json`; TTL de caché que llega.
3. Codex: que la resta de `total` cuadre con `turn_token_usage`; subagentes y bifurcaciones; si `cacheWriteInputTokens` llega alguna vez con suscripción; si `durationMs` incluye la aprobación.
4. `agy`: uso por turno por ACP; que `input` excluya caché; subagentes; modelo real usado.
5. Error de cuota agotada en cada una, para medir esa espera.
6. Sumar un día en Malacate y compararlo con ccusage.

Los datos de ejemplo para las pantallas son **inventados** (proyecto ficticio «Tienda Ceiba»).
