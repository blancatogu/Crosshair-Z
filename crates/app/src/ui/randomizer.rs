//! Randomizer page: roll random crosshairs and keep the ones you like.

use super::theme;
use super::UiState;
use crate::state::AppState;
use crosshair_z_core::{randomize, share, Crosshair};
use eframe::egui::{self, RichText, Vec2};

#[derive(Default)]
pub struct PageState {
    current: Option<Crosshair>,
    history: Vec<Crosshair>,
    counter: u64,
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Randomizer");
    theme::muted(
        ui,
        "Roll until something catches your eye, then use or save it.",
    );
    ui.add_space(6.0);

    if ui
        .add(
            egui::Button::new(
                RichText::new("Roll")
                    .size(16.0)
                    .strong()
                    .color(egui::Color32::from_rgb(8, 20, 24)),
            )
            .fill(theme::ACCENT)
            .min_size(Vec2::new(120.0, 38.0)),
        )
        .clicked()
        || (u.randomizer.current.is_none() && u.randomizer.counter == 0)
    {
        u.randomizer.counter += 1;
        let ch = randomize(seed().wrapping_add(u.randomizer.counter));
        if let Some(prev) = u.randomizer.current.replace(ch) {
            u.randomizer.history.insert(0, prev);
            u.randomizer.history.truncate(11);
        }
    }

    if let Some(ch) = u.randomizer.current.clone() {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                let id = u.tex.thumb(ui.ctx(), &ch, 200);
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 26, 36))
                    .corner_radius(8)
                    .show(ui, |ui| ui.image((id, Vec2::splat(200.0))));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&ch.name).strong().size(18.0));
                    ui.label(format!("{} layer(s)", ch.layers.len()));
                    ui.add_space(8.0);
                    if ui.button("Use now").clicked() {
                        st.store.profile_mut().crosshair = ch.clone();
                    }
                    if ui.button("Save to library").clicked() {
                        if !st.store.saved.crosshairs.contains(&ch) {
                            st.store.saved.crosshairs.push(ch.clone());
                        }
                        st.set_status("Saved to your library");
                    }
                    if ui.button("Copy share code").clicked() {
                        ui.ctx().copy_text(share::encode(&ch));
                        st.set_status("Share code copied");
                    }
                });
            });
        });
    }

    if !u.randomizer.history.is_empty() {
        theme::section(ui, "Earlier rolls");
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            for (i, ch) in u.randomizer.history.iter().enumerate() {
                let id = u.tex.thumb(ui.ctx(), ch, 72);
                let resp = ui.add(egui::Button::image((id, Vec2::splat(72.0))));
                if resp.on_hover_text(&ch.name).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            let ch = u.randomizer.history.remove(i);
            if let Some(prev) = u.randomizer.current.replace(ch) {
                u.randomizer.history.insert(0, prev);
            }
        }
    }
}
