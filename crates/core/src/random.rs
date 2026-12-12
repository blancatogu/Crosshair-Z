//! Crosshair randomizer. Deterministic for a given seed (small xorshift generator).

use crate::model::{Color, Crosshair, Layer, Outline, Shape};

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        // splitmix the seed so small seeds still give varied streams
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Rng((z ^ (z >> 31)) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn f(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() >> 40) as f32 / (1u64 << 24) as f32 * (hi - lo)
    }

    fn chance(&mut self, p: f32) -> bool {
        self.f(0.0, 1.0) < p
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.next() % items.len() as u64) as usize]
    }
}

const PALETTE: [Color; 8] = [
    Color::GREEN,
    Color::WHITE,
    Color::CYAN,
    Color::YELLOW,
    Color::MAGENTA,
    Color::RED,
    Color::ORANGE,
    Color([140, 160, 255]),
];

pub fn randomize(seed: u64) -> Crosshair {
    let mut r = Rng::new(seed);
    let color = r.pick(&PALETTE);
    let outline = Outline {
        enabled: r.chance(0.8),
        thickness: r.pick(&[1.0, 1.0, 2.0]),
        color: Color::BLACK,
    };
    let mut layers = Vec::new();
    let base = |shape: Shape, color: Color| {
        let mut l = Layer::new(shape);
        l.color = color;
        l.outline = outline;
        l
    };

    match r.next() % 4 {
        0 => {
            layers.push(base(
                Shape::Lines {
                    length: r.f(4.0, 16.0).round(),
                    thickness: r.f(1.0, 4.0).round(),
                    gap: r.f(0.0, 10.0).round(),
                    top: true,
                    bottom: true,
                    left: true,
                    right: true,
                    t_style: r.chance(0.3),
                },
                color,
            ));
        }
        1 => layers.push(base(
            Shape::Ring {
                radius: r.f(6.0, 24.0).round(),
                thickness: r.f(1.0, 4.0).round(),
            },
            color,
        )),
        2 => layers.push(base(
            Shape::Chevron {
                size: r.f(6.0, 18.0).round(),
                thickness: r.f(1.0, 4.0).round(),
                gap: r.f(0.0, 8.0).round(),
            },
            color,
        )),
        _ => layers.push(base(
            Shape::Dot {
                size: r.f(2.0, 8.0).round(),
                circle: r.chance(0.5),
            },
            color,
        )),
    }
    if r.chance(0.6) {
        layers.push(base(
            Shape::Dot {
                size: r.f(1.0, 4.0).round(),
                circle: r.chance(0.5),
            },
            r.pick(&PALETTE),
        ));
    }
    if r.chance(0.25) {
        let mut l = base(
            Shape::Ring {
                radius: r.f(14.0, 30.0).round(),
                thickness: 1.0,
            },
            r.pick(&PALETTE),
        );
        l.opacity = 0.7;
        layers.push(l);
    }
    let mut ch = Crosshair::new(format!("Random {:04}", seed % 10_000), layers);
    ch.sanitize();
    ch
}
