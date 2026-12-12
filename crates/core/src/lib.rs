//! Crosshair Z core: the crosshair model, presets, share codes and a software renderer.

pub mod logo;
pub mod model;
pub mod presets;
pub mod random;
pub mod render;
pub mod share;

pub use model::{Color, Crosshair, Layer, Outline, Shape, MAX_LAYERS};
pub use presets::{presets, Category, Preset};
pub use random::randomize;
pub use render::{render, render_sized, Image};

#[cfg(test)]
mod tests {
    use super::*;

    fn simple(shape: Shape) -> Crosshair {
        let mut l = Layer::new(shape);
        l.outline.enabled = false;
        Crosshair::new("t", vec![l])
    }

    #[test]
    fn share_code_round_trips() {
        for p in presets() {
            let code = share::encode(&p.crosshair);
            assert!(code.starts_with("CZ1:"));
            let back = share::decode(&code).unwrap();
            assert_eq!(back, p.crosshair, "preset {}", p.id);
        }
    }

    #[test]
    fn share_code_rejects_garbage() {
        assert_eq!(
            share::decode("hello"),
            Err(share::ShareError::MissingPrefix)
        );
        assert_eq!(
            share::decode("CZ1:***"),
            Err(share::ShareError::BadEncoding)
        );
        assert_eq!(share::decode("CZ1:AAAA"), Err(share::ShareError::BadJson));
    }

    #[test]
    fn imported_values_are_clamped() {
        let json = r#"{"name":"x","opacity":9,"layers":[{"shape":{"type":"dot","size":1e9,"circle":false},"offset_x":-1e9}]}"#;
        let code = format!(
            "CZ1:{}",
            base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, json)
        );
        let ch = share::decode(&code).unwrap();
        assert_eq!(ch.opacity, 1.0);
        assert_eq!(ch.layers[0].offset_x, -200.0);
        assert!(matches!(ch.layers[0].shape, Shape::Dot { size, .. } if size == 100.0));
    }

    #[test]
    fn has_about_thirty_unique_presets_that_render() {
        let ps = presets();
        assert!(ps.len() >= 30, "got {}", ps.len());
        let mut ids: Vec<_> = ps.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), ps.len());
        for cat in Category::ALL {
            assert!(ps.iter().any(|p| p.category == cat), "{cat:?} empty");
        }
        for p in ps {
            let img = render(&p.crosshair, 1.0);
            assert!(img.data.chunks(4).any(|px| px[3] > 0), "{} is blank", p.id);
        }
    }

    #[test]
    fn axis_aligned_lines_are_pixel_crisp() {
        let ch = simple(Shape::default_lines());
        let img = render(&ch, 1.0);
        assert!(
            img.data.chunks(4).all(|px| px[3] == 0 || px[3] == 255),
            "found anti-aliased edge pixels"
        );
        // centre gap is empty, an arm pixel is solid
        let c = img.width / 2;
        assert_eq!(img.pixel(c, c)[3], 0);
        assert_eq!(img.pixel(c + 5, c - 1)[3] | img.pixel(c + 5, c)[3], 255);
    }

    #[test]
    fn lines_are_symmetric() {
        for t in [1.0, 2.0, 3.0, 4.0] {
            let ch = simple(Shape::Lines {
                length: 6.0,
                thickness: t,
                gap: 3.0,
                top: true,
                bottom: true,
                left: true,
                right: true,
                t_style: false,
            });
            let img = render(&ch, 1.0);
            let w = img.width;
            // odd widths centre on a pixel, even widths on a pixel boundary
            let m = |v: u32| if t as u32 % 2 == 1 { w - v } else { w - 1 - v };
            for y in 1..w {
                for x in 1..w {
                    let (a, b) = (img.pixel(x, y)[3], img.pixel(m(x), y)[3]);
                    let (c, d) = (img.pixel(x, y)[3], img.pixel(x, m(y))[3]);
                    assert_eq!(a, b, "t={t} x-mirror at {x},{y}");
                    assert_eq!(c, d, "t={t} y-mirror at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn t_style_hides_top_arm() {
        let mut ch = simple(Shape::default_lines());
        if let Shape::Lines { t_style, .. } = &mut ch.layers[0].shape {
            *t_style = true;
        }
        let img = render(&ch, 1.0);
        let c = img.width / 2;
        let top: u32 = (0..c - 3)
            .map(|y| img.pixel(c, y)[3] as u32 + img.pixel(c - 1, y)[3] as u32)
            .sum();
        let bottom: u32 = (c + 3..img.width)
            .map(|y| img.pixel(c, y)[3] as u32 + img.pixel(c - 1, y)[3] as u32)
            .sum();
        assert_eq!(top, 0);
        assert!(bottom > 0);
    }

    #[test]
    fn rotation_and_offset_move_pixels() {
        let base = render_sized(&simple(Shape::default_dot()), 64, 64, 1.0);
        let mut moved = simple(Shape::default_dot());
        moved.layers[0].offset_x = 10.0;
        let moved = render_sized(&moved, 64, 64, 1.0);
        assert_ne!(base, moved);
        assert!(moved.pixel(42, 32)[3] > 0 || moved.pixel(42, 31)[3] > 0);
        // a 90 degree rotation of a symmetric cross is identical
        let mut rot = simple(Shape::default_lines());
        let a = render_sized(&rot, 64, 64, 1.0);
        rot.layers[0].rotation = 90.0;
        assert_eq!(a, render_sized(&rot, 64, 64, 1.0));
    }

    #[test]
    fn outline_adds_dark_border() {
        let mut ch = simple(Shape::default_dot());
        ch.layers[0].outline.enabled = true;
        let img = render_sized(&ch, 32, 32, 1.0);
        let opaque = img.data.chunks(4).filter(|p| p[3] == 255).count();
        let plain = render_sized(&simple(Shape::default_dot()), 32, 32, 1.0)
            .data
            .chunks(4)
            .filter(|p| p[3] == 255)
            .count();
        assert!(opaque > plain);
    }

    #[test]
    fn opacity_and_hidden_layers() {
        let mut ch = simple(Shape::default_dot());
        ch.opacity = 0.5;
        let img = render_sized(&ch, 16, 16, 1.0);
        let a = img.data.chunks(4).map(|p| p[3]).max().unwrap();
        assert!((126..=129).contains(&a), "alpha {a}");
        ch.layers[0].visible = false;
        let img = render_sized(&ch, 16, 16, 1.0);
        assert!(img.data.chunks(4).all(|p| p[3] == 0));
    }

    #[test]
    fn randomizer_is_deterministic_and_valid() {
        assert_eq!(randomize(7), randomize(7));
        assert_ne!(randomize(7), randomize(8));
        for s in 0..200 {
            let mut c = randomize(s);
            let before = c.clone();
            c.sanitize();
            assert_eq!(c, before);
            assert!(!c.layers.is_empty());
        }
    }

    #[test]
    fn colour_hex_parsing() {
        assert_eq!(Color::from_hex("#ff8000"), Some(Color([255, 128, 0])));
        assert_eq!(Color::from_hex("zzzzzz"), None);
        assert_eq!(Color::from_hex("#fff"), None);
    }
}
