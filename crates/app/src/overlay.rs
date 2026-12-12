//! The click-through, always-on-top overlay window (Win32 layered window).
//!
//! The window covers a whole monitor, is created with
//! `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`
//! and is painted with `UpdateLayeredWindow` using a premultiplied 32-bit bitmap.

use crosshair_z_core::Image;
use std::ffi::c_void;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors, GetDC,
    GetMonitorInfoW, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, HMONITOR,
    MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, PeekMessageW, RegisterClassW, SetWindowPos,
    ShowWindow, TranslateMessage, UpdateLayeredWindow, HWND_TOPMOST, MSG, PM_REMOVE,
    SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorInfo {
    /// Device name such as `\\.\DISPLAY1`.
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
    /// 1.0 at 96 dpi.
    pub dpi_scale_x100: u32,
}

impl MonitorInfo {
    pub fn dpi_scale(&self) -> f32 {
        self.dpi_scale_x100 as f32 / 100.0
    }

    pub fn label(&self) -> String {
        format!(
            "{}{} ({}x{} @ {}%)",
            self.name.trim_start_matches(r"\\.\"),
            if self.primary { " – primary" } else { "" },
            self.width,
            self.height,
            self.dpi_scale_x100
        )
    }
}

/// All attached monitors, in physical pixels (the process is per-monitor DPI aware).
pub fn monitors() -> Vec<MonitorInfo> {
    unsafe extern "system" fn cb(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let list = &mut *(data.0 as *mut Vec<MonitorInfo>);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(m, &mut info as *mut _ as *mut MONITORINFO).as_bool() {
            let r = info.monitorInfo.rcMonitor;
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let len = info
                .szDevice
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.szDevice.len());
            list.push(MonitorInfo {
                name: String::from_utf16_lossy(&info.szDevice[..len]),
                x: r.left,
                y: r.top,
                width: r.right - r.left,
                height: r.bottom - r.top,
                primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                dpi_scale_x100: dx.max(48) * 100 / 96,
            });
        }
        BOOL(1)
    }
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut list as *mut _ as isize));
    }
    list.sort_by_key(|m| !m.primary);
    list
}

const MONITORINFOF_PRIMARY: u32 = 1;

/// Everything the overlay needs to draw one frame.
#[derive(Clone)]
pub struct OverlayState {
    pub visible: bool,
    pub monitor: MonitorInfo,
    /// Rendered crosshair (premultiplied RGBA), drawn centred on the monitor.
    pub image: Arc<Image>,
    /// Pixel offset from the monitor centre.
    pub offset: (i32, i32),
    /// Overall opacity 0..=255.
    pub alpha: u8,
}

pub struct Overlay {
    tx: Sender<OverlayState>,
}

impl Overlay {
    pub fn spawn() -> Overlay {
        let (tx, rx) = mpsc::channel::<OverlayState>();
        std::thread::Builder::new()
            .name("overlay".into())
            .spawn(move || run(rx))
            .expect("spawn overlay thread");
        Overlay { tx }
    }

    pub fn update(&self, state: OverlayState) {
        let _ = self.tx.send(state);
    }
}

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    w: i32,
    h: i32,
}

impl Surface {
    fn new(w: i32, h: i32) -> Option<Surface> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            if bits.is_null() {
                let _ = DeleteObject(HGDIOBJ(bmp.0));
                let _ = DeleteDC(dc);
                return None;
            }
            SelectObject(dc, HGDIOBJ(bmp.0));
            Some(Surface {
                dc,
                bmp,
                bits: bits as *mut u8,
                w,
                h,
            })
        }
    }

    fn pixels(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(self.bmp.0));
            let _ = DeleteDC(self.dc);
        }
    }
}

fn create_window() -> Option<HWND> {
    unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).ok()?;
        let class = w!("CrosshairZOverlay");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Crosshair Z overlay"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .ok()
    }
}

fn run(rx: mpsc::Receiver<OverlayState>) {
    let Some(hwnd) = create_window() else {
        eprintln!("could not create overlay window");
        return;
    };
    let mut surface: Option<Surface> = None;
    let mut shown = false;
    let mut last_topmost = Instant::now();
    let mut current: Option<OverlayState> = None;

    loop {
        // Pump window messages (the window gets few, but Windows expects it).
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        let mut next = None;
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(s) => {
                next = Some(s);
                // coalesce a burst of updates (e.g. dragging a slider)
                while let Ok(s) = rx.try_recv() {
                    next = Some(s);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }

        if let Some(s) = next {
            apply(hwnd, &s, &mut surface, &mut shown);
            current = Some(s);
        }

        // Games and other topmost windows can steal the top spot; take it back.
        if shown && last_topmost.elapsed() >= Duration::from_secs(1) {
            last_topmost = Instant::now();
            unsafe {
                let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, topmost_flags());
            }
        }
        let _ = &current;
    }
}

fn topmost_flags() -> windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS {
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOMOVE, SWP_NOSIZE};
    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE
}

fn apply(hwnd: HWND, s: &OverlayState, surface: &mut Option<Surface>, shown: &mut bool) {
    unsafe {
        if !s.visible {
            if *shown {
                let _ = ShowWindow(hwnd, SW_HIDE);
                *shown = false;
            }
            return;
        }
        let m = &s.monitor;
        let (mw, mh) = (m.width.max(1), m.height.max(1));
        if surface.as_ref().map(|f| (f.w, f.h)) != Some((mw, mh)) {
            *surface = Surface::new(mw, mh);
        }
        let Some(surf) = surface.as_mut() else {
            return;
        };

        // Draw: clear, then copy the crosshair (premultiplied BGRA) to the centre + offset.
        let img = &s.image;
        let bgra = img.to_bgra_premultiplied();
        let pixels = surf.pixels();
        pixels.fill(0);
        let left = mw / 2 - img.width as i32 / 2 + s.offset.0;
        let top = mh / 2 - img.height as i32 / 2 + s.offset.1;
        for row in 0..img.height as i32 {
            let y = top + row;
            if y < 0 || y >= mh {
                continue;
            }
            let x0 = left.max(0);
            let x1 = (left + img.width as i32).min(mw);
            if x0 >= x1 {
                continue;
            }
            let src = ((row * img.width as i32 + (x0 - left)) * 4) as usize;
            let dst = ((y * mw + x0) * 4) as usize;
            let n = ((x1 - x0) * 4) as usize;
            pixels[dst..dst + n].copy_from_slice(&bgra[src..src + n]);
        }

        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), m.x, m.y, mw, mh, SWP_NOACTIVATE);
        let screen = GetDC(None);
        let pos = POINT { x: m.x, y: m.y };
        let size = SIZE { cx: mw, cy: mh };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: s.alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            Some(screen),
            Some(&pos),
            Some(&size),
            Some(surf.dc),
            Some(&src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        ReleaseDC(None, screen);
        if !*shown {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            *shown = true;
        }
    }
}
