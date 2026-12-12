//! Crosshairs page: Discover / Browse / Saved, search, categories, share and import.

use super::theme;
use super::UiState;
use crate::state::AppState;
use crosshair_z_core::{presets, share, Category, Crosshair};
use eframe::egui::{self, Color32, RichText, Vec2};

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

const CARD_W: f32 = 176.0;
const CARD_H: f32 = 170.0;
const SIDEBAR_W: f32 = 168.0;

/// What a card shows and which buttons it offers.
enum Source<'a> {
    Preset(&'a str),
    Mine(usize),
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    tab_row(ui, u, st);

    if u.crosshairs.import_open {
        import_box(ui, u, st);
    }

    ui.add_space(8.0);
    ui.add(
        egui::TextEdit::singleline(&mut u.crosshairs.search)
            .hint_text("Search crosshairs")
            .font(egui::FontId::proportional(15.0))
            .margin(egui::Margin::symmetric(14, 11))
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);

    if u.crosshairs.tab == Tab::Saved {
        saved(ui, u, st);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(SIDEBAR_W);
            category_list(ui, u);
        });
        ui.vertical(|ui| {
            let searching = !u.crosshairs.search.trim().is_empty();
            if u.crosshairs.tab == Tab::Discover && !searching && u.crosshairs.category.is_none() {
                discover(ui, u, st);
            } else {
                browse(ui, u, st);
            }
        });
    });
}

fn tab_row(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    ui.horizontal(|ui| {
        for (tab, label) in [
            (Tab::Discover, "Discover"),
            (Tab::Browse, "Browse"),
            (Tab::Saved, "Saved"),
        ] {
            if tab_button(ui, label, u.crosshairs.tab == tab).clicked() {
                u.crosshairs.tab = tab;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Import").clicked() {
                u.crosshairs.import_open = !u.crosshairs.import_open;
            }
            if ui
                .button("Share")
                .on_hover_text("Copy the share code of the active crosshair")
                .clicked()
            {
                ui.ctx()
                    .copy_text(share::encode(&st.store.profile().crosshair));
                st.set_status("Share code copied");
            }
        });
    });
    // thin rule under the tabs
    let y = ui.cursor().top();
    ui.painter().hline(
        ui.min_rect().x_range(),
        y,
        egui::Stroke::new(1.0, Color32::from_rgb(48, 50, 56)),
    );
}

/// A tab with an accent underline when selected.
fn tab_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let color = if selected {
        Color32::WHITE
    } else {
        Color32::from_gray(150)
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), egui::FontId::proportional(15.0), color);
    let size = Vec2::new(galley.size().x + 36.0, 38.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let color = if selected || resp.hovered() {
        Color32::WHITE
    } else {
        color
    };
    ui.painter().galley(
        egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        color,
    );
    if selected {
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), rect.bottom() - 2.0),
                rect.right_bottom(),
            ),
            0,
            theme::ACCENT,
        );
    }
    resp
}

fn import_box(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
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

fn category_list(ui: &mut egui::Ui, u: &mut UiState) {
    ui.label(RichText::new("CATEGORIES").size(11.0).color(theme::MUTED));
    ui.add_space(2.0);
    let mut entries: Vec<(Option<Category>, &str)> = vec![(None, "All")];
    entries.extend(Category::ALL.iter().map(|c| (Some(*c), c.label())));
    for (cat, label) in entries {
        let selected = u.crosshairs.category == cat;
        let btn = egui::Button::new(RichText::new(label).size(14.5).color(if selected {
            theme::ACCENT
        } else {
            Color32::from_gray(210)
        }))
        .fill(if selected {
            theme::CARD
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if selected {
            egui::Stroke::new(1.0, theme::ACCENT)
        } else {
            egui::Stroke::NONE
        })
        .min_size(Vec2::new(SIDEBAR_W - 12.0, 36.0));
        if ui.add(btn).clicked() {
            u.crosshairs.category = cat;
            if u.crosshairs.tab == Tab::Discover && cat.is_some() {
                u.crosshairs.tab = Tab::Browse;
            }
        }
    }
}

fn discover(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    let all = presets();
    theme::section(ui, "Featured");
    ui.horizontal_wrapped(|ui| {
        for p in all.iter().step_by(7).take(4) {
            card(ui, u, st, &p.crosshair, Source::Preset(p.id));
        }
    });
    for cat in Category::ALL {
        theme::section(ui, cat.label());
        let row: Vec<_> = all.iter().filter(|p| p.category == cat).take(4).collect();
        ui.horizontal_wrapped(|ui| {
            for p in row {
                card(ui, u, st, &p.crosshair, Source::Preset(p.id));
            }
        });
    }
}

fn browse(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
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
    let q = u.crosshairs.search.trim().to_lowercase();
    let matches = |c: &Crosshair| q.is_empty() || c.name.to_lowercase().contains(&q);
    let mine: Vec<(usize, Crosshair)> = st
        .store
        .saved
        .crosshairs
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, c)| matches(c))
        .collect();
    let marked: Vec<_> = presets()
        .into_iter()
        .filter(|p| st.store.saved.bookmarks.iter().any(|b| b == p.id))
        .filter(|p| matches(&p.crosshair))
        .collect();
    if mine.is_empty() && marked.is_empty() {
        theme::muted(
            ui,
            "Nothing saved yet. Bookmark presets from Browse, or save your own from the Designer.",
        );
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, c) in &mine {
            card(ui, u, st, c, Source::Mine(*i));
        }
        for p in &marked {
            card(ui, u, st, &p.crosshair, Source::Preset(p.id));
        }
    });
}

