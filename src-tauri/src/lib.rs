pub mod commands;
pub mod engine;
pub mod models;

use crate::engine::{
    analyzer::{ImpactAnalyzer, SessionAccumulator},
    game_watcher,
    governor,
    gpu,
    network::{self, NetworkMonitor},
    privilege,
    snapshot::SnapshotManager,
    topology, whitelist,
};
use crate::models::{
    ActiveGameInfo, AppConfig, CpuTopologyInfo, DashboardSnapshot, GameModeState, GpuTelemetry,
    ProcessMetric,
};
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};

pub static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);

pub struct DaemonState {
    pub mode: GameModeState,
    pub active_game: Option<ActiveGameInfo>,
    pub game_started_instant: Option<Instant>,
    pub manual_override: Option<String>,
    pub topology: CpuTopologyInfo,
    pub gpu: GpuTelemetry,
    pub analyzer: ImpactAnalyzer,
    pub snapshot: SnapshotManager,
    pub config: AppConfig,
    pub network: NetworkMonitor,
    pub session: Option<SessionAccumulator>,
    pub contained_pids: HashSet<u32>,
    pub trimmed_pids: HashSet<u32>,
    pub last_trim_at: Option<Instant>,
    pub last_metrics: Vec<ProcessMetric>,
    pub cpu_total_pct: f32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_used_pct: f32,
    pub last_status_message: Option<String>,
}

pub struct AppState {
    pub daemon: Arc<Mutex<DaemonState>>,
}

impl DaemonState {
    pub fn new() -> Self {
        let topo = topology::detect_cpu_topology();
        let mut snapshot = SnapshotManager::new_at(SnapshotManager::default_app_dir());
        let mut config = snapshot.load_config();
        config.run_at_startup = privilege::is_run_at_startup_enabled();

        if snapshot.has_pending_os_changes() {
            recover_dirty_snapshot(&mut snapshot);
        }

        let mut net = NetworkMonitor::new();
        let (_, dns_servers) = network::read_active_dns_servers();
        net.active_dns = dns_servers;

        let analyzer = ImpactAnalyzer::new(topo.total_logical);

        let (initial_gpu, _) = gpu::query_gpu_snapshot();

        Self {
            mode: GameModeState::Idle,
            active_game: None,
            game_started_instant: None,
            manual_override: None,
            topology: topo,
            gpu: initial_gpu,
            analyzer,
            snapshot,
            config,
            network: net,
            session: None,
            contained_pids: HashSet::new(),
            trimmed_pids: HashSet::new(),
            last_trim_at: None,
            last_metrics: Vec::new(),
            cpu_total_pct: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            ram_used_pct: 0.0,
            last_status_message: None,
        }
    }
}

pub fn recover_dirty_snapshot(snapshot: &mut SnapshotManager) {
    governor::restore_power_plan(snapshot);
    network::remove_game_qos(snapshot);
    network::restore_update_services(snapshot);
    network::restore_mmcss_tuning(snapshot);
    network::restore_dns(snapshot);
    network::restore_wifi_scan(snapshot);
    gpu::restore_gpu_preferences(snapshot);
    snapshot.clear_all();
}

pub fn build_dashboard_snapshot(d: &DaemonState) -> DashboardSnapshot {
    let mut active_game = d.active_game.clone();
    if let (Some(ref mut g), Some(started)) = (&mut active_game, d.game_started_instant) {
        g.elapsed_secs = started.elapsed().as_secs();
    }

    DashboardSnapshot {
        mode: d.mode.clone(),
        active_game,
        is_elevated: privilege::is_elevated(),
        cpu_total_pct: d.cpu_total_pct,
        ram_used_gb: d.ram_used_gb,
        ram_total_gb: d.ram_total_gb,
        ram_used_pct: d.ram_used_pct,
        topology: d.topology.clone(),
        gpu: d.gpu.clone(),
        processes: d.last_metrics.iter().take(40).cloned().collect(),
        contained_count: d.contained_pids.len(),
        network: d.network.telemetry(),
        config: d.config.clone(),
        snapshot_state: d.snapshot.state.clone(),
        snapshot_path: d.snapshot.snapshot_path().to_string_lossy().to_string(),
        last_status_message: d.last_status_message.clone(),
    }
}

