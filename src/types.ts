export type GameModeState = "idle" | "gaming";

export type ContainmentStatus = "protected" | "normal" | "contained" | "ram_trimmed";

export interface ActiveGameInfo {
  pid: number | null;
  exe_name: string;
  exe_path: string | null;
  manual_override: boolean;
  started_at: string;
  elapsed_secs: number;
}

export interface CpuTopologyInfo {
  total_logical: number;
  is_hybrid: boolean;
  full_mask: number;
  background_target_mask: number;
  summary: string;
}

export interface GpuTelemetry {
  available: boolean;
  name: string;
  utilization_pct: number;
  temperature_c: number;
  vram_used_mb: number;
  vram_total_mb: number;
  vram_used_pct: number;
  power_watts: number | null;
  clock_mhz: number | null;
  hags_enabled: boolean;
  game_mode_enabled: boolean;
  gpu_hogs_count: number;
}

export interface ProcessMetric {
  pid: number;
  exe_name: string;
  exe_path: string | null;
  cpu_pct: number;
  memory_mb: number;
  disk_kbps: number;
  net_endpoints: number;
  gpu_pct: number;
  vram_mb: number;
  impact_score: number;
  containment: ContainmentStatus;
  containment_detail: string | null;
}

export interface PingSample {
  timestamp: string;
  ping_ms: number | null;
  jitter_ms: number;
}

export interface NetworkTelemetry {
  current_ping_ms: number | null;
  avg_ping_ms: number | null;
  jitter_ms: number;
  packet_loss_pct: number;
  samples: PingSample[];
  qos_active: boolean;
  updates_paused: boolean;
  mmcss_active: boolean;
  wifi_scan_suppressed: boolean;
  active_dns: string[];
}

export interface DnsBenchmarkResult {
  provider: string;
  primary: string;
  secondary: string;
  avg_ms: number | null;
  min_ms: number | null;
  jitter_ms: number | null;
  loss_pct: number;
}

export interface AppConfig {
  auto_contain_enabled: boolean;
  auto_power_plan: boolean;
  smart_ram_trim: boolean;
  auto_qos_dscp: boolean;
  auto_pause_updates: boolean;
  auto_mmcss: boolean;
  wifi_scan_suppression_opt_in: boolean;
  cpu_threshold_pct: number;
  ram_trim_threshold_pct: number;
  impact_threshold: number;
  run_at_startup: boolean;
  user_whitelist: string[];
  custom_games: string[];
}

export interface VillainSummary {
  exe_name: string;
  peak_cpu_pct: number;
  avg_cpu_pct: number;
  peak_memory_mb: number;
  peak_disk_kbps: number;
  peak_net_endpoints: number;
  max_impact_score: number;
  was_contained: boolean;
  samples_flagged: number;
}

export interface SessionReport {
  id: string;
  game_name: string;
  started_at: string;
  ended_at: string;
  duration_secs: number;
  peak_ram_pct: number;
  avg_ping_ms: number | null;
  avg_jitter_ms: number;
  total_contained_actions: number;
  top_villains: VillainSummary[];
}

export interface OriginalProcessState {
  pid: number;
  exe_name: string;
  original_priority: number;
  original_affinity: number;
}

export interface SnapshotState {
  throttled_processes: Record<string, OriginalProcessState>;
  original_power_plan_guid: string | null;
  active_qos_policy_name: string | null;
  paused_services: string[];
  original_mmcss: {
    network_throttling_index: number | null;
    system_responsiveness: number | null;
  } | null;
  original_dns: {
    interface_alias: string;
    was_dhcp: boolean;
    servers: string[];
  } | null;
  wifi_autoconfig_disabled_iface: string | null;
  original_gpu_preferences?: Record<string, string | null>;
}

export interface DashboardSnapshot {
  mode: GameModeState;
  active_game: ActiveGameInfo | null;
  is_elevated: boolean;
  cpu_total_pct: number;
  ram_used_gb: number;
  ram_total_gb: number;
  ram_used_pct: number;
  topology: CpuTopologyInfo;
  gpu: GpuTelemetry;
  processes: ProcessMetric[];
  contained_count: number;
  network: NetworkTelemetry;
  config: AppConfig;
  snapshot_state: SnapshotState;
  snapshot_path: string;
  last_status_message: string | null;
}
