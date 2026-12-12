//! Randomizer page: open a "case" of random crosshairs. A strip of cards scrolls past a
//! centre marker, slows down and lands on the winner.

use super::textures::TexCache;
use super::theme;
use super::UiState;
use crate::state::AppState;
use crosshair_z_core::{randomize, share, Crosshair};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2};

const ITEM_W: f32 = 132.0;
const GAP: f32 = 8.0;
const STRIP_H: f32 = 184.0;
const TOTAL: usize = 64;
const WINNER: usize = 52;
const SPIN_SECS: f64 = 6.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    fn from_roll(r: u64) -> Rarity {
        match r % 1000 {
            0..=549 => Rarity::Common,
            550..=829 => Rarity::Uncommon,
            830..=949 => Rarity::Rare,
            950..=989 => Rarity::Epic,
            _ => Rarity::Legendary,
        }
    }

    fn color(self) -> Color32 {
        match self {
            Rarity::Common => Color32::from_rgb(75, 105, 255),
            Rarity::Uncommon => Color32::from_rgb(136, 71, 255),
            Rarity::Rare => Color32::from_rgb(211, 44, 230),
            Rarity::Epic => Color32::from_rgb(235, 75, 75),
            Rarity::Legendary => Color32::from_rgb(255, 205, 40),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Legendary => "Legendary",
        }
    }
}

type Item = (Crosshair, Rarity);

struct Strip {
    items: Vec<Item>,
    /// Scroll distance (px) that puts the winning card under the marker.
    target: f32,
    start: f64,
    duration: f64,
    /// Index of the winning card, `None` for the idle preview strip.
    winner: Option<usize>,
    done: bool,
}

impl Strip {
    fn offset(&self, now: f64) -> f32 {
        if self.done {
            return self.target;
        }
        let p = ((now - self.start) / self.duration).clamp(0.0, 1.0) as f32;
        // ease-out quintic: fast start, long slow crawl at the end
        self.target * (1.0 - (1.0 - p).powi(5))
    }
}

#[derive(Default)]
pub struct PageState {
    strip: Option<Strip>,
    current: Option<Item>,
    history: Vec<Item>,
    counter: u64,
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn make_item(s: u64) -> Item {
    (randomize(s), Rarity::from_roll(mix(s ^ 0xA5A5)))
}

fn item_center(i: usize) -> f32 {
    i as f32 * (ITEM_W + GAP) + ITEM_W / 2.0
}

fn idle_strip(base: u64) -> Strip {
    Strip {
        items: (0..TOTAL as u64).map(|i| make_item(base + i)).collect(),
        target: item_center(TOTAL / 2),
        start: 0.0,
        duration: 1.0,
        winner: None,
        done: true,
    }
}

fn start_roll(rz: &mut PageState, now: f64) {
    rz.counter += 1;
    let base = seed().wrapping_add(rz.counter.wrapping_mul(7919));
    let items: Vec<Item> = (0..TOTAL as u64).map(|i| make_item(base + i)).collect();
    // land somewhere inside the winning card, not always dead centre
    let jitter = ((mix(base) % 1000) as f32 / 1000.0 - 0.5) * ITEM_W * 0.8;
    rz.strip = Some(Strip {
        target: item_center(WINNER) + jitter,
        items,
        start: now,
        duration: SPIN_SECS,
        winner: Some(WINNER),
        done: false,
    });
}

/// Move a finished spin's winner into `current`.
fn settle(rz: &mut PageState) {
    let Some(strip) = rz.strip.as_mut() else {
        return;
    };
    strip.done = true;
    if let Some(w) = strip.winner {
        let item = strip.items[w].clone();
        if let Some(prev) = rz.current.replace(item) {
            rz.history.insert(0, prev);
            rz.history.truncate(11);
        }
    }
}

pub fn show(ui: &mut egui::Ui, u: &mut UiState, st: &mut AppState) {
    theme::heading(ui, "Randomizer");
    theme::muted(ui, "Open a case of random crosshairs and see what you get.");
    ui.add_space(8.0);

    let now = ui.input(|i| i.time);
    if u.randomizer.strip.is_none() {
        u.randomizer.strip = Some(idle_strip(seed()));
    }
    let spinning = u
        .randomizer
        .strip
        .as_ref()
        .is_some_and(|s| !s.done && now - s.start < s.duration);
    // a spin that has run its course: reveal the winner
    if u.randomizer
        .strip
        .as_ref()
        .is_some_and(|s| !s.done && s.winner.is_some() && now - s.start >= s.duration)
    {
        settle(&mut u.randomizer);
    }

    ui.horizontal(|ui| {
        let label = if spinning { "Opening..." } else { "Open case" };
        let btn = egui::Button::new(
            RichText::new(label)
                .size(16.0)
                .strong()
                .color(Color32::from_rgb(8, 20, 24)),
        )
        .fill(if spinning {
            theme::ACCENT_DIM
        } else {
            theme::ACCENT
        })
        .min_size(Vec2::new(150.0, 40.0));
        if ui.add_enabled(!spinning, btn).clicked() {
            start_roll(&mut u.randomizer, now);
        }
        if spinning && ui.button("Skip").clicked() {
            settle(&mut u.randomizer);
        }
    });
    ui.add_space(6.0);

    {
        let rz = &u.randomizer;
        if let Some(strip) = &rz.strip {
            draw_strip(ui, &mut u.tex, strip, now);
        }
    }
    if spinning {
        ui.ctx().request_repaint();
    }
    ui.add_space(10.0);

    if let Some((ch, rarity)) = u.randomizer.current.clone() {
        result_card(ui, u, st, &ch, rarity);
    }

    if !u.randomizer.history.is_empty() {
        theme::section(ui, "Earlier drops");
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            for (i, (ch, rarity)) in u.randomizer.history.iter().enumerate() {
                let id = u.tex.thumb(ui.ctx(), ch, 72);
                let resp = ui.add(
                    egui::Button::image((id, Vec2::splat(72.0)))
                        .stroke(egui::Stroke::new(1.5, rarity.color())),
                );
                if resp.on_hover_text(&ch.name).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            let rz = &mut u.randomizer;
            let item = rz.history.remove(i);
            if let Some(prev) = rz.current.replace(item) {
                rz.history.insert(0, prev);
            }
        }
    }
}

fn result_card(
    ui: &mut egui::Ui,
    u: &mut UiState,
    st: &mut AppState,
    ch: &Crosshair,
    rarity: Rarity,
) {
    theme::card_frame()
        .stroke(egui::Stroke::new(1.5, rarity.color()))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let id = u.tex.thumb(ui.ctx(), ch, 160);
                egui::Frame::new()
                    .fill(Color32::from_rgb(20, 21, 25))
                    .corner_radius(10)
                    .show(ui, |ui| ui.image((id, Vec2::splat(160.0))));
                ui.vertical(|ui| {
                    ui.label(RichText::new(rarity.label()).color(rarity.color()).strong());
                    ui.label(RichText::new(&ch.name).strong().size(20.0));
                    ui.label(format!("{} layer(s)", ch.layers.len()));
                    ui.add_space(8.0);
                    if theme::primary_button(ui, "Use now").clicked() {
                        st.store.profile_mut().crosshair = ch.clone();
                    }
                    if ui.button("Save to library").clicked() {
                        if !st.store.saved.crosshairs.contains(ch) {
                            st.store.saved.crosshairs.push(ch.clone());
                        }
                        st.set_status("Saved to your library");
                    }
                    if ui.button("Copy share code").clicked() {
                        ui.ctx().copy_text(share::encode(ch));
                        st.set_status("Share code copied");
                    }
                });
            });
        });
}

