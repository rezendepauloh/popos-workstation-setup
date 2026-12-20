use crate::models::catalog::{HOMELAB_WEB_SERVICES, HomelabWebService};
use crate::models::status::{
    DiskUsageInfo, DockerContainerInfo, DockerDfEntry, DockerImageUpdateInfo, DockerSystemInfo,
    DockerUpdateState, FastTelemetrySample, HomelabServerTelemetry, HomelabServiceHealth,
    HubPaths, NetworkHostStatus, NetworkMonitorInfo, RcloneMountInfo, RemoteDevicesInfo,
    ServiceHealthState, SystemHardwareInfo, SystemSnapshot, TailscalePeerStatus, WinAppsInfo,
};
use crate::services::env_service::read_env_map;
use crate::services::progress_service::read_completed_flags;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

#[derive(Debug, Clone, Copy)]
struct CpuTimes {
    busy: u64,
    total: u64,
}

#[derive(Debug, Clone, Copy)]
struct NetCounters {
    rx_bytes: u64,
    tx_bytes: u64,
    mpms_rx: u64,
    mpms_tx: u64,
    ts_rx: u64,
    ts_tx: u64,
    at: Instant,
}

static LAST_CPU_TIMES: OnceLock<Mutex<Option<CpuTimes>>> = OnceLock::new();
static LAST_NET_COUNTERS: OnceLock<Mutex<Option<NetCounters>>> = OnceLock::new();

pub fn parse_human_size_bytes(raw: &str) -> u64 {
    let token = raw
        .trim()
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches(|c: char| c == ',' || c == ';');
    if token.is_empty() || token == "0B" || token == "0" {
        return 0;
    }
    let split_idx = token
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(token.len());
    let num: f64 = token[..split_idx].parse().unwrap_or(0.0);
    let unit = token[split_idx..].trim().to_ascii_lowercase();
    let mult: f64 = match unit.as_str() {
        "" | "b" => 1.0,
        "kb" | "k" => 1_000.0,
        "kib" => 1_024.0,
        "mb" | "m" => 1_000_000.0,
        "mib" => 1_048_576.0,
        "gb" | "g" => 1_000_000_000.0,
        "gib" => 1_073_741_824.0,
        "tb" | "t" => 1_000_000_000_000.0,
        "tib" => 1_099_511_627_776.0,
        _ => 1.0,
    };
    (num * mult).max(0.0) as u64
}

pub fn parse_proc_stat_cpu(content: &str) -> Option<(u64, u64)> {
    let line = content.lines().find(|l| l.starts_with("cpu "))?;
    let vals: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse::<u64>().ok())
        .collect();
    if vals.len() < 4 {
        return None;
    }
    let idle = vals[3].saturating_add(*vals.get(4).unwrap_or(&0));
    let total: u64 = vals.iter().copied().sum();
    let busy = total.saturating_sub(idle);
    Some((busy, total))
}

pub fn parse_proc_net_dev(content: &str) -> (u64, u64) {
    let mut rx_total = 0u64;
    let mut tx_total = 0u64;
    for line in content.lines().skip(2) {
        let Some((iface_raw, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface_raw.trim();
        if iface == "lo"
            || iface.starts_with("veth")
            || iface.starts_with("br-")
            || iface.starts_with("docker")
            || iface.starts_with("virbr")
        {
            continue;
        }
        let cols: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|v| v.parse::<u64>().ok())
            .collect();
        if cols.len() >= 9 {
            rx_total = rx_total.saturating_add(cols[0]);
            tx_total = tx_total.saturating_add(cols[8]);
        }
    }
    (rx_total, tx_total)
}

fn read_cpu_percent() -> f32 {
    let Ok(content) = fs::read_to_string("/proc/stat") else {
        return 0.0;
    };
    let Some((busy, total)) = parse_proc_stat_cpu(&content) else {
        return 0.0;
    };
    let lock = LAST_CPU_TIMES.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    let pct = if let Some(prev) = *guard {
        let d_busy = busy.saturating_sub(prev.busy);
        let d_total = total.saturating_sub(prev.total);
        if d_total > 0 {
            ((d_busy as f64 / d_total as f64) * 100.0) as f32
        } else {
            0.0
        }
    } else {
        0.0
    };
    *guard = Some(CpuTimes { busy, total });
    pct.clamp(0.0, 100.0)
}

fn parse_iface_net_dev(content: &str, prefix: &str) -> (u64, u64) {
    let mut rx = 0u64;
    let mut tx = 0u64;
    for line in content.lines().skip(2) {
        let Some((iface_raw, rest)) = line.split_once(':') else {
            continue;
        };
        if !iface_raw.trim().starts_with(prefix) {
            continue;
        }
        let cols: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|v| v.parse::<u64>().ok())
            .collect();
        if cols.len() >= 9 {
            rx = rx.saturating_add(cols[0]);
            tx = tx.saturating_add(cols[8]);
        }
    }
    (rx, tx)
}

