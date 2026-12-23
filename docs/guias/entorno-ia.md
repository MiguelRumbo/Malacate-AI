# Entorno de trabajo con IA

## Qué se instala solo

`.claude/settings.json` declara el stack [`dev-stack`](https://github.com/MiguelRumbo/dev-stack) y sus plugins. Al abrir el repo en otra computadora, Claude Code pide confiar en la carpeta y ofrece instalarlos.

| Plugin | Para qué se usa aquí |
|---|---|
| `metodo` | Manda sobre el proceso: fases, módulos, bitácora, lecciones y seguridad |
| `superpowers` | Aclarar ideas, planear, probar primero y depurar |
| `ponytail` | Mantener la solución corta |
| `c4-skills` | Diagramas de arquitectura y ADRs |
| `interface-design` | Pantallas de producto y sistema visual |
| `ui-ux-pro-max` | Proponer opciones visuales |
| `impeccable` | Auditar pantallas terminadas |
| `emil-design-eng` | Animaciones e interacción fina |
| `frontend-design` | Solo si algún día hay sitio web |

## Qué usar en cada fase

| Fase | Skill | Resultado |
|---|---|---|
| Entender | `superpowers:brainstorming` | Diseño en `docs/specs/` |
| Diseñar un módulo | `metodo:arquitectura-modular` | Contrato y `docs/modulos/<modulo>.md` |
| Elegir un patrón | `metodo:patrones-diseno` | Una línea en el documento del módulo |
| Diseñar una pantalla | `interface-design:interface-design` y `open-pencil` | `diseno/malacate.fig` |
| Planear | `superpowers:writing-plans` | `docs/planes/<fecha>-<tema>.md` |
| Repartir | `metodo:balanceador` | Agente y modelo por tarea |
| Construir | `superpowers:test-driven-development` | Código con pruebas |
| Verificar | `metodo:revisor`, `metodo:auditor-seguridad` e `impeccable` | Hallazgos |
| Cerrar | `metodo:documentacion` y `metodo:lecciones` | Bitácora y lecciones |

## Qué no viaja con el repo

- **Skills personales** (`open-pencil`, `flujo-diseno-ui`): viven en la computadora, en `~/.claude/skills`.
- **OpenPencil y su conexión:** se instalan por computadora.
- **Sesiones** de Claude, Codex, Antigravity y GitHub: cada persona inicia las suyas.

En una sesión de nube se puede leer y programar, pero no editar el lienzo de OpenPencil. Para eso están las imágenes de `diseno/`.

## Editar las pantallas

**Con el programa:** abre `diseno/malacate.fig` en OpenPencil y Claude podrá dibujar y guardar en él. Comprobado el 2026-12-23. Crear o abrir otros archivos por MCP sigue dando `forbidden path` aunque se elija la carpeta en **Settings › MCP**; hay que abrirlos una vez a mano.

**Sin el programa:** la CLI trabaja directo sobre el archivo.

```bash
openpencil tree diseno/malacate.fig --depth 2
```

No edites el archivo desde el programa y la CLI a la vez: gana el último que guarda.

## Codex, Gemini CLI y Antigravity

Leen `AGENTS.md`; `GEMINI.md` lo importa para las dos últimas. Las skills del stack se instalan una vez por computadora siguiendo la guía multiagente de `dev-stack`.
