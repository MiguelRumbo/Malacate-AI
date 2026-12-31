import type { Ia } from "../../contratos";

export type Sistema = "Windows" | "Linux";
type Guia = { pagina: string; instalar: Record<Sistema, string>; /** `null`: se usa sin cuenta. */ entrar: string | null };

/** Los comandos oficiales de cada IA. De dónde sale cada uno: docs/guias/instalar-las-ias.md. */
export const GUIA: Record<Ia, Guia> = {
  Claude: {
    pagina: "https://code.claude.com/docs/en/setup",
    instalar: { Windows: "irm https://claude.ai/install.ps1 | iex", Linux: "curl -fsSL https://claude.ai/install.sh | bash" },
    entrar: "claude auth login",
  },
  Codex: {
    pagina: "https://github.com/openai/codex",
    instalar: { Windows: "irm https://chatgpt.com/codex/install.ps1 | iex", Linux: "curl -fsSL https://chatgpt.com/codex/install.sh | sh" },
    entrar: "codex login",
  },
  Antigravity: {
    pagina: "https://github.com/google-antigravity/antigravity-cli",
    instalar: { Windows: "irm https://antigravity.google/cli/install.ps1 | iex", Linux: "curl -fsSL https://antigravity.google/cli/install.sh | bash" },
    entrar: "agy",
  },
  OpenCode: {
    pagina: "https://opencode.ai/docs",
    instalar: { Windows: "npm.cmd install -g opencode-ai", Linux: "npm install -g opencode-ai" },
    entrar: null,
  },
  Copilot: {
    pagina: "https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli",
    instalar: { Windows: "winget install GitHub.Copilot", Linux: "curl -fsSL https://gh.io/copilot-install | bash" },
    entrar: "copilot login",
  },
};
/** Para ver qué modelos trae sin cuenta. */
export const MODELOS_DE_OPENCODE = "opencode models";
/** Solo si quiere usar OpenCode con un proveedor. */
export const PROVEEDOR_DE_OPENCODE = "opencode auth login";
