use crate::models::status::TvDiagnosticsReport;
use std::path::PathBuf;
use std::time::Duration;
use tokio::process::Command;

/// Faz parsing seguro da saída JSON do utilitário `util/remote-devices/tv_diagnostics.py`.
pub fn parse_tv_diagnostics_json(raw: &str) -> Result<TvDiagnosticsReport, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Resposta vazia do utilitário de diagnóstico de TVs.".to_string());
    }
    serde_json::from_str::<TvDiagnosticsReport>(trimmed)
        .map_err(|e| format!("Falha ao interpretar JSON do diagnóstico de TVs: {e}"))
}

/// Executa o diagnóstico assíncrono das TVs configuradas no `.env` via CLI Python desacoplada.
pub async fn collect_tv_diagnostics(popos_repo: PathBuf) -> Result<TvDiagnosticsReport, String> {
    let script = popos_repo.join("util/remote-devices/tv_diagnostics.py");
    if !script.is_file() {
        return Err(format!(
            "Script de diagnóstico não encontrado em {}.",
            script.display()
        ));
    }

    let output = tokio::time::timeout(
        Duration::from_secs(20),
        Command::new("python3")
            .arg(&script)
            .args(["--target", "all", "--action", "diagnose", "--json"])
            .current_dir(&popos_repo)
            .output(),
    )
    .await
    .map_err(|_| "Tempo limite (20s) excedido ao sondar as TVs na rede.".to_string())?
    .map_err(|e| format!("Falha ao executar tv_diagnostics.py: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("tv_diagnostics.py retornou código {:?}.", output.status.code())
        } else {
            stderr
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_tv_diagnostics_json(&stdout)
}
