//! Nombres de archivos delicados.

use std::path::Path;

pub fn es_credencial(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    // El segundo es la lista pública de autoridades que trae Python.
    if [".env.example", "cacert.pem"].contains(&n.as_str()) {
        return false;
    }
    [".env", "id_rsa", "id_dsa", "id_ed25519", "id_ecdsa", "credentials", "terraform.tfstate"]
        .iter()
        .any(|p| n.starts_with(p))
        || [".pem", ".key", ".p12", ".pfx", ".env", ".banco"].iter().any(|s| n.ends_with(s))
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
        ".devcontainer.json",
        ".zed",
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
        "lefthook-local.yml",
        ".lefthook.yml",
        "mise.toml",
        ".mise.toml",
        "mise.local.toml",
        ".mise.local.toml",
        ".mise",
        "opencode.json",
    ];
    let pareja = |a: &str, b: &str| nombres.windows(2).any(|p| p[0] == a && p[1] == b);
    nombres.iter().any(|n| PROPIOS.contains(&n.as_str()))
        || pareja(".github", "workflows")
        || pareja(".github", "actions")
        || nombres.iter().any(|n| n.ends_with(".code-workspace"))
        // Convierte su carpeta en un repositorio con configuración propia.
        || ruta.file_name().is_some_and(|n| n == "HEAD")
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn rf_84_el_banco_de_contrasenas_es_delicado() {
        assert!(super::es_credencial("credenciales.banco"));
        assert!(!super::es_credencial("banco.ts"));
    }
}
