//! Designer page: layer list, property editor and a zoomed pixel preview.

use super::theme;
use super::UiState;
use crate::state::AppState;
use crosshair_z_core::{share, Color, Layer, Shape, MAX_LAYERS};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2};
use std::ops::RangeInclusive;

pub struct PageState {
    selected: usize,
    zoom: f32,
    background: usize,
}

impl Default for PageState {
    fn default() -> Self {
        PageState {
            selected: 0,
            zoom: 8.0,
            background: 0,
        }
    }
}

const BACKGROUNDS: [(&str, Color32); 7] = [
    ("Dark", Color32::from_rgb(18, 20, 26)),
    ("Gray", Color32::from_rgb(110, 114, 120)),
    ("Light", Color32::from_rgb(232, 234, 238)),
    ("Grass", Color32::from_rgb(70, 120, 60)),
    ("Sky", Color32::from_rgb(110, 160, 215)),
    ("Sand", Color32::from_rgb(196, 170, 120)),
    ("Checker", Color32::from_rgb(60, 64, 72)),
];

enum Op {
    Up(usize),
    Down(usize),
    Dup(usize),
    Delete(usize),
    Add(Shape),
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Designer");
    let profile_name = st.store.profile().name.clone();
    theme::muted(
        ui,
        &format!("Editing the crosshair of profile '{profile_name}'. Changes apply live."),
    );
    ui.add_space(4.0);

    preview(ui, u, st);
    ui.add_space(8.0);

    let layer_count = st.store.profile().crosshair.layers.len();
    u.designer.selected = u.designer.selected.min(layer_count.saturating_sub(1));

    ui.columns(2, |cols| {
        let mut op = None;
        layer_list(&mut cols[0], u, st, &mut op);
        properties(&mut cols[1], u, st);
        if let Some(op) = op {
            apply(op, u, st);
        }
    });
}

fn preview(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    ui.horizontal(|ui| {
        ui.label("Background");
        for (i, (name, _)) in BACKGROUNDS.iter().enumerate() {
            if ui
                .selectable_label(u.designer.background == i, *name)
                .clicked()
            {
                u.designer.background = i;
            }
        }
        ui.separator();
        ui.label("Zoom");
        ui.add(
            egui::Slider::new(&mut u.designer.zoom, 2.0..=16.0)
                .step_by(1.0)
                .suffix("x"),
        );
    });

    let ch = st.store.profile().crosshair.clone();
    let (tex, size) = u.tex.pixels(ui.ctx(), &ch, 1.0);
    let zoom = u.designer.zoom.round().max(1.0);
    let height = (size[1] as f32 * zoom).clamp(160.0, 400.0).max(180.0);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    let (_, bg) = BACKGROUNDS[u.designer.background];
    painter.rect_filled(rect, 8, bg);
    if u.designer.background == BACKGROUNDS.len() - 1 {
        let cell = 16.0;
        let mut y = rect.top();
        let mut row = 0;
        while y < rect.bottom() {
            let mut x = rect.left();
            let mut col = row;
            while x < rect.right() {
                if col % 2 == 0 {
                    painter.rect_filled(
                        Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell)),
                        0,
                        Color32::from_rgb(78, 82, 92),
                    );
                }
                x += cell;
                col += 1;
            }
            y += cell;
            row += 1;
        }
    }
    let img_size = Vec2::new(size[0] as f32 * zoom, size[1] as f32 * zoom);
    let img_rect = Rect::from_center_size(rect.center(), img_size);
    painter.image(
        tex,
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    // true-size inset
    let inset = Rect::from_min_size(
        Pos2::new(
            rect.right() - size[0] as f32 - 14.0,
            rect.bottom() - size[1] as f32 - 14.0,
        ),
        Vec2::new(size[0] as f32, size[1] as f32),
    );
    if inset.left() > img_rect.right() + 8.0 && inset.top() > img_rect.top() {
        painter.rect_filled(inset.expand(3.0), 4, bg);
        painter.image(
            tex,
            inset,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(inset.center().x, inset.top() - 8.0),
            egui::Align2::CENTER_BOTTOM,
            "actual size",
            egui::FontId::proportional(11.0),
            Color32::from_gray(160),
        );
    }
}

fn layer_list(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState, op: &mut Option<Op>) {
    theme::section(ui, "Layers");
    let count = st.store.profile().crosshair.layers.len();
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(count < MAX_LAYERS, |ui| {
            for (label, shape) in [
                ("+ Lines", Shape::default_lines()),
                ("+ Dot", Shape::default_dot()),
                ("+ Ring", Shape::default_ring()),
                ("+ Chevron", Shape::default_chevron()),
            ] {
                if ui.small_button(label).clicked() {
                    *op = Some(Op::Add(shape));
                }
            }
        });
    });
    let layers = &mut st.store.profile_mut().crosshair.layers;
    // Show the top-most layer first, like most editors.
    for i in (0..layers.len()).rev() {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut layers[i].visible, "")
                    .on_hover_text("Show or hide this layer");
                let text = RichText::new(format!(
                    "{}  ({})",
                    layers[i].name,
                    layers[i].shape.kind_name()
                ));
                if ui
                    .selectable_label(u.designer.selected == i, text)
                    .clicked()
                {
                    u.designer.selected = i;
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button("Up").clicked() {
                    *op = Some(Op::Up(i));
                }
                if ui.small_button("Down").clicked() {
                    *op = Some(Op::Down(i));
                }
                if ui.small_button("Duplicate").clicked() {
                    *op = Some(Op::Dup(i));
                }
                if ui.small_button("Delete").clicked() {
                    *op = Some(Op::Delete(i));
                }
            });
        });
    }
}

