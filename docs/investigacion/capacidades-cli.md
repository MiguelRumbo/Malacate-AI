# Qué ofrecen de verdad `claude`, `codex` y `agy`

- Fecha: 2026-12-23
- Equipo: Linux. Versiones: **Claude Code 2.1.354**, **codex-cli 0.172.0**, **agy 1.6.3**
- Marcas: **[C]** comprobado aquí · **[D]** documentación oficial · **[S]** sin confirmar
- Todos los datos de ejemplo son inventados.
- No se envió ningún mensaje a un modelo. No se abrieron credenciales ni se cambió configuración. La prueba de `agy acp` (`session/new`) pudo dejar una conversación vacía en el historial de `agy`.

## 0. Resumen

| | Claude | Codex | agy |
|---|---|---|---|
| Conexión recomendada | `claude -p` con `stream-json` en ambos sentidos | `codex app-server` (JSON-RPC, marcado experimental) | `agy acp` (Agent Client Protocol) |
| Cuota sin gastar | Sí [C] | Sí [C] | Sí [C] |
| Lista de modelos | Sí [C] | Sí [C] | Sí [C] |
| Responder permisos desde una app | Sí [D] | Sí [C esquema] | Sí por ACP [D]; no en `-p` |
| MCP agregado por ejecución | Sí [C] | Sí [C] | Sí por ACP [C]; `-p` no tiene bandera [C] |

## 1. Uso y límites

Las tres informan el porcentaje y la hora de reinicio. No hace falta estimar las ventanas de 5 horas ni la semanal.

### 1.1 Claude

