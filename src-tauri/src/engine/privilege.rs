use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

struct SafeHandle(HANDLE);
impl Drop for SafeHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

struct SafeHKey(HKEY);
impl Drop for SafeHKey {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let _guard = SafeHandle(token);
        let mut elevation = TOKEN_ELEVATION::default();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        ok && elevation.TokenIsElevated != 0
    }
}

pub fn relaunch_as_admin() -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| format!("Falha ao localizar executável: {e}"))?;
    let exe_wide = to_wide_null(&exe_path.to_string_lossy());
    unsafe {
        let res = ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(exe_wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
        // ShellExecuteW returns an HINSTANCE > 32 on success
        if (res.0 as isize) <= 32 {
            return Err(format!("Elevação cancelada ou recusada (código {}).", res.0 as isize));
        }
    }
    Ok(())
}

pub fn is_run_at_startup_enabled() -> bool {
    let subkey = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = w!("GamePulse");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let _guard = SafeHKey(hkey);
        let mut data_len = 0u32;
        RegQueryValueExW(hkey, value_name, None, None, None, Some(&mut data_len)).is_ok()
    }
}

pub fn set_run_at_startup(enable: bool) -> Result<(), String> {
    let subkey = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value_name = w!("GamePulse");
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, subkey, 0, KEY_WRITE, &mut hkey)
            .ok()
            .map_err(|e| format!("Falha ao abrir registro Run: {e}"))?;
        let _guard = SafeHKey(hkey);
        if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Falha ao obter caminho do executável: {e}"))?;
            let cmd = format!("\"{}\" --minimized", exe.to_string_lossy());
            let wide = to_wide_null(&cmd);
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, value_name, 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("Falha ao gravar inicialização automática: {e}"))?;
        } else {
            let _ = RegDeleteValueW(hkey, value_name);
        }
    }
    Ok(())
}