fn read_net_rates_kib_s() -> (f32, f32, f32, f32, f32, f32) {
    let Ok(content) = fs::read_to_string("/proc/net/dev") else {
        return (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    };
    let (rx, tx) = parse_proc_net_dev(&content);
    let (mpms_rx, mpms_tx) = parse_iface_net_dev(&content, "ppp");
    let (ts_rx, ts_tx) = parse_iface_net_dev(&content, "tailscale");
    let now = Instant::now();
    let lock = LAST_NET_COUNTERS.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    let rates = if let Some(prev) = *guard {
        let dt = now.duration_since(prev.at).as_secs_f64();
        if dt > 0.05 {
            let calc = |cur: u64, old: u64| -> f32 {
                ((cur.saturating_sub(old) as f64 / 1024.0 / dt) as f32).max(0.0)
            };
            (
                calc(rx, prev.rx_bytes),
                calc(tx, prev.tx_bytes),
                calc(mpms_rx, prev.mpms_rx),
                calc(mpms_tx, prev.mpms_tx),
                calc(ts_rx, prev.ts_rx),
                calc(ts_tx, prev.ts_tx),
            )
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        }
    } else {
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    };
    *guard = Some(NetCounters {
        rx_bytes: rx,
        tx_bytes: tx,
        mpms_rx,
        mpms_tx,
        ts_rx,
        ts_tx,
        at: now,
    });
    rates
}

fn read_cpu_temp_celsius() -> Option<f32> {
    let hwmon_root = Path::new("/sys/class/hwmon");
    let entries = fs::read_dir(hwmon_root).ok()?;
    let preferred = ["k10temp", "coretemp", "zenpower", "ryzen_smu", "acpitz"];
    let mut best_rank = usize::MAX;
    let mut best_temp: Option<f32> = None;

    for entry in entries.flatten() {
        let dir = entry.path();
        let name = fs::read_to_string(dir.join("name"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let rank = preferred
            .iter()
            .position(|&p| p == name)
            .unwrap_or(preferred.len());
        if rank > best_rank {
            continue;
        }
        let temp_path = dir.join("temp1_input");
        if let Ok(raw) = fs::read_to_string(temp_path)
            && let Ok(milli) = raw.trim().parse::<f32>()
        {
            let c = milli / 1000.0;
            if (5.0..=125.0).contains(&c) {
                best_rank = rank;
                best_temp = Some(c);
            }
        }
    }
    best_temp
}

pub async fn probe_fast_telemetry() -> FastTelemetrySample {
    let mut s = FastTelemetrySample::default();
    s.cpu_percent = read_cpu_percent();
    s.cpu_temp_c = read_cpu_temp_celsius();

    if let Ok(load) = fs::read_to_string("/proc/loadavg") {
        let parts: Vec<&str> = load.split_whitespace().take(3).collect();
        if !parts.is_empty() {
            s.cpu_load_1m = parts[0].parse::<f32>().unwrap_or(0.0);
            s.cpu_load_text = format!("Load avg: {}", parts.join(" / "));
        }
    }

    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        let mut total_kb: u64 = 0;
        let mut avail_kb: u64 = 0;
        let mut swap_total_kb: u64 = 0;
        let mut swap_free_kb: u64 = 0;
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                avail_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("SwapTotal:") {
                swap_total_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("SwapFree:") {
                swap_free_kb = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
            }
        }
        if total_kb > 0 {
            let used_kb = total_kb.saturating_sub(avail_kb);
            s.ram_total_gib = (total_kb as f64 / 1048576.0) as f32;
            s.ram_used_gib = (used_kb as f64 / 1048576.0) as f32;
            s.ram_avail_gib = (avail_kb as f64 / 1048576.0) as f32;
            s.ram_percent = ((used_kb as f64 / total_kb as f64) * 100.0) as f32;
            s.ram_summary = format!(
                "{:.1} GiB / {:.1} GiB (disp: {:.1} GiB)",
                s.ram_used_gib, s.ram_total_gib, s.ram_avail_gib
            );
        }
        if swap_total_kb > 0 {
            let swap_used_kb = swap_total_kb.saturating_sub(swap_free_kb);
            s.swap_total_gib = (swap_total_kb as f64 / 1048576.0) as f32;
            s.swap_used_gib = (swap_used_kb as f64 / 1048576.0) as f32;
            s.swap_percent = ((swap_used_kb as f64 / swap_total_kb as f64) * 100.0) as f32;
        }
    }

    let (rx_kib, tx_kib, mpms_rx, mpms_tx, ts_rx, ts_tx) = read_net_rates_kib_s();
    s.net_rx_kib_s = rx_kib;
    s.net_tx_kib_s = tx_kib;
    s.vpn_mpms_rx_kib_s = mpms_rx;
    s.vpn_mpms_tx_kib_s = mpms_tx;
    s.vpn_ts_rx_kib_s = ts_rx;
    s.vpn_ts_tx_kib_s = ts_tx;
    s.vpn_mpms_ip = probe_vpn_mpms_ip().await;

    if let Ok(Ok(gpu_out)) = tokio::time::timeout(
        Duration::from_secs(1),
        Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .output(),
    )
    .await
    {
        if gpu_out.status.success() {
            let line = String::from_utf8_lossy(&gpu_out.stdout).trim().to_string();
            let p: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
            if p.len() >= 5 {
                s.gpu_detected = true;
                s.gpu_name = p[0].to_string();
                s.gpu_temp_c = p[1].parse::<f32>().ok();
                s.gpu_util_percent = p[2].parse::<f32>().unwrap_or(0.0);
                s.gpu_vram_used_mib = p[3].parse::<f32>().unwrap_or(0.0);
                s.gpu_vram_total_mib = p[4].parse::<f32>().unwrap_or(0.0);
                s.gpu_summary = format!(
                    "{} — {}°C | Uso: {}% | VRAM: {}/{} MiB",
                    p[0], p[1], p[2], p[3], p[4]
                );
            }
        }
    }
    if s.gpu_summary.is_empty() {
        s.gpu_summary = "Não detectada".to_string();
    }

    s
}

pub async fn collect_snapshot(paths: &HubPaths) -> SystemSnapshot {
    let completed_flags = read_completed_flags(&paths.popos_repo);
    let (homelab_local_host, homelab_tailscale_host, homelab_domain, homelab_user) =
        resolve_homelab_targets(&paths.homelab_repo);

    let active_hl_host = if !homelab_local_host.is_empty() {
        homelab_local_host.clone()
    } else {
        homelab_tailscale_host.clone()
    };

    let (
        adb_devices,
        docker_res,
        docker_info,
        hardware_info,
        antigravity_version,
        homelab_telemetry,
        homelab_services,
        vpn_mpms_ip,
        tailscale_ip,
        remote_devices,
    ) = tokio::join!(
        probe_adb_devices(),
        probe_docker_and_winapps(),
        probe_docker_info(),
        probe_hardware_info(),
        probe_antigravity_version(),
        probe_homelab_telemetry(&active_hl_host, &homelab_user),
        probe_homelab_services(&active_hl_host),
        probe_vpn_mpms_ip(),
        probe_tailscale_ip(),
        probe_remote_devices(&paths.popos_repo),
    );
    let homelab_online = homelab_telemetry.online;

    let (network_info, panel_tray_info, winapps_info) = tokio::join!(
        probe_network_monitor(
            &paths.popos_repo,
            &homelab_local_host,
            &homelab_tailscale_host,
            &remote_devices,
        ),
        crate::services::panel_tray_service::probe_panel_and_tray(),
        probe_winapps_info(&docker_info),
    );

    let local_android_backups = list_android_backups();
    let log_files = list_log_files(paths);
    let hub_executions = dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|d| crate::services::log_service::parse_hub_executions(&d.join("workstation-hub").join("logs")))
        .unwrap_or_default();

    SystemSnapshot {
        completed_flags,
        adb_devices,
        docker_active: docker_res.0,
        docker_info,
        hardware_info,
        network_info,
        panel_tray_info,
        daemons: Default::default(),
        winapps_running: docker_res.1 || winapps_info.container_running,
        winapps_info,
        antigravity_version,
        homelab_online: Some(homelab_online),
        homelab_local_host,
        homelab_tailscale_host,
        homelab_domain,
        homelab_user,
        homelab_telemetry,
        homelab_services,
        vpn_mpms_ip,
        tailscale_ip,
        remote_devices,
        local_android_backups,
        log_files,
        hub_executions,
    }
}

pub fn resolve_homelab_targets(homelab_repo: &Path) -> (String, String, String, String) {
    let cfg_path = homelab_repo.join("config.env");
    let map = read_env_map(&cfg_path);
    let local_host = map
        .get("SERVER_HOST")
        .or_else(|| map.get("STATIC_IP"))
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "umbrel.local".to_string());
    let tailscale_host = map
        .get("TAILSCALE_HOSTNAME")
        .or_else(|| map.get("TAILSCALE_IP"))
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_default();
    let domain = map
        .get("HOMELAB_DOMAIN")
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "pk.local".to_string());
    let user = map
        .get("SYSTEM_USER")
        .or_else(|| map.get("SERVER_USER"))
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "umbrel".to_string());
    (local_host, tailscale_host, domain, user)
}

