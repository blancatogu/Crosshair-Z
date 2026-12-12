//! Crosshair Z: an open-source crosshair overlay for Windows.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod hotkeys;
mod overlay;
mod state;
mod system;
mod ui;
mod worker;

use eframe::egui;
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::{Arc, Mutex};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use worker::Msg;

fn main() -> eframe::Result {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg_value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };

    // `--export-logo out.png` writes the logo (used for the README) and exits.
    if let Some(path) = arg_value("--export-logo") {
        let img = crosshair_z_core::logo::render(512);
        if let Err(e) = save_png(&img, &path) {
            eprintln!("could not write {path}: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let state = Arc::new(Mutex::new(state::AppState::new(config::data_dir())));
    let start_hidden = args.iter().any(|a| a == "--minimized")
        || state
            .lock()
            .map(|s| s.store.settings.start_minimized)
            .unwrap_or(false);
    let page = arg_value("--page");

    let logo = crosshair_z_core::logo::render(64);
    let icon = egui::IconData {
        rgba: logo.to_straight_rgba(),
        width: logo.width,
        height: logo.height,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Crosshair Z")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([920.0, 600.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Crosshair Z",
        options,
        Box::new(move |cc| {
            ui::theme::apply(&cc.egui_ctx);
            if let Ok(h) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = h.as_raw() {
                    system::set_main_hwnd(w.hwnd.get());
                    system::apply_dark_title_bar();
                }
            }
            let tx = worker::spawn(state.clone(), cc.egui_ctx.clone());

            // Global hotkeys and the tray icon must be created on this (the UI) thread.
            let hotkeys = hotkeys::Hotkeys::new();
            {
                let tx = tx.clone();
                GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
                    if e.state == HotKeyState::Pressed {
                        let _ = tx.send(Msg::Hotkey(e.id));
                    }
                }));
            }
            let tray = build_tray(tx.clone());

            let mut app = ui::App::new(state.clone(), hotkeys, tray, start_hidden);
            if let Some(p) = page {
                app.show_page(&p);
            }
            Ok(Box::new(app))
        }),
    )
}

fn build_tray(tx: std::sync::mpsc::Sender<Msg>) -> Option<tray_icon::TrayIcon> {
    let menu = Menu::new();
    let show = MenuItem::new("Show Crosshair Z", true, None);
    let toggle = MenuItem::new("Toggle overlay", true, None);
    let quit = MenuItem::new("Quit", true, None);
    menu.append_items(&[&show, &toggle, &PredefinedMenuItem::separator(), &quit])
        .ok()?;
    let (show_id, toggle_id, quit_id) = (show.id().clone(), toggle.id().clone(), quit.id().clone());
    {
        let tx = tx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
            let msg = if e.id == show_id {
                Msg::ShowWindow
            } else if e.id == toggle_id {
                Msg::ToggleOverlay
            } else if e.id == quit_id {
                Msg::Quit
            } else {
                return;
            };
            let _ = tx.send(msg);
        })));
    }
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            let _ = tx.send(Msg::ShowWindow);
        }
    }));
    let logo = crosshair_z_core::logo::render(32);
    let icon = Icon::from_rgba(logo.to_straight_rgba(), logo.width, logo.height).ok()?;
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Crosshair Z")
        .with_icon(icon)
        .build()
        .ok()
}

fn save_png(img: &crosshair_z_core::Image, path: &str) -> Result<(), String> {
    let mut pm = tiny_skia::Pixmap::new(img.width, img.height).ok_or("bad size")?;
    pm.data_mut().copy_from_slice(&img.data);
    pm.save_png(path).map_err(|e| e.to_string())
}
