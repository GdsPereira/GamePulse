use crate::engine::whitelist::is_protected_process;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

#[derive(Debug, Clone)]
pub struct RawProcInfo {
    pub pid: u32,
    pub exe_name: String,
    pub exe_path: Option<String>,
}

const KNOWN_GAME_PATHS: &[&str] = &[
    r"\steamapps\common\",
    r"\epic games\",
    r"\riot games\",
    r"\battle.net\",
    r"\xboxgames\",
    r"\ea games\",
    r"\ubisoft game launcher\games\",
    r"\gog galaxy\games\",
];

const EXCLUDED_LAUNCHER_HELPERS: &[&str] = &[
    "steam.exe",
    "steamwebhelper.exe",
    "steamservice.exe",
    "gameoverlayui.exe",
    "epicgameslauncher.exe",
    "epicwebhelper.exe",
    "riotclientservices.exe",
    "riotclientux.exe",
    "riotclientuxrender.exe",
    "riotclientcrashhandler.exe",
    "battle.net.exe",
    "agent.exe",
    "ubisoftconnect.exe",
    "upc.exe",
    "eadesktop.exe",
    "eabackgroundservice.exe",
    "crashhandler.exe",
    "crashhandler64.exe",
    "unitycrashhandler64.exe",
    "unrealcefsubp.exe",
    "cefsharp.browsersubprocess.exe",
];

const EXCLUDED_BROWSERS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "opera_gx.exe",
    "vivaldi.exe",
    "arc.exe",
];

fn is_excluded_helper_or_browser(exe_name: &str) -> bool {
    let lower = exe_name.trim().to_ascii_lowercase();
    EXCLUDED_LAUNCHER_HELPERS.contains(&lower.as_str())
        || EXCLUDED_BROWSERS.contains(&lower.as_str())
}

fn foreground_pid() -> Option<u32> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid > 4 {
            Some(pid)
        } else {
            None
        }
    }
}

fn is_d3d_fullscreen_active() -> bool {
    unsafe {
        matches!(
            SHQueryUserNotificationState(),
            Ok(state) if state == QUNS_RUNNING_D3D_FULL_SCREEN
        )
    }
}

/// Detects an active game without ever touching or injecting into its process.
/// Returns `(pid, exe_name, exe_path, manual_override)`.
pub fn detect_active_game(
    processes: &[RawProcInfo],
    custom_games: &[String],
    manual_override: Option<&str>,
    self_pid: u32,
    user_whitelist: &[String],
) -> Option<(Option<u32>, String, Option<String>, bool)> {
    // 1. Manual override from UI/Tray
    if let Some(name) = manual_override {
        let label = if name.trim().is_empty() {
            "Modo Jogo Manual".to_string()
        } else {
            name.trim().to_string()
        };
        return Some((None, label, None, true));
    }

    // 2. Custom user-configured game executables
    for proc_info in processes {
        if proc_info.pid <= 4 || proc_info.pid == self_pid {
            continue;
        }
        if custom_games
            .iter()
            .any(|g| g.trim().eq_ignore_ascii_case(&proc_info.exe_name))
        {
            return Some((
                Some(proc_info.pid),
                proc_info.exe_name.clone(),
                proc_info.exe_path.clone(),
                false,
            ));
        }
    }

    // 3. Known game library install paths (excluding launcher/crash helpers)
    for proc_info in processes {
        if proc_info.pid <= 4 || proc_info.pid == self_pid {
            continue;
        }
        if is_excluded_helper_or_browser(&proc_info.exe_name) {
            continue;
        }
        if is_protected_process(
            &proc_info.exe_name,
            proc_info.exe_path.as_deref(),
            proc_info.pid,
            None,
            self_pid,
            user_whitelist,
        ) {
            continue;
        }
        if let Some(path) = &proc_info.exe_path {
            let lower_path = path.to_ascii_lowercase();
            if KNOWN_GAME_PATHS.iter().any(|p| lower_path.contains(p)) {
                return Some((
                    Some(proc_info.pid),
                    proc_info.exe_name.clone(),
                    proc_info.exe_path.clone(),
                    false,
                ));
            }
        }
    }

    // 4. Fullscreen Direct3D foreground window fallback
    if is_d3d_fullscreen_active() {
        if let Some(fg_pid) = foreground_pid() {
            if let Some(proc_info) = processes.iter().find(|p| p.pid == fg_pid) {
                if !is_excluded_helper_or_browser(&proc_info.exe_name)
                    && !is_protected_process(
                        &proc_info.exe_name,
                        proc_info.exe_path.as_deref(),
                        proc_info.pid,
                        None,
                        self_pid,
                        user_whitelist,
                    )
                {
                    return Some((
                        Some(proc_info.pid),
                        proc_info.exe_name.clone(),
                        proc_info.exe_path.clone(),
                        false,
                    ));
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::{detect_active_game, RawProcInfo};

    #[test]
    fn detects_steam_game_while_ignoring_launcher_helpers() {
        let procs = vec![
            RawProcInfo {
                pid: 1001,
                exe_name: "steamwebhelper.exe".into(),
                exe_path: Some(r"C:\Program Files (x86)\Steam\bin\cef\steamwebhelper.exe".into()),
            },
            RawProcInfo {
                pid: 1002,
                exe_name: "UnityCrashHandler64.exe".into(),
                exe_path: Some(r"C:\Program Files (x86)\Steam\steamapps\common\MyGame\UnityCrashHandler64.exe".into()),
            },
            RawProcInfo {
                pid: 1003,
                exe_name: "cs2.exe".into(),
                exe_path: Some(r"C:\Program Files (x86)\Steam\steamapps\common\Counter-Strike Global Offensive\game\bin\win64\cs2.exe".into()),
            },
        ];
        let detected = detect_active_game(&procs, &[], None, 9999, &["steam.exe".into()]).unwrap();
        assert_eq!(detected.0, Some(1003));
        assert_eq!(detected.1, "cs2.exe");
        assert!(!detected.3);
    }

    #[test]
    fn respects_manual_override_and_custom_games() {
        let procs = vec![RawProcInfo {
            pid: 555,
            exe_name: "javaw.exe".into(),
            exe_path: Some(r"C:\Java\bin\javaw.exe".into()),
        }];
        let custom = detect_active_game(&procs, &["javaw.exe".into()], None, 1, &[]).unwrap();
        assert_eq!(custom.0, Some(555));

        let manual = detect_active_game(&procs, &[], Some("Valorant"), 1, &[]).unwrap();
        assert_eq!(manual.1, "Valorant");
        assert!(manual.3);
    }
}