/// A clickable preview card: click to use, bookmark top-right, share bottom-right.
fn card(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState, ch: &Crosshair, src: Source) {
    let active = st.store.profile().crosshair == *ch;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(CARD_W, CARD_H), egui::Sense::click());
    let fill = if resp.hovered() {
        theme::CARD_HOVER
    } else {
        theme::CARD
    };
    let border = if active {
        egui::Stroke::new(1.5, theme::ACCENT)
    } else if resp.hovered() {
        egui::Stroke::new(1.0, theme::ACCENT_DIM)
    } else {
        egui::Stroke::new(1.0, theme::BORDER)
    };
    ui.painter()
        .rect(rect, 12, fill, border, egui::StrokeKind::Inside);
    // darker well behind the preview
    let well = egui::Rect::from_min_size(
        rect.left_top() + Vec2::new(8.0, 8.0),
        Vec2::new(CARD_W - 16.0, CARD_H - 54.0),
    );
    ui.painter()
        .rect_filled(well, 8, Color32::from_rgb(20, 21, 25));
    if active {
        let badge = egui::Rect::from_min_size(
            rect.left_top() + Vec2::new(14.0, 14.0),
            Vec2::new(52.0, 18.0),
        );
        ui.painter().rect_filled(badge, 9, theme::ACCENT);
        ui.painter().text(
            badge.center(),
            egui::Align2::CENTER_CENTER,
            "IN USE",
            egui::FontId::proportional(10.5),
            Color32::from_rgb(8, 20, 24),
        );
    }

    // preview
    let id = u.tex.thumb(ui.ctx(), ch, 112);
    let img_rect = egui::Rect::from_center_size(well.center(), Vec2::splat(112.0));
    ui.painter().image(
        id,
        img_rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );

    // name, bottom-left
    ui.painter().text(
        rect.left_bottom() + Vec2::new(12.0, -14.0),
        egui::Align2::LEFT_CENTER,
        &ch.name,
        egui::FontId::proportional(14.0),
        if active {
            theme::ACCENT
        } else {
            Color32::from_gray(225)
        },
    );

    let mut clicked_button = false;
    // top-right: bookmark / delete
    let top = egui::Rect::from_min_size(
        rect.right_top() + Vec2::new(-72.0, 6.0),
        Vec2::new(66.0, 24.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(top));
    match &src {
        Source::Preset(pid) => {
            let marked = st.store.saved.bookmarks.iter().any(|b| b == pid);
            let label = if marked { "Saved" } else { "Save" };
            if child.small_button(label).clicked() {
                clicked_button = true;
                if marked {
                    st.store.saved.bookmarks.retain(|b| b != pid);
                } else {
                    st.store.saved.bookmarks.push(pid.to_string());
                }
            }
        }
        Source::Mine(i) => {
            if child.small_button("Delete").clicked() {
                clicked_button = true;
                st.store.saved.crosshairs.remove(*i);
            }
        }
    }
    // bottom-right: share
    if resp.hovered() || active {
        let bottom = egui::Rect::from_min_size(
            rect.right_bottom() + Vec2::new(-66.0, -32.0),
            Vec2::new(60.0, 24.0),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bottom));
        if child.small_button("Share").clicked() {
            clicked_button = true;
            ui.ctx().copy_text(share::encode(ch));
            st.set_status("Share code copied");
        }
    }

    if resp.clicked() && !clicked_button {
        st.store.profile_mut().crosshair = ch.clone();
    }
}
