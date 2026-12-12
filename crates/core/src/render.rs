//! Software renderer: crosshair -> premultiplied RGBA pixels via `tiny-skia`.
//!
//! Axis-aligned geometry (lines, square dots at multiples of 90 degrees) is snapped to the
//! pixel grid and drawn without anti-aliasing so edges stay razor sharp. Curves and
//! arbitrary rotations are anti-aliased.

use crate::model::{Color, Crosshair, Layer, Shape};
use tiny_skia::{
    FillRule, LineJoin, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform,
};

/// Premultiplied RGBA8 image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Image {
        Image {
            width,
            height,
            data: vec![0; (width * height * 4) as usize],
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.data[i],
            self.data[i + 1],
            self.data[i + 2],
            self.data[i + 3],
        ]
    }

    /// Premultiplied BGRA, the layout GDI expects for a 32-bit layered window.
    pub fn to_bgra_premultiplied(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        for px in out.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
        out
    }

    /// Straight (non-premultiplied) RGBA, as egui textures want.
    pub fn to_straight_rgba(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        for px in out.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            if a != 0 && a != 255 {
                for c in &mut px[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        out
    }
}

/// Render at `scale` (1.0 = 100%) into a canvas just big enough for the crosshair.
pub fn render(ch: &Crosshair, scale: f32) -> Image {
    let scale = scale.clamp(0.1, 16.0);
    let half = (ch.bounds_radius() * scale).ceil().clamp(2.0, 2048.0) as u32;
    let side = half * 2;
    render_sized(ch, side, side, scale)
}

/// Render into a fixed-size canvas with the crosshair centred.
pub fn render_sized(ch: &Crosshair, width: u32, height: u32, scale: f32) -> Image {
    let (w, h) = (width.max(1), height.max(1));
    let Some(mut canvas) = Pixmap::new(w, h) else {
        return Image::new(w, h);
    };
    let center = (w as f32 / 2.0, h as f32 / 2.0);
    for layer in ch.layers.iter().filter(|l| l.visible) {
        let Some(mut lp) = Pixmap::new(w, h) else {
            continue;
        };
        let o = if layer.outline.enabled && layer.outline.thickness > 0.0 {
            (layer.outline.thickness * scale).round().max(1.0)
        } else {
            0.0
        };
        if o > 0.0 {
            draw_shape(&mut lp, layer, center, scale, o, layer.outline.color);
        }
        draw_shape(&mut lp, layer, center, scale, 0.0, layer.color);
        let paint = PixmapPaint {
            opacity: (layer.opacity * ch.opacity).clamp(0.0, 1.0),
            ..PixmapPaint::default()
        };
        canvas.draw_pixmap(0, 0, lp.as_ref(), &paint, Transform::identity(), None);
    }
    Image {
        width: w,
        height: h,
        data: canvas.take(),
    }
}

fn paint_for(color: Color, aa: bool) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(color.0[0], color.0[1], color.0[2], 255);
    p.anti_alias = aa;
    p
}

fn is_quarter(deg: f32) -> bool {
    let r = deg.rem_euclid(90.0);
    r < 0.01 || r > 89.99
}

/// Number of clockwise quarter turns for a (near) multiple of 90 degrees.
fn quarter_turns(deg: f32) -> i32 {
    ((deg / 90.0).round() as i32).rem_euclid(4)
}

/// Snapped pixel coordinates for a centred feature of integer width `t`:
/// returns (low edge, high edge) of the centre cell. Odd widths centre on a pixel,
/// even widths centre on a pixel boundary.
fn center_cell(c: f32, t: f32) -> (f32, f32) {
    if (t as i32) % 2 != 0 {
        let lo = c.floor();
        (lo, lo + 1.0)
    } else {
        let m = c.round();
        (m, m)
    }
}

fn fill_snapped(pm: &mut Pixmap, l: f32, t: f32, r: f32, b: f32, color: Color) {
    if let Some(rect) = Rect::from_ltrb(l, t, r, b) {
        pm.fill_rect(rect, &paint_for(color, false), Transform::identity(), None);
    }
}

