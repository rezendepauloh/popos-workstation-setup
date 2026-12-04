use crate::models::status::{DaemonInfo, DaemonKind, DaemonsSnapshot};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy)]
pub struct DaemonCatalogEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub unit_or_script: &'static str,
    pub process_pattern: &'static str,
    pub kind: DaemonKind,
}

pub const DAEMON_CATALOG: &[DaemonCatalogEntry] = &[
    DaemonCatalogEntry {
        id: "alt-numpad",
        name: "Alt-Numpad Daemon",
        description: "Emulador de Alt Codes do Windows no Numpad via evdev/uinput",
        unit_or_script: "alt-numpad.service",
        process_pattern: "alt-numpad-daemon.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "wacom-expresskeys",
        name: "Wacom ExpressKeys",
        description: "Daemon evdev/uinput para ExpressKeys e Touch Ring da Wacom Intuos Pro S",
        unit_or_script: "wacom-expresskeys.service",
        process_pattern: "wacom-expresskeys-daemon.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "espanso-indicator",
        name: "Espanso Indicator",
        description: "Ícone de bandeja StatusNotifierItem para o Espanso Wayland",
        unit_or_script: "espanso-indicator.service",
        process_pattern: "espanso-indicator.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "bt-audio-switcher",
        name: "Bluetooth Audio Switcher",
        description: "Comutação automática de áudio (QCY H3S, Logitech G733 e caixas de som)",
        unit_or_script: "bt-audio-switcher.py",
        process_pattern: "bt-audio-switcher.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "onedrive-indicator",
        name: "OneDrive Indicator",
        description: "Indicador de bandeja StatusNotifierItem para Microsoft OneDrive (MPMS)",
        unit_or_script: "onedrive-indicator.py",
        process_pattern: "onedrive-indicator.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "rclone-cloud-indicator",
        name: "Rclone Cloud Indicator",
        description: "Indicador de bandeja para Google Drive, OneDrive Pessoal e MEGA",
        unit_or_script: "rclone-cloud-indicator.py",
        process_pattern: "rclone-cloud-indicator.py",
        kind: DaemonKind::UserService,
    },
    DaemonCatalogEntry {
        id: "patch-cedilla-electron",
        name: "Patch Cedilha & Aspas (Electron)",
        description: "Patch binário idempotente em ui::CharacterComposer (' + c = ç, aspas)",
        unit_or_script: "patch_cedilla_electron.py",
        process_pattern: "",
        kind: DaemonKind::BinaryPatch,
    },
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedSystemdShow {
    pub active: bool,
    pub enabled: bool,
    pub sub_state: String,
    pub pid: Option<u32>,
    pub memory_mb: Option<f32>,
}

/// Faz o parsing da saída de `systemctl [--user] show -p ActiveState,SubState,MainPID,MemoryCurrent,UnitFileState`.
pub fn parse_systemctl_show(output: &str) -> ParsedSystemdShow {
    let mut parsed = ParsedSystemdShow::default();
    for line in output.lines() {
        if let Some((key, val)) = line.split_once('=') {
            let val = val.trim();
            match key.trim() {
                "ActiveState" => parsed.active = val == "active",
                "SubState" => parsed.sub_state = val.to_string(),
                "UnitFileState" => parsed.enabled = val == "enabled" || val == "static",
                "MainPID" => {
                    if let Ok(pid) = val.parse::<u32>() {
                        if pid > 0 {
                            parsed.pid = Some(pid);
                        }
                    }
                }
                "MemoryCurrent" => {
                    if let Ok(bytes) = val.parse::<u64>() {
                        // systemd retorna u64::MAX quando não há cgroup accounting
                        if bytes < (1u64 << 50) {
                            parsed.memory_mb = Some((bytes as f32) / (1024.0 * 1024.0));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if parsed.sub_state.is_empty() {
        parsed.sub_state = if parsed.active {
            "running".to_string()
        } else {
            "dead".to_string()
        };
    }
    parsed
}

fn query_systemd_unit(unit: &str, user_scope: bool) -> Option<ParsedSystemdShow> {
    let mut cmd = Command::new("systemctl");
    if user_scope {
        cmd.arg("--user");
    }
    let out = cmd
        .args([
            "show",
            unit,
            "-p",
            "ActiveState,SubState,MainPID,MemoryCurrent,UnitFileState",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Some(parse_systemctl_show(&text))
}

fn query_pgrep_pid_and_mem(pattern: &str) -> (Option<u32>, Option<f32>) {
    if pattern.is_empty() {
        return (None, None);
    }
    let Ok(out) = Command::new("pgrep").args(["-f", pattern]).output() else {
        return (None, None);
    };
    if !out.status.success() {
        return (None, None);
    }
    let pid = String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.trim().parse::<u32>().ok());

    let mem = pid.and_then(|p| {
        let status_path = format!("/proc/{p}/status");
        let content = std::fs::read_to_string(status_path).ok()?;
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kb: f32 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())?;
                return Some(kb / 1024.0);
            }
        }
        None
    });
    (pid, mem)
}

fn probe_cedilla_patch_status(repo_root: &Path) -> DaemonInfo {
    let script_path = repo_root.join("scripts/daemons/patch_cedilla_electron.py");
    let script_exists = script_path.exists();

    // Verifica se há backups .orig conhecidos de Electron apps patcheados
    let candidate_origs = [
        "/usr/share/antigravity/antigravity.orig",
        "/usr/share/code/code.orig",
        "/opt/Obsidian/obsidian.orig",
    ];
    let patched_count = candidate_origs
        .iter()
        .filter(|p| Path::new(p).exists())
        .count();

    let (active, sub_state, detail) = if !script_exists {
        (
            false,
            "missing".to_string(),
            "Script patch_cedilla_electron.py não encontrado".to_string(),
        )
    } else if patched_count > 0 {
        (
            true,
            "patched".to_string(),
            format!("{patched_count} binário(s) Electron com backup .orig ativo"),
        )
    } else {
        (
            false,
            "standby".to_string(),
            "Script pronto; nenhum backup .orig detectado neste host".to_string(),
        )
    };

    DaemonInfo {
        id: "patch-cedilla-electron".to_string(),
        name: "Patch Cedilha & Aspas (Electron)".to_string(),
        description: "Patch binário idempotente em ui::CharacterComposer (' + c = ç, aspas)"
            .to_string(),
        unit_or_script: "patch_cedilla_electron.py".to_string(),
        kind: DaemonKind::BinaryPatch,
        active,
        enabled: script_exists,
        sub_state,
        pid: None,
        memory_mb: None,
        detail,
    }
}

pub fn collect_daemons_snapshot(repo_root: &Path) -> DaemonsSnapshot {
    let mut daemons = Vec::with_capacity(DAEMON_CATALOG.len());
    let mut active_count = 0usize;
    let mut total_services = 0usize;
    let mut total_memory_mb = 0.0f32;

    for entry in DAEMON_CATALOG {
        if entry.kind == DaemonKind::BinaryPatch {
            daemons.push(probe_cedilla_patch_status(repo_root));
            continue;
        }

        total_services += 1;
        let user_scope = entry.kind == DaemonKind::UserService;
        let parsed = if entry.unit_or_script.ends_with(".service") {
            query_systemd_unit(entry.unit_or_script, user_scope).unwrap_or_default()
        } else {
            ParsedSystemdShow::default()
        };

        // Fallback via pgrep se o daemon não tiver .service ou se systemd não retornou PID
        let (pgrep_pid, pgrep_mem) = if parsed.pid.is_none() {
            query_pgrep_pid_and_mem(entry.process_pattern)
        } else {
            (parsed.pid, parsed.memory_mb)
        };

        let active = parsed.active || pgrep_pid.is_some();
        let pid = parsed.pid.or(pgrep_pid);
        let memory_mb = parsed.memory_mb.or(pgrep_mem);

        if active {
            active_count += 1;
        }
        if let Some(m) = memory_mb {
            total_memory_mb += m;
        }

        let sub_state = if active && parsed.sub_state == "dead" {
            "running".to_string()
        } else if parsed.sub_state.is_empty() {
            if active { "running" } else { "inactive" }.to_string()
        } else {
            parsed.sub_state
        };

        let detail = if active {
            match (pid, memory_mb) {
                (Some(p), Some(m)) => format!("PID {p} • {m:.1} MB"),
                (Some(p), None) => format!("PID {p}"),
                _ => "Em execução".to_string(),
            }
        } else {
            "Inativo".to_string()
        };

        daemons.push(DaemonInfo {
            id: entry.id.to_string(),
            name: entry.name.to_string(),
            description: entry.description.to_string(),
            unit_or_script: entry.unit_or_script.to_string(),
            kind: entry.kind,
            active,
            enabled: parsed.enabled,
            sub_state,
            pid,
            memory_mb,
            detail,
        });
    }

    let last_updated = chrono::Local::now().format("%H:%M:%S").to_string();

    DaemonsSnapshot {
        daemons,
        active_count,
        total_services,
        total_memory_mb,
        last_updated,
    }
}

pub fn control_daemon(id: &str, action: &str, repo_root: &Path) -> Result<String, String> {
    let entry = DAEMON_CATALOG
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("Daemon desconhecido: {id}"))?;

    if entry.kind == DaemonKind::BinaryPatch {
        return Err("Use a ação de reaplicar patch para patches binários.".to_string());
    }

    if !entry.unit_or_script.ends_with(".service") {
        let script_path = repo_root.join("scripts/daemons").join(entry.unit_or_script);
        if matches!(action, "stop" | "restart") && !entry.process_pattern.is_empty() {
            let _ = Command::new("pkill")
                .args(["-f", entry.process_pattern])
                .output();
            if action == "stop" {
                return Ok(format!("{}: processo encerrado.", entry.name));
            }
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        if matches!(action, "start" | "restart") {
            if !script_path.exists() {
                return Err(format!("Script não encontrado: {}", script_path.display()));
            }
            Command::new("setsid")
                .arg("python3")
                .arg(&script_path)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .map_err(|e| format!("Falha ao iniciar {}: {e}", entry.unit_or_script))?;
            return Ok(format!("{}: '{}' executado com sucesso.", entry.name, action));
        }
        return Err(format!("Ação desconhecida: {action}"));
    }

    let mut cmd = Command::new("systemctl");
    if entry.kind == DaemonKind::UserService {
        cmd.arg("--user");
    }
    let out = cmd
        .args([action, entry.unit_or_script])
        .output()
        .map_err(|e| format!("Falha ao executar systemctl: {e}"))?;

    if out.status.success() {
        Ok(format!(
            "{}: '{}' executado com sucesso.",
            entry.name, action
        ))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!(
            "Erro ao executar '{action}' em {}: {stderr}",
            entry.unit_or_script
        ))
    }
}

pub fn reapply_cedilla_patch(repo_root: &Path) -> Result<String, String> {
    let script = repo_root.join("scripts/02_teclado_cedilha_numlock.sh");
    if !script.exists() {
        return Err("Script scripts/02_teclado_cedilha_numlock.sh não encontrado.".to_string());
    }
    let out = Command::new("pkexec")
        .args(["bash", &script.to_string_lossy(), "--force"])
        .output()
        .map_err(|e| format!("Falha ao executar pkexec: {e}"))?;

    if out.status.success() {
        Ok("Patch de Cedilha & Aspas reaplicado com sucesso.".to_string())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("Falha ao reaplicar patch: {stderr}"))
    }
}

pub fn fetch_daemon_logs(id: &str, lines: usize) -> Result<String, String> {
    let entry = DAEMON_CATALOG
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("Daemon desconhecido: {id}"))?;

    if !entry.unit_or_script.ends_with(".service") {
        return Ok(format!(
            "Sem unit systemd para '{}'. Verifique ~/.local/state ou stdout da sessão.",
            entry.unit_or_script
        ));
    }

    let n_str = lines.to_string();
    let mut cmd = Command::new("journalctl");
    if entry.kind == DaemonKind::UserService {
        cmd.arg("--user");
    }
    let out = cmd
        .args(["-u", entry.unit_or_script, "-n", &n_str, "--no-pager"])
        .output()
        .map_err(|e| format!("Falha ao executar journalctl: {e}"))?;

    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if text.is_empty() {
            Ok("Nenhum log recente encontrado no journald.".to_string())
        } else {
            Ok(text)
        }
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("Erro ao ler journalctl: {stderr}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_systemctl_show_active_service() {
        let sample = "\
ActiveState=active
SubState=running
MainPID=4219
MemoryCurrent=18874368
UnitFileState=enabled
";
        let parsed = parse_systemctl_show(sample);
        assert!(parsed.active);
        assert!(parsed.enabled);
        assert_eq!(parsed.sub_state, "running");
        assert_eq!(parsed.pid, Some(4219));
        let mem = parsed.memory_mb.expect("memory_mb should be Some");
        assert!((mem - 18.0).abs() < 0.01);
    }

    #[test]
    fn parse_systemctl_show_inactive_and_max_memory() {
        let sample = "\
ActiveState=inactive
SubState=dead
MainPID=0
MemoryCurrent=18446744073709551615
UnitFileState=disabled
";
        let parsed = parse_systemctl_show(sample);
        assert!(!parsed.active);
        assert!(!parsed.enabled);
        assert_eq!(parsed.sub_state, "dead");
        assert_eq!(parsed.pid, None);
        assert_eq!(parsed.memory_mb, None);
    }

    #[test]
    fn catalog_contains_core_workstation_daemons() {
        let ids: Vec<&str> = DAEMON_CATALOG.iter().map(|d| d.id).collect();
        assert!(ids.contains(&"alt-numpad"));
        assert!(ids.contains(&"wacom-expresskeys"));
        assert!(ids.contains(&"espanso-indicator"));
        assert!(ids.contains(&"patch-cedilla-electron"));
    }
}
