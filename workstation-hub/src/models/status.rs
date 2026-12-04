use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HubPaths {
    pub popos_repo: PathBuf,
    pub homelab_repo: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomelabNetworkMode {
    #[default]
    Local,
    Tailscale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomelabAddressMode {
    #[default]
    Dns,
    Ip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomelabServiceFilter {
    #[default]
    All,
    Online,
    Attention,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceHealthState {
    Online,
    Attention,
    #[default]
    Offline,
}

#[derive(Debug, Clone, Default)]
pub struct HomelabServiceHealth {
    pub name: String,
    pub subdomain: String,
    pub port: u16,
    pub state: ServiceHealthState,
    pub http_status: Option<u16>,
    pub latency_ms: Option<f32>,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct HomelabServerTelemetry {
    pub online: bool,
    pub load_1m: f32,
    pub cpu_percent: f32,
    pub cpu_temp_c: Option<f32>,
    pub ram_used_gib: f32,
    pub ram_total_gib: f32,
    pub ram_percent: f32,
    pub containers_running: usize,
    pub containers_total: usize,
    pub containers_unhealthy: Vec<String>,
    pub disks: Vec<DiskUsageInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SamsungTarget {
    #[default]
    Tv,
    Projector,
}

#[derive(Debug, Clone, Default)]
pub struct RemoteDevicesInfo {
    pub win_label: String,
    pub win_lan_host: String,
    pub win_ts_host: String,
    pub win_user: String,
    pub win_online: Option<bool>,
    pub android_label: String,
    pub android_lan_host: String,
    pub android_ts_host: String,
    pub android_port: String,
    pub tablet_label: String,
    pub tablet_lan_host: String,
    pub tablet_ts_host: String,
    pub tablet_port: String,
    pub tv_label: String,
    pub tv_ip: String,
    pub projector_label: String,
    pub projector_ip: String,
    pub semp_tv_label: String,
    pub semp_tv_ip: String,
    pub semp_tv_adb_port: String,
    pub ha_configured: bool,
    pub rustdesk_installed: bool,
    pub rustdesk_service_active: bool,
    pub rustdesk_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TvAppFilter {
    #[default]
    All,
    MostUsed,
    Unused,
    DevMode,
}

#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct TvAlert {
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct TvAppInfo {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub app_id: String,
    #[serde(default)]
    pub package_name: String,
    #[serde(default)]
    pub hub_id: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub install_date: String,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub use_count: u64,
    #[serde(default)]
    pub is_dev_mode: bool,
    #[serde(default)]
    pub is_removable: bool,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct TvDiagSummary {
    #[serde(default)]
    pub total_apps: usize,
    #[serde(default)]
    pub active_apps: usize,
    #[serde(default)]
    pub unused_apps: usize,
    #[serde(default)]
    pub dev_mode_apps: usize,
    #[serde(default)]
    pub store_apps: usize,
    #[serde(default)]
    pub total_apps_bytes: u64,
    #[serde(default)]
    pub duplicate_titles: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct TvDeviceDiagnostic {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub platform_label: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub configured: bool,
    #[serde(default)]
    pub online: bool,
    #[serde(default)]
    pub latency_ms: Option<f32>,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub model_name: String,
    #[serde(default)]
    pub model_code: String,
    #[serde(default)]
    pub os_version: String,
    #[serde(default)]
    pub resolution: String,
    #[serde(default)]
    pub cpu_arch: String,
    #[serde(default)]
    pub power_state: String,
    #[serde(default)]
    pub developer_mode: bool,
    #[serde(default)]
    pub developer_ip: String,
    #[serde(default)]
    pub sdb_connected: bool,
    #[serde(default)]
    pub adb_connected: bool,
    #[serde(default)]
    pub open_ports: Vec<u16>,
    #[serde(default)]
    pub ram_used_mb: Option<f32>,
    #[serde(default)]
    pub ram_total_mb: Option<f32>,
    #[serde(default)]
    pub ram_used_percent: Option<f32>,
    #[serde(default)]
    pub storage_used_mb: Option<f32>,
    #[serde(default)]
    pub storage_total_mb: Option<f32>,
    #[serde(default)]
    pub storage_used_percent: Option<f32>,
    #[serde(default)]
    pub health_score: u8,
    #[serde(default)]
    pub summary: TvDiagSummary,
    #[serde(default)]
    pub alerts: Vec<TvAlert>,
    #[serde(default)]
    pub apps: Vec<TvAppInfo>,
    #[serde(default)]
    pub maintenance_tips: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct TvDiagnosticsReport {
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub local_ips: Vec<String>,
    #[serde(default)]
    pub devices: Vec<TvDeviceDiagnostic>,
}

#[derive(Debug, Clone, Default)]
pub struct DockerContainerInfo {
    pub name: String,
    pub image: String,
    pub status: String,
    pub running: bool,
    pub compose_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockerUpdateState {
    UpToDate,
    UpdateAvailable { remote_digest: String },
    LocalOrUnverifiable,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockerImageUpdateInfo {
    pub container_name: String,
    pub image: String,
    pub local_version: String,
    pub local_digest: String,
    pub state: DockerUpdateState,
}

#[derive(Debug, Clone, Default)]
pub struct DockerDfEntry {
    pub kind: String,
    pub total_count: u64,
    pub active_count: u64,
    pub size_bytes: u64,
    pub size_str: String,
    pub reclaimable_bytes: u64,
    pub reclaimable_str: String,
}

#[derive(Debug, Clone, Default)]
pub struct DockerSystemInfo {
    pub daemon_active: bool,
    pub containers: Vec<DockerContainerInfo>,
    pub df_lines: Vec<String>,
    pub df_entries: Vec<DockerDfEntry>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskUsageInfo {
    pub mount_point: String,
    pub used_str: String,
    pub size_str: String,
    pub avail_str: String,
    pub used_percent: f32,
}

#[derive(Debug, Clone, Default)]
pub struct RcloneMountInfo {
    pub label: String,
    pub mounted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SystemHardwareInfo {
    pub cpu_load: String,
    pub cpu_load_1m: f32,
    pub cpu_percent: f32,
    pub cpu_temp: String,
    pub cpu_temp_c: Option<f32>,
    pub ram_summary: String,
    pub ram_used_gib: f32,
    pub ram_total_gib: f32,
    pub ram_avail_gib: f32,
    pub ram_percent: f32,
    pub swap_used_gib: f32,
    pub swap_total_gib: f32,
    pub swap_percent: f32,
    pub gpu_summary: String,
    pub gpu_detected: bool,
    pub gpu_name: String,
    pub gpu_util_percent: f32,
    pub gpu_temp_c: Option<f32>,
    pub gpu_vram_used_mib: f32,
    pub gpu_vram_total_mib: f32,
    pub net_rx_kib_s: f32,
    pub net_tx_kib_s: f32,
    pub vpn_mpms_rx_kib_s: f32,
    pub vpn_mpms_tx_kib_s: f32,
    pub vpn_ts_rx_kib_s: f32,
    pub vpn_ts_tx_kib_s: f32,
    pub disks: Vec<String>,
    pub disk_entries: Vec<DiskUsageInfo>,
    pub rclone_status: Vec<String>,
    pub rclone_entries: Vec<RcloneMountInfo>,
    pub sunshine_active: bool,
    pub homelab_backup_summary: String,
}

#[derive(Debug, Clone, Default)]
pub struct FastTelemetrySample {
    pub cpu_percent: f32,
    pub cpu_load_1m: f32,
    pub cpu_load_text: String,
    pub cpu_temp_c: Option<f32>,
    pub ram_used_gib: f32,
    pub ram_total_gib: f32,
    pub ram_avail_gib: f32,
    pub ram_percent: f32,
    pub ram_summary: String,
    pub swap_used_gib: f32,
    pub swap_total_gib: f32,
    pub swap_percent: f32,
    pub gpu_detected: bool,
    pub gpu_name: String,
    pub gpu_util_percent: f32,
    pub gpu_temp_c: Option<f32>,
    pub gpu_vram_used_mib: f32,
    pub gpu_vram_total_mib: f32,
    pub gpu_summary: String,
    pub net_rx_kib_s: f32,
    pub net_tx_kib_s: f32,
    pub vpn_mpms_rx_kib_s: f32,
    pub vpn_mpms_tx_kib_s: f32,
    pub vpn_ts_rx_kib_s: f32,
    pub vpn_ts_tx_kib_s: f32,
    pub vpn_mpms_ip: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TelemetryHistory {
    pub max_points: usize,
    pub cpu_pct: VecDeque<f32>,
    pub cpu_temp_c: VecDeque<f32>,
    pub ram_pct: VecDeque<f32>,
    pub gpu_util_pct: VecDeque<f32>,
    pub gpu_temp_c: VecDeque<f32>,
    pub net_rx_kib_s: VecDeque<f32>,
    pub net_tx_kib_s: VecDeque<f32>,
    pub vpn_mpms_rx_kib_s: VecDeque<f32>,
    pub vpn_mpms_tx_kib_s: VecDeque<f32>,
    pub vpn_ts_rx_kib_s: VecDeque<f32>,
    pub vpn_ts_tx_kib_s: VecDeque<f32>,
    pub host_latencies: HashMap<String, VecDeque<f32>>,
    pub homelab_cpu_pct: VecDeque<f32>,
    pub daemons_active_pct: VecDeque<f32>,
    pub daemons_mem_mb: VecDeque<f32>,
    pub homelab_ram_pct: VecDeque<f32>,
    pub homelab_service_latencies: HashMap<String, VecDeque<f32>>,
}

impl Default for TelemetryHistory {
    fn default() -> Self {
        Self::new(60)
    }
}

impl TelemetryHistory {
    pub fn new(max_points: usize) -> Self {
        Self {
            max_points: max_points.max(10),
            cpu_pct: VecDeque::with_capacity(max_points),
            cpu_temp_c: VecDeque::with_capacity(max_points),
            ram_pct: VecDeque::with_capacity(max_points),
            gpu_util_pct: VecDeque::with_capacity(max_points),
            gpu_temp_c: VecDeque::with_capacity(max_points),
            net_rx_kib_s: VecDeque::with_capacity(max_points),
            net_tx_kib_s: VecDeque::with_capacity(max_points),
            vpn_mpms_rx_kib_s: VecDeque::with_capacity(max_points),
            vpn_mpms_tx_kib_s: VecDeque::with_capacity(max_points),
            vpn_ts_rx_kib_s: VecDeque::with_capacity(max_points),
            vpn_ts_tx_kib_s: VecDeque::with_capacity(max_points),
            host_latencies: HashMap::new(),
            homelab_cpu_pct: VecDeque::with_capacity(30),
            daemons_active_pct: VecDeque::with_capacity(max_points),
            daemons_mem_mb: VecDeque::with_capacity(max_points),
            homelab_ram_pct: VecDeque::with_capacity(30),
            homelab_service_latencies: HashMap::new(),
        }
    }

    fn push_ring(buf: &mut VecDeque<f32>, val: f32, max_len: usize) {
        if buf.len() >= max_len {
            buf.pop_front();
        }
        buf.push_back(if val.is_finite() { val.max(0.0) } else { 0.0 });
    }

    pub fn push_sample(&mut self, s: &FastTelemetrySample) {
        Self::push_ring(&mut self.cpu_pct, s.cpu_percent.clamp(0.0, 100.0), self.max_points);
        if let Some(t) = s.cpu_temp_c {
            Self::push_ring(&mut self.cpu_temp_c, t, self.max_points);
        }
        Self::push_ring(&mut self.ram_pct, s.ram_percent.clamp(0.0, 100.0), self.max_points);
        if s.gpu_detected {
            Self::push_ring(
                &mut self.gpu_util_pct,
                s.gpu_util_percent.clamp(0.0, 100.0),
                self.max_points,
            );
            if let Some(t) = s.gpu_temp_c {
                Self::push_ring(&mut self.gpu_temp_c, t, self.max_points);
            }
        }
        Self::push_ring(&mut self.net_rx_kib_s, s.net_rx_kib_s, self.max_points);
        Self::push_ring(&mut self.net_tx_kib_s, s.net_tx_kib_s, self.max_points);
        Self::push_ring(&mut self.vpn_mpms_rx_kib_s, s.vpn_mpms_rx_kib_s, self.max_points);
        Self::push_ring(&mut self.vpn_mpms_tx_kib_s, s.vpn_mpms_tx_kib_s, self.max_points);
        Self::push_ring(&mut self.vpn_ts_rx_kib_s, s.vpn_ts_rx_kib_s, self.max_points);
        Self::push_ring(&mut self.vpn_ts_tx_kib_s, s.vpn_ts_tx_kib_s, self.max_points);
    }

    pub fn push_network_latencies(&mut self, hosts: &[NetworkHostStatus]) {
        for h in hosts {
            let entry = self
                .host_latencies
                .entry(h.label.clone())
                .or_insert_with(|| VecDeque::with_capacity(24));
            let val = if h.online {
                h.latency_val_ms.unwrap_or(0.0)
            } else {
                0.0
            };
            Self::push_ring(entry, val, 24);
        }
    }

    pub fn push_homelab_snapshot(
        &mut self,
        tel: &HomelabServerTelemetry,
        services: &[HomelabServiceHealth],
    ) {
        if tel.online {
            Self::push_ring(&mut self.homelab_cpu_pct, tel.cpu_percent.clamp(0.0, 100.0), 30);
            Self::push_ring(&mut self.homelab_ram_pct, tel.ram_percent.clamp(0.0, 100.0), 30);
        }
        for svc in services {
            let entry = self
                .homelab_service_latencies
                .entry(svc.subdomain.clone())
                .or_insert_with(|| VecDeque::with_capacity(24));
            let val = match svc.state {
                ServiceHealthState::Offline => 0.0,
                _ => svc.latency_ms.unwrap_or(1.0),
            };
            Self::push_ring(entry, val, 24);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct NetworkHostStatus {
    pub label: String,
    pub host: String,
    pub network_type: String,
    pub online: bool,
    pub latency_ms: String,
    pub latency_val_ms: Option<f32>,
}

#[derive(Debug, Clone, Default)]
pub struct TailscalePeerStatus {
    pub ip: String,
    pub hostname: String,
    pub os: String,
    pub status: String,
}

#[derive(Debug, Clone, Default)]
pub struct NetworkMonitorInfo {
    pub gateway_ip: String,
    pub local_interfaces: Vec<String>,
    pub hosts: Vec<NetworkHostStatus>,
    pub tailscale_peers: Vec<TailscalePeerStatus>,
    pub lan_neighbors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelSegment {
    Start,
    Center,
    End,
    #[default]
    Hidden,
}

#[derive(Debug, Clone, Default)]
pub struct PanelAppletInfo {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub icon: String,
    pub segment: PanelSegment,
}

#[derive(Debug, Clone, Default)]
pub struct TrayItemInfo {
    pub bus_name: String,
    pub object_path: String,
    pub id: String,
    pub title: String,
    pub icon: String,
    pub status: String,
    pub systemd_unit: Option<String>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ManagedIndicatorInfo {
    pub unit: String,
    pub label: String,
    pub icon: String,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelTarget {
    #[default]
    Panel,
    Dock,
}

#[derive(Debug, Clone, Default)]
pub struct PanelAndTrayInfo {
    pub applets: Vec<PanelAppletInfo>,
    pub dock_applets: Vec<PanelAppletInfo>,
    pub tray_items: Vec<TrayItemInfo>,
    pub managed_indicators: Vec<ManagedIndicatorInfo>,
    pub status_hub_active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WinAppsInfo {
    pub container_running: bool,
    pub container_status: String,
    pub smb_mounted: bool,
    pub smb_files_count: usize,
    pub rdp_port_open: bool,
    pub vnc_web_open: bool,
    pub indicator_active: bool,
    pub smb_service_active: bool,
    pub last_sync_state: String,
    pub last_sync_message: String,
    pub last_sync_timestamp: String,
    pub winapps_cli_installed: bool,
    pub sync_scripts_ready: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DaemonKind {
    #[default]
    UserService,
    SystemService,
    BinaryPatch,
}

#[derive(Debug, Clone, Default)]
pub struct DaemonInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub unit_or_script: String,
    pub kind: DaemonKind,
    pub active: bool,
    pub enabled: bool,
    pub sub_state: String,
    pub pid: Option<u32>,
    pub memory_mb: Option<f32>,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct DaemonsSnapshot {
    pub daemons: Vec<DaemonInfo>,
    pub active_count: usize,
    pub total_services: usize,
    pub total_memory_mb: f32,
    pub last_updated: String,
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub completed_flags: HashSet<String>,
    pub adb_devices: Vec<String>,
    pub docker_active: bool,
    pub docker_info: DockerSystemInfo,
    pub hardware_info: SystemHardwareInfo,
    pub network_info: NetworkMonitorInfo,
    pub panel_tray_info: PanelAndTrayInfo,
    pub daemons: DaemonsSnapshot,
    pub winapps_running: bool,
    pub winapps_info: WinAppsInfo,
    pub antigravity_version: String,
    pub homelab_online: Option<bool>,
    pub homelab_local_host: String,
    pub homelab_tailscale_host: String,
    pub homelab_domain: String,
    pub homelab_user: String,
    pub homelab_telemetry: HomelabServerTelemetry,
    pub homelab_services: Vec<HomelabServiceHealth>,
    pub vpn_mpms_ip: Option<String>,
    pub tailscale_ip: Option<String>,
    pub remote_devices: RemoteDevicesInfo,
    pub local_android_backups: Vec<String>,
    pub log_files: Vec<PathBuf>,
    pub hub_executions: Vec<crate::services::log_service::HubExecutionRecord>,
}
