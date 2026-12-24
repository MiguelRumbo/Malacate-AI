//! Nombres de archivos delicados.

use std::path::Path;

pub fn es_credencial(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    if n == ".env.example" {
        return false;
    }
    [".env", "id_rsa", "id_dsa", "id_ed25519", "id_ecdsa", "credentials", "terraform.tfstate"]
        .iter()
        .any(|p| n.starts_with(p))
        || [".pem", ".key", ".p12", ".pfx", ".env"].iter().any(|s| n.ends_with(s))
        || [".npmrc", ".netrc", ".pypirc", ".git-credentials", ".ssh", ".aws", ".pgpass"].contains(&n.as_str())
}

/// Da permisos a una IA o lanza programas por su cuenta. La ruta es relativa al proyecto.
pub fn es_protegida(ruta: &Path) -> bool {
    // En macOS y Windows `.GIT` y `.git` son la misma carpeta.
    let nombres: Vec<String> = ruta.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    const PROPIOS: &[&str] = &[
        ".git",
        ".claude",
        ".codex",
        ".agents",
        ".gemini",
        ".mcp.json",
        ".husky",
        ".githooks",
        ".gitmodules",
        ".envrc",
        ".pre-commit-config.yaml",
        ".gitlab-ci.yml",
        ".vscode",
        ".cursor",
        ".idea",
        ".devcontainer",
        ".circleci",
        "jenkinsfile",
        "azure-pipelines.yml",
        ".cargo",
        "rust-toolchain",
        "rust-toolchain.toml",
        ".yarnrc",
        ".yarnrc.yml",
        ".pnpmfile.cjs",
        "lefthook.yml",
        "lefthook.yaml",
        "mise.toml",
        ".mise.toml",
        "opencode.json",
    ];
    let pareja = |a: &str, b: &str| nombres.windows(2).any(|p| p[0] == a && p[1] == b);
    nombres.iter().any(|n| PROPIOS.contains(&n.as_str()))
        || pareja(".github", "workflows")
        || pareja(".github", "actions")
}
