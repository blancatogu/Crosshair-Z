//! Crosshairs page: Discover / Browse / Saved, search, categories, share and import.

use super::theme;
use super::UiState;
use crate::state::AppState;
use crosshair_z_core::{presets, share, Category, Crosshair};
use eframe::egui::{self, RichText, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Discover,
    Browse,
    Saved,
}

#[derive(Default)]
pub struct PageState {
    tab: Tab,
    search: String,
    category: Option<Category>,
    import_open: bool,
    import_text: String,
}

const CARD_W: f32 = 148.0;

/// What a card shows and which buttons it offers.
enum Source<'a> {
    Preset(&'a str),
    Mine(usize),
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Crosshairs");
    ui.horizontal(|ui| {
        for (tab, label) in [
            (Tab::Discover, "Discover"),
            (Tab::Browse, "Browse"),
            (Tab::Saved, "Saved"),
        ] {
            if ui
                .selectable_label(u.crosshairs.tab == tab, RichText::new(label).size(15.0))
                .clicked()
            {
                u.crosshairs.tab = tab;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Import code").clicked() {
                u.crosshairs.import_open = !u.crosshairs.import_open;
            }
            if ui
                .button("Share current")
                .on_hover_text("Copy the share code of the active crosshair")
                .clicked()
            {
                let code = share::encode(&st.store.profile().crosshair);
                ui.ctx().copy_text(code);
                st.set_status("Share code copied");
            }
        });
    });

    if u.crosshairs.import_open {
        theme::card_frame().show(ui, |ui| {
            ui.label("Paste a share code (CZ1:...)");
            ui.add(
                egui::TextEdit::multiline(&mut u.crosshairs.import_text)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                if ui.button("Import").clicked() {
                    match share::decode(&u.crosshairs.import_text) {
                        Ok(ch) => {
                            st.set_status(format!("Imported '{}'", ch.name));
                            st.store.profile_mut().crosshair = ch.clone();
                            st.store.saved.crosshairs.push(ch);
                            u.crosshairs.import_text.clear();
                            u.crosshairs.import_open = false;
                            u.crosshairs.tab = Tab::Saved;
                        }
                        Err(e) => st.set_status(format!("Import failed: {e}")),
                    }
                }
                if ui.button("Cancel").clicked() {
                    u.crosshairs.import_open = false;
                }
            });
        });
    }
    ui.add_space(6.0);

    match u.crosshairs.tab {
        Tab::Discover => discover(ui, u, st),
        Tab::Browse => browse(ui, u, st),
        Tab::Saved => saved(ui, u, st),
    }
}

fn discover(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    let all = presets();
    for cat in Category::ALL {
        theme::section(ui, cat.label());
        let row: Vec<_> = all.iter().filter(|p| p.category == cat).take(5).collect();
        ui.horizontal_wrapped(|ui| {
            for p in row {
                card(ui, u, st, &p.crosshair, Source::Preset(p.id));
            }
        });
    }
}

fn browse(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut u.crosshairs.search)
                .hint_text("Search crosshairs")
                .desired_width(220.0),
        );
        if ui
            .selectable_label(u.crosshairs.category.is_none(), "All")
            .clicked()
        {
            u.crosshairs.category = None;
        }
        for cat in Category::ALL {
            if ui
                .selectable_label(u.crosshairs.category == Some(cat), cat.label())
                .clicked()
            {
                u.crosshairs.category = Some(cat);
            }
        }
    });
    let q = u.crosshairs.search.trim().to_lowercase();
    let shown: Vec<_> = presets()
        .into_iter()
        .filter(|p| u.crosshairs.category.is_none_or(|c| c == p.category))
        .filter(|p| {
            q.is_empty()
                || p.crosshair.name.to_lowercase().contains(&q)
                || p.category.label().to_lowercase().contains(&q)
        })
        .collect();
    if shown.is_empty() {
        theme::muted(ui, "Nothing matches that search.");
    }
    ui.horizontal_wrapped(|ui| {
        for p in &shown {
            card(ui, u, st, &p.crosshair, Source::Preset(p.id));
        }
    });
}

fn saved(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    let mine: Vec<Crosshair> = st.store.saved.crosshairs.clone();
    let marked: Vec<_> = presets()
        .into_iter()
        .filter(|p| st.store.saved.bookmarks.iter().any(|b| b == p.id))
        .collect();
    if mine.is_empty() && marked.is_empty() {
        theme::muted(
            ui,
            "Nothing saved yet. Bookmark presets from Browse, or save your own from the Designer.",
        );
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, c) in mine.iter().enumerate() {
            card(ui, u, st, c, Source::Mine(i));
        }
        for p in &marked {
            card(ui, u, st, &p.crosshair, Source::Preset(p.id));
        }
    });
}

fn card(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState, ch: &Crosshair, src: Source) {
    let active = st.store.profile().crosshair == *ch;
    let frame = theme::card_frame().stroke(if active {
        egui::Stroke::new(1.5, theme::ACCENT)
    } else {
        egui::Stroke::NONE
    });
    frame.show(ui, |ui| {
        ui.set_width(CARD_W);
        ui.vertical_centered(|ui| {
            let id = u.tex.thumb(ui.ctx(), ch, 96);
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(22, 26, 36))
                .corner_radius(8)
                .show(ui, |ui| ui.image((id, Vec2::splat(96.0))));
            ui.label(RichText::new(&ch.name).strong());
            ui.horizontal(|ui| {
                if ui
                    .small_button(if active { "In use" } else { "Use" })
                    .clicked()
                {
                    st.store.profile_mut().crosshair = ch.clone();
                }
                match &src {
                    Source::Preset(pid) => {
                        let marked = st.store.saved.bookmarks.iter().any(|b| b == pid);
                        if ui
                            .small_button(if marked { "Saved" } else { "Save" })
                            .clicked()
                        {
                            if marked {
                                st.store.saved.bookmarks.retain(|b| b != pid);
                            } else {
                                st.store.saved.bookmarks.push(pid.to_string());
                            }
                        }
                    }
                    Source::Mine(i) => {
                        if ui.small_button("Delete").clicked() {
                            st.store.saved.crosshairs.remove(*i);
                        }
                    }
                }
                if ui.small_button("Share").clicked() {
                    ui.ctx().copy_text(share::encode(ch));
                    st.set_status("Share code copied");
                }
            });
        });
    });
}