async fn probe_adb_devices() -> Vec<String> {
    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("adb").arg("devices").output(),
    )
    .await
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let id = parts.next()?;
            let state = parts.next()?;
            if state == "device" {
                Some(id.to_string())
            } else {
                None
            }
        })
        .collect()
}

async fn probe_docker_and_winapps() -> (bool, bool) {
    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("docker")
            .args(["ps", "--format", "{{.Names}}"])
            .output(),
    )
    .await
    else {
        return (false, false);
    };
    if !out.status.success() {
        return (false, false);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let winapps = text.lines().any(|l| l.trim() == "winapps-windows");
    (true, winapps)
}

pub fn parse_onedrive_sync_status(raw_json: &str) -> (String, String, String) {
    let cleaned = raw_json.trim_start_matches('\u{feff}').trim();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(cleaned) else {
        return (String::new(), String::new(), String::new());
    };
    let state = val
        .get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let message = val
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let timestamp = val
        .get("timestamp")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    (state, message, timestamp)
}

async fn probe_winapps_info(docker_info: &DockerSystemInfo) -> WinAppsInfo {
    let mut info = WinAppsInfo::default();

    if let Some(c) = docker_info
        .containers
        .iter()
        .find(|c| c.name == "winapps-windows")
    {
        info.container_running = c.running;
        info.container_status = c.status.clone();
    }

    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    let onedrive_dir = home.join("OneDrive_MPMS");
    if let Ok(rd) = fs::read_dir(&onedrive_dir) {
        let count = rd.filter_map(Result::ok).count();
        info.smb_files_count = count;
        info.smb_mounted = count > 0;
    }

    let shared_dir = home.join("Compartilhado_VM");
    info.sync_scripts_ready = shared_dir.join("sync_onedrive.ps1").is_file()
        && shared_dir.join("sync_onedrive.vbs").is_file();
    info.winapps_cli_installed = home.join(".local/bin/winapps-vm").is_file();

    if let Ok(raw) = fs::read_to_string(shared_dir.join("onedrive_sync_status.json")) {
        let (st, msg, ts) = parse_onedrive_sync_status(&raw);
        info.last_sync_state = st;
        info.last_sync_message = msg;
        info.last_sync_timestamp = ts;
    }

    let (rdp_res, vnc_res, ind_res, smb_svc_res) = tokio::join!(
        tokio::time::timeout(
            Duration::from_millis(350),
            tokio::net::TcpStream::connect("127.0.0.1:3389"),
        ),
        tokio::time::timeout(
            Duration::from_millis(350),
            tokio::net::TcpStream::connect("127.0.0.1:8006"),
        ),
        tokio::time::timeout(
            Duration::from_secs(1),
            Command::new("systemctl")
                .args(["--user", "is-active", "--quiet", "onedrive-indicator.service"])
                .status(),
        ),
        tokio::time::timeout(
            Duration::from_secs(1),
            Command::new("systemctl")
                .args(["--user", "is-active", "--quiet", "winapps-smb-sync.service"])
                .status(),
        ),
    );

    info.rdp_port_open = rdp_res.is_ok_and(|r| r.is_ok());
    info.vnc_web_open = vnc_res.is_ok_and(|r| r.is_ok());
    info.indicator_active = ind_res.is_ok_and(|r| r.is_ok_and(|s| s.success()));
    info.smb_service_active = smb_svc_res.is_ok_and(|r| r.is_ok_and(|s| s.success()));

    info
}

