# Módulo `capacidades`

- Estado: construido con IAs simuladas y conectores de prueba (corte 4B)
- Contrato: `crates/contratos/src/capacidades.rs` · versión 0.7.0 ([ADR 0071](../adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md))
- Código: `crates/modulos/capacidades/` · pantalla: `app/src/modulos/capacidades/`

## Propósito

Conectores y skills que se configuran una vez y usa la IA que la persona elija. Y lo que cada IA ya trae: de su CLI, de sus plugins y de su cuenta.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `conectores`, `skills` | Todos, con las IAs que los usan en ese proyecto | |
| `crear`, `cambiar` | Guarda la ficha. Nace apagado; cambiar lo que abre lo apaga | `NombreVacio`, `NombreInvalido`, `ProgramaInvalido`, `DireccionInvalida`, `VariableInvalida`, `ConSecreto`, `MuyLargo`, `YaEsta` |
| `encender` | Aprueba exactamente la ficha que la persona vio y lo abre para saber qué ofrece | `Cambio`, `NoExiste` |
| `apagar`, `quitar` | Deja de contestar en el momento, también a media conversación | `NoExiste` |
| `sumar_skill`, `sumar_hallada` | Copia una carpeta con `SKILL.md` | `NoEsSkill`, `ConEnlaces`, `ConSecreto`, `MuyLargo`, `YaEsta` |
| `repartir` | Elige qué IAs lo usan en un proyecto | `NoExiste` |
| `en_tu_equipo` | Lo que cada CLI ya tiene, de qué plugin viene y si le llega en ese proyecto. No abre nada | |
| `agente_hallado` | El archivo de un agente de ahí. Lo pide `instrucciones` para «Traer» | |
| `anotar_cuenta`, `de_cuenta` | Los conectores de la cuenta que dijo su CLI, y cuáles usa el proyecto | |
| `anotar_complementos` | Los complementos de la cuenta que dijo su CLI, y cuáles están apagados. Vale mientras la app siga abierta | |
| `usar_de_cuenta`, `elegidos_de_cuenta` | Encender uno, y los que recibe la IA | `NoExiste` |
| `empezar`, `usar`, `terminar` | La vida de los conectores dentro de un turno | `NoToca`, `Cambio`, `Fallo` |
| `skills_de` | Las que recibe una IA: las repartidas, y las suyas que su CLI no carga así como se abre | |

`usar` **no pregunta**: quien lo llama ya tiene el sí. Lo pide `hilos`, con `permisos`.

## Por dentro

- `cliente.rs`: habla con el programa por su entrada y salida (MCP por stdio), con tiempos límite, y tapa claves en lo que contesta. Pasa hasta dos imágenes por respuesta. A todos les pide no mandar estadísticas (`DISABLE_TELEMETRY`, `DO_NOT_TRACK`). El programa corre con el mismo bloqueo que las IAs del proyecto ([`aislamiento`](aislamiento.md)), en su carpeta, salvo que la persona lo suelte.
- `web.rs`: habla con uno de internet (MCP por HTTP) por medio del `curl` del equipo. La clave va por su entrada, nunca en sus argumentos.
- `equipo.rs`: lee las carpetas de skills y agentes, los plugins y la configuración de las cinco CLIs. `skill_llega` y sus vecinas dicen qué carga cada una, encerrada o no: es la tabla del [ADR 0065](../adr/0065-lo-que-ya-trae-cada-ia.md). Los plugins los lee `nucleo::plugins`, que también usa `aislamiento`.
- **Lo de la cuenta** sale de dos partes. Los conectores los dice la CLI (`de_cuenta` de `motores`). Las skills y los plugins ya los bajó: `EnTuEquipo.cuenta` los marca, y solo cuentan los de la cuenta que tiene la sesión. La pantalla pregunta al entrar, a todas las CLIs a la vez, y recuerda la respuesta media hora, salvo que faltara la sesión (`cuenta.ts`). `SinCuenta` dice por qué no se supo.
- **Un complemento es un plugin entero** (`ClaseDeHallazgo::Complemento`) y sale aunque no traiga nada visible. `NoLlega` en uno: está en la cuenta y su CLI todavía no lo baja.
- **Las carpetas de skills que la persona sumó** en la configuración de Copilot, OpenCode o Antigravity también se leen (`sumadas`). Las rutas relativas no: dependen del proyecto.
- Tablas `de_cuenta` (lo que hay) y `de_cuenta_en_uso` (lo elegido por proyecto). Una lista vacía no se guarda: puede ser una sesión vencida.
- `skills.rs`: revisa la carpeta completa antes de copiar.

## Dependencias

`nucleo`, y de otros contratos `permisos` (olvidar lo permitido) y los tipos de `motores`.

## Cómo apagarlo

Ajustes generales, Hilos, «Usar conectores y skills». Apagado, ninguna IA los recibe ni ve sus nombres y no se abre ningún programa. Lo configurado se conserva. Lo que cada CLI carga sola sigue llegando.

## Lo que falta

- **Lo de la cuenta con una cuenta de verdad:** solo se ha visto con una de mentira. Los pasos, en [esta guía](../guias/probar-lo-que-trae-cada-ia.md).
- **Las skills guardadas en ChatGPT:** Codex las usa en cada mensaje, pero su programa no las lista. No se pueden enseñar.
- Probarlo con las IAs reales, y en Windows y macOS. Con uno real, el de Blender, funcionó en Linux.
- Conectores de internet que piden iniciar sesión en una página (OAuth): hoy solo con una clave o sin ella, o los que ya están en la cuenta de la IA.
- Capacidades distintas por agente: hoy valen las del proyecto.

## Decisiones de diseño

En los ADR [0027](../adr/0027-conectores-que-abre-malacate.md), [0065](../adr/0065-lo-que-ya-trae-cada-ia.md), [0066](../adr/0066-conectores-de-la-cuenta.md) y [0071](../adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md). Cómo se usa: [guía de conectores](../guias/conectores.md).
