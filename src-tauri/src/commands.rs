use crate::engine::{game_watcher, governor, gpu, network, privilege, whitelist};
use crate::models::{AppConfig, DashboardSnapshot, DnsBenchmarkResult, SessionReport};
use crate::{build_dashboard_snapshot, enter_gaming_mode, exit_gaming_mode, perform_full_rollback, AppState};
use tauri::State;

#[tauri::command]
pub fn get_dashboard_snapshot(state: State<'_, AppState>) -> Result<DashboardSnapshot, String> {
    let guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    Ok(build_dashboard_snapshot(&guard))
}

#[tauri::command]
pub fn toggle_manual_game_mode(
    active: bool,
    target_name: Option<String>,
    state: State<'_, AppState>,
) -> Result<DashboardSnapshot, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    if active {
        let label = target_name
            .unwrap_or_else(|| "Modo Jogo Manual".to_string())
            .trim()
            .to_string();
        let label = if label.is_empty() {
            "Modo Jogo Manual".to_string()
        } else {
            label
        };
        guard.manual_override = Some(label.clone());
        enter_gaming_mode(&mut guard, None, label, None, true);
    } else {
        guard.manual_override = None;
        exit_gaming_mode(&mut guard);
    }
    Ok(build_dashboard_snapshot(&guard))
}

#[tauri::command]
pub fn contain_process_now(pid: u32, state: State<'_, AppState>) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    let active_pid = guard.active_game.as_ref().and_then(|g| g.pid);
    let self_pid = std::process::id();
    let proc_info = guard
        .last_metrics
        .iter()
        .find(|m| m.pid == pid)
        .map(|m| (m.exe_name.clone(), m.exe_path.clone()))
        .ok_or_else(|| format!("Processo PID {pid} não encontrado na amostra atual."))?;

    let fg_pid = game_watcher::get_foreground_pid();
    if whitelist::is_protected_process(
        &proc_info.0,
        proc_info.1.as_deref(),
        pid,
        active_pid,
        fg_pid,
        self_pid,
        &guard.config.user_whitelist,
        &guard.config.custom_games,
    ) {
        return Err(format!("'{}' é protegido e não pode ser contido.", proc_info.0));
    }

    let bg_mask = guard.topology.background_target_mask;
    let DaemonParts { snapshot, contained_pids, .. } = DaemonParts::split(&mut guard);
    governor::contain_process(pid, &proc_info.0, bg_mask, snapshot)?;
    contained_pids.insert(pid);
    guard.last_status_message = Some(format!(
        "{} (PID {pid}) contido: EcoQoS + Prioridade Baixa + E-Cores.",
        proc_info.0
    ));
    Ok(guard.last_status_message.clone().unwrap_or_default())
}

struct DaemonParts<'a> {
    snapshot: &'a mut crate::engine::snapshot::SnapshotManager,
    contained_pids: &'a mut std::collections::HashSet<u32>,
}

impl<'a> DaemonParts<'a> {
    fn split(d: &'a mut crate::DaemonState) -> Self {
        Self {
            snapshot: &mut d.snapshot,
            contained_pids: &mut d.contained_pids,
        }
    }
}

#[tauri::command]
pub fn restore_process_now(pid: u32, state: State<'_, AppState>) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    if let Some(orig) = guard.snapshot.state.throttled_processes.get(&pid).cloned() {
        governor::restore_process(pid, &orig)?;
        guard.snapshot.remove_process_record(pid);
        guard.contained_pids.remove(&pid);
        let msg = format!("Processo {} (PID {pid}) restaurado ao normal.", orig.exe_name);
        guard.last_status_message = Some(msg.clone());
        Ok(msg)
    } else {
        guard.contained_pids.remove(&pid);
        Ok(format!("PID {pid} não possuía contenção ativa."))
    }
}

