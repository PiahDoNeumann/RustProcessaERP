//! Módulo de verificação de atualização automática via GitHub Releases.

use std::process::Command;

/// Informações de versão e repositório público no GitHub.
pub const REPO_OWNER: &str = "PiahDoNeumann";
pub const REPO_NAME: &str = "RustProcessaERP";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Estado da verificação de atualização.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Atualizado { versao: String },
    Disponivel { atual: String, nova: String, url: String },
    Erro(String),
}

/// Compara duas versões semânticas simples (ex.: "0.1.0" < "0.2.0").
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |v: &str| -> Vec<u32> {
        v.trim_start_matches('v')
            .split('.')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    parse(latest) > parse(current)
}

/// URL da API de releases do GitHub para o projeto.
pub fn github_latest_release_url() -> String {
    format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        REPO_OWNER, REPO_NAME
    )
}

/// Consulta a API de releases do GitHub e verifica se há versão mais nova.
pub fn check_for_updates() -> UpdateStatus {
    let url = github_latest_release_url();
    let output = Command::new("curl")
        .args(["-sL", "-H", "User-Agent: RustProcessaERP", &url])
        .output();

    let out = match output {
        Ok(o) if o.status.success() => o,
        Ok(o) => return UpdateStatus::Erro(format!("curl falhou (código {:?})", o.status.code())),
        Err(e) => return UpdateStatus::Erro(format!("Erro ao executar curl: {}", e)),
    };

    let json: serde_json::Value = match serde_json::from_slice(&out.stdout) {
        Ok(v) => v,
        Err(e) => return UpdateStatus::Erro(format!("Resposta inválida do GitHub: {}", e)),
    };

    let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) else {
        let msg = json
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Nenhuma release publicada ainda");
        return UpdateStatus::Erro(msg.to_string());
    };

    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if is_newer_version(CURRENT_VERSION, tag) {
        UpdateStatus::Disponivel {
            atual: CURRENT_VERSION.to_string(),
            nova: tag.to_string(),
            url: html_url,
        }
    } else {
        UpdateStatus::Atualizado {
            versao: CURRENT_VERSION.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_versoes_corretamente() {
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(!is_newer_version("0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
    }
}
