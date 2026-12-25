# 0040: Los archivos de IA de un proyecto se proponen, no mandan

- Estado: propuesto
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] detectarlos al agregar un proyecto, avisar del gasto y preguntar sí o no, no modificarlos, encender o apagar cada cosa y contar lecturas; [Claude→MiguelRumbo] cómo
- Afecta a: instrucciones 0.1.0 (nuevo), motores 0.8.0, permisos 0.12.0, hilos, agentes, nucleo, app

El 0039 lo usa el pull request de `escritorio`.

## Contexto y problema

Un proyecto puede traer `CLAUDE.md`, `AGENTS.md`, `GEMINI.md` y parecidos. Cada IA carga unos y otros no, y la persona no lo ve. Como los escribe cualquiera que toque el repositorio, tampoco pueden decidir qué se permite.

Lo que se comprobó en la nube, con servidores de modelo falsos y sin gastar:

| IA, como la abre Malacate | Carga sola | ¿Dice qué cargó? |
|---|---|---|
| Claude Code 2.1.358 | `CLAUDE.md`, lo que suma con `@`, `.claude/rules` y `CLAUDE.local.md`. `AGENTS.md` solo si no hay `CLAUDE.md` | Sí, lo del inicio. No avisa cuando carga el de una subcarpeta |
| Codex 0.180.0 | **Ninguno**: Malacate la abre sin confiar en la carpeta | Sí |
| Antigravity | `AGENTS.md`, `GEMINI.md` y sus reglas, **según su documentación** | No |

Nadie carga `codex.md`.

## Decisión

1. **Detectar no gasta.** Se leen las carpetas del proyecto, sin seguir enlaces que salgan de ellas ni abrir archivos de claves.
2. **Interpretar pide un sí** y gasta un mensaje, con la IA que elija la persona. Antes se dice cuánto pesan los archivos y a quién se mandan.
3. **La IA que interpreta no puede hacer nada.** Trabaja en Plan, en una carpeta vacía y con todo permiso negado. Recibe los archivos como dato y con los secretos tapados.
4. **Solo vale lo que el archivo dice.** Cada propuesta trae la cita; si no está en el archivo, se descarta. Un comando permitido o un freno tiene que aparecer escrito tal cual.
5. **Nada queda encendido solo.** Los permisos ni siquiera se ofrecen en montón, y uno de la lista fija nunca se puede encender.
6. **Se usan las piezas que ya existen.** Un bloqueo pone un freno de `permisos`; un permiso, su regla; un agente entra a `agentes`. Lo demás es solo texto, y la pantalla lo dice.
7. **Sin repetir.** Malacate da lo encendido solo a la IA que no carga ese archivo por su cuenta.
8. **Contar solo lo que se sabe.** Tres cuentas aparte: cargado al empezar, abierto mientras trabaja y dado por Malacate. Lo que una IA no informa dice «No informa», nunca cero.
9. **Los archivos no se tocan.** Si uno cambia, lo encendido sigue y se avisa que el archivo ya no lo dice.

Los agentes y los permisos de Claude Code tienen formato fijo: se leen sin gastar.

## Opciones consideradas

- **Abrir Codex confiando en la carpeta**, para que cargue `AGENTS.md`: también activaría la configuración y los ganchos del repositorio.
- **Interpretar con reglas fijas, sin IA:** no gasta, pero no distingue «nunca publiques» de «nunca uses comas».
- **Encender todo al interpretar:** un repositorio ajeno podría darse permisos.
- **Contar buscando el texto en la conversación:** daría números inventados.

## Consecuencias

- Un freno detiene y pregunta. No aísla: eso es del aislamiento, otro trabajo.
- En Sin freno, los frenos no se aplican.
- Las instrucciones de un agente pasan de 4,000 a 16,000 letras: los que traen los proyectos suelen ser más largos.
- Si una CLI cambia qué carga, hay que actualizar `buscar.rs`.