pub fn enter_gaming_mode(
    d: &mut DaemonState,
    pid: Option<u32>,
    exe_name: String,
    exe_path: Option<String>,
    manual_override: bool,
) {
    if d.mode == GameModeState::Gaming {
        return;
    }
    d.mode = GameModeState::Gaming;
    d.game_started_instant = Some(Instant::now());
    d.active_game = Some(ActiveGameInfo {
        pid,
        exe_name: exe_name.clone(),
        exe_path,
        manual_override,
        started_at: Utc::now().to_rfc3339(),
        elapsed_secs: 0,
    });
    d.session = Some(SessionAccumulator::start(exe_name.clone()));
    d.trimmed_pids.clear();
    d.last_trim_at = None;

    if d.config.auto_power_plan {
        let _ = governor::activate_high_performance_power_plan(&mut d.snapshot);
    }
    if d.config.auto_qos_dscp && privilege::is_elevated() {
        if network::apply_game_qos(&exe_name, &mut d.snapshot).is_ok() {
            d.network.qos_active = true;
        }
    }
    if d.config.auto_pause_updates && privilege::is_elevated() {
        if network::pause_update_services(&mut d.snapshot).is_ok() {
            d.network.updates_paused = true;
        }
    }
    if d.config.auto_mmcss && privilege::is_elevated() {
        if network::apply_mmcss_tuning(&mut d.snapshot).is_ok() {
            d.network.mmcss_active = true;
        }
    }
    if d.config.wifi_scan_suppression_opt_in && privilege::is_elevated() {
        if network::set_wifi_scan_suppression(true, &mut d.snapshot).is_ok() {
            d.network.wifi_scan_suppressed = true;
        }
    }

    d.last_status_message = Some(format!(
        "Modo Jogo ativo para '{exe_name}'. Monitorando e contendo vilões em background."
    ));
}

pub fn exit_gaming_mode(d: &mut DaemonState) {
    if d.mode == GameModeState::Idle && d.active_game.is_none() {
        return;
    }

    governor::restore_all_processes(&mut d.snapshot);
    governor::restore_power_plan(&mut d.snapshot);
    network::remove_game_qos(&mut d.snapshot);
    network::restore_update_services(&mut d.snapshot);
    network::restore_wifi_scan(&mut d.snapshot);

    d.contained_pids.clear();
    d.trimmed_pids.clear();
    d.network.qos_active = false;
    d.network.updates_paused = false;
    d.network.wifi_scan_suppressed = false;
    d.mode = GameModeState::Idle;
    d.active_game = None;
    d.game_started_instant = None;

    if let Some(acc) = d.session.take() {
        let report = acc.finalize();
        d.snapshot.append_history(report);
    }

    d.last_status_message = Some("Sessão encerrada. Prioridades, energia e rede restauradas.".into());
}

pub fn perform_full_rollback(d: &mut DaemonState) {
    exit_gaming_mode(d);
    network::restore_mmcss_tuning(&mut d.snapshot);
    network::restore_dns(&mut d.snapshot);
    gpu::restore_gpu_preferences(&mut d.snapshot);
    d.network.mmcss_active = false;
    let (_, dns_servers) = network::read_active_dns_servers();
    d.network.active_dns = dns_servers;
    d.snapshot.clear_all();
}