fn apply(op: Op, u: &mut UiState, st: &mut AppState) {
    let layers = &mut st.store.profile_mut().crosshair.layers;
    match op {
        // layers draw in order, so a higher index is drawn on top
        Op::Up(i) if i + 1 < layers.len() => {
            layers.swap(i, i + 1);
            u.designer.selected = i + 1;
        }
        Op::Down(i) if i > 0 => {
            layers.swap(i, i - 1);
            u.designer.selected = i - 1;
        }
        Op::Dup(i) if layers.len() < MAX_LAYERS => {
            let mut l = layers[i].clone();
            l.name = format!("{} copy", l.name);
            layers.insert(i + 1, l);
            u.designer.selected = i + 1;
        }
        Op::Delete(i) if layers.len() > 1 => {
            layers.remove(i);
            u.designer.selected = u.designer.selected.saturating_sub(1);
        }
        Op::Add(shape) if layers.len() < MAX_LAYERS => {
            layers.push(Layer::new(shape));
            u.designer.selected = layers.len() - 1;
        }
        _ => {}
    }
}

fn properties(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::section(ui, "Crosshair");
    {
        let ch = &mut st.store.profile_mut().crosshair;
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut ch.name);
        });
        slider(ui, "Overall opacity", &mut ch.opacity, 0.0..=1.0, 0.01);
    }
    ui.horizontal(|ui| {
        if theme::primary_button(ui, "Save to library").clicked() {
            let ch = st.store.profile().crosshair.clone();
            if !st.store.saved.crosshairs.contains(&ch) {
                st.store.saved.crosshairs.push(ch);
            }
            st.set_status("Saved to your library");
        }
        if ui.button("Copy share code").clicked() {
            ui.ctx()
                .copy_text(share::encode(&st.store.profile().crosshair));
            st.set_status("Share code copied");
        }
    });

    let sel = u.designer.selected;
    let Some(layer) = st.store.profile_mut().crosshair.layers.get_mut(sel) else {
        return;
    };
    theme::section(ui, "Layer");
    ui.horizontal(|ui| {
        ui.label("Name");
        ui.text_edit_singleline(&mut layer.name);
    });
    shape_editor(ui, &mut layer.shape);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label("Colour");
        ui.color_edit_button_srgb(&mut layer.color.0);
        ui.label(layer.color.to_hex());
    });
    slider(ui, "Opacity", &mut layer.opacity, 0.0..=1.0, 0.01);
    slider(ui, "Rotation", &mut layer.rotation, -180.0..=180.0, 1.0);
    slider(ui, "Offset X", &mut layer.offset_x, -100.0..=100.0, 1.0);
    slider(ui, "Offset Y", &mut layer.offset_y, -100.0..=100.0, 1.0);
    ui.horizontal(|ui| {
        ui.checkbox(&mut layer.outline.enabled, "Outline");
        if layer.outline.enabled {
            let mut c = layer.outline.color;
            ui.color_edit_button_srgb(&mut c.0);
            layer.outline.color = Color(c.0);
        }
    });
    if layer.outline.enabled {
        slider(
            ui,
            "Outline thickness",
            &mut layer.outline.thickness,
            0.0..=6.0,
            1.0,
        );
    }
}

fn shape_editor(ui: &mut egui::Ui, shape: &mut Shape) {
    match shape {
        Shape::Lines {
            length,
            thickness,
            gap,
            top,
            bottom,
            left,
            right,
            t_style,
        } => {
            slider(ui, "Length", length, 0.0..=60.0, 1.0);
            slider(ui, "Thickness", thickness, 1.0..=20.0, 1.0);
            slider(ui, "Gap", gap, -20.0..=60.0, 1.0);
            ui.horizontal(|ui| {
                ui.checkbox(top, "Top");
                ui.checkbox(bottom, "Bottom");
                ui.checkbox(left, "Left");
                ui.checkbox(right, "Right");
                ui.checkbox(t_style, "T-style");
            });
        }
        Shape::Dot { size, circle } => {
            slider(ui, "Size", size, 1.0..=40.0, 1.0);
            ui.checkbox(circle, "Circle (otherwise square)");
        }
        Shape::Ring { radius, thickness } => {
            slider(ui, "Radius", radius, 2.0..=80.0, 1.0);
            slider(ui, "Thickness", thickness, 1.0..=20.0, 1.0);
        }
        Shape::Chevron {
            size,
            thickness,
            gap,
        } => {
            slider(ui, "Size", size, 2.0..=60.0, 1.0);
            slider(ui, "Thickness", thickness, 1.0..=20.0, 1.0);
            slider(ui, "Gap", gap, -20.0..=60.0, 1.0);
        }
    }
}

fn slider(ui: &mut egui::Ui, label: &str, v: &mut f32, range: RangeInclusive<f32>, step: f64) {
    ui.horizontal(|ui| {
        ui.add_sized([110.0, 20.0], egui::Label::new(label));
        ui.add(egui::Slider::new(v, range).step_by(step));
    });
}