async fn probe_docker_info() -> DockerSystemInfo {
    let mut info = DockerSystemInfo::default();
    let Ok(Ok(ps_out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("docker")
            .args([
                "ps",
                "-a",
                "--format",
                "{{.Names}}|{{.Image}}|{{.Status}}|{{.Label \"com.docker.compose.project.working_dir\"}}",
            ])
            .output(),
    )
    .await
    else {
        return info;
    };
    if !ps_out.status.success() {
        return info;
    }
    info.daemon_active = true;
    for line in String::from_utf8_lossy(&ps_out.stdout).lines() {
        let parts: Vec<&str> = line.splitn(4, '|').collect();
        if parts.len() < 3 {
            continue;
        }
        let status = parts[2].trim().to_string();
        let running = status.starts_with("Up ");
        info.containers.push(DockerContainerInfo {
            name: parts[0].trim().to_string(),
            image: parts[1].trim().to_string(),
            status,
            running,
            compose_dir: parts.get(3).map(|s| s.trim().to_string()).unwrap_or_default(),
        });
    }

    if let Ok(Ok(df_out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("docker")
            .args([
                "system",
                "df",
                "--format",
                "{{.Type}}|{{.TotalCount}}|{{.Active}}|{{.Size}}|{{.Reclaimable}}",
            ])
            .output(),
    )
    .await
    {
        if df_out.status.success() {
            for line in String::from_utf8_lossy(&df_out.stdout).lines() {
                let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
                if parts.len() >= 5 && !parts[0].is_empty() {
                    let kind = parts[0].to_string();
                    let total_count = parts[1].parse::<u64>().unwrap_or(0);
                    let active_count = parts[2].parse::<u64>().unwrap_or(0);
                    let size_str = parts[3].to_string();
                    let reclaimable_str = parts[4].to_string();
                    let size_bytes = parse_human_size_bytes(&size_str);
                    let reclaimable_bytes = parse_human_size_bytes(&reclaimable_str);
                    info.df_lines.push(format!(
                        "{kind}: {total_count} total ({active_count} ativos) — {size_str} (recuperável: {reclaimable_str})"
                    ));
                    info.df_entries.push(DockerDfEntry {
                        kind,
                        total_count,
                        active_count,
                        size_bytes,
                        size_str,
                        reclaimable_bytes,
                        reclaimable_str,
                    });
                }
            }
        }
    }
    info
}

pub fn short_sha(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return "desconhecido".to_string();
    }
    let stripped = trimmed.strip_prefix("sha256:").unwrap_or(trimmed);
    stripped.chars().take(12).collect()
}

pub fn parse_local_image_metadata(
    img_json: &str,
    fallback_img_id: &str,
) -> (String, HashSet<String>, String) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(img_json) else {
        return (String::new(), HashSet::new(), fallback_img_id.to_string());
    };
    let Some(img_data) = val.as_array().and_then(|arr| arr.first()) else {
        return (String::new(), HashSet::new(), fallback_img_id.to_string());
    };

    let labels = img_data
        .get("Config")
        .and_then(|c| c.get("Labels"))
        .and_then(|l| l.as_object());
    let oci_ver = labels
        .and_then(|m| {
            m.get("org.opencontainers.image.version")
                .or_else(|| m.get("version"))
        })
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let mut local_digests = HashSet::new();
    let mut first_digest: Option<String> = None;
    if let Some(repo_digests) = img_data.get("RepoDigests").and_then(|r| r.as_array()) {
        for item in repo_digests {
            if let Some(s) = item.as_str() {
                if let Some((_, digest)) = s.split_once('@') {
                    let d = digest.trim().to_string();
                    if !d.is_empty() {
                        if first_digest.is_none() {
                            first_digest = Some(d.clone());
                        }
                        local_digests.insert(d);
                    }
                }
            }
        }
    }

    let primary_digest = first_digest.unwrap_or_else(|| fallback_img_id.to_string());
    (oci_ver, local_digests, primary_digest)
}

pub fn parse_imagetools_digest(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Digest:") {
            let digest = rest.trim();
            if digest.starts_with("sha256:") {
                return Some(digest.to_string());
            }
        }
    }
    None
}

pub fn parse_remote_manifest_digest(manifest_json: &str, host_arch: &str) -> Option<String> {
    let val = serde_json::from_str::<serde_json::Value>(manifest_json).ok()?;
    if let Some(arr) = val.as_array() {
        for entry in arr {
            let desc = entry.get("Descriptor");
            let plat = desc.and_then(|d| d.get("platform"));
            let os = plat.and_then(|p| p.get("os")).and_then(|v| v.as_str());
            let arch = plat
                .and_then(|p| p.get("architecture"))
                .and_then(|v| v.as_str());
            if os == Some("linux") && arch == Some(host_arch) {
                if let Some(digest) = desc.and_then(|d| d.get("digest")).and_then(|v| v.as_str()) {
                    return Some(digest.to_string());
                }
            }
        }
        arr.first()
            .and_then(|e| e.get("Descriptor"))
            .and_then(|d| d.get("digest"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    } else if val.is_object() {
        val.get("Descriptor")
            .and_then(|d| d.get("digest"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    } else {
        None
    }
}

fn docker_host_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "arm" => "arm",
        _ => "amd64",
    }
}

async fn check_single_container_update(c: DockerContainerInfo) -> (String, DockerImageUpdateInfo) {
    let cname = c.name.clone();
    let image = c.image.clone();

    let inspect_c = tokio::time::timeout(
        Duration::from_secs(5),
        Command::new("docker").args(["inspect", &cname]).output(),
    )
    .await;

    let img_id = match inspect_c {
        Ok(Ok(out)) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| {
                    v.as_array()
                        .and_then(|a| a.first())
                        .and_then(|o| o.get("Image"))
                        .and_then(|i| i.as_str())
                        .map(|s| s.to_string())
                })
                .unwrap_or_default()
        }
        _ => {
            return (
                cname.clone(),
                DockerImageUpdateInfo {
                    container_name: cname,
                    image,
                    local_version: String::new(),
                    local_digest: String::new(),
                    state: DockerUpdateState::Error("Falha ao inspecionar container".to_string()),
                },
            );
        }
    };

    let inspect_img = tokio::time::timeout(
        Duration::from_secs(5),
        Command::new("docker").args(["inspect", &img_id]).output(),
    )
    .await;

    let (local_version, local_digests, local_digest) = match inspect_img {
        Ok(Ok(out)) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            parse_local_image_metadata(&text, &img_id)
        }
        _ => (String::new(), HashSet::new(), img_id),
    };

    let imagetools_out = tokio::time::timeout(
        Duration::from_secs(15),
        Command::new("docker")
            .args(["buildx", "imagetools", "inspect", &image])
            .output(),
    )
    .await;

    let mut remote_digest = match imagetools_out {
        Ok(Ok(out)) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            parse_imagetools_digest(&text)
        }
        _ => None,
    };

    if remote_digest.is_none() {
        let manifest_out = tokio::time::timeout(
            Duration::from_secs(15),
            Command::new("docker")
                .args(["manifest", "inspect", "-v", &image])
                .output(),
        )
        .await;

        remote_digest = match manifest_out {
            Ok(Ok(out)) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout);
                parse_remote_manifest_digest(&text, docker_host_arch())
            }
            _ => None,
        };
    }

    let state = match remote_digest {
        None => DockerUpdateState::LocalOrUnverifiable,
        Some(rd) if local_digests.contains(&rd) => DockerUpdateState::UpToDate,
        Some(rd) => DockerUpdateState::UpdateAvailable { remote_digest: rd },
    };

    (
        cname.clone(),
        DockerImageUpdateInfo {
            container_name: cname,
            image,
            local_version,
            local_digest,
            state,
        },
    )
}

pub async fn check_docker_updates(
    containers: Vec<DockerContainerInfo>,
) -> HashMap<String, DockerImageUpdateInfo> {
    let futures_vec = containers.into_iter().map(check_single_container_update);
    let results = futures::future::join_all(futures_vec).await;
    results.into_iter().collect()
}