fn run_background_tick(
    d: &mut DaemonState,
    ping_ms: Option<f64>,
    gpu_tel: GpuTelemetry,
    gpu_procs: HashMap<u32, (f32, f64)>,
) {
    d.gpu = gpu_tel;
    d.network.push_probe(ping_ms);
    let net_tel = d.network.telemetry();

    let active_pid = d.active_game.as_ref().and_then(|g| g.pid);
    let fg_pid = game_watcher::get_foreground_pid();
    let self_pid = std::process::id();

    let sample = d.analyzer.sample(
        active_pid,
        fg_pid,
        self_pid,
        &d.config.user_whitelist,
        &d.config.custom_games,
        &d.contained_pids,
        &d.trimmed_pids,
        &gpu_procs,
    );

    d.cpu_total_pct = sample.cpu_total_pct;
    d.ram_used_gb = sample.ram_used_gb;
    d.ram_total_gb = sample.ram_total_gb;
    d.ram_used_pct = sample.ram_used_pct;

    let detected = game_watcher::detect_active_game(
        &sample.raw_processes,
        &d.config.custom_games,
        d.manual_override.as_deref(),
        self_pid,
        &d.config.user_whitelist,
    );

    match (d.mode.clone(), detected) {
        (GameModeState::Idle, Some((pid, exe, path, manual))) => {
            enter_gaming_mode(d, pid, exe, path, manual);
        }
        (GameModeState::Gaming, None) => {
            exit_gaming_mode(d);
        }
        (GameModeState::Gaming, Some((pid, exe, path, manual))) => {
            // Upgrade active_game if a real game opened during Manual Mode or game switched
            if let Some(ref mut g) = d.active_game {
                if g.pid != pid || g.exe_name != exe {
                    g.pid = pid;
                    g.exe_name = exe;
                    g.exe_path = path;
                    g.manual_override = manual;
                }
            }
            // Safety invariant: if the detected game PID was ever contained, restore it immediately
            if let Some(gpid) = pid {
                if let Some(orig) = d.snapshot.state.throttled_processes.get(&gpid).cloned() {
                    let _ = governor::restore_process(gpid, &orig);
                    d.snapshot.remove_process_record(gpid);
                    d.contained_pids.remove(&gpid);
                }
            }
        }
        _ => {}
    }

    if d.mode == GameModeState::Gaming {
        // Automatic containment of high-impact non-protected background processes
        if d.config.auto_contain_enabled {
            let cpu_thresh = d.config.cpu_threshold_pct;
            let impact_thresh = d.config.impact_threshold;
            let bg_mask = d.topology.background_target_mask;
            let cur_game_pid = d.active_game.as_ref().and_then(|g| g.pid);

            for m in &sample.metrics {
                if whitelist::is_protected_process(
                    &m.exe_name,
                    m.exe_path.as_deref(),
                    m.pid,
                    cur_game_pid,
                    fg_pid,
                    self_pid,
                    &d.config.user_whitelist,
                    &d.config.custom_games,
                ) {
                    continue;
                }
                if !d.contained_pids.contains(&m.pid)
                    && (m.cpu_pct >= cpu_thresh || m.impact_score >= impact_thresh)
                {
                    if governor::contain_process(m.pid, &m.exe_name, bg_mask, &mut d.snapshot)
                        .is_ok()
                    {
                        d.contained_pids.insert(m.pid);
                        if let Some(ref mut sess) = d.session {
                            sess.total_contained_actions += 1;
                        }
                    }
                }
            }
        }

        // Smart RAM Trim: only at game start or >= 90s intervals when RAM pressure is high
        if d.config.smart_ram_trim {
            let ram_load = governor::global_ram_load_pct() as f32;
            let cooldown_ok = d
                .last_trim_at
                .map(|t| t.elapsed() >= Duration::from_secs(90))
                .unwrap_or(true);
            let is_initial = d.last_trim_at.is_none();

            if cooldown_ok && (is_initial || ram_load >= d.config.ram_trim_threshold_pct) {
                let cur_game_pid = d.active_game.as_ref().and_then(|g| g.pid);
                for m in &sample.metrics {
                    if m.memory_mb > 150.0
                        && m.cpu_pct < 2.0
                        && !whitelist::is_protected_process(
                            &m.exe_name,
                            m.exe_path.as_deref(),
                            m.pid,
                            cur_game_pid,
                            fg_pid,
                            self_pid,
                            &d.config.user_whitelist,
                            &d.config.custom_games,
                        )
                    {
                        if governor::smart_trim_process_ram(m.pid) {
                            d.trimmed_pids.insert(m.pid);
                        }
                    }
                }
                d.last_trim_at = Some(Instant::now());
            }
        }

        if let Some(ref mut sess) = d.session {
            sess.record_tick(
                d.ram_used_pct,
                net_tel.current_ping_ms,
                net_tel.jitter_ms,
                &sample.metrics,
            );
        }
    }

    d.last_metrics = sample.metrics;
}

pub fn open_or_focus_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    } else {
        let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
            .title("GamePulse — Otimizador Gamer")
            .inner_size(1080.0, 720.0)
            .min_inner_size(920.0, 600.0)
            .resizable(true)
            .build();
    }
}

