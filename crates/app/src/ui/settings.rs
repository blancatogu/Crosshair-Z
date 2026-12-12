//! Settings page: size, position, monitor, opacity, startup behaviour, profiles.

use super::theme;
use super::UiState;
use crate::config::Profile;
use crate::state::AppState;
use crate::system;
use eframe::egui;

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Settings");

    theme::section(ui, "Crosshair placement (this profile)");
    theme::card_frame().show(ui, |ui| {
        let p = st.store.profile_mut();

        let mut pct = (p.size * 100.0).round() as i32;
        if stepper(ui, "Size", &mut pct, 5, 25..=600, 100, "%") {
            p.size = pct as f32 / 100.0;
        }
        stepper(ui, "Position X", &mut p.pos_x, 1, -8000..=8000, 0, " px");
        stepper(ui, "Position Y", &mut p.pos_y, 1, -8000..=8000, 0, " px");
        ui.horizontal(|ui| {
            ui.add_sized([90.0, 20.0], egui::Label::new("Opacity"));
            let mut o = (p.opacity * 100.0).round();
            if ui
                .add(egui::Slider::new(&mut o, 5.0..=100.0).suffix("%"))
                .changed()
            {
                p.opacity = o / 100.0;
            }
        });
        if ui.button("Reset size, position and opacity").clicked() {
            p.size = 1.0;
            p.pos_x = 0;
            p.pos_y = 0;
            p.opacity = 1.0;
        }
        theme::muted(
            ui,
            "Position is measured in pixels from the centre of the monitor.",
        );
    });

    theme::section(ui, "Display");
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add_sized([90.0, 20.0], egui::Label::new("Monitor"));
            let current = st.selected_monitor();
            egui::ComboBox::from_id_salt("monitor")
                .selected_text(current.label())
                .width(300.0)
                .show_ui(ui, |ui| {
                    let monitors = st.monitors.clone();
                    for m in monitors {
                        let selected = m.name == current.name;
                        if ui.selectable_label(selected, m.label()).clicked() {
                            st.store.settings.monitor = Some(m.name.clone());
                        }
                    }
                });
            if ui.button("Refresh").clicked() {
                st.refresh_monitors();
            }
        });
        theme::muted(
            ui,
            "The overlay follows the monitor's DPI scale, so the crosshair stays the same physical size.",
        );
    });

    theme::section(ui, "Behaviour");
    theme::card_frame().show(ui, |ui| {
        let s = &mut st.store.settings;
        ui.checkbox(&mut s.start_minimized, "Start minimized");
        if ui
            .checkbox(&mut s.minimize_to_tray, "Minimize to tray when the window is closed")
            .changed()
        {
            u.tray_dirty = true;
        }
        let mut startup = s.launch_on_startup;
        if ui.checkbox(&mut startup, "Launch when Windows starts").changed() {
            match system::set_launch_on_startup(startup) {
                Ok(()) => s.launch_on_startup = startup,
                Err(e) => {
                    st.set_status(format!("Could not change startup entry: {e}"));
                }
            }
        }
        let s = &mut st.store.settings;
        ui.checkbox(&mut s.game_only, "Show only when a game window is focused");
        if s.game_only {
            ui.horizontal(|ui| {
                ui.label("Extra game programs");
                ui.add(
                    egui::TextEdit::singleline(&mut s.game_exes)
                        .hint_text("game.exe, other.exe")
                        .desired_width(260.0),
                );
            });
            theme::muted(
                ui,
                "A focused window counts as a game when it fills a whole monitor, or when its program is listed here.",
            );
        }
    });

    theme::section(ui, "Profiles");
    theme::card_frame().show(ui, |ui| {
        let active = st.store.settings.active_profile;
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut st.store.profiles[active].name);
        });
        ui.horizontal(|ui| {
            if ui.button("New profile").clicked() {
                let name = format!("Profile {}", st.store.profiles.len() + 1);
                st.store.profiles.push(Profile {
                    name,
                    ..Profile::default()
                });
                st.store.settings.active_profile = st.store.profiles.len() - 1;
            }
            if ui.button("Duplicate").clicked() {
                let mut p = st.store.profiles[active].clone();
                p.name = format!("{} copy", p.name);
                st.store.profiles.push(p);
                st.store.settings.active_profile = st.store.profiles.len() - 1;
            }
            let can_delete = st.store.profiles.len() > 1;
            if ui
                .add_enabled(can_delete, egui::Button::new("Delete"))
                .clicked()
            {
                st.store.profiles.remove(active);
                st.store.settings.active_profile = active.saturating_sub(1);
            }
        });
    });
}

/// `label  [-] [value] [+] [reset]`; returns true when the value changed.
fn stepper(
    ui: &mut egui::Ui,
    label: &str,
    v: &mut i32,
    step: i32,
    range: std::ops::RangeInclusive<i32>,
    default: i32,
    suffix: &str,
) -> bool {
    let before = *v;
    ui.horizontal(|ui| {
        ui.add_sized([90.0, 20.0], egui::Label::new(label));
        if ui.button("-").clicked() {
            *v = (*v - step).max(*range.start());
        }
        ui.add(egui::DragValue::new(v).range(range.clone()).suffix(suffix));
        if ui.button("+").clicked() {
            *v = (*v + step).min(*range.end());
        }
        if ui.button("Reset").clicked() {
            *v = default;
        }
    });
    *v != before
}
