# Módulo `motores`

- Estado: en construcción, etapa 0. Claude, Codex y Antigravity ensayadas con IAs reales el 2026-12-23; OpenCode y Copilot, con sus programas y un modelo de mentira
- Contrato: `crates/contratos/src/motores.rs` · versión 0.15.0 ([ADR 0071](../adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md))
- Código: `crates/modulos/motores/` · pantalla: `app/src/modulos/motores/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; aprobado por MiguelRumbo

## Propósito

Habla con cada IA y traduce su idioma al de la app. Es el único lugar que sabe cómo funciona cada CLI.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `modos` | nada | modos en que se puede confiar con esa IA en este equipo; vacío: no se ofrece | ninguno |
| `version` | nada | versión instalada | `NoInstalado` |
| `modelos` | nada | lista de `Modelo`: id, nombre, esfuerzos que admite y si corre en este equipo (`local`) | `NoInstalado`, `SinSesion`, `NoDisponible` |
| `cuota` | nada | lista de `Ventana`: grupo, duración, porcentaje usado y reinicio | `NoDisponible` |
| `filtra` | nada | si consulta a Malacate antes de cada acción; sin eso no se abre en Acceso completo | ninguno |
| `del_filtro` | lo que la CLI le mandó al filtro | la `Accion`, o `None` si no le toca a Malacate | ninguno |
| `iniciar` | `Pedido`: carpeta, mensaje, modo, modelo, esfuerzo, sesión previa y servidor de ayudantes y filtro | `Sesion` | `NoInstalado`, `Falla` |
| `Sesion::agregar` | id y texto | `true` si se le mandó al turno en marcha: después dirá `Agregado` o `NoAgregado`. Solo Claude y Codex ([ADR 0062](../adr/0062-la-conversacion-no-se-para.md)) | `SesionCerrada` |
| `previas` | nada | las conversaciones que la persona tuvo con esa CLI fuera de Malacate, o `None` si no las deja leer ([ADR 0064](../adr/0064-traer-conversaciones-de-fuera.md)) | `NoInstalado`, `NoDisponible` |
| `previa` | su id | esa conversación, completa y en orden, sin lo que respondieron sus acciones | `NoDisponible` |

Una `Sesion` es un turno. Al soltarla se cierra la CLI con todo lo que abrió.

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `siguiente` | cuánto esperar | `EventoMotor`, o nada si no hubo novedades | `SesionCerrada` |
| `responder` | id del permiso, decisión | nada | `SesionCerrada`, `PermisoVencido` |
| `interrumpir` | nada | nada | `SesionCerrada` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `motor.cambio` | IA, estado | se instala, pierde la sesión o cambia de versión |

### Puertos que necesita

| Puerto | Lo implementa |
|---|---|
| `Motor` | `claude`, `codex`, `antigravity`, `opencode`, `copilot`, `simulado` |

## Dependencias

- Del núcleo: configuración, eventos, errores.
- De otros contratos: ninguno.

## Cómo apagarlo

- Cada motor por separado: `motores.<ia>.activo = false`.
- Un motor apagado no aparece como disponible y `reparto` no lo elige.

## Flujo principal

1. Comprueba que la CLI existe, su versión y su sesión, sin leer credenciales.
2. La ejecuta en la carpeta del hilo.
3. Traduce cada línea a `EventoMotor`: texto, acción, permiso, límite, uso de contexto, consumo del turno, qué usó, error o fin. El consumo sale ya en la [forma común](consumo.md#la-medición).
4. Al terminar o detener, cierra el proceso y todos sus hijos.

## Modelos, esfuerzo y modo

- Las listas de modelos y esfuerzos las informa cada CLI; no se fijan en el código.
- Se pueden elegir en cada turno.
- `Uso` dice cada skill, plugin, conector y subagente del turno, con los tokens de las respuestas en que intervino. Lo lleva `adaptadores/usos.rs`, igual para todas; cada adaptador solo le avisa qué empezó, qué terminó y cuándo llegó una respuesta.
- El **uso de contexto** (cuánto de la memoria de la conversación va lleno) es distinto de la cuota.

### Traducción de modos

Detalle en [capacidades de cada CLI](../investigacion/capacidades-cli.md#6-traducción-de-modos).

| Malacate | Claude | Codex (`app-server`) | Antigravity (ACP) |
|---|---|---|---|
| Plan | `plan` | modo `plan`, `read-only` | `plan` |
| Preguntar | `manual` y reglas `ask` | `untrusted`, revisa la persona | `default` |
| Auto | `auto`: su clasificador decide | `on-request` con `auto_review`; encerrada por Malacate, `never` | `default`; contesta `permisos` |
| Acceso completo | `bypassPermissions` | `danger-full-access`, `never` | en Windows, `default` y contesta `permisos`; en Linux no se ofrece |

Es la capa de la IA. El modo decide qué se pregunta. Hasta dónde alcanza lo que la IA ejecuta lo decide [`aislamiento`](aislamiento.md), y vale en todos los modos: cada adaptador le pide a él el programa que abre (`encerrada.rs`) y le dice a la IA que está encerrada. Encerrada por Malacate, Codex no arma además su propio bloqueo: no cabe uno dentro de otro.

### El filtro de Malacate en cada CLI

Claude y Codex corren un programa antes de cada acción (`PreToolUse`), también en Acceso completo.

| | Claude | Codex |
|---|---|---|
| Si el filtro falla | no corre: `onFailure: "block"` | la orden se envuelve para que cualquier cosa que no sea un sí salga con 2 y un motivo |
| Que esté puesto | se comprueba la versión mínima | `hooks/list` antes del turno: sin su marca de confianza, no empieza |
| Que nada se lo salte | — | lo que empieza sin haber pasado corta el turno |
| Versión mínima | la de `claude.rs` | 0.180 |

- **Claude:** la regla `ask` propia no basta: su clasificador puede pasarla por alto. Quien pregunta es el filtro.
- **Hooks del repositorio.** Correrían programas sin que nadie los pida. En Claude, si el proyecto los trae, no se lee su configuración, pero sí su `CLAUDE.md`. En Codex se apagan. En Acceso completo sí corren.
- **Lo demás que se apaga** fuera de Acceso completo: servidores MCP personales y, en Codex, complementos y conectores de la cuenta que no se eligieron.
- **Conectores de la cuenta.** `de_cuenta` pide la lista a la CLI: `mcp_status` en Claude, y espera mientras dice `connectorsPending`; `app/list` en Codex, después de `account/read`. Si no hay sesión contesta `SinSesion`. En Claude también espera a que baje las skills de la cuenta ([ADR 0071](../adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md)). `Pedido.de_cuenta` lleva los elegidos: en Claude van en `--mcp-config` como `claudeai-proxy`, y en Codex en `apps`. Se usan sin pasar por Malacate, así que pregunta el filtro; sin filtro no se abre ninguno.
- **Sin los archivos del proyecto.** Con `Pedido.sin_archivos`, Claude recibe `claudeMdExcludes` con la carpeta. Las demás lo ignoran: Codex y OpenCode no los cargan nunca, y Copilot no hace caso de su opción cuando la abre otro programa.
- **Complementos de la cuenta.** `complementos` los pide a Codex con `plugin/installed`, y repite la pregunta hasta que baja los que faltan, 15 segundos como mucho. Las demás CLI no los dicen y contestan `None`.
- **Antigravity:** en Linux no tiene filtro y va siempre encerrada. En Windows, [abajo](#antigravity-en-windows).
- **OpenCode y Copilot:** [abajo](#opencode-y-copilot).

La app contesta las consultas ([ADR 0010](../adr/0010-sesiones-y-freno-en-la-app.md)). Si una IA no acepta el modo pedido, el turno no empieza.

### Dentro del bloqueo de Windows

- **Codex** se abre con su `codex.exe`, no con el guion de Node de `npm`: Node no puede recorrer `AppData` desde adentro.
- **Claude** cree que todo comando de PowerShell falla con 5. Lo lanza con `cmd`, que adentro se cae al terminar (`0xC0000005`, del que solo llega el 5). Se le avisa a la IA y la conversación dice que no se sabe si terminó bien.

## Antigravity en Windows

No se encierra y solo se abre en proyectos en Abierto ([ADR 0048](../adr/0048-antigravity-en-windows.md)).

- **Su carpeta** es `antigravity/<proyecto>/.gemini`, en los datos de la app. Va con `--gemini-dir`: ahí quedan sus conversaciones y el gancho (`config/hooks.json`).
- **El gancho** es siempre el mismo: `%MALACATE_FILTRO% || echo <no>`. La orden de cada turno va en esa variable, para que dos hilos no se crucen. Si falta, truena o no contesta, es un no. Ese texto no lleva acentos: `cmd` los rompería, y una respuesta que Antigravity no entiende deja pasar la acción.
- **`malacate filtro <llave> --antigravity`** contesta en su formato y siempre sale con 0. Cómo se escribe esa respuesta lo sabe solo el adaptador (`para_antigravity`).
- **No se usa `--dangerously-skip-permissions`** en ningún modo.
- **Si el proyecto trae `hooks.json`, `mcp_config.json` o `plugins`** en `.agents` o `.agent`, no se abre, salvo en Acceso completo. Aun ahí, el no del filtro gana.
- **Sin filtro** solo se abre en Plan, para consultas sin herramientas: su gancho le niega todas.
- Con esa carpeta encuentra la sesión de la persona (`agy` 1.6.5, 2026-12-29). Solo `acp` acepta `--gemini-dir`; `models` y `usage` van sin ella.
- Probada desde la ventana en Auto, con cuenta y un modelo de Gemini. Los otros tres niveles, solo con modelo de mentira.

## OpenCode y Copilot

Hablan ACP, como Antigravity: `acp.rs` traduce y cada adaptador pone sus diferencias en un `Dialecto`. Por qué así: [ADR 0046](../adr/0046-opencode-y-copilot.md).

| | OpenCode | Copilot |
|---|---|---|
| Modos | los cuatro; quien contesta es `permisos` | los cuatro; quien contesta es `permisos` |
| Filtro | plugin de Malacate (`opencode.js`), en una carpeta que se borra al terminar | gancho `preToolUse` de un plugin igual de pasajero |
| Prueba de que está puesto | el plugin crea el modo `malacate`: sin él, el turno no empieza | versión mínima; no se abre si algo apaga los ganchos |
| Lo del repositorio que lanza programas | no se lee su configuración, ni sus instrucciones | si trae ganchos, no se abre, salvo en Acceso completo |
| Servidores MCP de la persona | apagados | apagados |
| Consumo | de cada modelo en el turno, por el plugin | el total del turno |
| Cuota | no informa | no informa |
| Subagentes | negados: su permiso no llega por ACP y el turno se quedaría esperando | sí, y también consultan |
| Versión mínima | 1.19.0 | 1.0.129 |

- **La cuota de Copilot** se pide a `copilot --headless --stdio` con `account.getQuota`, el método de su kit oficial; ACP no la da. No gasta y tarda menos de un segundo. GitHub lo marca como experimental: si cambia, se dice que no se pudo leer y lo demás sigue. Sus mensajes van con `Content-Length` (`Arranque::con_tamano`). Con la real: `cargo test -p motores la_cuota_de_verdad -- --ignored --nocapture`.
- **Copilot en Windows** solo se abre en proyectos en Abierto ([ADR 0050](../adr/0050-copilot-en-windows.md)).
- **Modelos de este equipo.** `locales.rs` pregunta a Ollama, LM Studio y llama.cpp en sus puertos de siempre (o el de `OLLAMA_HOST`). Local es el que atiende uno de ellos en este equipo; los de nube de Ollama, no.
- **Un modelo local que piensa** se declara así a OpenCode (`reasoning` e `interleaved`). Sin eso, tras usar una herramienta su pensamiento sale como respuesta o se queda a medias.
- **`glob`** da nombres, no contenido: dentro de la carpeta se consulta como `ls`.
- **Sin elegir** usa el primer modelo local que sepa usar herramientas; si no hay, el que la persona puso en OpenCode; si tampoco, no empieza.
- **Espacio de verdad.** Ollama decide cuánto contexto da al abrir el modelo, y recorta sin avisar. Se abre antes del turno, se le pregunta, y con menos de 16 000 tokens no empieza y dice cómo subirlo.
- **Permiso antes que la acción.** OpenCode a veces pide permiso y luego anuncia qué va a hacer. Se espera ese anuncio para preguntar con su nombre. Si pasa medio segundo sin decir nada, se pregunta igual como acción desconocida.
- **Comandos sin programa.** OpenCode no consulta por `> archivo`. Se antepone `sleep 0; ` y se quita al mostrarlo y al revisarlo.
- **`npm` en Windows** deja un guion: los dos se abren por su `.exe`.
- **Primer turno sin bloqueo:** OpenCode baja unos 64 MB antes de cargar un plugin, y espera más de un minuto. Encerrada no: se le deja puesto lo que busca.

Se prueban con sus programas y un modelo de mentira (`de_mentira.rs`), sin cuenta y sin gastar: `cargo test -p motores -- --ignored opencode:: copilot::` y, encerradas (Copilot, solo en Linux), `cargo test -p ensayo --test encerradas -- --ignored`. GitHub lo repite en Linux y en Windows 11 cuando cambia algo de los motores o del aislamiento ([ias](../../.github/workflows/ias.yml)).

## Conversaciones de fuera

Un archivo por CLI en `previas/`. Con las de este equipo, sin gastar: `cargo test -p motores las_de_verdad -- --ignored --nocapture`. Comprobado el 2026-12-31 con lo que dejaron Claude Code 2.1.358, Codex 0.180.0, OpenCode 1.19.6 y Copilot 1.0.129 hablando con un modelo de mentira.

## Preguntas, texto en vivo, imágenes y formato

| | Claude | Codex | Antigravity |
|---|---|---|---|
| Pregunta | `AskUserQuestion`; la respuesta va en su entrada | `item/tool/requestUserInput`; una secreta se niega | llega como permiso |
| Texto a pedazos | `--include-partial-messages` | `item/agentMessage/delta` | `agent_message_chunk` |
| Imagen | bloque `image` en base64 | `localImage` con su ruta | bloque `image` si la CLI dice que las admite |
| Formato fijo | `--json-schema`; llega en `structured_output` | `outputSchema`, para ese turno | no: contesta con texto |
| Revisor | `/code-review`, `/security-review` | `review/start` | no trae |

Claude y Codex mandan después el mensaje entero: solo se entrega lo que faltaba ([ADR 0033](../adr/0033-lo-que-ya-ofrecen-las-cli.md)).

## Qué archivos de IA lee cada una

`EventoMotor::Leyo` dice qué archivos leyó, y si los cargó sola al empezar o los abrió trabajando. `dice_que_carga` es falso si la CLI no informa lo primero ([ADR 0040](../adr/0040-archivos-de-ia-del-proyecto.md)).

| IA | Al empezar | Trabajando |
|---|---|---|
| Claude | pregunta `get_context_usage`, que no gasta: `memoryFiles` | herramienta `Read` |
| Codex | `instructionSources` al abrir la conversación; vacío, porque se abre sin confiar en la carpeta | `commandActions` de tipo `read` |
| Antigravity | no lo informa | lecturas que pide por ACP |
| OpenCode | no lo informa; las del proyecto no las carga | lecturas que pide por ACP |
| Copilot | no lo informa | lecturas que pide por ACP |

## Servidor de ayudantes

`Pedido.ayudantes` es el servidor MCP de [`delegacion`](delegacion.md), solo para ese turno. Por ahí llegan también los [conectores](capacidades.md): las CLIs no los abren. Codex espera una herramienta hasta 29 minutos.

| IA | Cómo lo recibe | ¿Pregunta antes de usar sus herramientas? | En Plan |
|---|---|---|---|
| Claude | `--mcp-config`, con `--strict-mcp-config` | No: el adaptador contesta «sí» | Debería funcionar; sin comprobar con la real |
| Codex | configuración del hilo, `default_tools_approval_mode = "approve"`; encerrada en Windows, por dirección web | No | Debería funcionar; sin comprobar con la real |
| Antigravity | `mcpServers` por ACP | Sí | Sí, con el mismo permiso |

- En Claude el «sí» automático exige que el servidor vaya en ese pedido y que el nombre sea exactamente `mcp__<servidor>__<herramienta>`, con `delegar`, `estado`, `resultado`, `proponer_hilos` o `proponer_recuerdo`. `--strict-mcp-config` deja fuera cualquier otro servidor con ese nombre.
- En Antigravity se sigue preguntando: no tiene cómo ignorar los servidores de la persona o del proyecto, y uno llamado `malacate` se vería igual que el propio.
- Encerrada, Antigravity ve de los datos de la app solo el programa puente y el archivo de la llave, en solo lectura, y llega a `127.0.0.1`. Probado con `bwrap` real.
- Sin probar: el puente dentro del encierro cuando Malacate se distribuye como AppImage, que necesita más archivos que su ejecutable.

## Decisiones de diseño

- Estrategia y adaptador: cinco IAs con el mismo contrato y formatos distintos.
- Capa anticorrupción: ningún tipo propio de una CLI sale de su adaptador.
- Conversación en dos sentidos, porque los permisos necesitan respuesta a mitad del turno.
- Un límite solo se reconoce en señales de error, nunca en el texto que escribe la IA.

## Cómo probarlo

RF-01, RF-02, RF-14, RF-25 y RF-26. Cada adaptador se prueba con muestras guardadas de su CLI, sin red ni cuota. Todos pasan la misma prueba del contrato.

## Qué significa que abrió sesión

`EventoMotor::Sesion` quiere decir que la IA **ya recibió el mensaje**, no solo que abrió una conversación: `hilos` decide con eso si lo reenvía. Codex la anuncia cuando acepta el turno y Antigravity al salir el mensaje. Si falta iniciar sesión, `siguiente` devuelve `ErrorMotor::SinSesion`.

## Cuando el encierro de Codex bloquea algo

Codex tiene dos caminos para escribir un archivo. Con `apply_patch` pide permiso siempre. Con un comando (`cat > archivo`) solo lo pide si el modelo se acuerda; si no, el comando falla y nadie pregunta.

1. El adaptador reconoce el bloqueo y lo muestra como una acción que falló.
2. Le avisa a Codex dentro del mismo turno (`turn/steer`), una sola vez, para que pida el permiso.
3. Si acaba sin pedirlo, el turno termina con `Error`, no con `Fin`: el hilo queda interrumpido y «Continuar» lo retoma. En Plan no, porque ahí no tenía que escribir.

El permiso lo sigue decidiendo `permisos`. El encierro no cambió.

- **Versión mínima: 0.180.** Con una anterior el turno no empieza y se pide actualizar.
- El aviso va en `additionalContext` de `turn/start`. Las instrucciones de `thread/resume` no le llegan al modelo.
- Puede quedar interrumpido un turno que sí acabó, si Codex decidió que lo bloqueado no hacía falta. Se prefiere eso a dar por hecho algo que falta.
- El reconocimiento se comprobó en Linux. En macOS y Windows falta ver qué texto deja un comando lento que se bloquea.
- Un bloqueo dentro de un subagente de Codex no se detecta.

## Pendientes y riesgos

- **Copilot con una cuenta real:** en Windows entra, lista sus modelos y trabaja en Abierto. Falta ver cómo dice que se acabó el plan y, en Linux, su sesión del llavero estando encerrado.
- **OpenCode con un modelo de verdad:** probado en Windows con `gpt-oss:20b`. Falta ver otros modelos locales y qué dice cada proveedor al llegar a su límite.
- `Uso` se probó con mensajes inventados según la documentación oficial. En Codex falta ver si el aviso de tokens llega antes o después de la herramienta: de eso depende a qué respuesta se le cuentan.
- Los formatos de las CLIs pueden cambiar sin aviso: se fija un rango de versiones probadas.
- **`Pedido.lecturas`** son carpetas de fuera que la IA puede leer, nunca cambiar. Codex las recibe en su perfil, Antigravity montadas en solo lectura, las dos sin contraseñas ni llaves; Claude pide permiso y lo contesta `permisos`. El perfil se probó con Codex 0.180, sin cuenta ni mensajes.
- **En Linux, Antigravity trabaja siempre encerrada** ([`aislamiento`](aislamiento.md)): Plan con el proyecto en solo lectura y Auto escribiendo solo en su copia. Preguntar no se ofrece, porque edita sin consultar. Sin `bwrap` o `xdg-dbus-proxy`, `modos` está vacío. Sus conversaciones quedan en `antigravity/` de los datos de la app, una carpeta por proyecto ([ADR 0012](../adr/0012-encierro-de-antigravity.md)).
- **Codex:** las reglas personales de `~/.codex/rules` tampoco se pueden anular. La app debe avisar si existen.
- El contrato no distingue borrar o mover un archivo: salen como acción desconocida y se preguntan.
- En Claude, al retomar una sesión, el consumo no incluye a sus subagentes.
- Las conexiones candidatas (`codex app-server`, flujo JSON de Claude y `agy acp`) se confirman en la etapa 0.