pub fn run_self_test() -> Result<String, String> {
    let topo = topology::detect_cpu_topology();
    let snapshot = SnapshotManager::new_at(SnapshotManager::default_app_dir());
    let mut analyzer = ImpactAnalyzer::new(topo.total_logical);
    std::thread::sleep(Duration::from_millis(350));
    let (gpu_tel, gpu_procs) = gpu::query_gpu_snapshot();
    let sample = analyzer.sample(
        None,
        game_watcher::get_foreground_pid(),
        std::process::id(),
        &AppConfig::default().user_whitelist,
        &[],
        &HashSet::new(),
        &HashSet::new(),
        &gpu_procs,
    );

    let rt = tokio::runtime::Runtime::new().map_err(|e| format!("Tokio init error: {e}"))?;
    let ping_ms = rt.block_on(network::probe_latency_ms("1.1.1.1", 1200));

    let payload = serde_json::json!({
        "status": "ok",
        "is_elevated": privilege::is_elevated(),
        "topology": topo,
        "gpu": gpu_tel,
        "process_count": sample.raw_processes.len(),
        "top_process": sample.metrics.first().map(|m| &m.exe_name),
        "cpu_total_pct": sample.cpu_total_pct,
        "ram_used_pct": sample.ram_used_pct,
        "ping_ms": ping_ms,
        "snapshot_path": snapshot.snapshot_path().to_string_lossy(),
    });
    serde_json::to_string_pretty(&payload).map_err(|e| format!("JSON serialize error: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    let daemon = Arc::new(Mutex::new(DaemonState::new()));
    let daemon_loop = Arc::clone(&daemon);

    let app = tauri::Builder::default()
        .manage(AppState {
            daemon: Arc::clone(&daemon),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard_snapshot,
            commands::toggle_manual_game_mode,
            commands::contain_process_now,
            commands::restore_process_now,
            commands::update_whitelist,
            commands::add_custom_game,
            commands::remove_custom_game,
            commands::update_config,
            commands::run_dns_benchmark,
            commands::apply_dns,
            commands::reset_dns,
            commands::set_network_feature,
            commands::get_session_history,
            commands::clear_session_history,
            commands::trigger_full_rollback,
            commands::set_gpu_preference,
            commands::elevate_to_admin,
        ])
        .setup(move |app| {
            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.close();
                }
            }

            let open_item = MenuItem::with_id(app, "open", "Abrir Painel GamePulse", true, None::<&str>)?;
            let toggle_item =
                MenuItem::with_id(app, "toggle_game", "Alternar Modo Jogo Manual", true, None::<&str>)?;
            let rollback_item = MenuItem::with_id(
                app,
                "rollback",
                "Restaurar Padrões do Windows (Rollback)",
                true,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Sair (Restaurar e Fechar)", true, None::<&str>)?;

            let tray_menu = Menu::with_items(
                app,
                &[&open_item, &toggle_item, &rollback_item, &quit_item],
            )?;

            let icon_bytes = include_bytes!("../icons/32x32.png");
            let tray_icon = tauri::image::Image::from_bytes(icon_bytes)?;

            let tray_daemon = Arc::clone(&daemon);
            TrayIconBuilder::with_id("gamepulse-tray")
                .icon(tray_icon)
                .tooltip("GamePulse — Otimizador Gamer")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        open_or_focus_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(move |app_handle, event| match event.id().as_ref() {
                    "open" => open_or_focus_main_window(app_handle),
                    "toggle_game" => {
                        if let Ok(mut guard) = tray_daemon.lock() {
                            if guard.mode == GameModeState::Gaming {
                                guard.manual_override = None;
                                exit_gaming_mode(&mut guard);
                            } else {
                                guard.manual_override = Some("Modo Jogo Manual".into());
                                enter_gaming_mode(
                                    &mut guard,
                                    None,
                                    "Modo Jogo Manual".into(),
                                    None,
                                    true,
                                );
                            }
                        }
                    }
                    "rollback" => {
                        if let Ok(mut guard) = tray_daemon.lock() {
                            guard.manual_override = None;
                            perform_full_rollback(&mut guard);
                        }
                    }
                    "quit" => {
                        if let Ok(mut guard) = tray_daemon.lock() {
                            guard.manual_override = None;
                            perform_full_rollback(&mut guard);
                        }
                        SHOULD_EXIT.store(true, Ordering::SeqCst);
                        app_handle.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Background monitoring loop (never holds MutexGuard across .await)
            tauri::async_runtime::spawn(async move {
                loop {
                    let ping_ms = network::probe_latency_ms("1.1.1.1", 1000).await;
                    let (gpu_tel, gpu_procs) = tokio::task::spawn_blocking(gpu::query_gpu_snapshot)
                        .await
                        .unwrap_or_else(|_| (GpuTelemetry::default(), HashMap::new()));
                    let sleep_ms = {
                        if let Ok(mut guard) = daemon_loop.lock() {
                            run_background_tick(&mut guard, ping_ms, gpu_tel, gpu_procs);
                            if guard.mode == GameModeState::Gaming {
                                2500
                            } else {
                                4500
                            }
                        } else {
                            4000
                        }
                    };
                    tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Erro ao construir aplicação Tauri GamePulse");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if !SHOULD_EXIT.load(Ordering::SeqCst) && code.is_none() {
                // Keep background Rust motor alive in System Tray when WebView2 window closes
                api.prevent_exit();
            }
        }
    });
}