fn draw_shape(
    pm: &mut Pixmap,
    layer: &Layer,
    canvas_center: (f32, f32),
    s: f32,
    grow: f32,
    color: Color,
) {
    let quarter = is_quarter(layer.rotation);
    // Integer offsets keep snapped geometry on the pixel grid.
    let (ox, oy) = if quarter {
        ((layer.offset_x * s).round(), (layer.offset_y * s).round())
    } else {
        (layer.offset_x * s, layer.offset_y * s)
    };
    let cx = canvas_center.0 + ox;
    let cy = canvas_center.1 + oy;

    match &layer.shape {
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
            let t = (thickness * s).round().max(1.0);
            let len = (length * s).round().max(0.0);
            let g = (gap * s).round();
            // Arm base angles, clockwise from +x: right, bottom, left, top.
            let arms = [
                (0, *right),
                (1, *bottom),
                (2, *left),
                (3, *top && !*t_style),
            ];
            for (idx, on) in arms {
                if !on || len <= 0.0 {
                    continue;
                }
                if quarter {
                    let dir = (idx + quarter_turns(layer.rotation)) % 4;
                    let (c0x, c1x) = center_cell(cx, t);
                    let (c0y, c1y) = center_cell(cy, t);
                    let (hx, hy) = (c0x + (c1x - c0x) / 2.0, c0y + (c1y - c0y) / 2.0);
                    let half = t / 2.0;
                    let (l, tp, r, b) = match dir {
                        0 => (c1x + g, hy - half, c1x + g + len, hy + half),
                        1 => (hx - half, c1y + g, hx + half, c1y + g + len),
                        2 => (c0x - g - len, hy - half, c0x - g, hy + half),
                        _ => (hx - half, c0y - g - len, hx + half, c0y - g),
                    };
                    fill_snapped(pm, l - grow, tp - grow, r + grow, b + grow, color);
                } else if let Some(rect) = Rect::from_ltrb(
                    cx + g - grow,
                    cy - t / 2.0 - grow,
                    cx + g + len + grow,
                    cy + t / 2.0 + grow,
                ) {
                    let path = PathBuilder::from_rect(rect);
                    let ang = layer.rotation + idx as f32 * 90.0;
                    pm.fill_path(
                        &path,
                        &paint_for(color, true),
                        FillRule::Winding,
                        Transform::from_rotate_at(ang, cx, cy),
                        None,
                    );
                }
            }
        }
        Shape::Dot { size, circle } => {
            let d = (size * s).round().max(1.0);
            if *circle {
                let mut pb = PathBuilder::new();
                pb.push_circle(cx, cy, d / 2.0 + grow);
                if let Some(path) = pb.finish() {
                    pm.fill_path(
                        &path,
                        &paint_for(color, true),
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            } else if quarter {
                let (c0x, c1x) = center_cell(cx, d);
                let (c0y, c1y) = center_cell(cy, d);
                let (hx, hy) = ((c0x + c1x) / 2.0, (c0y + c1y) / 2.0);
                let h = d / 2.0 + grow;
                fill_snapped(pm, hx - h, hy - h, hx + h, hy + h, color);
            } else if let Some(rect) = Rect::from_ltrb(
                cx - d / 2.0 - grow,
                cy - d / 2.0 - grow,
                cx + d / 2.0 + grow,
                cy + d / 2.0 + grow,
            ) {
                pm.fill_path(
                    &PathBuilder::from_rect(rect),
                    &paint_for(color, true),
                    FillRule::Winding,
                    Transform::from_rotate_at(layer.rotation, cx, cy),
                    None,
                );
            }
        }
        Shape::Ring { radius, thickness } => {
            let t = (thickness * s).max(1.0);
            let r = radius * s;
            let outer = r + t / 2.0 + grow;
            let inner = (r - t / 2.0 - grow).max(0.0);
            let mut pb = PathBuilder::new();
            pb.push_circle(cx, cy, outer);
            if inner > 0.0 {
                pb.push_circle(cx, cy, inner);
            }
            if let Some(path) = pb.finish() {
                pm.fill_path(
                    &path,
                    &paint_for(color, true),
                    FillRule::EvenOdd,
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Chevron {
            size,
            thickness,
            gap,
        } => {
            let t = (thickness * s).max(1.0);
            let d = size * s * std::f32::consts::FRAC_1_SQRT_2;
            let g = gap * s;
            let mut pb = PathBuilder::new();
            pb.move_to(cx - d, cy - g + d);
            pb.line_to(cx, cy - g);
            pb.line_to(cx + d, cy - g + d);
            if let Some(path) = pb.finish() {
                let stroke = Stroke {
                    width: t + grow * 2.0,
                    line_join: LineJoin::Miter,
                    ..Stroke::default()
                };
                pm.stroke_path(
                    &path,
                    &paint_for(color, true),
                    &stroke,
                    Transform::from_rotate_at(layer.rotation, cx, cy),
                    None,
                );
            }
        }
    }
}
