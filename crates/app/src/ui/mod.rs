//! The egui user interface.

mod crosshairs;
mod designer;
mod help;
mod keybinds;
mod randomizer;
mod settings;
pub mod textures;
pub mod theme;

use crate::config::Action;
use crate::hotkeys::Hotkeys;
use crate::state::AppState;
use crate::system;
use crosshair_z_core::Crosshair;
use eframe::egui::{self, Color32, RichText, Vec2};
use std::sync::{Arc, Mutex};
use textures::TexCache;
use tray_icon::TrayIcon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Crosshairs,
    Designer,
    Keybinds,
    Randomizer,
    Settings,
    Help,
}

impl Page {
    const ALL: [(Page, &'static str); 6] = [
        (Page::Crosshairs, "Crosshairs"),
        (Page::Designer, "Designer"),
        (Page::Keybinds, "Keybinds"),
        (Page::Randomizer, "Randomizer"),
        (Page::Settings, "Settings"),
        (Page::Help, "Help"),
    ];
}

/// Everything the pages need besides the shared [`AppState`].
pub struct UiState {
    pub page: Page,
    pub tex: TexCache,
    pub crosshairs: crosshairs::PageState,
    pub designer: designer::PageState,
    pub keybinds: keybinds::PageState,
    pub randomizer: randomizer::PageState,
    /// Set by pages when the hotkey registrations must be redone.
    pub rebind_hotkeys: bool,
    /// Set by the settings page to show/hide the tray icon.
    pub tray_dirty: bool,
}

pub struct App {
    state: Arc<Mutex<AppState>>,
    ui: UiState,
    hotkeys: Hotkeys,
    tray: Option<TrayIcon>,
    frames: u32,
    start_hidden: bool,
    logo: Option<egui::TextureHandle>,
}

impl App {
    pub fn new(
        state: Arc<Mutex<AppState>>,
        hotkeys: Hotkeys,
        tray: Option<TrayIcon>,
        start_hidden: bool,
    ) -> App {
        App {
            state,
            ui: UiState {
                page: Page::Crosshairs,
                tex: TexCache::default(),
                crosshairs: Default::default(),
                designer: Default::default(),
                keybinds: Default::default(),
                randomizer: Default::default(),
                rebind_hotkeys: true,
                tray_dirty: true,
            },
            hotkeys,
            tray,
            frames: 0,
            start_hidden,
            logo: None,
        }
    }

    pub fn show_page(&mut self, name: &str) {
        if let Some((p, _)) = Page::ALL.iter().find(|(_, n)| n.eq_ignore_ascii_case(name)) {
            self.ui.page = *p;
        }
    }

    fn handle_window_events(&mut self, ctx: &egui::Context, st: &AppState) {
        if ctx.input(|i| i.viewport().close_requested()) && st.store.settings.minimize_to_tray {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            system::hide_main_window();
        }
        // The window is shown by eframe after the first frames; hide it again afterwards.
        if self.start_hidden && self.frames == 3 {
            if st.store.settings.minimize_to_tray {
                system::hide_main_window();
            } else {
                system::minimize_main_window();
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames = self.frames.saturating_add(1);
        if self.frames <= 4 {
            ctx.request_repaint();
        }
        let logo = self
            .logo
            .get_or_insert_with(|| {
                let logo = crosshair_z_core::logo::render(64);
                let ci =
                    egui::ColorImage::from_rgba_unmultiplied([64, 64], &logo.to_straight_rgba());
                ctx.load_texture("logo", ci, egui::TextureOptions::LINEAR)
            })
            .id();
        let state = self.state.clone();
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        self.handle_window_events(&ctx, &st);

        egui::Panel::left("sidebar")
            .exact_size(64.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ui, |ui| sidebar(ui, &mut self.ui, logo));

        egui::Panel::top("topbar")
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ui, |ui| top_bar(ui, &mut self.ui, &mut st, &ctx));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.ui.page {
                        Page::Crosshairs => crosshairs::show(ui, &mut self.ui, &mut st),
                        Page::Designer => designer::show(ui, &mut self.ui, &mut st),
                        Page::Keybinds => keybinds::show(ui, &mut self.ui, &mut st),
                        Page::Randomizer => randomizer::show(ui, &mut self.ui, &mut st),
                        Page::Settings => settings::show(ui, &mut self.ui, &mut st),
                        Page::Help => help::show(ui, &mut st),
                    });
            });

