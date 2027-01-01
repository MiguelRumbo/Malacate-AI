# Instalar las IAs e iniciar sesión

Malacate usa los programas oficiales de cada IA, con tu cuenta. Con una basta. Lo mismo está dentro de la app, en **Tus IAs**, pulsando la que dice «Sin instalar», con un botón para copiar cada comando. Malacate no corre ninguno ni ve tu contraseña.

**En Windows** abre PowerShell desde el menú Inicio, sin permisos de administrador. **En Linux**, una terminal.

## Claude

Necesita un plan de pago de Claude. El gratis no lo incluye.

```powershell
irm https://claude.ai/install.ps1 | iex
```

```bash
curl -fsSL https://claude.ai/install.sh | bash
```

Después, en los dos sistemas:

```bash
claude auth login
```

## Codex

Entras con tu cuenta de ChatGPT.

```powershell
irm https://chatgpt.com/codex/install.ps1 | iex
```

```bash
curl -fsSL https://chatgpt.com/codex/install.sh | sh
```

```bash
codex login
```

## Antigravity

Entras con tu cuenta de Google.

```powershell
irm https://antigravity.google/cli/install.ps1 | iex
```

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Ábrela una vez y te pide entrar en tu navegador:

```bash
agy
```

## OpenCode, sin cuenta

Se instala con npm, que viene con [Node.js](https://nodejs.org).

```powershell
npm.cmd install -g opencode-ai
```

```bash
npm install -g opencode-ai
```

No hay que iniciar sesión. Esto enseña los modelos que ya trae; los que terminan en «free» son gratis:

```bash
opencode models
```

**Los gratis trabajan por internet, y algunos guardan lo que leen para mejorar el modelo.** No los uses con código privado. Para que nada salga de tu equipo, usa Ollama o LM Studio: los pasos están en [esta guía](opencode-y-copilot.md).

Solo si quieres usar un proveedor con tu cuenta o tu llave:

```bash
opencode auth login
```

## Copilot

Necesita un plan de GitHub Copilot. En Windows solo trabaja en proyectos con el aislamiento en Abierto.

```powershell
winget install GitHub.Copilot
```

```bash
curl -fsSL https://gh.io/copilot-install | bash
```

```bash
copilot login
```

## Al terminar

1. Si instalaste una, cierra Malacate con **Salir**, en su icono junto al reloj, y ábrelo otra vez. Así la encuentra.
2. En **Equipo, Quién hace qué**, en «Si una se agota», agrégala a tu proyecto.
3. En los ajustes del proyecto, **Conectores y skills**, sale lo que ya trae tu cuenta. Si dice que falta iniciar sesión, corre su comando y pulsa **Volver a revisar**.

## De dónde salen los comandos

Leídos el 31 de diciembre de 2026 en las páginas de cada una. Si uno falla, manda su página.

| IA | Página oficial |
|---|---|
| Claude | [code.claude.com/docs/en/setup](https://code.claude.com/docs/en/setup) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) y [su guía de sesión](https://learn.chatgpt.com/docs/auth) |
| Antigravity | [github.com/google-antigravity/antigravity-cli](https://github.com/google-antigravity/antigravity-cli) |
| OpenCode | [opencode.ai/docs](https://opencode.ai/docs) y [sus modelos gratis](https://opencode.ai/docs/zen) |
| Copilot | [docs.github.com](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli) |

OpenCode ya ofrece un instalador de su versión 2. Aquí se usa el paquete `opencode-ai` porque es con el que Malacate está probado.
