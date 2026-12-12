//! The Crosshair Z logo, drawn procedurally: a dark tile, a ring with four ticks and a Z.

use crate::render::Image;
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

fn paint(r: u8, g: u8, b: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(r, g, b, 255);
    p.anti_alias = true;
    p
}

pub fn render(size: u32) -> Image {
    let size = size.max(16);
    let s = size as f32;
    let mut pm = Pixmap::new(size, size).expect("non-zero size");

    // rounded square tile
    let r = s * 0.22;
    let mut pb = PathBuilder::new();
    pb.move_to(r, 0.0);
    pb.line_to(s - r, 0.0);
    pb.quad_to(s, 0.0, s, r);
    pb.line_to(s, s - r);
    pb.quad_to(s, s, s - r, s);
    pb.line_to(r, s);
    pb.quad_to(0.0, s, 0.0, s - r);
    pb.line_to(0.0, r);
    pb.quad_to(0.0, 0.0, r, 0.0);
    pb.close();
    let tile = pb.finish().expect("tile path");
    pm.fill_path(
        &tile,
        &paint(15, 18, 26),
        tiny_skia::FillRule::Winding,
        Transform::identity(),
        None,
    );

    let c = s / 2.0;
    let cyan = paint(40, 224, 255);

    // ring
    let mut pb = PathBuilder::new();
    pb.push_circle(c, c, s * 0.30);
    let ring = pb.finish().expect("ring path");
    pm.stroke_path(
        &ring,
        &cyan,
        &Stroke {
            width: s * 0.055,
            ..Stroke::default()
        },
        Transform::identity(),
        None,
    );

    // four ticks pointing at the centre
    let tick = Stroke {
        width: s * 0.055,
        line_cap: LineCap::Butt,
        ..Stroke::default()
    };
    for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
        let mut pb = PathBuilder::new();
        pb.move_to(c + dx * s * 0.20, c + dy * s * 0.20);
        pb.line_to(c + dx * s * 0.42, c + dy * s * 0.42);
        pm.stroke_path(
            &pb.finish().expect("tick path"),
            &cyan,
            &tick,
            Transform::identity(),
            None,
        );
    }

    // the Z
    let mut pb = PathBuilder::new();
    pb.move_to(c - s * 0.13, c - s * 0.13);
    pb.line_to(c + s * 0.13, c - s * 0.13);
    pb.line_to(c - s * 0.13, c + s * 0.13);
    pb.line_to(c + s * 0.13, c + s * 0.13);
    pm.stroke_path(
        &pb.finish().expect("z path"),
        &paint(245, 248, 255),
        &Stroke {
            width: s * 0.07,
            line_join: LineJoin::Miter,
            line_cap: LineCap::Square,
            ..Stroke::default()
        },
        Transform::identity(),
        None,
    );

    Image {
        width: size,
        height: size,
        data: pm.take(),
    }
}