        if std::mem::take(&mut self.ui.rebind_hotkeys) {
            let (ids, errors) = self.hotkeys.apply(&st.store.keybinds);
            st.hotkey_ids = ids;
            if let Some((_, msg)) = errors.first() {
                st.set_status(msg.clone());
            }
            self.ui.keybinds.errors = errors;
        }
        if std::mem::take(&mut self.ui.tray_dirty) {
            if let Some(t) = &self.tray {
                let _ = t.set_visible(st.store.settings.minimize_to_tray);
            }
        }

        st.sync();
        if st.current_status().is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}

#[derive(Clone, Copy)]
enum Icon {
    Crosshair,
    Designer,
    Keys,
    Dice,
    Gear,
    Help,
}

impl Page {
    fn icon(self) -> Icon {
        match self {
            Page::Crosshairs => Icon::Crosshair,
            Page::Designer => Icon::Designer,
            Page::Keybinds => Icon::Keys,
            Page::Randomizer => Icon::Dice,
            Page::Settings => Icon::Gear,
            Page::Help => Icon::Help,
        }
    }
}

fn paint_icon(p: &egui::Painter, icon: Icon, c: egui::Pos2, col: Color32) {
    use egui::{pos2, Rect, Stroke, StrokeKind};
    let s = Stroke::new(1.7, col);
    match icon {
        Icon::Crosshair => {
            p.circle_stroke(c, 6.5, s);
            for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                p.line_segment(
                    [
                        pos2(c.x + dx * 3.0, c.y + dy * 3.0),
                        pos2(c.x + dx * 10.0, c.y + dy * 10.0),
                    ],
                    s,
                );
            }
        }
        Icon::Designer => {
            for (y, knob) in [(-6.0, -3.0), (0.0, 4.0), (6.0, -1.0)] {
                p.line_segment([pos2(c.x - 9.0, c.y + y), pos2(c.x + 9.0, c.y + y)], s);
                p.circle_filled(pos2(c.x + knob, c.y + y), 2.6, col);
            }
        }
        Icon::Keys => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::new(21.0, 14.0)),
                3,
                s,
                StrokeKind::Inside,
            );
            for x in [-5.0, 0.0, 5.0] {
                p.circle_filled(pos2(c.x + x, c.y - 2.5), 1.1, col);
            }
            p.line_segment([pos2(c.x - 5.0, c.y + 3.0), pos2(c.x + 5.0, c.y + 3.0)], s);
        }
        Icon::Dice => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(17.0)),
                4,
                s,
                StrokeKind::Inside,
            );
            for (x, y) in [(-3.5, -3.5), (0.0, 0.0), (3.5, 3.5)] {
                p.circle_filled(pos2(c.x + x, c.y + y), 1.4, col);
            }
        }
        Icon::Gear => {
            p.circle_stroke(c, 4.5, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (sn, cs) = a.sin_cos();
                p.line_segment(
                    [
                        pos2(c.x + cs * 7.0, c.y + sn * 7.0),
                        pos2(c.x + cs * 10.0, c.y + sn * 10.0),
                    ],
                    Stroke::new(2.4, col),
                );
            }
        }
        Icon::Help => {
            p.circle_stroke(c, 9.0, s);
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                "?",
                egui::FontId::proportional(13.0),
                col,
            );
        }
    }
}

