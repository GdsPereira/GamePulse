use crate::models::{
    AppConfig, DnsBackup, MmcssBackup, OriginalProcessState, SessionReport, SnapshotState,
};
use std::fs;
use std::path::{Path, PathBuf};

pub struct SnapshotManager {
    base_dir: PathBuf,
    snapshot_file: PathBuf,
    config_file: PathBuf,
    history_file: PathBuf,
    pub state: SnapshotState,
}

impl SnapshotManager {
    pub fn default_app_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("GamePulse")
    }

    pub fn new_at(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        let snapshot_file = base_dir.join("snapshot.json");
        let config_file = base_dir.join("config.json");
        let history_file = base_dir.join("history.json");

        let state = if snapshot_file.exists() {
            fs::read_to_string(&snapshot_file)
                .ok()
                .and_then(|s| serde_json::from_str::<SnapshotState>(&s).ok())
                .unwrap_or_default()
        } else {
            SnapshotState::default()
        };

        Self {
            base_dir,
            snapshot_file,
            config_file,
            history_file,
            state,
        }
    }

    pub fn snapshot_path(&self) -> &Path {
        &self.snapshot_file
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn persist(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.state) {
            let tmp = self.snapshot_file.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &self.snapshot_file);
            }
        }
    }

    /// Idempotent: only saves the original priority & affinity the FIRST time a PID is modified.
    pub fn record_process_original(
        &mut self,
        pid: u32,
        exe_name: String,
        original_priority: u32,
        original_affinity: usize,
    ) {
        if !self.state.throttled_processes.contains_key(&pid) {
            self.state.throttled_processes.insert(
                pid,
                OriginalProcessState {
                    pid,
                    exe_name,
                    original_priority,
                    original_affinity,
                },
            );
            self.persist();
        }
    }

    pub fn remove_process_record(&mut self, pid: u32) {
        if self.state.throttled_processes.remove(&pid).is_some() {
            self.persist();
        }
    }

    pub fn record_power_plan_if_unset(&mut self, guid: String) {
        if self.state.original_power_plan_guid.is_none() {
            self.state.original_power_plan_guid = Some(guid);
            self.persist();
        }
    }

    pub fn clear_power_plan(&mut self) {
        if self.state.original_power_plan_guid.take().is_some() {
            self.persist();
        }
    }

    pub fn record_qos_policy(&mut self, policy_name: String) {
        self.state.active_qos_policy_name = Some(policy_name);
        self.persist();
    }

    pub fn clear_qos_policy(&mut self) {
        if self.state.active_qos_policy_name.take().is_some() {
            self.persist();
        }
    }

    pub fn record_paused_service(&mut self, service_name: String) {
        if !self.state.paused_services.iter().any(|s| s.eq_ignore_ascii_case(&service_name)) {
            self.state.paused_services.push(service_name);
            self.persist();
        }
    }

    pub fn clear_paused_services(&mut self) {
        if !self.state.paused_services.is_empty() {
            self.state.paused_services.clear();
            self.persist();
        }
    }

    pub fn record_mmcss_if_unset(&mut self, backup: MmcssBackup) {
        if self.state.original_mmcss.is_none() {
            self.state.original_mmcss = Some(backup);
            self.persist();
        }
    }

    pub fn clear_mmcss(&mut self) {
        if self.state.original_mmcss.take().is_some() {
            self.persist();
        }
    }

    pub fn record_dns_if_unset(&mut self, backup: DnsBackup) {
        if self.state.original_dns.is_none() {
            self.state.original_dns = Some(backup);
            self.persist();
        }
    }

    pub fn clear_dns(&mut self) {
        if self.state.original_dns.take().is_some() {
            self.persist();
        }
    }

    pub fn record_wifi_autoconfig(&mut self, iface: String) {
        if self.state.wifi_autoconfig_disabled_iface.is_none() {
            self.state.wifi_autoconfig_disabled_iface = Some(iface);
            self.persist();
        }
    }

    pub fn clear_wifi_autoconfig(&mut self) {
        if self.state.wifi_autoconfig_disabled_iface.take().is_some() {
            self.persist();
        }
    }

    pub fn record_gpu_preference_if_unset(&mut self, exe_path: String, previous: Option<String>) {
        if !self.state.original_gpu_preferences.contains_key(&exe_path) {
            self.state.original_gpu_preferences.insert(exe_path, previous);
            self.persist();
        }
    }

    pub fn clear_gpu_preferences(&mut self) {
        if !self.state.original_gpu_preferences.is_empty() {
            self.state.original_gpu_preferences.clear();
            self.persist();
        }
    }

    pub fn has_pending_os_changes(&self) -> bool {
        self.state.original_power_plan_guid.is_some()
            || self.state.active_qos_policy_name.is_some()
            || !self.state.paused_services.is_empty()
            || self.state.original_mmcss.is_some()
            || self.state.original_dns.is_some()
            || self.state.wifi_autoconfig_disabled_iface.is_some()
            || !self.state.original_gpu_preferences.is_empty()
    }

    pub fn clear_all(&mut self) {
        self.state = SnapshotState::default();
        self.persist();
    }

    pub fn load_config(&self) -> AppConfig {
        if self.config_file.exists() {
            if let Ok(raw) = fs::read_to_string(&self.config_file) {
                if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
                    return cfg;
                }
            }
        }
        let default_cfg = AppConfig::default();
        self.save_config(&default_cfg);
        default_cfg
    }

    pub fn save_config(&self, cfg: &AppConfig) {
        if let Ok(json) = serde_json::to_string_pretty(cfg) {
            let _ = fs::write(&self.config_file, json);
        }
    }

    pub fn load_history(&self) -> Vec<SessionReport> {
        if self.history_file.exists() {
            if let Ok(raw) = fs::read_to_string(&self.history_file) {
                if let Ok(list) = serde_json::from_str::<Vec<SessionReport>>(&raw) {
                    return list;
                }
            }
        }
        Vec::new()
    }

    pub fn append_history(&self, report: SessionReport) {
        let mut history = self.load_history();
        history.insert(0, report);
        history.truncate(20);
        if let Ok(json) = serde_json::to_string_pretty(&history) {
            let _ = fs::write(&self.history_file, json);
        }
    }

    pub fn clear_history(&self) {
        let _ = fs::write(&self.history_file, "[]");
    }
}