async fn probe_hardware_info() -> SystemHardwareInfo {
    let mut hw = SystemHardwareInfo::default();
    let fast = probe_fast_telemetry().await;

    hw.cpu_load = fast.cpu_load_text;
    hw.cpu_load_1m = fast.cpu_load_1m;
    hw.cpu_percent = fast.cpu_percent;
    hw.cpu_temp_c = fast.cpu_temp_c;
    hw.cpu_temp = fast
        .cpu_temp_c
        .map(|t| format!("{t:.0}°C"))
        .unwrap_or_default();
    hw.ram_summary = fast.ram_summary;
    hw.ram_used_gib = fast.ram_used_gib;
    hw.ram_total_gib = fast.ram_total_gib;
    hw.ram_avail_gib = fast.ram_avail_gib;
    hw.ram_percent = fast.ram_percent;
    hw.swap_used_gib = fast.swap_used_gib;
    hw.swap_total_gib = fast.swap_total_gib;
    hw.swap_percent = fast.swap_percent;
    hw.gpu_summary = fast.gpu_summary;
    hw.gpu_detected = fast.gpu_detected;
    hw.gpu_name = fast.gpu_name;
    hw.gpu_util_percent = fast.gpu_util_percent;
    hw.gpu_temp_c = fast.gpu_temp_c;
    hw.gpu_vram_used_mib = fast.gpu_vram_used_mib;
    hw.gpu_vram_total_mib = fast.gpu_vram_total_mib;
    hw.net_rx_kib_s = fast.net_rx_kib_s;
    hw.net_tx_kib_s = fast.net_tx_kib_s;
    hw.vpn_mpms_rx_kib_s = fast.vpn_mpms_rx_kib_s;
    hw.vpn_mpms_tx_kib_s = fast.vpn_mpms_tx_kib_s;
    hw.vpn_ts_rx_kib_s = fast.vpn_ts_rx_kib_s;
    hw.vpn_ts_tx_kib_s = fast.vpn_ts_tx_kib_s;

    if let Ok(Ok(df_out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("df")
            .args(["-h", "--output=target,used,size,avail,pcent", "/", "/mnt/storage_700", "/mnt/storage_930"])
            .output(),
    )
    .await
    {
        for line in String::from_utf8_lossy(&df_out.stdout).lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 5 {
                let pct = cols[4].trim_end_matches('%').parse::<f32>().unwrap_or(0.0);
                hw.disks.push(format!(
                    "{} — {}/{} ({} livre, {} usado)",
                    cols[0], cols[1], cols[2], cols[3], cols[4]
                ));
                hw.disk_entries.push(DiskUsageInfo {
                    mount_point: cols[0].to_string(),
                    used_str: cols[1].to_string(),
                    size_str: cols[2].to_string(),
                    avail_str: cols[3].to_string(),
                    used_percent: pct.clamp(0.0, 100.0),
                });
            }
        }
    }

    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    for (label, rel) in [
        ("Google Drive (gdrive_pessoal)", "GoogleDrive_Pessoal"),
        ("OneDrive (onedrive_pessoal)", "OneDrive_Pessoal"),
        ("MEGA (mega_pessoal)", "Mega_Pessoal"),
    ] {
        let p = home_dir.join(rel);
        let mounted = p.exists()
            && fs::read_dir(&p).map(|mut d| d.next().is_some()).unwrap_or(false);
        hw.rclone_status.push(format!(
            "{label}: {}",
            if mounted { "Montado" } else { "Não montado / Vazio" }
        ));
        hw.rclone_entries.push(RcloneMountInfo {
            label: label.to_string(),
            mounted,
        });
    }

    if let Ok(Ok(sun_out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("systemctl")
            .args(["--user", "is-active", "sunshine"])
            .output(),
    )
    .await
    {
        hw.sunshine_active = sun_out.status.success();
    }

    let hb_dir = Path::new("/mnt/storage_930/Backups_Homelab");
    if hb_dir.exists() {
        let count = fs::read_dir(hb_dir)
            .map(|rd| rd.filter_map(Result::ok).count())
            .unwrap_or(0);
        hw.homelab_backup_summary = format!("Pasta presente ({count} itens em Backups_Homelab)");
    } else {
        hw.homelab_backup_summary = "Pasta /mnt/storage_930/Backups_Homelab não encontrada".to_string();
    }

    hw
}

async fn probe_antigravity_version() -> String {
    let product_json = Path::new("/opt/antigravity/resources/app/product.json");
    if let Ok(content) = tokio::fs::read_to_string(product_json).await
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&content)
        && let Some(ver) = val
            .get("ideVersion")
            .or_else(|| val.get("version"))
            .and_then(|v| v.as_str())
    {
        return ver.to_string();
    }
    "não detectado".to_string()
}

pub fn parse_http_status_code(raw: &str) -> Option<u16> {
    let first_line = raw.lines().next()?.trim();
    let mut parts = first_line.split_whitespace();
    let proto = parts.next()?;
    if !proto.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse::<u16>().ok()
}