fn rail_button(ui: &mut egui::Ui, page: Page, label: &str, current: &mut Page) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(46.0, 44.0), egui::Sense::click());
    let selected = *current == page;
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 10, theme::CARD);
        p.rect_filled(
            egui::Rect::from_min_size(
                rect.left_top() + Vec2::new(-8.0, 10.0),
                Vec2::new(3.0, 24.0),
            ),
            2,
            theme::ACCENT,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, 10, Color32::from_rgb(40, 42, 48));
    }
    let col = if selected {
        theme::ACCENT
    } else if resp.hovered() {
        Color32::WHITE
    } else {
        Color32::from_gray(160)
    };
    paint_icon(p, page.icon(), rect.center(), col);
    if resp.on_hover_text(label).clicked() {
        *current = page;
    }
}

fn is_bottom(page: Page) -> bool {
    matches!(page, Page::Settings | Page::Help)
}

fn sidebar(ui: &mut egui::Ui, u: &mut UiState, logo: egui::TextureId) {
    ui.vertical_centered(|ui| {
        ui.image((logo, Vec2::splat(34.0)));
        ui.add_space(14.0);
        for (page, label) in Page::ALL {
            if !is_bottom(page) {
                rail_button(ui, page, label, &mut u.page);
            }
        }
    });
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
        for (page, label) in Page::ALL.iter().rev() {
            if is_bottom(*page) {
                rail_button(ui, *page, label, &mut u.page);
            }
        }
    });
}

fn power_pill(ui: &mut egui::Ui, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(62.0, 30.0), egui::Sense::click());
    let fill = if on {
        Color32::from_rgb(22, 150, 175)
    } else {
        Color32::from_rgb(58, 60, 68)
    };
    let mark = if on {
        theme::ACCENT
    } else {
        Color32::from_gray(140)
    };
    let p = ui.painter();
    p.rect_filled(rect, 15, fill);
    let knob_x = if on {
        rect.right() - 15.0
    } else {
        rect.left() + 15.0
    };
    let knob = egui::pos2(knob_x, rect.center().y);
    p.circle_filled(knob, 11.0, Color32::from_rgb(20, 21, 24));
    p.circle_stroke(knob, 5.0, egui::Stroke::new(1.6, mark));
    p.circle_filled(knob, 1.8, mark);
    resp.on_hover_text(if on { "Overlay on" } else { "Overlay off" })
}

fn top_bar(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState, ctx: &egui::Context) {
    let ch: Crosshair = st.store.profile().crosshair.clone();
    ui.horizontal(|ui| {
        // left: current crosshair name and overlay state
        ui.vertical(|ui| {
            ui.label(RichText::new(&ch.name).strong().size(15.0));
            let (txt, col) = if !st.store.settings.overlay_enabled {
                ("Overlay off", theme::MUTED)
            } else if st.overlay_visible() {
                ("Overlay showing", theme::GOOD)
            } else {
                ("Waiting for a game window", Color32::from_rgb(255, 200, 80))
            };
            ui.label(RichText::new(txt).color(col).size(12.0));
        });
        if let Some(msg) = st.current_status() {
            ui.label(RichText::new(msg).color(theme::ACCENT));
        }

        // right: profile, live preview tile, power pill
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if power_pill(ui, st.store.settings.overlay_enabled).clicked() {
                st.apply_action(Action::ToggleOverlay);
            }
            let id = u.tex.thumb(ctx, &ch, 40);
            egui::Frame::new()
                .fill(Color32::from_rgb(14, 15, 17))
                .stroke(egui::Stroke::new(1.5, theme::ACCENT))
                .corner_radius(8)
                .show(ui, |ui| ui.image((id, Vec2::splat(40.0))));
            let names: Vec<String> = st.store.profiles.iter().map(|p| p.name.clone()).collect();
            let active = st.store.settings.active_profile;
            egui::ComboBox::from_id_salt("profile")
                .selected_text(names[active].clone())
                .width(150.0)
                .show_ui(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        if ui.selectable_label(i == active, n).clicked() {
                            st.store.settings.active_profile = i;
                        }
                    }
                });
        });
    });
}
