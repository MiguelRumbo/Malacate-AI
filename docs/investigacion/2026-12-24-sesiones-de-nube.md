# Qué deja hacer cada CLI con su nube

- Fecha: 2026-12-24. Leído, no probado: no se mandó nada ni se usó ninguna cuenta.
- **[D]** documentación oficial · **[T]** la cuenta un tercero

| | Claude | Codex | Antigravity |
|---|---|---|---|
| Mandar | `claude --cloud "tarea"` [D] | `codex exec --cloud "tarea"` [D] | Solo desde su pantalla, con `agy --remote-agent` [D] |
| Qué recibe | Clona de GitHub la rama actual. Si no puede, sube la carpeta con su historial y sus cambios [D] | El repositorio conectado en ChatGPT [T] | No usa la carpeta [D] |
| Seguir hablando | `claude -p "…" --cloud <sesión>` [D] | No encontrado | En su pantalla |
| Listar o ver el avance | No desde la CLI [D] | No: se quitó `codex cloud` en la 0.175 [D] | No |
| Traer | `claude --teleport <sesión>`, con la carpeta limpia [D] | No: se quitó `codex apply` [D] | No |
| Costo | El límite del plan, sin cobro aparte por la máquina [D] | El de la cuenta de ChatGPT [T] | No encontrado |

## Un riesgo para lo que ya existe

Desde Codex 0.175, `-c` solo acepta algunas claves [T]. Malacate le pasa varias al abrir `codex app-server`. El mismo artículo dice que `app-server` se salta esa revisión, pero hay que verlo con la versión que tenga la persona antes de confiar.

## Fuentes

- [Claude Code en la web](https://code.claude.com/docs/en/claude-code-on-the-web) y [su CLI](https://code.claude.com/docs/en/cli-reference)
- [Codex 0.175](https://github.com/openai/codex/releases/tag/rust-v0.175.0); de terceros, [los cambios de `-c`](https://redreamality.com/blog/codex-cli-0-177-config-flag-cloud-removal-plugin-hooks/) y [`exec --cloud`](https://ramadigital.id/en/blog/codex-cli-0-175-exec-cloud-codex-cloud-apply-dihapus)
- [Agentes remotos de Antigravity](https://antigravity.google/docs/remote-agents.md)
