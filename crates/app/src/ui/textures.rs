//! Cache of egui textures for rendered crosshairs.

use crosshair_z_core::{render_sized, Crosshair};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;

#[derive(Default)]
pub struct TexCache {
    map: HashMap<String, TextureHandle>,
}

impl TexCache {
    /// A `cell`x`cell` thumbnail with the crosshair scaled to fit.
    pub fn thumb(&mut self, ctx: &egui::Context, ch: &Crosshair, cell: u32) -> egui::TextureId {
        let key = format!(
            "thumb{cell}|{}",
            serde_json::to_string(ch).unwrap_or_default()
        );
        if self.map.len() > 400 {
            self.map.clear();
        }
        let tex = self.map.entry(key.clone()).or_insert_with(|| {
            let fit = (cell as f32 / 2.0 - 2.0) / ch.bounds_radius();
            let scale = fit.clamp(0.5, 3.0);
            let img = render_sized(ch, cell, cell, scale);
            let ci = ColorImage::from_rgba_unmultiplied(
                [cell as usize, cell as usize],
                &img.to_straight_rgba(),
            );
            ctx.load_texture(key, ci, TextureOptions::LINEAR)
        });
        tex.id()
    }

    /// A 1:1 pixel render (for zooming with nearest-neighbour filtering).
    pub fn pixels(
        &mut self,
        ctx: &egui::Context,
        ch: &Crosshair,
        scale: f32,
    ) -> (egui::TextureId, [usize; 2]) {
        let key = format!(
            "px{scale}|{}",
            serde_json::to_string(ch).unwrap_or_default()
        );
        if self.map.len() > 400 {
            self.map.clear();
        }
        if !self.map.contains_key(&key) {
            let img = crosshair_z_core::render(ch, scale);
            let size = [img.width as usize, img.height as usize];
            let ci = ColorImage::from_rgba_unmultiplied(size, &img.to_straight_rgba());
            self.map.insert(
                key.clone(),
                ctx.load_texture(key.clone(), ci, TextureOptions::NEAREST),
            );
        }
        let tex = &self.map[&key];
        let size = tex.resolution();
        (tex.id(), size)
    }
}
