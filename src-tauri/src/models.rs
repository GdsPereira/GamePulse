use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GameModeState {
    Idle,
    Gaming,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContainmentStatus {
    Protected,
    Normal,
    Contained,
    RamTrimmed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveGameInfo {
    pub pid: Option<u32>,
    pub exe_name: String,
    pub exe_path: Option<String>,
    pub manual_override: bool,
    pub started_at: String,
    pub elapsed_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuTopologyInfo {
    pub total_logical: usize,
    pub is_hybrid: bool,
    pub full_mask: usize,
    pub background_target_mask: usize,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuTelemetry {
    pub available: bool,
    pub name: String,
    pub utilization_pct: f32,
    pub temperature_c: f32,
    pub vram_used_mb: f64,
    pub vram_total_mb: f64,
    pub vram_used_pct: f32,
    pub power_watts: Option<f32>,
    pub clock_mhz: Option<u32>,
    pub hags_enabled: bool,
    pub game_mode_enabled: bool,
    pub gpu_hogs_count: usize,
}

impl Default for GpuTelemetry {
    fn default() -> Self {
        Self {
            available: false,
            name: "GPU não detectada".to_string(),
            utilization_pct: 0.0,
            temperature_c: 0.0,
            vram_used_mb: 0.0,
            vram_total_mb: 0.0,
            vram_used_pct: 0.0,
            power_watts: None,
            clock_mhz: None,
            hags_enabled: false,
            game_mode_enabled: true,
            gpu_hogs_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessMetric {
    pub pid: u32,
    pub exe_name: String,
    pub exe_path: Option<String>,
    pub cpu_pct: f32,
    pub memory_mb: f64,
    pub disk_kbps: f64,
    pub net_endpoints: u32,
    #[serde(default)]
    pub gpu_pct: f32,
    #[serde(default)]
    pub vram_mb: f64,
    pub impact_score: f32,
    pub containment: ContainmentStatus,
    pub containment_detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingSample {
    pub timestamp: String,
    pub ping_ms: Option<f64>,
    pub jitter_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTelemetry {
    pub current_ping_ms: Option<f64>,
    pub avg_ping_ms: Option<f64>,
    pub jitter_ms: f64,
    pub packet_loss_pct: f32,
    pub samples: Vec<PingSample>,
    pub qos_active: bool,
    pub updates_paused: bool,
    pub mmcss_active: bool,
    pub wifi_scan_suppressed: bool,
    pub active_dns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsBenchmarkResult {
    pub provider: String,
    pub primary: String,
    pub secondary: String,
    pub avg_ms: Option<f64>,
    pub min_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub loss_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub auto_contain_enabled: bool,
    pub auto_power_plan: bool,
    pub smart_ram_trim: bool,
    pub auto_qos_dscp: bool,
    pub auto_pause_updates: bool,
    pub auto_mmcss: bool,
    pub wifi_scan_suppression_opt_in: bool,
    pub cpu_threshold_pct: f32,
    pub ram_trim_threshold_pct: f32,
    pub impact_threshold: f32,
    pub run_at_startup: bool,
    pub user_whitelist: Vec<String>,
    pub custom_games: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_contain_enabled: true,
            auto_power_plan: true,
            smart_ram_trim: true,
            auto_qos_dscp: true,
            auto_pause_updates: true,
            auto_mmcss: false,
            wifi_scan_suppression_opt_in: false,
            cpu_threshold_pct: 5.0,
            ram_trim_threshold_pct: 78.0,
            impact_threshold: 18.0,
            run_at_startup: false,
            user_whitelist: vec![
                "discord.exe".to_string(),
                "obs64.exe".to_string(),
                "teamspeak3.exe".to_string(),
                "steam.exe".to_string(),
            ],
            custom_games: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VillainSummary {
    pub exe_name: String,
    pub peak_cpu_pct: f32,
    pub avg_cpu_pct: f32,
    pub peak_memory_mb: f64,
    pub peak_disk_kbps: f64,
    pub peak_net_endpoints: u32,
    pub max_impact_score: f32,
    pub was_contained: bool,
    pub samples_flagged: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionReport {
    pub id: String,
    pub game_name: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_secs: u64,
    pub peak_ram_pct: f32,
    pub avg_ping_ms: Option<f64>,
    pub avg_jitter_ms: f64,
    pub total_contained_actions: u32,
    pub top_villains: Vec<VillainSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OriginalProcessState {
    pub pid: u32,
    pub exe_name: String,
    pub original_priority: u32,
    pub original_affinity: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MmcssBackup {
    pub network_throttling_index: Option<u32>,
    pub system_responsiveness: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DnsBackup {
    pub interface_alias: String,
    pub was_dhcp: bool,
    pub servers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SnapshotState {
    pub throttled_processes: HashMap<u32, OriginalProcessState>,
    pub original_power_plan_guid: Option<String>,
    pub active_qos_policy_name: Option<String>,
    pub paused_services: Vec<String>,
    pub original_mmcss: Option<MmcssBackup>,
    pub original_dns: Option<DnsBackup>,
    pub wifi_autoconfig_disabled_iface: Option<String>,
    #[serde(default)]
    pub original_gpu_preferences: HashMap<String, Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub mode: GameModeState,
    pub active_game: Option<ActiveGameInfo>,
    pub is_elevated: bool,
    pub cpu_total_pct: f32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_used_pct: f32,
    pub topology: CpuTopologyInfo,
    pub gpu: GpuTelemetry,
    pub processes: Vec<ProcessMetric>,
    pub contained_count: usize,
    pub network: NetworkTelemetry,
    pub config: AppConfig,
    pub snapshot_state: SnapshotState,
    pub snapshot_path: String,
    pub last_status_message: Option<String>,
}
