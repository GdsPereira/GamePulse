import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  DashboardSnapshot,
  DnsBenchmarkResult,
  SessionReport,
} from "./types";

export const api = {
  getDashboardSnapshot: () => invoke<DashboardSnapshot>("get_dashboard_snapshot"),
  toggleManualGameMode: (active: boolean, targetName?: string) =>
    invoke<DashboardSnapshot>("toggle_manual_game_mode", {
      active,
      targetName: targetName ?? null,
    }),
  containProcessNow: (pid: number) => invoke<string>("contain_process_now", { pid }),
  restoreProcessNow: (pid: number) => invoke<string>("restore_process_now", { pid }),
  updateWhitelist: (exeName: string, add: boolean) =>
    invoke<AppConfig>("update_whitelist", { exeName, add }),
  addCustomGame: (exeName: string) => invoke<AppConfig>("add_custom_game", { exeName }),
  removeCustomGame: (exeName: string) =>
    invoke<AppConfig>("remove_custom_game", { exeName }),
  updateConfig: (config: AppConfig) => invoke<AppConfig>("update_config", { config }),
  runDnsBenchmark: () => invoke<DnsBenchmarkResult[]>("run_dns_benchmark"),
  applyDns: (primary: string, secondary: string) =>
    invoke<string>("apply_dns", { primary, secondary }),
  resetDns: () => invoke<string>("reset_dns"),
  setNetworkFeature: (feature: string, enabled: boolean) =>
    invoke<string>("set_network_feature", { feature, enabled }),
  getSessionHistory: () => invoke<SessionReport[]>("get_session_history"),
  clearSessionHistory: () => invoke<void>("clear_session_history"),
  triggerFullRollback: () => invoke<DashboardSnapshot>("trigger_full_rollback"),
  setGpuPreference: (exePath: string, preference: 1 | 2) =>
    invoke<string>("set_gpu_preference", { exePath, preference }),
  elevateToAdmin: () => invoke<void>("elevate_to_admin"),
};
