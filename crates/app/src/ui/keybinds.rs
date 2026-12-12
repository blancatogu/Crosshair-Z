//! Keybinds page: rebind the global hotkeys.

use super::theme;
use super::UiState;
use crate::config::Action;
use crate::hotkeys::{code_name, pretty};
use crate::state::AppState;
use eframe::egui::{self, Event, RichText};

#[derive(Default)]
pub struct PageState {
    capturing: Option<Action>,
    pub errors: Vec<(Action, String)>,
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Keybinds");
    theme::muted(
        ui,
        "Global hotkeys work in any app, including while this window is hidden in the tray.",
    );
    ui.add_space(6.0);

    if let Some(action) = u.keybinds.capturing {
        if let Some(bind) = read_pressed_key(ui) {
            match bind {
                Pressed::Cancel => {}
                Pressed::Bind(b) => {
                    st.store.keybinds.set(action, b);
                    u.rebind_hotkeys = true;
                }
            }
            u.keybinds.capturing = None;
        }
    }

    for action in Action::ALL {
        let capturing = u.keybinds.capturing == Some(action);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [200.0, 24.0],
                    egui::Label::new(RichText::new(action.label()).strong()),
                );
                let bind = st.store.keybinds.get(action).to_string();
                let text = if capturing {
                    RichText::new("Press a key combination... (Esc cancels)").color(theme::ACCENT)
                } else {
                    RichText::new(pretty(&bind)).monospace()
                };
                ui.label(text);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Reset").clicked() {
                        st.store.keybinds.set(
                            action,
                            crate::config::Keybinds::default().get(action).to_string(),
                        );
                        u.rebind_hotkeys = true;
                    }
                    if ui.small_button("Clear").clicked() {
                        st.store.keybinds.set(action, String::new());
                        u.rebind_hotkeys = true;
                    }
                    if ui
                        .small_button(if capturing { "Cancel" } else { "Set" })
                        .clicked()
                    {
                        u.keybinds.capturing = if capturing { None } else { Some(action) };
                    }
                });
            });
            if let Some((_, msg)) = u.keybinds.errors.iter().find(|(a, _)| *a == action) {
                ui.label(RichText::new(msg).color(egui::Color32::from_rgb(255, 120, 100)));
            }
        });
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Nudge step");
        ui.add(
            egui::DragValue::new(&mut st.store.settings.nudge_step)
                .range(1..=50)
                .suffix(" px"),
        );
        if ui.button("Reset all keybinds").clicked() {
            st.store.keybinds = Default::default();
            u.rebind_hotkeys = true;
        }
    });
}

enum Pressed {
    Cancel,
    Bind(String),
}

/// Look for the next non-modifier key press this frame.
fn read_pressed_key(ui: &egui::Ui) -> Option<Pressed> {
    ui.input(|i| {
        for ev in &i.events {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = ev
            {
                if *key == egui::Key::Escape {
                    return Some(Pressed::Cancel);
                }
                let Some(code) = code_name(*key) else {
                    continue;
                };
                let is_fkey =
                    code.starts_with('F') && code[1..].chars().all(|c| c.is_ascii_digit());
                if !(modifiers.ctrl
                    || modifiers.alt
                    || modifiers.shift
                    || modifiers.command
                    || is_fkey)
                {
                    continue; // a bare letter would steal normal typing everywhere
                }
                let mut parts = Vec::new();
                if modifiers.ctrl || modifiers.command {
                    parts.push("ctrl");
                }
                if modifiers.shift {
                    parts.push("shift");
                }
                if modifiers.alt {
                    parts.push("alt");
                }
                parts.push(&code);
                return Some(Pressed::Bind(parts.join("+")));
            }
        }
        None
    })
}
