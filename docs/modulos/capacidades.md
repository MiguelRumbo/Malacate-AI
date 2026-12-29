# Módulo `capacidades`

- Estado: construido con IAs simuladas y conectores de prueba (corte 4B)
- Contrato: `crates/contratos/src/capacidades.rs` · versión 0.4.0 (`encender` recibe el proyecto)
- Código: `crates/modulos/capacidades/` · pantalla: `app/src/modulos/capacidades/`

## Propósito

Conectores y skills que se configuran una vez y usa la IA que la persona elija.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `conectores`, `skills` | Todos, con las IAs que los usan en ese proyecto | |
| `crear`, `cambiar` | Guarda la ficha. Nace apagado; cambiar lo que abre lo apaga | `NombreVacio`, `NombreInvalido`, `ProgramaInvalido`, `DireccionInvalida`, `VariableInvalida`, `ConSecreto`, `MuyLargo`, `YaEsta` |
| `encender` | Aprueba exactamente la ficha que la persona vio y lo abre para saber qué ofrece | `Cambio`, `NoExiste` |
| `apagar`, `quitar` | Deja de contestar en el momento, también a media conversación | `NoExiste` |
| `sumar_skill`, `sumar_hallada` | Copia una carpeta con `SKILL.md` | `NoEsSkill`, `ConEnlaces`, `ConSecreto`, `MuyLargo`, `YaEsta` |
| `repartir` | Elige qué IAs lo usan en un proyecto | `NoExiste` |
| `en_tu_equipo` | Lo que cada CLI ya tiene, sin abrir nada | |
| `empezar`, `usar`, `terminar` | La vida de los conectores dentro de un turno | `NoToca`, `Cambio`, `Fallo` |
| `skills_de` | Las que recibe una IA | |

`usar` **no pregunta**: quien lo llama ya tiene el sí. Lo pide `hilos`, con `permisos`.

## Por dentro

- `cliente.rs`: habla con el programa por su entrada y salida (MCP por stdio), con tiempos límite, y tapa claves en lo que contesta. Pasa hasta dos imágenes por respuesta. A todos les pide no mandar estadísticas (`DISABLE_TELEMETRY`, `DO_NOT_TRACK`). El programa corre con el mismo bloqueo que las IAs del proyecto ([`aislamiento`](aislamiento.md)), en su carpeta, salvo que la persona lo suelte.
- `web.rs`: habla con uno de internet (MCP por HTTP) por medio del `curl` del equipo. La clave va por su entrada, nunca en sus argumentos.
- `equipo.rs`: lee `~/.claude.json`, `~/.codex/config.toml` y los de Antigravity, OpenCode y Copilot. Solo se llama al pulsar «Buscar».
- `skills.rs`: revisa la carpeta completa antes de copiar.

## Dependencias

`nucleo`, y de otros contratos `permisos` (olvidar lo permitido) y los tipos de `motores`.

## Cómo apagarlo

Ajustes, «Conectores y skills». Apagado, ninguna IA los recibe ni ve sus nombres y no se abre ningún programa. Lo configurado se conserva.

## Lo que falta

- Probarlo con las IAs reales, y en Windows y macOS. Con uno real, el de Blender, funcionó en Linux.
- Conectores de internet que piden iniciar sesión en una página (OAuth): hoy solo con una clave o sin ella.
- Capacidades distintas por agente: hoy valen las del proyecto.

## Decisiones de diseño

En el [ADR 0027](../adr/0027-conectores-que-abre-malacate.md). Cómo se usa: [guía de conectores](../guias/conectores.md).