| Fuente | Qué da | Cuándo sirve |
|---|---|---|
| Petición de control `get_usage` | `rate_limits.five_hour`, `.seven_day`, `limits[]`, `model_scoped[]`: porcentaje **usado** (0–100) y `resets_at` en ISO 8601 | **La mejor.** Sin mensaje y sin costo [C]. No es un contrato documentado: puede cambiar [S] |
| `claude -p "/usage" --output-format json` | Texto para personas en `result`: sesión, semana, reinicios | Respaldo. 0 turnos, costo 0 [C]. Hay que leer texto |
| Status line | `rate_limits.five_hour` / `seven_day`: `used_percentage`, `resets_at` (segundos Unix) | Solo tras la primera respuesta de la API y en la interfaz de terminal [D] [statusline](https://code.claude.com/docs/en/statusline). No sirve para consultar en frío |
| Evento `rate_limit_event` en `stream-json` | estado, tipo de ventana, reinicio | El nombre está en el binario [C]; su forma solo consta en fuentes de terceros [S] |

Cómo se comprobó `get_usage` (`--setting-sources ""` o `--safe-mode` evitan cargar la configuración del usuario):

```
claude -p --input-format stream-json --output-format stream-json --verbose --no-session-persistence --safe-mode
stdin: {"type":"control_request","request_id":"1","request":{"subtype":"initialize"}}
stdin: {"type":"control_request","request_id":"2","request":{"subtype":"get_usage"}}
```

```json
{"rate_limits_available": true,
 "rate_limits": {
  "five_hour": {"utilization": 12, "resets_at": "2030-01-01T10:00:00Z"},
  "seven_day": {"utilization": 34, "resets_at": "2030-01-05T10:00:00Z"},
  "seven_day_opus": null, "seven_day_sonnet": null, "model_scoped": [],
  "limits": [{"kind": "session", "group": "session", "percent": 12, "scope": null, "resets_at": "..."},
             {"kind": "weekly_all", "group": "weekly", "percent": 34, "scope": null, "resets_at": "..."}]}}
```

**Por modelo:** hay campos (`seven_day_opus`, `seven_day_sonnet`, `model_scoped`), hoy vacíos en esta cuenta [C]. Mostrarlos solo si llegan. `seven_day_breakdown` y `behaviors` reparten el consumo por origen; `/usage` advierte que esa parte es aproximada y solo cuenta este equipo [C].

### 1.2 Codex

`account/rateLimits/read` en `codex app-server` [C]. Sin mensaje. Además llega la notificación `account/rateLimits/updated` [C esquema].

```json
{"ordinaryUsageAllowed": true,
 "rateLimits": {"limitId": "codex",
   "primary":   {"usedPercent": 12, "windowDurationMins": 300,   "resetsAt": 1900000000},
   "secondary": {"usedPercent": 34, "windowDurationMins": 10080, "resetsAt": 1900500000},
   "rateLimitReachedType": null},
 "rateLimitsByLimitId": {"codex": {"...": "igual"}}}
```

- Identificar la ventana por `windowDurationMins` (300 = 5 h, 10080 = semana), no por `primary`/`secondary`.
- `resetsAt` en segundos Unix.
- **Por modelo:** `rateLimitsByLimitId` admite varios límites y `limitName`; aquí solo hay uno [C].
- `account/usage/read` existe (consumo de tokens); no se consultó [S].
- `account/rateLimitResetCredit/consume` **gasta** un crédito de reinicio: Malacate no debe llamarlo solo.

### 1.3 agy

`agy usage --output-format json` (o `--json`) [C]. Devuelve `num_turns: 0` y 0 tokens.

```json
{"status": "SUCCESS", "num_turns": 0,
 "command": {"name": "usage", "data": {"groups": [
   {"name": "Gemini Models", "buckets": [
     {"id": "gemini-weekly", "window": "weekly", "remaining_fraction": 0.66, "reset_time": "2030-01-05T10:00:00Z"},
     {"id": "gemini-5h",     "window": "5h",     "remaining_fraction": 0.88, "reset_time": "..."}]},
   {"name": "Claude and GPT models", "buckets": [{"id": "3p-weekly"}, {"id": "3p-5h"}]}]}}}
```

- Es fracción **restante**: usado = `(1 - remaining_fraction) * 100`.
- El límite es **por grupo de modelos**, no por modelo.
- Usar Claude dentro de `agy` gasta el grupo «Claude and GPT» de `agy`, no la cuota de `claude`.
- `agy acp` también acepta `/usage` sin llamar al modelo [D, `agy changelog`].
- Planes sin medidor por cubetas (Workspace compartido) no traen cubetas [D, changelog].

### 1.4 Informado o estimado

| Dato | Estado |
|---|---|
| % usado y reinicio, 5 h y semana | Informado por las tres |
| Por modelo | Claude: solo si llega; Codex: por `limitId`; agy: por grupo |
| Cuánto gastará un hilo, o cuánto falta para agotarse | Habría que estimarlo; ninguna lo da |
| Sin suscripción (API key) o sin dato | Mostrar «desconocido», no 0 |
| Cada cuánto se puede consultar sin que el proveedor frene | [S]. Sugerencia: al terminar un turno y cada varios minutos |

Para `relevo`, `Cuota` necesita: cuenta, grupo o modelo, duración de la ventana, % usado, reinicio, origen (informado / estimado / desconocido) y hora de la lectura.

## 2. Modelos y esfuerzo

No fijar listas en el código: las tres las entregan.

### 2.1 Claude

- **Listar:** respuesta de `initialize` → `models[]` con `value`, `displayName`, `supportsEffort`, `supportedEffortLevels`, `supportsAutoMode` [C]. En el SDK, `supportedModels()` [D].
- **Por ejecución:** `--model <alias|nombre>`, `--effort <nivel>`, `--fallback-model` [C `claude --help`].
- **A mitad de sesión:** interfaz: `/model`, `/effort` [D]. Protocolo: `set_model` y `apply_flag_settings` (presentes en el binario [C]; en el SDK `setModel()` y `applyFlagSettings({effortLevel})`, aplica en la siguiente llamada [D] [SDK](https://code.claude.com/docs/en/agent-sdk/typescript)).
- **Alias vistos:** `default`, `opus`, `sonnet`, `fable`, `haiku`, `opusplan`, más nombres completos de versiones anteriores [C].
- **Esfuerzo:** `low`, `medium`, `high`, `xhigh`, `max` [C]. Algunos modelos viejos no tienen `xhigh` o no tienen esfuerzo (Haiku 4.5) [C]. `ultracode` no es un nivel: activa orquestación con `xhigh`; la ayuda local no lo lista y la web sí [D] [model-config](https://code.claude.com/docs/en/model-config).

### 2.2 Codex

- **Listar:** `model/list` [C]: `id`, `displayName`, `supportedReasoningEfforts`, `defaultReasoningEffort`, `hidden`, `serviceTiers`.
- **Por ejecución:** `-m <modelo>`, `-c model_reasoning_effort="high"` [C ayuda / D].
- **A mitad de sesión:** `turn/start` con `model` y `effort`, o `thread/settings/update` [C esquema].
- **Vistos:** `gpt-6.3-astra`, `gpt-6.2-astra`, `gpt-6.2-sol`, `gpt-6.1-terra`, `gpt-6.1-sol`, `gpt-6-astra`, `gpt-6-sol`, `gpt-6-luna`, `gpt-5.6-luna` [C].
- **Esfuerzo:** `low`, `medium`, `high`, `xhigh`, `max`, `ultra`; los `luna` no tienen `ultra` [C].

### 2.3 agy

- **Listar:** `agy models` (texto con tabuladores) o `session/new` de ACP → `models.availableModels` y `configOptions` [C].
- **Por ejecución:** `--model`, `--effort` [C `agy --help`].
- **A mitad de sesión:** interfaz `/model`, `/effort`; ACP `session/set_config_option` con `model` / `thought_level` [C que las opciones existen; D el método, [ACP](https://agentclientprotocol.com)]. En `stream-json`, los comandos `/model` terminan la sesión [D].
- **Vistos:** Gemini Neon, Carbon, Helium, Hydrogen, dos Orchestrator, Claude Opus 5.5 y Sonnet 5.5; el nivel va en el id (`gemini-4-neon-high`) [C].
- **Esfuerzo:** la ayuda local dice `none|low|medium|high|xhigh|max`; ACP ofrece `low`, `medium`, `high`, `xhigh` («Extra»). Los Claude solo `low|medium|high` [C]. Qué modelo acepta `none` o `max`: [S].

## 3. Modos y permisos

### 3.1 Claude

Modos (`--permission-mode`) [C ayuda; efectos D [permission-modes](https://code.claude.com/docs/en/permission-modes)]:

| Modo | Sin preguntar | Qué frena |
|---|---|---|
| `manual` (= `default`) | Lecturas en la carpeta | Todo lo demás pregunta |
| `acceptEdits` | Además, edición y `mkdir`, `mv`, `cp`, `rm`, `sed` dentro de la carpeta. **Ojo: incluye `rm`** | Otros comandos, fuera de la carpeta, rutas protegidas |
| `plan` | Lecturas; comandos que apruebe el clasificador | Ediciones con las herramientas de archivos |
| `auto` | Casi todo, revisado por un clasificador | Lo riesgoso se **bloquea** |
| `dontAsk` | Lecturas y lo ya permitido | Lo que preguntaría se niega |
| `bypassPermissions` | Todo | Reglas `deny` y `ask`, hooks, `rm` de rutas críticas |

La ayuda local lista `manual`; la web usa `default` y lo llama alias. `initialize` devuelve `default` [C].

**Modo auto** [D]:
1. Primero mandan las reglas `allow`/`ask`/`deny`.
2. Lecturas y ediciones dentro de la carpeta pasan solas (salvo `.git`, `.claude`, `.mcp.json` y otras protegidas).
3. Lo demás lo juzga un modelo clasificador. Al entrar, descarta reglas `allow` demasiado amplias (`Bash(*)`, intérpretes con comodín).
4. Si bloquea, **no pregunta**: le dice el motivo a Claude, que busca otra vía. Tras 3 bloqueos seguidos o 20 en total, vuelve a preguntar.
- Bloquea por defecto, entre otros: descargar y ejecutar código, producción, `push --force`, `reset --hard`, borrados masivos, dar permisos, sacar datos. `claude auto-mode defaults` imprime las reglas: 16 `allow`, 72 `soft_deny`, 1 `hard_deny` [C].

**Cómo pregunta a una app:**
- SDK: `canUseTool` → `{behavior:"allow", updatedInput}` o `{behavior:"deny", message}` [D] [permisos SDK](https://code.claude.com/docs/en/agent-sdk/permissions).
- Sin SDK (nuestro caso en Rust): mensaje `control_request` subtipo `can_use_tool` por stdout, respondido con `control_response` por stdin. `can_use_tool` está en el binario [C]; el SDK lo activa con `--permission-prompt-tool stdio`; el formato exacto no está documentado [S].
- Alternativa documentada: `--permission-prompt-tool <herramienta MCP>` [D] [headless](https://code.claude.com/docs/en/headless).
- Sin nadie que conteste, en `-p` se niega [D].
- Para revisar **todas** las acciones, incluso las aprobadas solas: hook `PreToolUse` [D].

**Freno propio de Malacate:** reglas `permissions.ask` (p. ej. `Bash(git push *)`) pasadas con `--settings` llegan a `canUseTool` en cualquier modo, incluso `bypassPermissions` [D]. Un patrón de comando no cubre todas las formas de escribirlo.

### 3.2 Codex

Dos ajustes separados [C ayuda; D [aprobaciones](https://learn.chatgpt.com/docs/agent-approvals-security.md)]:

- **Sandbox** (`-s`): `read-only`, `workspace-write`, `danger-full-access`. Perfiles equivalentes en app-server: `:read-only`, `:workspace`, `:danger-full-access` [C].
- **Aprobación** (`-a`): `on-request` (el modelo pide salir del sandbox) o `never` (no pregunta; lo que el sandbox impide falla). El esquema local aún acepta `untrusted` y una forma `granular` (`sandbox_approval`, `rules`, `mcp_elicitations`, `request_permissions`, `skill_approval`) [C]; la web dice que `untrusted` se retiró: no usarlo.
- **Quién revisa:** `approvalsReviewer`: `user` o `auto_review` [C esquema / D].
- En `workspace-write` no hay red por defecto y `.git`, `.codex`, `.agents` quedan de solo lectura [D]. Por eso un commit o un push piden salir del sandbox.

**Automático con freno:** `--approve-for-me` = `workspace-write` + revisión automática [C ayuda]. El revisor bloquea exfiltración, búsqueda de credenciales, debilitar la seguridad y destrucción irreversible; si niega 3 veces seguidas o 10 de las últimas 50, corta el turno; si la revisión vence, la acción no corre [D] [auto-review](https://learn.chatgpt.com/docs/sandboxing/auto-review.md). El revisor solo ve lo que intenta salir del sandbox: dentro de la carpeta nada se revisa.

**Modo plan:** `collaborationMode.mode = "plan"` (`collaborationMode/list` devuelve `plan` y `default`) [C]. Por sí solo no es un candado: combinar con `read-only`.

**Cómo pregunta a una app** [C esquema de `codex app-server generate-json-schema`]: peticiones del servidor `item/commandExecution/requestApproval`, `item/fileChange/requestApproval`, `item/permissions/requestApproval`, `item/tool/requestUserInput`, `mcpServer/elicitation/request`.

```json
← {"id": 7, "method": "item/commandExecution/requestApproval",
   "params": {"threadId": "t-x", "turnId": "u-x", "itemId": "i-x", "command": "git push", "cwd": "/ruta", "reason": "..."}}
→ {"id": 7, "result": {"decision": "accept"}}
```

`decision`: `accept`, `acceptForSession`, `acceptWithExecpolicyAmendment`, `applyNetworkPolicyAmendment`, `decline`, `cancel`. En archivos: `accept`, `acceptForSession`, `decline`, `cancel`.

`codex exec` no contesta preguntas: lo que necesite aprobación nueva falla [D]. Hay reglas de comandos (`.rules`, `--ignore-rules`) y hooks [C]; cómo pasarlas solo para una ejecución: [S].

### 3.3 agy

`--mode`: `accept-edits`, `auto`, `plan` [C]. ACP añade `default` [C]:

| Modo | Descripción que da la propia CLI [C] |
|---|---|
| `default` | Pregunta antes de ediciones y comandos |
| `accept-edits` | Aprueba ediciones en el espacio de trabajo |
| `auto` | Aprueba ediciones y comandos seguros; pregunta antes de lo irreversible |
| `plan` | Planea antes de ejecutar |

- **Auto** [D] [modos](https://www.antigravity.google/docs/cli/modes): necesita el sandbox de terminal (aquí hay `bwrap` [C]) y cuenta personal. Los comandos corren en el sandbox; los que salen se evalúan y lo irreversible **pregunta**. También pregunta por archivos de configuración protegidos.
- Además: `--sandbox`, `--dangerously-skip-permissions` [C], y reglas `allow`/`ask`/`deny` de forma `accion(objetivo)` (`command(git)`, `mcp(servidor/*)`), con prioridad `deny > ask > allow` [D] [permisos](https://antigravity.google/docs/cli/permissions).
- **Sin terminal (`-p`):** no se puede contestar; lo que pide aprobación se niega en silencio, el proceso sale con 0 y avisa por stderr. Un `control_request` por stdin termina la sesión [D] [headless](https://antigravity.google/docs/cli/headless.md).
- **Contradicción en la web:** la página de modos dice que en headless `--mode=auto` cae a `default` con aviso; la de headless dice que `-p` usa `auto` si está disponible. El changelog local indica que el aviso ocurre cuando falta el sandbox [D]. Probar en la etapa 0 [S].
- **Cómo pregunta a una app:** por `agy acp`, con `session/request_permission`; la app responde `{"outcome":{"outcome":"selected","optionId":"..."}}` (estándar [ACP](https://agentclientprotocol.com/protocol/tool-calls)) [D]; no se provocó aquí [S].
- **Freno propio:** reglas `ask` (`--settings` en CLI; `agy acp` no tiene esa bandera [C] y lee las del `settings.json` guardado [D, changelog]) o hook `PreToolUse` en `.agents/hooks.json` que devuelva `force_ask` o `deny` [D, documentación incluida en la CLI].

### 3.4 Consecuencia para `permisos`

- «Publicar y borrar se preguntan siempre» **no lo garantiza ningún modo auto**. Hay que añadirlo con reglas `ask` o hooks, y probarlo por CLI.
- `evaluar` solo ve lo que la CLI pregunta. Para verlo todo hacen falta hooks.
- Las tres difieren al frenar: Claude bloquea y sigue; Codex tiene revisor propio; agy pregunta.

## 4. Subagentes

| | Claude | Codex | agy |
|---|---|---|---|
| Definición | `.md` con frontmatter en `.claude/agents/`, `~/.claude/agents/`, plugins o `--agents <json>` [C/D] | TOML en `.codex/agents/` o `~/.codex/agents/` [D] | `.md` en `.agents/agents/`, `~/.gemini/config/agents/`, plugins, o `define_subagent` [D] |
| Lanzamiento | herramienta `Agent` | al pedirlo, o por `AGENTS.md`/skills [D] | herramienta `invoke_subagent` [D] |
| Modelo propio | Sí: `sonnet`, `opus`, `haiku`, `fable`, id o `inherit` [D] | Sí: `model` [D] | Nivel `inherit`/`flash`/`pro` [D]; con cuenta personal, cualquier Gemini habilitado [D, changelog] |
| Esfuerzo propio | Sí: `low`–`max` [D] | Sí: `model_reasoning_effort` [D] | No documentado [S] |
| Permisos propios | `permissionMode`, salvo que el padre esté en `plan`, `acceptEdits`, `auto` o `bypass` [D] | Heredan sandbox y aprobación [D] | `commandExecutionPolicy`: `off`/`auto`/`eager`/`sandbox` [D] |
| Límites | 3 niveles (`CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`) [D] | `agents.max_concurrent_threads_per_session` [D]; `max_depth`=1 [S, solo un resumen de búsqueda] | 10 niveles [D] |

Fuentes: [Claude](https://code.claude.com/docs/en/sub-agents) · [Codex](https://learn.chatgpt.com/docs/agent-configuration/subagents.md) · [agy](https://antigravity.google/docs/cli/subagents).

## 5. Delegar en otra IA por MCP

**Es viable en las tres.** Se comprobó con un servidor de prueba (una herramienta `delegar`) que cada CLI lo arranca y lista la herramienta **sin escribir en la configuración**. No se llegó a invocar la herramienta, porque exige un modelo [S].

| CLI | Cómo agregarlo por ejecución |
|---|---|
| Claude | `--mcp-config '{"mcpServers":{"malacate":{"command":"...","args":[]}}}'` (opcional `--strict-mcp-config`) [C] |
| Codex | `-c mcp_servers.malacate.command="..." -c 'mcp_servers.malacate.args=[...]'` [C]; por hilo con `config` en `thread/start` [S] |
| agy | `mcpServers` en `session/new` de ACP, stdio [C]; anuncia también HTTP. Con `agy -p` solo por configuración o plugin |

**Que no pregunte en cada delegación:** Claude, `--allowedTools mcp__malacate__delegar` [C bandera / D]; Codex, `default_tools_approval_mode` del servidor (`auto`, `prompt`, `writes`, `approve`) [D], efecto exacto [S]; agy, regla `allow` `mcp(malacate/delegar)` [D]; en auto solo pasa solo lo marcado de solo lectura [D, changelog].

**Límites de tiempo**

| CLI | Límite |
|---|---|
| Claude | Total ~28 h; sin respuesta ni progreso: 30 min (stdio), 5 min (HTTP). En sesión interactiva pasa a segundo plano a los 2 min; en `-p` no [D] [MCP](https://code.claude.com/docs/en/mcp) |
| Codex | **60 s por herramienta** por defecto; subir con `tool_timeout_sec` [D] [config](https://learn.chatgpt.com/docs/config-file/config-reference) |
| agy | [S] |

**Recomendación:** que `delegar` devuelva al instante un id y haya `estado` / `resultado` aparte. Así ningún límite importa.

**Recursión** (Claude → Codex → Claude…):
- Malacate lanza cada hilo, así que sabe su profundidad: **no entregar `delegar` a un hilo delegado** (o tope de 1).
- Tope de hilos simultáneos y consultar la cuota antes de aceptar.
- El hilo hijo nunca recibe un modo con más permisos que el padre.
- Una IA puede saltarse el control ejecutando `claude`/`codex`/`agy` desde la terminal. Poner reglas `ask` para esos comandos.

**Alternativas:** lanzar la otra CLI por terminal (`claude -p`, `codex exec --json`, `agy -p`): simple, sin control de profundidad ni de permisos. En Codex, `dynamicTools` de `thread/start` + `item/tool/call` evita MCP [C esquema], pero es solo de Codex y experimental.

## 6. Traducción de modos

| Malacate | Claude | Codex (`app-server` / CLI) | agy (ACP / CLI) |
|---|---|---|---|
| **Plan** | `--permission-mode plan` | `collaborationMode.mode="plan"`, `sandbox="read-only"`, `approvalPolicy="on-request"` / `-s read-only -a on-request` | `plan` / `--mode plan` |
| **Preguntar** | `--permission-mode manual` | `read-only`, `on-request`, `approvalsReviewer="user"` / `-s read-only -a on-request` | `default` / sin valor de `--mode`; usar ACP |
| **Auto** | `--permission-mode auto` | `workspace-write`, `on-request`, `auto_review` / `--approve-for-me` | `auto` / `--mode auto` |
| **Sin freno** | `--permission-mode bypassPermissions` | `danger-full-access`, `never` / `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-skip-permissions` al lanzar `agy acp` o `agy` |

- **Preguntar en Codex no es idéntico:** ya no hay «preguntar por cada comando»; en solo lectura los comandos que no escriben corren sin preguntar.
- **Auto:** Claude solo con modelos que lo soporten (`supportsAutoMode`); agy solo con sandbox y cuenta personal. Si no está disponible, caer a **Preguntar**, nunca a Sin freno.
- **Sin freno** conserva reglas `deny` en Claude y en agy [D].

## 7. Pendiente para la etapa 0

Los puntos 1 a 4 se comprobaron el 2026-12-23: ver el [resultado del ensayo](../planes/2026-12-23-etapa-0-prueba-real.md#resultado-del-ensayo-real-2026-12-23). El resto queda [S]:

1. Provocar un permiso real en las tres y guardar las muestras.
2. Formato exacto de `can_use_tool` por `stream-json` y estabilidad de `get_usage`.
3. Invocar `delegar` de verdad y medir límites de tiempo, sobre todo en agy.
4. Que las reglas `ask` frenen publicar y borrar en modo auto.
5. `agy` sin terminal en modo auto.
6. Esfuerzo por subagente en agy y profundidad máxima en Codex.
7. Forma de `rate_limit_event` de Claude y error de cuota agotada en cada CLI.