pub fn parse_homelab_telemetry_output(raw: &str) -> HomelabServerTelemetry {
    let mut tel = HomelabServerTelemetry::default();
    let mut any_marker = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("LOAD|") {
            any_marker = true;
            let p: Vec<&str> = rest.split('|').collect();
            if p.len() >= 2 {
                let load1 = p[0].parse::<f32>().unwrap_or(0.0);
                let cores = p[1].parse::<f32>().unwrap_or(4.0).max(1.0);
                tel.load_1m = load1;
                tel.cpu_percent = ((load1 / cores) * 100.0).clamp(0.0, 100.0);
            }
        } else if let Some(rest) = trimmed.strip_prefix("MEM|") {
            any_marker = true;
            let p: Vec<&str> = rest.split('|').collect();
            if p.len() >= 2 {
                let total_kb = p[0].parse::<u64>().unwrap_or(0);
                let avail_kb = p[1].parse::<u64>().unwrap_or(0);
                if total_kb > 0 {
                    let used_kb = total_kb.saturating_sub(avail_kb);
                    tel.ram_total_gib = (total_kb as f64 / 1_048_576.0) as f32;
                    tel.ram_used_gib = (used_kb as f64 / 1_048_576.0) as f32;
                    tel.ram_percent = ((used_kb as f64 / total_kb as f64) * 100.0) as f32;
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("TEMP|") {
            any_marker = true;
            if let Ok(milli) = rest.trim().parse::<f32>() {
                let c = if milli > 200.0 { milli / 1000.0 } else { milli };
                if (5.0..=125.0).contains(&c) {
                    tel.cpu_temp_c = Some(c);
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("DISK|") {
            any_marker = true;
            let p: Vec<&str> = rest.split('|').collect();
            if p.len() >= 5 {
                let pct = p[4].trim_end_matches('%').parse::<f32>().unwrap_or(0.0);
                tel.disks.push(DiskUsageInfo {
                    mount_point: p[0].to_string(),
                    used_str: p[1].to_string(),
                    size_str: p[2].to_string(),
                    avail_str: p[3].to_string(),
                    used_percent: pct.clamp(0.0, 100.0),
                });
            }
        } else if let Some(rest) = trimmed.strip_prefix("DOCKER|") {
            any_marker = true;
            let p: Vec<&str> = rest.split('|').collect();
            if p.len() >= 2 {
                tel.containers_total = p[0].parse::<usize>().unwrap_or(0);
                tel.containers_running = p[1].parse::<usize>().unwrap_or(0);
                if let Some(probs) = p.get(2) {
                    for name in probs.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                        tel.containers_unhealthy.push(name.to_string());
                    }
                }
            }
        }
    }

    tel.online = any_marker;
    tel
}

async fn probe_homelab_telemetry(host: &str, user: &str) -> HomelabServerTelemetry {
    if host.is_empty() || user.is_empty() {
        return HomelabServerTelemetry::default();
    }
    let target = format!("{user}@{host}");
    let remote_cmd = r#"
load1=$(awk '{print $1}' /proc/loadavg 2>/dev/null || echo 0)
cores=$(nproc 2>/dev/null || echo 4)
echo "LOAD|${load1}|${cores}"
awk '/MemTotal:/{t=$2} /MemAvailable:/{a=$2} END{printf "MEM|%d|%d\n", t+0, a+0}' /proc/meminfo 2>/dev/null
tval=""
for f in /sys/class/thermal/thermal_zone*/temp /sys/class/hwmon/hwmon*/temp1_input; do
  if [ -r "$f" ]; then
    v=$(cat "$f" 2>/dev/null)
    if [ -n "$v" ] && [ "$v" -gt 10000 ] 2>/dev/null; then tval="$v"; break; fi
  fi
done
[ -n "$tval" ] && echo "TEMP|${tval}"
for m in / /data /home/umbrel/umbrel/external/disk1 /home/umbrel/umbrel/external/disk2 /home/umbrel/umbrel/external/disk3 /mnt/disk1 /mnt/disk2 /mnt/disk3 /mnt/data; do
  if [ -d "$m" ]; then
    df -h --output=target,used,size,avail,pcent "$m" 2>/dev/null | awk 'NR==2{printf "DISK|%s|%s|%s|%s|%s\n",$1,$2,$3,$4,$5}'
  fi
done | awk '!seen[$0]++'
if command -v docker >/dev/null 2>&1; then
  out=$(docker ps -a --format '{{.Names}}|{{.Status}}' 2>/dev/null)
  tot=$(printf '%s\n' "$out" | grep -c '|' || true)
  run=$(printf '%s\n' "$out" | grep -c '|Up ' || true)
  bad=$(printf '%s\n' "$out" | awk -F'|' '$2 ~ /(Restarting|unhealthy)/ {printf "%s,", $1}' | sed 's/,$//')
  echo "DOCKER|${tot}|${run}|${bad}"
fi
"#;

    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(3),
        Command::new("ssh")
            .args([
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=2",
                "-o",
                "StrictHostKeyChecking=accept-new",
                &target,
                remote_cmd,
            ])
            .output(),
    )
    .await
    else {
        return HomelabServerTelemetry::default();
    };
    if !out.status.success() {
        return HomelabServerTelemetry::default();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut tel = parse_homelab_telemetry_output(&text);
    tel.online = true;
    tel
}

async fn probe_single_homelab_service(host: &str, svc: HomelabWebService) -> HomelabServiceHealth {
    if host.is_empty() {
        return HomelabServiceHealth {
            name: svc.name.to_string(),
            subdomain: svc.subdomain.to_string(),
            port: svc.port,
            state: ServiceHealthState::Offline,
            http_status: None,
            latency_ms: None,
            detail: "Sem host".to_string(),
        };
    }

    let addr = format!("{host}:{}", svc.port);
    let start = Instant::now();
    let conn = tokio::time::timeout(
        Duration::from_millis(900),
        tokio::net::TcpStream::connect(&addr),
    )
    .await;

    let (mut stream, req_host) = if let Ok(Ok(s)) = conn {
        (s, host.to_string())
    } else {
        // Fallback via Nginx Proxy Manager (porta 80 com Host: <subdomain>.pk.local)
        let proxy_addr = format!("{host}:80");
        let proxy_conn = tokio::time::timeout(
            Duration::from_millis(900),
            tokio::net::TcpStream::connect(&proxy_addr),
        )
        .await;
        let Ok(Ok(s)) = proxy_conn else {
            return HomelabServiceHealth {
                name: svc.name.to_string(),
                subdomain: svc.subdomain.to_string(),
                port: svc.port,
                state: ServiceHealthState::Offline,
                http_status: None,
                latency_ms: None,
                detail: "Offline".to_string(),
            };
        };
        (s, format!("{}.pk.local", svc.subdomain))
    };

    let req = format!("HEAD / HTTP/1.0\r\nHost: {req_host}\r\nConnection: close\r\n\r\n");
    let mut http_status: Option<u16> = None;
    if tokio::time::timeout(Duration::from_millis(450), stream.write_all(req.as_bytes()))
        .await
        .is_ok_and(|r| r.is_ok())
    {
        let mut buf = [0u8; 160];
        if let Ok(Ok(n)) =
            tokio::time::timeout(Duration::from_millis(550), stream.read(&mut buf)).await
            && n > 0
        {
            let head = String::from_utf8_lossy(&buf[..n]);
            http_status = parse_http_status_code(&head);
        }
    }

    let latency_ms = start.elapsed().as_secs_f32() * 1000.0;
    let (state, detail) = match http_status {
        Some(code) if code >= 500 => (
            ServiceHealthState::Attention,
            format!("HTTP {code} · {latency_ms:.0} ms"),
        ),
        _ if latency_ms >= 300.0 => (
            ServiceHealthState::Attention,
            format!("Lento · {latency_ms:.0} ms"),
        ),
        Some(code) => (
            ServiceHealthState::Online,
            format!("{code} · {latency_ms:.0} ms"),
        ),
        None => (
            ServiceHealthState::Online,
            format!("TCP · {latency_ms:.0} ms"),
        ),
    };

    HomelabServiceHealth {
        name: svc.name.to_string(),
        subdomain: svc.subdomain.to_string(),
        port: svc.port,
        state,
        http_status,
        latency_ms: Some(latency_ms),
        detail,
    }
}

pub async fn probe_homelab_services(host: &str) -> Vec<HomelabServiceHealth> {
    let futs = HOMELAB_WEB_SERVICES
        .iter()
        .copied()
        .map(|svc| probe_single_homelab_service(host, svc));
    futures::future::join_all(futs).await
}

fn list_android_backups() -> Vec<String> {
    let mut candidates = vec![
        PathBuf::from("/mnt/storage_930/Backups_Android"),
        PathBuf::from("/mnt/storage_700/Backups_Android"),
        PathBuf::from("/mnt/nvme_01/Backups_Android"),
    ];
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("Backups_Android"));
    }

    for dir in candidates {
        if dir.is_dir()
            && let Ok(read_dir) = fs::read_dir(&dir)
        {
            let mut items: Vec<String> = read_dir
                .flatten()
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("android-backup-") && entry.path().is_dir() {
                        Some(name)
                    } else {
                        None
                    }
                })
                .collect();
            items.sort();
            items.reverse();
            return items;
        }
    }
    Vec::new()
}