/// The scrolling case strip with a centre marker and faded edges.
fn draw_strip(ui: &mut egui::Ui, tex: &mut TexCache, strip: &Strip, now: f64) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), STRIP_H),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 12, Color32::from_rgb(14, 15, 18));

    let offset = strip.offset(now);
    let cx = rect.center().x;
    let card_h = STRIP_H - 28.0;
    for (i, (ch, rarity)) in strip.items.iter().enumerate() {
        let x = cx + item_center(i) - offset;
        if x + ITEM_W / 2.0 < rect.left() || x - ITEM_W / 2.0 > rect.right() {
            continue;
        }
        let card = Rect::from_center_size(Pos2::new(x, rect.center().y), Vec2::new(ITEM_W, card_h));
        let color = rarity.color();
        let won = strip.done && strip.winner == Some(i);
        painter.rect_filled(card, 8, theme::CARD);
        // rarity glow rising from the bottom edge
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(card.left(), card.bottom() - 36.0),
                card.right_bottom(),
            ),
            egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: 8,
                se: 8,
            },
            color.gamma_multiply(0.22),
        );
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(card.left(), card.bottom() - 4.0),
                card.right_bottom(),
            ),
            egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: 8,
                se: 8,
            },
            color,
        );
        if won {
            painter.rect_stroke(
                card,
                8,
                egui::Stroke::new(2.0, color),
                egui::StrokeKind::Inside,
            );
        }
        let id = tex.thumb(ui.ctx(), ch, 96);
        painter.image(
            id,
            Rect::from_center_size(card.center() - Vec2::new(0.0, 12.0), Vec2::splat(96.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(card.center().x, card.bottom() - 14.0),
            egui::Align2::CENTER_CENTER,
            &ch.name,
            egui::FontId::proportional(12.0),
            Color32::from_gray(225),
        );
    }

    // soft fades at both ends
    let fade = 90.0;
    for left in [true, false] {
        let (x0, x1) = if left {
            (rect.left(), rect.left() + fade)
        } else {
            (rect.right() - fade, rect.right())
        };
        let (c0, c1) = if left {
            (theme::BG, Color32::TRANSPARENT)
        } else {
            (Color32::TRANSPARENT, theme::BG)
        };
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(Pos2::new(x0, rect.top()), c0);
        mesh.colored_vertex(Pos2::new(x1, rect.top()), c1);
        mesh.colored_vertex(Pos2::new(x1, rect.bottom()), c1);
        mesh.colored_vertex(Pos2::new(x0, rect.bottom()), c0);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(mesh));
    }

    // centre marker
    let gold = Color32::from_rgb(255, 205, 40);
    painter.line_segment(
        [
            Pos2::new(cx, rect.top() + 6.0),
            Pos2::new(cx, rect.bottom() - 6.0),
        ],
        egui::Stroke::new(2.0, gold),
    );
    for (y, dir) in [(rect.top(), 1.0), (rect.bottom(), -1.0)] {
        painter.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(cx - 9.0, y),
                Pos2::new(cx + 9.0, y),
                Pos2::new(cx, y + 11.0 * dir),
            ],
            gold,
            egui::Stroke::NONE,
        ));
    }
}
