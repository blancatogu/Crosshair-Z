//! Crosshair data model. Everything here is plain serde data.

use serde::{de, Deserialize, Deserializer, Serialize, Serializer};

/// Maximum number of layers a crosshair may contain (also enforced on import).
pub const MAX_LAYERS: usize = 24;

/// An opaque RGB colour, serialised as `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl Color {
    pub const WHITE: Color = Color([255, 255, 255]);
    pub const BLACK: Color = Color([0, 0, 0]);
    pub const GREEN: Color = Color([57, 255, 120]);
    pub const RED: Color = Color([255, 64, 64]);
    pub const CYAN: Color = Color([40, 230, 255]);
    pub const YELLOW: Color = Color([255, 226, 64]);
    pub const MAGENTA: Color = Color([255, 80, 220]);
    pub const ORANGE: Color = Color([255, 150, 40]);

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }

    pub fn from_hex(s: &str) -> Option<Color> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 || !s.is_ascii() {
            return None;
        }
        let v = u32::from_str_radix(s, 16).ok()?;
        Some(Color([(v >> 16) as u8, (v >> 8) as u8, v as u8]))
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Color::from_hex(&s).ok_or_else(|| de::Error::custom("expected a #rrggbb colour"))
    }
}

/// Dark border drawn around a layer's shape.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outline {
    pub enabled: bool,
    pub thickness: f32,
    pub color: Color,
}

impl Default for Outline {
    fn default() -> Self {
        Outline {
            enabled: true,
            thickness: 1.0,
            color: Color::BLACK,
        }
    }
}

/// The geometry of a layer. All lengths are in logical pixels at 100% size.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Shape {
    /// Up to four arms around the centre. `t_style` hides the top arm.
    Lines {
        length: f32,
        thickness: f32,
        gap: f32,
        top: bool,
        bottom: bool,
        left: bool,
        right: bool,
        t_style: bool,
    },
    /// A filled square or circle.
    Dot { size: f32, circle: bool },
    /// A circle outline.
    Ring { radius: f32, thickness: f32 },
    /// A V shape pointing up (rotate the layer to aim it elsewhere).
    Chevron { size: f32, thickness: f32, gap: f32 },
}

impl Shape {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Shape::Lines { .. } => "Lines",
            Shape::Dot { .. } => "Dot",
            Shape::Ring { .. } => "Ring",
            Shape::Chevron { .. } => "Chevron",
        }
    }

    pub fn default_lines() -> Shape {
        Shape::Lines {
            length: 8.0,
            thickness: 2.0,
            gap: 4.0,
            top: true,
            bottom: true,
            left: true,
            right: true,
            t_style: false,
        }
    }

    pub fn default_dot() -> Shape {
        Shape::Dot {
            size: 3.0,
            circle: false,
        }
    }

    pub fn default_ring() -> Shape {
        Shape::Ring {
            radius: 12.0,
            thickness: 2.0,
        }
    }

    pub fn default_chevron() -> Shape {
        Shape::Chevron {
            size: 10.0,
            thickness: 2.0,
            gap: 4.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub color: Color,
    /// 0.0 – 1.0
    pub opacity: f32,
    pub outline: Outline,
    /// Degrees, clockwise.
    pub rotation: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub shape: Shape,
}

impl Default for Layer {
    fn default() -> Self {
        Layer::new(Shape::default_lines())
    }
}

impl Layer {
    pub fn new(shape: Shape) -> Layer {
        Layer {
            name: shape.kind_name().to_string(),
            visible: true,
            color: Color::GREEN,
            opacity: 1.0,
            outline: Outline::default(),
            rotation: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            shape,
        }
    }

    /// Distance from the layer centre to the farthest drawn pixel (logical px).
    fn radius(&self) -> f32 {
        let o = if self.outline.enabled {
            self.outline.thickness
        } else {
            0.0
        };
        let body = match &self.shape {
            Shape::Lines {
                length,
                thickness,
                gap,
                ..
            } => gap + length + thickness,
            Shape::Dot { size, .. } => size * 0.75,
            Shape::Ring { radius, thickness } => radius + thickness * 0.5,
            Shape::Chevron {
                size,
                thickness,
                gap,
            } => gap + size + thickness * 1.5,
        };
        body + o + self.offset_x.abs().max(self.offset_y.abs()) * 1.5
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crosshair {
    pub name: String,
    /// Overall opacity applied on top of each layer's own opacity (0.0 – 1.0).
    pub opacity: f32,
    pub layers: Vec<Layer>,
}

impl Default for Crosshair {
    fn default() -> Self {
        Crosshair {
            name: "Untitled".into(),
            opacity: 1.0,
            layers: vec![Layer::default()],
        }
    }
}

impl Crosshair {
    pub fn new(name: impl Into<String>, layers: Vec<Layer>) -> Crosshair {
        Crosshair {
            name: name.into(),
            opacity: 1.0,
            layers,
        }
    }

    /// Radius (logical px) of a square around the centre that contains every visible layer.
    pub fn bounds_radius(&self) -> f32 {
        self.layers
            .iter()
            .filter(|l| l.visible)
            .map(Layer::radius)
            .fold(4.0, f32::max)
            + 2.0
    }

    /// Clamp every value into a sane range. Applied to anything imported.
    pub fn sanitize(&mut self) {
        fn fix(v: &mut f32, lo: f32, hi: f32, default: f32) {
            *v = if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                default
            };
        }
        self.name = self
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(48)
            .collect();
        fix(&mut self.opacity, 0.0, 1.0, 1.0);
        self.layers.truncate(MAX_LAYERS);
        for l in &mut self.layers {
            l.name = l
                .name
                .chars()
                .filter(|c| !c.is_control())
                .take(32)
                .collect();
            fix(&mut l.opacity, 0.0, 1.0, 1.0);
            fix(&mut l.rotation, -360.0, 360.0, 0.0);
            fix(&mut l.offset_x, -200.0, 200.0, 0.0);
            fix(&mut l.offset_y, -200.0, 200.0, 0.0);
            fix(&mut l.outline.thickness, 0.0, 8.0, 1.0);
            match &mut l.shape {
                Shape::Lines {
                    length,
                    thickness,
                    gap,
                    ..
                } => {
                    fix(length, 0.0, 200.0, 8.0);
                    fix(thickness, 0.5, 40.0, 2.0);
                    fix(gap, -50.0, 200.0, 4.0);
                }
                Shape::Dot { size, .. } => fix(size, 0.5, 100.0, 3.0),
                Shape::Ring { radius, thickness } => {
                    fix(radius, 1.0, 200.0, 12.0);
                    fix(thickness, 0.5, 40.0, 2.0);
                }
                Shape::Chevron {
                    size,
                    thickness,
                    gap,
                } => {
                    fix(size, 1.0, 120.0, 10.0);
                    fix(thickness, 0.5, 40.0, 2.0);
                    fix(gap, -50.0, 200.0, 4.0);
                }
            }
        }
    }
}
