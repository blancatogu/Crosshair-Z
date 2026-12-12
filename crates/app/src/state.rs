//! Shared application state. Both the UI and the background worker (hotkeys, tray,
//! game detection) mutate it under a mutex, so everything keeps working while the
//! window is hidden in the tray.

use crate::config::{Action, Store};
use crate::overlay::{MonitorInfo, Overlay, OverlayState};
use crosshair_z_core::{presets, render, Crosshair};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct AppState {
    pub store: Store,
    pub monitors: Vec<MonitorInfo>,
    pub game_focused: bool,
    /// Registered global hotkey id -> action.
    pub hotkey_ids: HashMap<u32, Action>,
    pub status: Option<(String, Instant)>,
    overlay: Overlay,
    last_overlay_key: String,
    last_saved: Store,
    dir: PathBuf,
}

impl AppState {
    pub fn new(dir: PathBuf) -> AppState {
        let store = Store::load_from(&dir);
        AppState {
            last_saved: store.clone(),
            store,
            monitors: crate::overlay::monitors(),
            game_focused: false,
            hotkey_ids: HashMap::new(),
            status: None,
            overlay: Overlay::spawn(),
            last_overlay_key: String::new(),
            dir,
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), Instant::now()));
    }

    pub fn current_status(&self) -> Option<&str> {
        self.status
            .as_ref()
            .filter(|(_, t)| t.elapsed() < Duration::from_secs(4))
            .map(|(m, _)| m.as_str())
    }

    pub fn refresh_monitors(&mut self) {
        self.monitors = crate::overlay::monitors();
    }

    pub fn selected_monitor(&self) -> MonitorInfo {
        self.store
            .settings
            .monitor
            .as_ref()
            .and_then(|n| self.monitors.iter().find(|m| &m.name == n))
            .or_else(|| self.monitors.first())
            .cloned()
            .unwrap_or(MonitorInfo {
                name: "primary".into(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                primary: true,
                dpi_scale_x100: 100,
            })
    }

    pub fn overlay_visible(&self) -> bool {
        let s = &self.store.settings;
        s.overlay_enabled && (!s.game_only || self.game_focused)
    }

    /// Saved crosshairs followed by bookmarked presets: what next/previous cycles through.
    pub fn saved_list(&self) -> Vec<Crosshair> {
        let mut out = self.store.saved.crosshairs.clone();
        for p in presets() {
            if self.store.saved.bookmarks.iter().any(|b| b == p.id) {
                out.push(p.crosshair);
            }
        }
        out
    }

    pub fn apply_action(&mut self, action: Action) {
        let step = self.store.settings.nudge_step;
        match action {
            Action::ToggleOverlay => {
                let s = &mut self.store.settings;
                s.overlay_enabled = !s.overlay_enabled;
                let msg = if s.overlay_enabled {
                    "Overlay on"
                } else {
                    "Overlay off"
                };
                self.set_status(msg);
            }
            Action::NextCrosshair | Action::PrevCrosshair => {
                let list = self.saved_list();
                if list.is_empty() {
                    self.set_status("No saved crosshairs to cycle through");
                } else {
                    let cur = list
                        .iter()
                        .position(|c| *c == self.store.profile().crosshair);
                    let n = list.len();
                    let next = match (cur, action) {
                        (Some(i), Action::NextCrosshair) => (i + 1) % n,
                        (Some(i), _) => (i + n - 1) % n,
                        (None, Action::NextCrosshair) => 0,
                        (None, _) => n - 1,
                    };
                    let c = list[next].clone();
                    self.set_status(format!("Crosshair: {}", c.name));
                    self.store.profile_mut().crosshair = c;
                }
            }
            Action::NudgeUp => self.store.profile_mut().pos_y -= step,
            Action::NudgeDown => self.store.profile_mut().pos_y += step,
            Action::NudgeLeft => self.store.profile_mut().pos_x -= step,
            Action::NudgeRight => self.store.profile_mut().pos_x += step,
            Action::ResetPosition => {
                let p = self.store.profile_mut();
                p.pos_x = 0;
                p.pos_y = 0;
            }
        }
        self.store.profile_mut().sanitize();
        self.sync();
    }

    /// Push the current state to the overlay window and to disk if anything changed.
    pub fn sync(&mut self) {
        self.sync_overlay();
        if self.store != self.last_saved {
            match self.store.save_to(&self.dir) {
                Ok(()) => self.last_saved = self.store.clone(),
                Err(e) => eprintln!("could not save settings: {e}"),
            }
        }
    }

    fn sync_overlay(&mut self) {
        let visible = self.overlay_visible();
        let monitor = self.selected_monitor();
        let p = self.store.profile();
        let key = format!(
            "{visible}|{monitor:?}|{}|{}|{}|{}|{}",
            serde_json::to_string(&p.crosshair).unwrap_or_default(),
            p.size,
            p.pos_x,
            p.pos_y,
            p.opacity
        );
        if key == self.last_overlay_key {
            return;
        }
        self.last_overlay_key = key;
        let scale = p.size * monitor.dpi_scale();
        let image = Arc::new(render(&p.crosshair, scale));
        self.overlay.update(OverlayState {
            visible,
            // the offset is in logical px so it scales with DPI like the crosshair does
            offset: (
                (p.pos_x as f32 * monitor.dpi_scale()).round() as i32,
                (p.pos_y as f32 * monitor.dpi_scale()).round() as i32,
            ),
            alpha: (p.opacity * 255.0).round() as u8,
            monitor,
            image,
        });
    }
}
