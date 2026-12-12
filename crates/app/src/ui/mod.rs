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
            .exact_size(150.0)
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

fn sidebar(ui: &mut egui::Ui, u: &mut UiState, logo: egui::TextureId) {
    ui.horizontal(|ui| {
        ui.image((logo, Vec2::splat(30.0)));
        ui.label(RichText::new("Crosshair Z").strong().size(15.0));
    });
    ui.add_space(14.0);
    for (page, label) in Page::ALL {
        let selected = u.page == page;
        let text = RichText::new(label).size(15.0).color(if selected {
            theme::ACCENT
        } else {
            Color32::from_gray(210)
        });
        let btn = egui::Button::new(text)
            .fill(if selected {
                theme::CARD
            } else {
                Color32::TRANSPARENT
            })
            .min_size(Vec2::new(ui.available_width(), 34.0));
        if ui.add(btn).clicked() {
            u.page = page;
        }
    }
    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).color(theme::MUTED));
    });
}

fn top_bar(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState, ctx: &egui::Context) {
    ui.horizontal(|ui| {
        // profile dropdown
        let names: Vec<String> = st.store.profiles.iter().map(|p| p.name.clone()).collect();
        let active = st.store.settings.active_profile;
        egui::ComboBox::from_id_salt("profile")
            .selected_text(format!("Profile: {}", names[active]))
            .width(190.0)
            .show_ui(ui, |ui| {
                for (i, n) in names.iter().enumerate() {
                    if ui.selectable_label(i == active, n).clicked() {
                        st.store.settings.active_profile = i;
                    }
                }
            });

        // live preview
        let ch: Crosshair = st.store.profile().crosshair.clone();
        let id = u.tex.thumb(ctx, &ch, 44);
        egui::Frame::new()
            .fill(Color32::from_rgb(34, 40, 52))
            .corner_radius(8)
            .show(ui, |ui| ui.image((id, Vec2::splat(44.0))));
        ui.vertical(|ui| {
            ui.label(RichText::new(&ch.name).strong());
            let visible = st.overlay_visible();
            let (txt, col) = if !st.store.settings.overlay_enabled {
                ("Overlay off", theme::MUTED)
            } else if visible {
                ("Overlay showing", theme::GOOD)
            } else {
                ("Waiting for a game window", Color32::from_rgb(255, 200, 80))
            };
            ui.label(RichText::new(txt).color(col).size(12.0));
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let on = st.store.settings.overlay_enabled;
            let (label, fill) = if on {
                ("ON", Color32::from_rgb(24, 130, 90))
            } else {
                ("OFF", Color32::from_rgb(70, 76, 94))
            };
            let power = egui::Button::new(RichText::new(label).strong().size(15.0))
                .fill(fill)
                .corner_radius(18)
                .min_size(Vec2::new(64.0, 34.0));
            if ui
                .add(power)
                .on_hover_text("Turn the overlay on or off")
                .clicked()
            {
                st.apply_action(Action::ToggleOverlay);
            }
            if let Some(msg) = st.current_status() {
                ui.label(RichText::new(msg).color(theme::ACCENT));
            }
        });
    });
}