#[tauri::command]
pub fn update_whitelist(
    exe_name: String,
    add: bool,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let clean = exe_name.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return Err("Nome do executável inválido.".into());
    }
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    if add {
        if !guard
            .config
            .user_whitelist
            .iter()
            .any(|w| w.eq_ignore_ascii_case(&clean))
        {
            guard.config.user_whitelist.push(clean.clone());
        }
        // Immediately restore if any matching PID is currently contained
        let matching_pids: Vec<u32> = guard
            .snapshot
            .state
            .throttled_processes
            .iter()
            .filter(|(_, st)| st.exe_name.eq_ignore_ascii_case(&clean))
            .map(|(&pid, _)| pid)
            .collect();
        for pid in matching_pids {
            if let Some(orig) = guard.snapshot.state.throttled_processes.get(&pid).cloned() {
                let _ = governor::restore_process(pid, &orig);
                guard.snapshot.remove_process_record(pid);
                guard.contained_pids.remove(&pid);
            }
        }
    } else {
        guard
            .config
            .user_whitelist
            .retain(|w| !w.eq_ignore_ascii_case(&clean));
    }
    let cfg = guard.config.clone();
    guard.snapshot.save_config(&cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn add_custom_game(exe_name: String, state: State<'_, AppState>) -> Result<AppConfig, String> {
    let clean = exe_name.trim().to_string();
    if clean.is_empty() {
        return Err("Informe o nome do .exe do jogo (ex: valorant.exe).".into());
    }
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    if !guard
        .config
        .custom_games
        .iter()
        .any(|g| g.eq_ignore_ascii_case(&clean))
    {
        guard.config.custom_games.push(clean);
    }
    let cfg = guard.config.clone();
    guard.snapshot.save_config(&cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn remove_custom_game(exe_name: String, state: State<'_, AppState>) -> Result<AppConfig, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    guard
        .config
        .custom_games
        .retain(|g| !g.eq_ignore_ascii_case(exe_name.trim()));
    let cfg = guard.config.clone();
    guard.snapshot.save_config(&cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn update_config(config: AppConfig, state: State<'_, AppState>) -> Result<AppConfig, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    if config.run_at_startup != guard.config.run_at_startup {
        privilege::set_run_at_startup(config.run_at_startup)?;
    }
    guard.config = config.clone();
    guard.snapshot.save_config(&guard.config);
    Ok(guard.config.clone())
}

#[tauri::command]
pub async fn run_dns_benchmark() -> Result<Vec<DnsBenchmarkResult>, String> {
    Ok(network::benchmark_dns_providers().await)
}

#[tauri::command]
pub fn apply_dns(
    primary: String,
    secondary: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    network::apply_dns_provider(&primary, &secondary, &mut guard.snapshot)?;
    let (_, servers) = network::read_active_dns_servers();
    guard.network.active_dns = servers;
    let msg = format!("DNS aplicado ({primary} / {secondary}). Backup salvo no snapshot.");
    guard.last_status_message = Some(msg.clone());
    Ok(msg)
}

#[tauri::command]
pub fn reset_dns(state: State<'_, AppState>) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    network::restore_dns(&mut guard.snapshot);
    let (_, servers) = network::read_active_dns_servers();
    guard.network.active_dns = servers;
    let msg = "DNS restaurado para o padrão anterior/DHCP.".to_string();
    guard.last_status_message = Some(msg.clone());
    Ok(msg)
}

#[tauri::command]
pub fn set_network_feature(
    feature: String,
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    match feature.as_str() {
        "qos" => {
            guard.config.auto_qos_dscp = enabled;
            if enabled {
                if let Some(game) = guard.active_game.clone() {
                    network::apply_game_qos(&game.exe_name, &mut guard.snapshot)?;
                    guard.network.qos_active = true;
                }
            } else {
                network::remove_game_qos(&mut guard.snapshot);
                guard.network.qos_active = false;
            }
        }
        "pause_updates" => {
            guard.config.auto_pause_updates = enabled;
            if enabled {
                let _ = network::pause_update_services(&mut guard.snapshot)?;
                guard.network.updates_paused = true;
            } else {
                network::restore_update_services(&mut guard.snapshot);
                guard.network.updates_paused = false;
            }
        }
        "mmcss" => {
            guard.config.auto_mmcss = enabled;
            if enabled {
                network::apply_mmcss_tuning(&mut guard.snapshot)?;
                guard.network.mmcss_active = true;
            } else {
                network::restore_mmcss_tuning(&mut guard.snapshot);
                guard.network.mmcss_active = false;
            }
        }
        "wifi_scan" => {
            guard.config.wifi_scan_suppression_opt_in = enabled;
            network::set_wifi_scan_suppression(enabled, &mut guard.snapshot)?;
            guard.network.wifi_scan_suppressed = enabled;
        }
        other => return Err(format!("Recurso de rede desconhecido: {other}")),
    }
    let cfg = guard.config.clone();
    guard.snapshot.save_config(&cfg);
    Ok(format!("Configuração '{feature}' atualizada."))
}

#[tauri::command]
pub fn get_session_history(state: State<'_, AppState>) -> Result<Vec<SessionReport>, String> {
    let guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    Ok(guard.snapshot.load_history())
}

#[tauri::command]
pub fn clear_session_history(state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    guard.snapshot.clear_history();
    Ok(())
}

#[tauri::command]
pub fn trigger_full_rollback(state: State<'_, AppState>) -> Result<DashboardSnapshot, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    guard.manual_override = None;
    perform_full_rollback(&mut guard);
    guard.last_status_message = Some("Rollback completo aplicado: padrões do Windows restaurados.".into());
    Ok(build_dashboard_snapshot(&guard))
}

#[tauri::command]
pub fn set_gpu_preference(
    exe_path: String,
    preference: u32,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut guard = state.daemon.lock().map_err(|_| "Estado interno bloqueado".to_string())?;
    let msg = gpu::set_app_gpu_preference(&exe_path, preference, &mut guard.snapshot)?;
    guard.last_status_message = Some(msg.clone());
    Ok(msg)
}

#[tauri::command]
pub fn elevate_to_admin(app: tauri::AppHandle) -> Result<(), String> {
    if privilege::is_elevated() {
        return Ok(());
    }
    privilege::relaunch_as_admin()?;
    crate::SHOULD_EXIT.store(true, std::sync::atomic::Ordering::SeqCst);
    app.exit(0);
    Ok(())
}
