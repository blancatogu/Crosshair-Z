//! Dark theme and small shared widgets.

use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};

pub const ACCENT: Color32 = Color32::from_rgb(40, 224, 255);
pub const BG: Color32 = Color32::from_rgb(15, 18, 26);
pub const PANEL: Color32 = Color32::from_rgb(21, 25, 36);
pub const CARD: Color32 = Color32::from_rgb(28, 33, 46);
pub const MUTED: Color32 = Color32::from_rgb(140, 150, 170);
pub const GOOD: Color32 = Color32::from_rgb(70, 220, 130);

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::from_rgb(10, 12, 18);
    v.faint_bg_color = PANEL;
    v.selection.bg_fill = Color32::from_rgb(20, 110, 135);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    let r = CornerRadius::same(6);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.inactive.bg_fill = Color32::from_rgb(36, 42, 58);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(36, 42, 58);
    v.widgets.hovered.bg_fill = Color32::from_rgb(48, 58, 80);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(48, 58, 80);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.slider_width = 220.0;
    });
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
}

pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(22.0).strong());
}

pub fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).size(15.0).strong().color(ACCENT));
}

pub fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED));
}
