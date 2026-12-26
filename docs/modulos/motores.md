# Módulo `motores`

- Estado: en construcción, etapa 0. Ensayado con las tres IAs reales el 2026-12-23
- Contrato: `crates/contratos/src/motores.rs` · versión 0.9.0 ([ADR 0045](../adr/0045-permisos-en-dos-capas.md))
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
| `modelos` | nada | lista de `Modelo`: id, nombre y esfuerzos que admite | `NoInstalado`, `SinSesion`, `NoDisponible` |
| `cuota` | nada | lista de `Ventana`: grupo, duración, porcentaje usado y reinicio | `NoDisponible` |
| `filtra` | nada | si consulta a Malacate antes de cada acción; sin eso no se abre en Acceso completo | ninguno |
| `del_filtro` | lo que la CLI le mandó al filtro | la `Accion`, o `None` si no le toca a Malacate | ninguno |
| `iniciar` | `Pedido`: carpeta, mensaje, modo, modelo, esfuerzo, sesión previa y servidor de ayudantes y filtro | `Sesion` | `NoInstalado`, `Falla` |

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
| `Motor` | `claude`, `codex`, `antigravity`, `simulado` |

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
- `Uso` dice cada skill, plugin, conector y subagente del turno, con los tokens de las respuestas en que intervino. Lo lleva `adaptadores/usos.rs`, igual para las tres; cada adaptador solo le avisa qué empezó, qué terminó y cuándo llegó una respuesta.
- El **uso de contexto** (cuánto de la memoria de la conversación va lleno) es distinto de la cuota.

### Traducción de modos

Detalle en [capacidades de cada CLI](../investigacion/capacidades-cli.md#6-traducción-de-modos).

| Malacate | Claude | Codex (`app-server`) | Antigravity (ACP) |
|---|---|---|---|
| Plan | `plan` | modo `plan`, `read-only` | `plan` |
| Preguntar | `manual` y reglas `ask` | `untrusted`, revisa la persona | `default` |
| Auto | `auto`: su clasificador decide | `on-request` con `auto_review`; encerrada por Malacate, `never` | `default`; contesta `permisos` |
| Acceso completo | `bypassPermissions` | `danger-full-access`, `never` | no se ofrece |

Es la capa de la IA. El modo decide qué se pregunta. Hasta dónde alcanza lo que la IA ejecuta lo decide [`aislamiento`](aislamiento.md), y vale en todos los modos: cada adaptador le pide a él el programa que abre (`encerrada.rs`) y le dice a la IA que está encerrada. Encerrada por Malacate, Codex no arma además su propio bloqueo: no cabe uno dentro de otro.

### El filtro de Malacate en cada CLI

Las dos corren un programa antes de cada acción (`PreToolUse`), también en Acceso completo.

| | Claude | Codex |
|---|---|---|
| Si el filtro falla | no corre: `onFailure: "block"` | la orden se envuelve para que cualquier cosa que no sea un sí salga con 2 y un motivo |
| Que esté puesto | se comprueba la versión mínima | `hooks/list` antes del turno: sin su marca de confianza, no empieza |
| Que nada se lo salte | — | lo que empieza sin haber pasado corta el turno |
| Versión mínima | la de `claude.rs` | 0.180 |

- **Claude:** la regla `ask` propia no basta: su clasificador puede pasarla por alto. Quien pregunta es el filtro.
- **Hooks del repositorio.** Correrían programas sin que nadie los pida. En Claude, si el proyecto los trae, no se lee su configuración, pero sí su `CLAUDE.md`. En Codex se apagan. En Acceso completo sí corren.
- **Lo demás que se apaga** fuera de Acceso completo: servidores MCP personales y, en Codex, complementos y conectores.
- **Antigravity:** no tiene filtro; sigue como antes, siempre encerrada.

La app contesta las consultas ([ADR 0010](../adr/0010-sesiones-y-freno-en-la-app.md)). Si una IA no acepta el modo pedido, el turno no empieza.

### Dentro del bloqueo de Windows

- **Codex** se abre con su `codex.exe`, no con el guion de Node de `npm`: Node no puede recorrer `AppData` desde adentro.
- **Claude** cree que todo comando de PowerShell falla con 5. Lo lanza con `cmd`, que adentro se cae al terminar (`0xC0000005`, del que solo llega el 5). Se le avisa a la IA y la conversación dice que no se sabe si terminó bien.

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

- Estrategia y adaptador: tres IAs con el mismo contrato y formatos distintos.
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

- `Uso` se probó con mensajes inventados según la documentación oficial. En Codex falta ver si el aviso de tokens llega antes o después de la herramienta: de eso depende a qué respuesta se le cuentan.
- Los formatos de las CLIs pueden cambiar sin aviso: se fija un rango de versiones probadas.
- **`Pedido.lecturas`** son carpetas de fuera que la IA puede leer, nunca cambiar. Codex las recibe en su perfil, Antigravity montadas en solo lectura, las dos sin contraseñas ni llaves; Claude pide permiso y lo contesta `permisos`. El perfil se probó con Codex 0.180, sin cuenta ni mensajes.
- **Antigravity trabaja siempre encerrada** (solo Linux, [`aislamiento`](aislamiento.md)): Plan con el proyecto en solo lectura y Auto escribiendo solo en su copia. Preguntar no se ofrece, porque edita sin consultar. Sin `bwrap` o `xdg-dbus-proxy`, `modos` está vacío. Sus conversaciones quedan en `antigravity/` de los datos de la app, una carpeta por proyecto ([ADR 0012](../adr/0012-encierro-de-antigravity.md)).
- **Codex:** las reglas personales de `~/.codex/rules` tampoco se pueden anular. La app debe avisar si existen.
- El contrato no distingue borrar o mover un archivo: salen como acción desconocida y se preguntan.
- En Claude, al retomar una sesión, el consumo no incluye a sus subagentes.
- Las conexiones candidatas (`codex app-server`, flujo JSON de Claude y `agy acp`) se confirman en la etapa 0.
