//! Background thread: handles hotkeys, tray menu clicks and game-window polling, so the
//! overlay keeps responding while the main window is hidden.

use crate::config::Action;
use crate::state::AppState;
use crate::system;
use eframe::egui;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub enum Msg {
    Hotkey(u32),
    ShowWindow,
    ToggleOverlay,
    Quit,
}

pub fn spawn(state: Arc<Mutex<AppState>>, ctx: egui::Context) -> Sender<Msg> {
    let (tx, rx) = mpsc::channel::<Msg>();
    std::thread::Builder::new()
        .name("worker".into())
        .spawn(move || loop {
            let msg = rx.recv_timeout(Duration::from_millis(400));
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            match msg {
                Ok(Msg::Hotkey(id)) => {
                    if let Some(action) = st.hotkey_ids.get(&id).copied() {
                        st.apply_action(action);
                    }
                }
                Ok(Msg::ToggleOverlay) => st.apply_action(Action::ToggleOverlay),
                Ok(Msg::ShowWindow) => system::show_main_window(),
                Ok(Msg::Quit) => {
                    st.sync();
                    std::process::exit(0);
                }
                Err(RecvTimeoutError::Timeout) => {
                    if st.store.settings.game_only {
                        let focused = system::foreground_is_game(&st.store.settings.game_exes);
                        if focused != st.game_focused {
                            st.game_focused = focused;
                            st.sync();
                        }
                    } else if st.game_focused {
                        st.game_focused = false;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
            drop(st);
            ctx.request_repaint();
        })
        .expect("spawn worker thread");
    tx
}