async fn probe_remote_devices(popos_repo: &Path) -> RemoteDevicesInfo {
    let map = read_env_map(&popos_repo.join(".env"));
    let get = |k: &str, default: &str| {
        map.get(k)
            .filter(|v| !v.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| default.to_string())
    };

    let win_lan = get("REMOTE_WIN_LAN_HOST", "");
    let win_online = if !win_lan.is_empty() && !win_lan.ends_with(".x") {
        let addr_rdp = format!("{win_lan}:3389");
        let addr_ssh = format!("{win_lan}:22");
        let rdp_ok = tokio::time::timeout(
            Duration::from_millis(600),
            tokio::net::TcpStream::connect(&addr_rdp),
        )
        .await
        .is_ok_and(|r| r.is_ok());
        let ssh_ok = if rdp_ok {
            true
        } else {
            tokio::time::timeout(
                Duration::from_millis(600),
                tokio::net::TcpStream::connect(&addr_ssh),
            )
            .await
            .is_ok_and(|r| r.is_ok())
        };
        Some(ssh_ok)
    } else {
        None
    };

    let rustdesk_installed = Path::new("/usr/bin/rustdesk").exists()
        || Command::new("which")
            .arg("rustdesk")
            .output()
            .await
            .is_ok_and(|o| o.status.success());

    let (rustdesk_service_active, rustdesk_id) = if rustdesk_installed {
        let active = Command::new("systemctl")
            .args(["is-active", "--quiet", "rustdesk"])
            .status()
            .await
            .is_ok_and(|s| s.success());
        let id = match tokio::time::timeout(
            Duration::from_secs(1),
            Command::new("rustdesk").arg("--get-id").output(),
        )
        .await
        {
            Ok(Ok(out)) if out.status.success() => {
                String::from_utf8_lossy(&out.stdout).trim().to_string()
            }
            _ => String::new(),
        };
        (active, id)
    } else {
        (false, String::new())
    };

    RemoteDevicesInfo {
        win_label: get("REMOTE_WIN_LABEL", "Windows 11 Remoto"),
        win_lan_host: win_lan,
        win_ts_host: get("REMOTE_WIN_TS_HOST", ""),
        win_user: get("REMOTE_WIN_USER", ""),
        win_online,
        android_label: get("REMOTE_ANDROID_LABEL", "Android (ADB Wi-Fi)"),
        android_lan_host: get("REMOTE_ANDROID_LAN_HOST", ""),
        android_ts_host: get("REMOTE_ANDROID_TS_HOST", ""),
        android_port: get("REMOTE_ANDROID_PORT", "5555"),
        tablet_label: get("REMOTE_TABLET_ANDROID_LABEL", "Tablet Android (ADB Wi-Fi)"),
        tablet_lan_host: get("REMOTE_TABLET_ANDROID_LAN_HOST", ""),
        tablet_ts_host: get("REMOTE_TABLET_ANDROID_TS_HOST", ""),
        tablet_port: get("REMOTE_TABLET_ANDROID_PORT", "5555"),
        tv_label: get("REMOTE_TV_LABEL", "Smart TV Samsung"),
        tv_ip: get("REMOTE_TV_IP", ""),
        projector_label: get("REMOTE_PROJECTOR_LABEL", "Projetor Samsung"),
        projector_ip: get("REMOTE_PROJECTOR_IP", ""),
        semp_tv_label: {
            let v = get("SEMP_REMOTE_TV_LABEL", "");
            if v.is_empty() {
                get("SEMP_REMORTE_TV_LABEL", "Smart TV SEMP (Google TV)")
            } else {
                v
            }
        },
        semp_tv_ip: {
            let v = get("SEMP_REMOTE_TV_IP", "");
            if v.is_empty() {
                get("SEMP_REMORTE_TV_IP", "")
            } else {
                v
            }
        },
        semp_tv_adb_port: {
            let v = get("SEMP_REMOTE_TV_ADB_PORT", "");
            if v.is_empty() {
                get("SEMP_REMORTE_TV_ADB_PORT", "5555")
            } else {
                v
            }
        },
        ha_configured: !get("HA_URL", "").is_empty() && !get("HA_TOKEN", "").is_empty(),
        rustdesk_installed,
        rustdesk_service_active,
        rustdesk_id,
    }
}

async fn probe_vpn_mpms_ip() -> Option<String> {
    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(1),
        Command::new("ip")
            .args(["-4", "-o", "addr", "show", "ppp0"])
            .output(),
    )
    .await
    else {
        return None;
    };
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .skip_while(|&w| w != "inet")
        .nth(1)
        .map(|s| s.split('/').next().unwrap_or(s).to_string())
}

async fn probe_tailscale_ip() -> Option<String> {
    let Ok(Ok(status_out)) = tokio::time::timeout(
        Duration::from_secs(1),
        Command::new("tailscale").arg("status").output(),
    )
    .await
    else {
        return None;
    };
    let status_text = String::from_utf8_lossy(&status_out.stdout);
    if !status_out.status.success() || status_text.contains("Tailscale is stopped") {
        return None;
    }

    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(1),
        Command::new("tailscale").args(["ip", "-4"]).output(),
    )
    .await
    else {
        return None;
    };
    if !out.status.success() {
        return None;
    }
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if ip.is_empty() { None } else { Some(ip) }
}

