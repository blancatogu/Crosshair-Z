//! Small Windows integrations: game-window detection, launch on startup, main-window control.

use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId,
    SetForegroundWindow, ShowWindow, SW_HIDE, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "CrosshairZ";

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn set_main_hwnd(h: isize) {
    MAIN_HWND.store(h, Ordering::Relaxed);
}

fn main_hwnd() -> Option<HWND> {
    match MAIN_HWND.load(Ordering::Relaxed) {
        0 => None,
        h => Some(HWND(h as *mut _)),
    }
}

/// Hide the main window completely (it lives in the tray).
pub fn hide_main_window() {
    if let Some(h) = main_hwnd() {
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}

pub fn minimize_main_window() {
    if let Some(h) = main_hwnd() {
        unsafe {
            let _ = ShowWindow(h, SW_MINIMIZE);
        }
    }
}

pub fn show_main_window() {
    if let Some(h) = main_hwnd() {
        unsafe {
            let _ = ShowWindow(h, SW_SHOW);
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
        }
    }
}

fn process_exe_name(hwnd: HWND) -> Option<(u32, String)> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(proc, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                .is_ok();
        let _ = CloseHandle(proc);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let name = path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        Some((pid, name))
    }
}

/// Is the focused window a game? True when it is not us or the shell and either its
/// executable is in `extra_exes` (comma separated) or it covers its whole monitor
/// (fullscreen or borderless-fullscreen).
pub fn foreground_is_game(extra_exes: &str) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return false;
        }
        let Some((pid, exe)) = process_exe_name(fg) else {
            return false;
        };
        if pid == GetCurrentProcessId() {
            return false;
        }
        let listed = extra_exes
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .any(|s| s == exe);
        if listed {
            return true;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(fg, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) || exe == "explorer.exe"
        {
            return false;
        }
        let mut wr = RECT::default();
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(fg, &mut wr).is_err() || !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        wr.left <= m.left && wr.top <= m.top && wr.right >= m.right && wr.bottom >= m.bottom
    }
}

/// Add or remove the per-user autostart entry.
pub fn set_launch_on_startup(enable: bool) -> Result<(), String> {
    let mut cmd = std::process::Command::new("reg");
    cmd.creation_flags(CREATE_NO_WINDOW);
    if enable {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let value = format!("\"{}\" --minimized", exe.display());
        cmd.args([
            "add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &value, "/f",
        ]);
    } else {
        cmd.args(["delete", RUN_KEY, "/v", RUN_VALUE, "/f"]);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    // deleting a value that is not there is fine
    if out.status.success() || !enable {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Make the native title bar dark (and tint it to match the UI) on Windows 10/11.
pub fn apply_dark_title_bar() {
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
    let Some(h) = main_hwnd() else {
        return;
    };
    // (attribute id, value): immersive dark mode, border, caption and text colours (0x00BBGGRR).
    for (attr, value) in [
        (20i32, 1u32),
        (34, 0x0039_312E),
        (35, 0x001E_1A19),
        (36, 0x00FF_FFFF),
    ] {
        unsafe {
            let _ = DwmSetWindowAttribute(
                h,
                DWMWINDOWATTRIBUTE(attr),
                &value as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}
