//! Help page.

use super::theme;
use crate::config::{data_dir, Action};
use crate::hotkeys::pretty;
use crate::state::AppState;
use eframe::egui;

pub fn show(ui: &mut egui::Ui, st: &mut AppState) {
    theme::heading(ui, "Help");

    theme::section(ui, "Getting started");
    theme::card_frame().show(ui, |ui| {
        ui.label("1. Pick a crosshair on the Crosshairs page, or build your own in the Designer.");
        ui.label(
            "2. Use the ON/OFF button at the top (or your toggle hotkey) to show the overlay.",
        );
        ui.label("3. Fine-tune size and position on the Settings page, or nudge with hotkeys.");
        ui.label("4. Share a crosshair with the Share button; friends paste the code with Import.");
    });

    theme::section(ui, "Works with windowed and borderless games only");
    theme::card_frame().show(ui, |ui| {
        ui.label(
            "The overlay is a normal always-on-top, click-through window. It shows over games running \
             in windowed or borderless-windowed mode. Games in exclusive fullscreen take over the \
             display, so the overlay cannot be drawn over them. Switch the game to borderless.",
        );
    });

    theme::section(ui, "Hotkeys");
    theme::card_frame().show(ui, |ui| {
        egui::Grid::new("help-keys").num_columns(2).show(ui, |ui| {
            for a in Action::ALL {
                ui.label(a.label());
                ui.monospace(pretty(st.store.keybinds.get(a)));
                ui.end_row();
            }
        });
    });

    theme::section(ui, "Your data");
    theme::card_frame().show(ui, |ui| {
        let dir = data_dir();
        ui.label(format!("Settings are stored in {}", dir.display()));
        if ui.button("Open folder").clicked() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::process::Command::new("explorer").arg(&dir).spawn();
        }
    });

    theme::section(ui, "About");
    theme::card_frame().show(ui, |ui| {
        ui.label(format!(
            "Crosshair Z {} - open source, MIT licensed.",
            env!("CARGO_PKG_VERSION")
        ));
        ui.hyperlink_to(
            "github.com/blancatogu/Crosshair-Z",
            "https://github.com/blancatogu/Crosshair-Z",
        );
        theme::muted(ui, "Not affiliated with Crosshair X or CenterPoint Gaming.");
    });
}