pub fn list_log_files(paths: &HubPaths) -> Vec<PathBuf> {
    let mut dirs_to_scan = vec![
        paths.popos_repo.join("Logs"),
        paths.homelab_repo.join("Logs"),
        paths.homelab_repo.join("temp"),
    ];
    if let Some(state) = dirs::state_dir().or_else(dirs::data_local_dir) {
        dirs_to_scan.push(state.join("workstation-hub").join("logs"));
    }

    let mut files: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for dir in dirs_to_scan {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() && p.extension().is_some_and(|ext| ext == "log") {
                let mtime = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                files.push((mtime, p));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().take(40).map(|(_, p)| p).collect()
}

fn extract_host_from_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let no_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let host_port = no_scheme.split('/').next().unwrap_or(no_scheme);
    host_port.split(':').next().unwrap_or(host_port).trim().to_string()
}

async fn ping_host(label: String, host: String, network_type: &'static str) -> NetworkHostStatus {
    if host.is_empty() {
        return NetworkHostStatus {
            label,
            host: "não configurado".to_string(),
            network_type: network_type.to_string(),
            online: false,
            latency_ms: "—".to_string(),
            latency_val_ms: None,
        };
    }

    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("ping")
            .args(["-c", "1", "-W", "1", &host])
            .output(),
    )
    .await
    else {
        return NetworkHostStatus {
            label,
            host,
            network_type: network_type.to_string(),
            online: false,
            latency_ms: "Timeout".to_string(),
            latency_val_ms: None,
        };
    };

    if !out.status.success() {
        return NetworkHostStatus {
            label,
            host,
            network_type: network_type.to_string(),
            online: false,
            latency_ms: "Offline".to_string(),
            latency_val_ms: None,
        };
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let raw_ms = stdout
        .split("time=")
        .nth(1)
        .and_then(|s| s.split_whitespace().next());
    let latency_val_ms = raw_ms.and_then(|v| v.parse::<f32>().ok());
    let latency_ms = raw_ms
        .map(|v| format!("{v} ms"))
        .unwrap_or_else(|| "Online".to_string());

    NetworkHostStatus {
        label,
        host,
        network_type: network_type.to_string(),
        online: true,
        latency_ms,
        latency_val_ms,
    }
}

async fn probe_network_monitor(
    popos_repo: &Path,
    homelab_lan: &str,
    homelab_ts: &str,
    remote: &RemoteDevicesInfo,
) -> NetworkMonitorInfo {
    let mut info = NetworkMonitorInfo::default();

    let (gw_out, if_out, ts_out, neigh_out) = tokio::join!(
        tokio::time::timeout(
            Duration::from_secs(2),
            Command::new("ip").args(["route", "show", "default"]).output(),
        ),
        tokio::time::timeout(
            Duration::from_secs(2),
            Command::new("ip").args(["-br", "-4", "addr", "show"]).output(),
        ),
        tokio::time::timeout(
            Duration::from_secs(2),
            Command::new("tailscale").arg("status").output(),
        ),
        tokio::time::timeout(
            Duration::from_secs(2),
            Command::new("ip").args(["-4", "neigh", "show"]).output(),
        ),
    );

    if let Ok(Ok(out)) = gw_out
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        info.gateway_ip = text
            .split_whitespace()
            .skip_while(|&w| w != "via")
            .nth(1)
            .unwrap_or("")
            .to_string();
    }

    if let Ok(Ok(out)) = if_out
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 3 {
                let iface = cols[0];
                if iface.starts_with("veth") || iface.starts_with("br-") || iface == "lo" {
                    continue;
                }
                info.local_interfaces
                    .push(format!("{iface} ({}) — {}", cols[1], cols[2..].join(", ")));
            }
        }
    }

    if let Ok(Ok(out)) = ts_out
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = trimmed.split_whitespace().collect();
            if cols.len() >= 4 && cols[0].contains('.') {
                let status = if cols.len() >= 5 {
                    cols[4..].join(" ")
                } else {
                    "local".to_string()
                };
                info.tailscale_peers.push(TailscalePeerStatus {
                    ip: cols[0].to_string(),
                    hostname: cols[1].to_string(),
                    os: cols[3].to_string(),
                    status,
                });
            }
        }
    }

    if let Ok(Ok(out)) = neigh_out
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let trimmed = line.trim();
            if trimmed.contains("FAILED") || trimmed.is_empty() {
                continue;
            }
            info.lan_neighbors.push(trimmed.to_string());
        }
    }

    let env_map = read_env_map(&popos_repo.join(".env"));
    let ha_host = env_map
        .get("HA_URL")
        .map(|s| extract_host_from_url(s))
        .unwrap_or_default();

    let mut targets: Vec<(String, String, &'static str)> = Vec::new();
    if !info.gateway_ip.is_empty() {
        targets.push((
            "Roteador / Gateway".to_string(),
            info.gateway_ip.clone(),
            "LAN",
        ));
    }
    targets.push((
        "umbrelOS Homelab (LAN)".to_string(),
        homelab_lan.to_string(),
        "LAN",
    ));
    targets.push((
        "umbrelOS Homelab (Tailscale)".to_string(),
        homelab_ts.to_string(),
        "Tailscale",
    ));
    targets.push(("Home Assistant".to_string(), ha_host, "LAN/DNS"));
    targets.push((
        format!("{} (LAN)", remote.win_label),
        remote.win_lan_host.clone(),
        "LAN",
    ));
    targets.push((
        format!("{} (Tailscale)", remote.win_label),
        remote.win_ts_host.clone(),
        "Tailscale",
    ));
    targets.push((
        format!("{} (LAN)", remote.android_label),
        remote.android_lan_host.clone(),
        "LAN",
    ));
    targets.push((
        format!("{} (Tailscale)", remote.android_label),
        remote.android_ts_host.clone(),
        "Tailscale",
    ));
    targets.push((
        format!("{} (LAN)", remote.tablet_label),
        remote.tablet_lan_host.clone(),
        "LAN",
    ));
    targets.push((
        format!("{} (Tailscale)", remote.tablet_label),
        remote.tablet_ts_host.clone(),
        "Tailscale",
    ));
    targets.push((remote.tv_label.clone(), remote.tv_ip.clone(), "LAN"));
    targets.push((
        remote.projector_label.clone(),
        remote.projector_ip.clone(),
        "LAN",
    ));
    targets.push((
        remote.semp_tv_label.clone(),
        remote.semp_tv_ip.clone(),
        "LAN",
    ));
    targets.push(("Internet / DNS Cloudflare".to_string(), "1.1.1.1".to_string(), "WAN"));

    let mut futs = Vec::with_capacity(targets.len());
    for (label, host, net) in targets {
        futs.push(ping_host(label, host, net));
    }
    info.hosts = futures::future::join_all(futs).await;

    info
}
