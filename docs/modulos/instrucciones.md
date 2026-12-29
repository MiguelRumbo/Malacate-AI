# Módulo `instrucciones`

- Estado: construido con IAs simuladas, en Linux
- Contrato: `crates/contratos/src/instrucciones.rs` · versión 0.1.0
- Código: `crates/modulos/instrucciones/` · pantalla: `app/src/modulos/instrucciones/`
- Decisión: [ADR 0040](../adr/0040-archivos-de-ia-del-proyecto.md)

## Propósito

Encontrar lo que un proyecto trae escrito para las IAs, separarlo en cosas que la persona enciende o apaga, y contar quién lo lee.

## Contrato

| Método | Qué hace | Errores |
|---|---|---|
| `del_proyecto` | Los archivos que hay ahora, lo que dicen y las cuentas. No gasta | `NoExiste`, `Base` |
| `interpretar` | Gasta un mensaje de esa IA y espera. Nada queda encendido | `IaNoPermitida`, `SinCuota`, `SinSesion`, `EnMarcha`, `NadaQueInterpretar`, `Detenida`, `NoSeEntendio`, `Fallo` |
| `detener` | Corta la que está en marcha, sin guardar nada | |
| `decir_no` | Recuerda que la persona dijo que no, o lo olvida | |
| `encender` | Pone o quita el freno, la regla o el agente | `NoRecordable`, `YaProcede`, `YaEsta`, `MuyLargo`, `NoExiste` |
| `para` | Lo encendido que esa IA no carga sola. Lo pide `hilos` | |
| `anotar` | Suma una lectura. La avisa `hilos` | |

## Qué reconoce

- **Instrucciones:** `CLAUDE.md`, `CLAUDE.local.md`, `AGENTS.md`, `GEMINI.md`, `codex.md`, los de Cursor, Copilot, Windsurf y Cline, las reglas de `.claude`, `.agents` y `.cursor`, y lo que `CLAUDE.md` suma con `@`.
- **Agentes:** `.claude/agents`, `.codex/agents` y `.agents/agents`.
- **Permisos:** `.claude/settings.json`.
- **Solo se enseñan:** skills y conectores. Se suman en «Conectores y skills».

Mira hasta 6 carpetas de hondo y 4,000 en total, y se salta librerías y carpetas ocultas que no son de una IA.

## Qué hace cada cosa encendida

| Clase | Encendida | ¿Detiene de verdad? |
|---|---|---|
| Instrucción | Malacate se la da a la IA que no lee ese archivo | No, es texto |
| Bloqueo con freno | Agrega un freno al proyecto | Sí, pregunta antes en todos los modos |
| Bloqueo sin freno | Se da como texto | No, y la pantalla lo dice |
| Permiso | Ese comando exacto deja de preguntar | |
| Agente | Se suma a Agentes, en Plan o Auto según sus herramientas | |

## Qué se cuenta

| Cuenta | De dónde sale | Claude | Codex | Antigravity, OpenCode y Copilot |
|---|---|---|---|---|
| Cargado | la CLI lo informa al empezar | sí | sí, hoy siempre cero | no informa |
| Abierto | la IA lo lee mientras trabaja | sí | sí | sí |
| Dado | Malacate se lo dio en una conversación | sí | sí | sí |

No se ven el `CLAUDE.md` de una subcarpeta que Claude carga al entrar en ella, ni una lectura con un comando que la CLI no reconoce como lectura.

## Dependencias

`nucleo` y los contratos de `proyectos`, `permisos`, `agentes`, `cuotas`, `consumo` y `motores`. Lo que gasta al interpretar se ve en Consumo como «Interpretar archivos de IA».

## Cómo apagarlo

Decir que no. Los archivos siguen a la vista y contados, y nada se manda. Cada cosa se apaga sola en su interruptor.

## Cómo probarlo

`cargo test -p instrucciones` y `cargo test -p malacate rf_8`. En la ventana, [esta guía](../guias/probar-archivos-de-ia.md).

## Pendientes y riesgos

- **Falta probarlo con IAs reales.** Interpretar gasta un mensaje, y qué tan bien separa cada una no se ha visto.
- Copilot carga `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` y lo de `.github/`, según su documentación. OpenCode se abre sin leer la configuración del proyecto, y con ella se quedan fuera sus instrucciones.
- Lo que carga Antigravity sale de su documentación. No se pudo comprobar en la nube.
- Falta probarlo en Windows.
- Una IA puede clasificar mal. Por eso cada cosa enseña la frase del archivo.
- Falta el dibujo en `diseno/`.
