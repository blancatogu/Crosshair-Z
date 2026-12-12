//! Dark theme, fonts and small shared widgets.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText,
    Shadow, Stroke, TextStyle,
};
use std::sync::Arc;

pub const ACCENT: Color32 = Color32::from_rgb(40, 224, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(18, 140, 164);
pub const BG: Color32 = Color32::from_rgb(18, 19, 22);
pub const PANEL: Color32 = Color32::from_rgb(25, 26, 30);
pub const CARD: Color32 = Color32::from_rgb(32, 34, 39);
pub const CARD_HOVER: Color32 = Color32::from_rgb(40, 43, 50);
pub const BORDER: Color32 = Color32::from_rgb(46, 49, 57);
pub const MUTED: Color32 = Color32::from_rgb(139, 146, 163);
pub const GOOD: Color32 = Color32::from_rgb(70, 220, 130);

/// Use Segoe UI (shipped with Windows) when available; egui's bundled font is the fallback.
fn load_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "C:\\Windows".into())
        .join("Fonts");
    for (name, file) in [("segoe", "segoeui.ttf"), ("segoe-bold", "segoeuib.ttf")] {
        if let Ok(bytes) = std::fs::read(dir.join(file)) {
            fonts
                .font_data
                .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    if fonts.font_data.contains_key("segoe") {
        if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
            f.insert(0, "segoe".into());
        }
    }
    // The "bold" family must always exist; without Segoe UI Bold it mirrors the normal one.
    let bold_family = if fonts.font_data.contains_key("segoe-bold") {
        vec!["segoe-bold".to_string()]
    } else {
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default()
    };
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_family);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    load_fonts(ctx);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.extreme_bg_color = Color32::from_rgb(13, 14, 16);
    v.faint_bg_color = PANEL;
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    let r = CornerRadius::same(8);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.bg_fill = Color32::from_rgb(40, 42, 49);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 42, 49);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.hovered.bg_fill = Color32::from_rgb(52, 55, 64);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 55, 64);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_DIM);
    v.widgets.active.bg_fill = Color32::from_rgb(60, 64, 74);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(60, 64, 74);
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.slider_width = 220.0;
        s.spacing.interact_size.y = 26.0;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.5));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles
            .insert(TextStyle::Heading, FontId::proportional(26.0));
    });
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .shadow(Shadow {
            offset: [0, 3],
            blur: 10,
            spread: 0,
            color: Color32::from_black_alpha(70),
        })
}

fn bold(text: &str, size: f32) -> RichText {
    let t = RichText::new(text).size(size);
    // Falls back to egui's synthetic strong style if Segoe UI Bold was not found.
    t.family(FontFamily::Name("bold".into()))
}

/// Page title with a short accent bar underneath.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(bold(text, 26.0).color(Color32::WHITE));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 3.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 2, ACCENT);
    ui.add_space(4.0);
}

pub fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(bold(text, 16.0).color(ACCENT));
}

pub fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED));
}

/// An accent-filled button for the main action in a group.
pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(Color32::from_rgb(8, 20, 24))
                .strong(),
        )
        .fill(ACCENT)
        .stroke(Stroke::NONE),
    )
}