#[cfg(test)]
mod tests {
    use super::SnapshotManager;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gamepulse_test_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn process_snapshot_recording_is_idempotent() {
        let dir = temp_dir("idempotent");
        let mut mgr = SnapshotManager::new_at(dir.clone());
        mgr.record_process_original(4120, "chrome.exe".into(), 0x20, 0b1111);
        // Subsequent tick must NOT overwrite original priority/affinity
        mgr.record_process_original(4120, "chrome.exe".into(), 0x4000, 0b1100);

        let saved = mgr.state.throttled_processes.get(&4120).unwrap();
        assert_eq!(saved.original_priority, 0x20);
        assert_eq!(saved.original_affinity, 0b1111);

        // Reload from disk to verify persistence
        let reloaded = SnapshotManager::new_at(dir.clone());
        assert_eq!(reloaded.state.throttled_processes.get(&4120).unwrap().original_priority, 0x20);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn crash_recovery_detects_dirty_os_state() {
        let dir = temp_dir("dirty");
        {
            let mut mgr = SnapshotManager::new_at(dir.clone());
            mgr.record_power_plan_if_unset("381b4222-f694-41f0-9685-ff5bb260df2e".into());
            mgr.record_paused_service("BITS".into());
        }
        let reloaded = SnapshotManager::new_at(dir.clone());
        assert!(reloaded.has_pending_os_changes());
        assert_eq!(reloaded.state.paused_services, vec!["BITS".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
