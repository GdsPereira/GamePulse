const CRITICAL_WINDOWS_EXES: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "winlogon.exe",
    "dwm.exe",
    "explorer.exe",
    "audiodg.exe",
    "fontdrvhost.exe",
    "sihost.exe",
    "taskhostw.exe",
    "ctfmon.exe",
    "conhost.exe",
    "dllhost.exe",
    "spoolsv.exe",
    "wudfhost.exe",
    "dashost.exe",
    "msmpeng.exe",
    "nissrv.exe",
    "securityhealthservice.exe",
    "runtimebroker.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "gamepulse.exe",
];

const ANTICHEAT_EXES: &[&str] = &[
    "vgk.exe",
    "vgc.exe",
    "vgtray.exe",
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    "beservice.exe",
    "bedaisy.exe",
    "ace-base.exe",
    "ricochet.exe",
    "faceitclient.exe",
    "faceitservice.exe",
    "eac_launcher.exe",
];

const DRIVER_EXES: &[&str] = &[
    "nvcontainer.exe",
    "nvdisplay.container.exe",
    "nvidia share.exe",
    "nvidia web helper.exe",
    "amdrsserv.exe",
    "radeonsoftware.exe",
    "igfxem.exe",
    "rtkauduservice64.exe",
];

/// Returns true if a process is sacred (OS, Anti-Cheat, Driver, Self, Active Game, or User Whitelisted)
/// and MUST NEVER be modified or trimmed by GamePulse.
pub fn is_protected_process(
    exe_name: &str,
    exe_path: Option<&str>,
    pid: u32,
    active_game_pid: Option<u32>,
    self_pid: u32,
    user_whitelist: &[String],
) -> bool {
    if pid <= 4 || pid == self_pid {
        return true;
    }
    if let Some(gpid) = active_game_pid {
        if pid == gpid {
            return true;
        }
    }

    let lower = exe_name.trim().to_ascii_lowercase();
    if CRITICAL_WINDOWS_EXES.contains(&lower.as_str())
        || ANTICHEAT_EXES.contains(&lower.as_str())
        || DRIVER_EXES.contains(&lower.as_str())
    {
        return true;
    }

    if let Some(path) = exe_path {
        let p = path.to_ascii_lowercase();
        if p.contains(r"\riot vanguard\") || p.contains(r"\easyanticheat") || p.contains(r"\battleye\") {
            return true;
        }
    }

    user_whitelist
        .iter()
        .any(|w| w.trim().eq_ignore_ascii_case(&lower))
}

#[cfg(test)]
mod tests {
    use super::is_protected_process;

    #[test]
    fn protects_critical_os_anticheat_self_and_game() {
        let wl = vec!["discord.exe".to_string()];
        assert!(is_protected_process("csrss.exe", None, 500, Some(999), 100, &wl));
        assert!(is_protected_process("vgc.exe", None, 600, Some(999), 100, &wl));
        assert!(is_protected_process("EasyAntiCheat_EOS.exe", None, 601, Some(999), 100, &wl));
        assert!(is_protected_process("Discord.exe", None, 700, Some(999), 100, &wl));
        assert!(is_protected_process("cs2.exe", None, 999, Some(999), 100, &wl));
        assert!(is_protected_process("anything.exe", None, 100, Some(999), 100, &wl));
    }

    #[test]
    fn allows_containment_of_background_bloat() {
        let wl = vec!["discord.exe".to_string(), "steam.exe".to_string()];
        assert!(!is_protected_process("chrome.exe", None, 1234, Some(999), 100, &wl));
        assert!(!is_protected_process("steamwebhelper.exe", None, 1235, Some(999), 100, &wl));
    }
}
