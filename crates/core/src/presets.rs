//! Built-in presets. All designs here are original to Crosshair Z.

use crate::model::{Color, Crosshair, Layer, Outline, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Classic,
    Dot,
    Circle,
    Tactical,
    Minimal,
    Chevron,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Classic,
        Category::Dot,
        Category::Circle,
        Category::Tactical,
        Category::Minimal,
        Category::Chevron,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Classic => "Classic",
            Category::Dot => "Dot",
            Category::Circle => "Circle",
            Category::Tactical => "Tactical",
            Category::Minimal => "Minimal",
            Category::Chevron => "Chevron",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Preset {
    /// Stable identifier, safe to store in settings.
    pub id: &'static str,
    pub category: Category,
    pub crosshair: Crosshair,
}

fn layer(shape: Shape, color: Color) -> Layer {
    let mut l = Layer::new(shape);
    l.color = color;
    l
}

fn no_outline(mut l: Layer) -> Layer {
    l.outline = Outline {
        enabled: false,
        ..l.outline
    };
    l
}

fn lines(len: f32, th: f32, gap: f32, color: Color) -> Layer {
    layer(
        Shape::Lines {
            length: len,
            thickness: th,
            gap,
            top: true,
            bottom: true,
            left: true,
            right: true,
            t_style: false,
        },
        color,
    )
}

fn t_lines(len: f32, th: f32, gap: f32, color: Color) -> Layer {
    layer(
        Shape::Lines {
            length: len,
            thickness: th,
            gap,
            top: true,
            bottom: true,
            left: true,
            right: true,
            t_style: true,
        },
        color,
    )
}

fn dot(size: f32, circle: bool, color: Color) -> Layer {
    layer(Shape::Dot { size, circle }, color)
}

fn ring(radius: f32, th: f32, color: Color) -> Layer {
    layer(
        Shape::Ring {
            radius,
            thickness: th,
        },
        color,
    )
}

fn chevron(size: f32, th: f32, gap: f32, color: Color) -> Layer {
    layer(
        Shape::Chevron {
            size,
            thickness: th,
            gap,
        },
        color,
    )
}

fn rotated(mut l: Layer, deg: f32) -> Layer {
    l.rotation = deg;
    l
}

fn faded(mut l: Layer, opacity: f32) -> Layer {
    l.opacity = opacity;
    l
}

fn preset(id: &'static str, name: &str, category: Category, layers: Vec<Layer>) -> Preset {
    Preset {
        id,
        category,
        crosshair: Crosshair::new(name, layers),
    }
}

const ICE: Color = Color([150, 220, 255]);
const LIME: Color = Color([190, 255, 60]);
const PINK: Color = Color([255, 120, 190]);
const VIOLET: Color = Color([170, 120, 255]);

/// The ~30 built-in presets.
pub fn presets() -> Vec<Preset> {
    use Category::*;
    let (g, w, c, y, r, m, o) = (
        Color::GREEN,
        Color::WHITE,
        Color::CYAN,
        Color::YELLOW,
        Color::RED,
        Color::MAGENTA,
        Color::ORANGE,
    );
    vec![
        // Classic
        preset(
            "classic-green",
            "Verdant Cross",
            Classic,
            vec![lines(8.0, 2.0, 4.0, g)],
        ),
        preset(
            "classic-white",
            "Chalk Cross",
            Classic,
            vec![lines(10.0, 2.0, 5.0, w)],
        ),
        preset(
            "classic-wide",
            "Wide Open",
            Classic,
            vec![lines(12.0, 2.0, 10.0, c)],
        ),
        preset(
            "classic-centered",
            "Cross & Pin",
            Classic,
            vec![lines(7.0, 2.0, 4.0, y), dot(2.0, false, r)],
        ),
        preset(
            "classic-thick",
            "Heavy Plus",
            Classic,
            vec![lines(9.0, 4.0, 3.0, o)],
        ),
        // Dot
        preset("dot-pin", "Pinpoint", Dot, vec![dot(2.0, false, g)]),
        preset("dot-bead", "Bead", Dot, vec![dot(5.0, true, r)]),
        preset("dot-pearl", "Pearl", Dot, vec![dot(4.0, true, w)]),
        preset(
            "dot-halo",
            "Halo Dot",
            Dot,
            vec![dot(3.0, true, c), faded(ring(7.0, 1.0, c), 0.6)],
        ),
        preset("dot-block", "Block", Dot, vec![dot(6.0, false, m)]),
        // Circle
        preset("circle-ring", "Hoop", Circle, vec![ring(14.0, 2.0, g)]),
        preset(
            "circle-ring-dot",
            "Ring & Seed",
            Circle,
            vec![ring(12.0, 2.0, c), dot(2.0, true, c)],
        ),
        preset(
            "circle-double",
            "Twin Orbit",
            Circle,
            vec![ring(8.0, 1.0, w), ring(18.0, 1.0, ICE)],
        ),
        preset(
            "circle-ticks",
            "Dial",
            Circle,
            vec![ring(16.0, 1.0, y), lines(5.0, 2.0, 16.0, y)],
        ),
        preset(
            "circle-thin",
            "Halo Thin",
            Circle,
            vec![
                no_outline(faded(ring(22.0, 1.0, w), 0.85)),
                dot(1.0, false, w),
            ],
        ),
        // Tactical
        preset(
            "tac-t",
            "T-Frame",
            Tactical,
            vec![t_lines(9.0, 2.0, 4.0, g)],
        ),
        preset(
            "tac-t-dot",
            "T-Frame Pin",
            Tactical,
            vec![t_lines(9.0, 2.0, 5.0, LIME), dot(2.0, false, LIME)],
        ),
        preset(
            "tac-broken",
            "Broken Square",
            Tactical,
            vec![
                lines(6.0, 2.0, 8.0, w),
                rotated(lines(3.0, 2.0, 12.0, ICE), 45.0),
            ],
        ),
        preset(
            "tac-long",
            "Long Rifle",
            Tactical,
            vec![lines(24.0, 1.0, 6.0, c), dot(2.0, true, c)],
        ),
        preset(
            "tac-diag",
            "Saltire",
            Tactical,
            vec![rotated(lines(7.0, 2.0, 3.0, r), 45.0)],
        ),
        // Minimal
        preset(
            "min-ticks",
            "Ticks",
            Minimal,
            vec![no_outline(lines(3.0, 1.0, 6.0, w))],
        ),
        preset(
            "min-hair",
            "Hairline",
            Minimal,
            vec![no_outline(lines(14.0, 1.0, 3.0, g))],
        ),
        preset(
            "min-corners",
            "Corners",
            Minimal,
            vec![rotated(no_outline(lines(4.0, 1.0, 9.0, y)), 45.0)],
        ),
        preset(
            "min-speck",
            "Speck",
            Minimal,
            vec![no_outline(dot(1.0, false, w))],
        ),
        preset(
            "min-whisper",
            "Whisper",
            Minimal,
            vec![no_outline(faded(lines(6.0, 1.0, 5.0, PINK), 0.7))],
        ),
        // Chevron
        preset("chev-up", "Peak", Chevron, vec![chevron(9.0, 2.0, 2.0, g)]),
        preset(
            "chev-dot",
            "Peak & Pin",
            Chevron,
            vec![chevron(10.0, 2.0, 5.0, r), dot(2.0, false, r)],
        ),
        preset(
            "chev-down",
            "Dive",
            Chevron,
            vec![rotated(chevron(9.0, 3.0, 3.0, VIOLET), 180.0)],
        ),
        preset(
            "chev-stack",
            "Double Stripe",
            Chevron,
            vec![chevron(8.0, 2.0, 0.0, c), chevron(8.0, 2.0, 6.0, c)],
        ),
        preset(
            "chev-quad",
            "Four Wings",
            Chevron,
            vec![
                chevron(6.0, 2.0, 8.0, o),
                rotated(chevron(6.0, 2.0, 8.0, o), 90.0),
                rotated(chevron(6.0, 2.0, 8.0, o), 180.0),
                rotated(chevron(6.0, 2.0, 8.0, o), 270.0),
            ],
        ),
    ]
}
