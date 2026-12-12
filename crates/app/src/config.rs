//! Persistent configuration: JSON files in `%APPDATA%\CrosshairZ\`.

use crosshair_z_core::{Crosshair, Layer, Shape};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Things a global hotkey (or the keybinds page) can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    ToggleOverlay,
    NextCrosshair,
    PrevCrosshair,
    NudgeUp,
    NudgeDown,
    NudgeLeft,
    NudgeRight,
    ResetPosition,
}

impl Action {
    pub const ALL: [Action; 8] = [
        Action::ToggleOverlay,
        Action::NextCrosshair,
        Action::PrevCrosshair,
        Action::NudgeUp,
        Action::NudgeDown,
        Action::NudgeLeft,
        Action::NudgeRight,
        Action::ResetPosition,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Action::ToggleOverlay => "toggle_overlay",
            Action::NextCrosshair => "next_crosshair",
            Action::PrevCrosshair => "prev_crosshair",
            Action::NudgeUp => "nudge_up",
            Action::NudgeDown => "nudge_down",
            Action::NudgeLeft => "nudge_left",
            Action::NudgeRight => "nudge_right",
            Action::ResetPosition => "reset_position",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Action::ToggleOverlay => "Toggle overlay",
            Action::NextCrosshair => "Next saved crosshair",
            Action::PrevCrosshair => "Previous saved crosshair",
            Action::NudgeUp => "Nudge up",
            Action::NudgeDown => "Nudge down",
            Action::NudgeLeft => "Nudge left",
            Action::NudgeRight => "Nudge right",
            Action::ResetPosition => "Reset position",
        }
    }

    fn default_bind(self) -> &'static str {
        match self {
            Action::ToggleOverlay => "ctrl+alt+KeyZ",
            Action::NextCrosshair => "ctrl+alt+BracketRight",
            Action::PrevCrosshair => "ctrl+alt+BracketLeft",
            Action::NudgeUp => "ctrl+shift+alt+ArrowUp",
            Action::NudgeDown => "ctrl+shift+alt+ArrowDown",
            Action::NudgeLeft => "ctrl+shift+alt+ArrowLeft",
            Action::NudgeRight => "ctrl+shift+alt+ArrowRight",
            Action::ResetPosition => "ctrl+shift+alt+Digit0",
        }
    }
}

/// Action id -> hotkey string such as `ctrl+alt+KeyZ`. Missing or empty means unbound.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keybinds {
    pub binds: BTreeMap<String, String>,
}

impl Default for Keybinds {
    fn default() -> Self {
        Keybinds {
            binds: Action::ALL
                .iter()
                .map(|a| (a.id().to_string(), a.default_bind().to_string()))
                .collect(),
        }
    }
}

impl Keybinds {
    pub fn get(&self, a: Action) -> &str {
        self.binds.get(a.id()).map(String::as_str).unwrap_or("")
    }

    pub fn set(&mut self, a: Action, v: String) {
        self.binds.insert(a.id().to_string(), v);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub overlay_enabled: bool,
    /// Device name of the chosen monitor, `None` = primary.
    pub monitor: Option<String>,
    pub start_minimized: bool,
    pub minimize_to_tray: bool,
    pub launch_on_startup: bool,
    pub game_only: bool,
    /// Extra executable names (comma separated) that count as a game, e.g. `game.exe`.
    pub game_exes: String,
    pub nudge_step: i32,
    pub active_profile: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            overlay_enabled: true,
            monitor: None,
            start_minimized: false,
            minimize_to_tray: true,
            launch_on_startup: false,
            game_only: false,
            game_exes: String::new(),
            nudge_step: 1,
            active_profile: 0,
        }
    }
}

/// A crosshair plus how it is placed on screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub crosshair: Crosshair,
    /// Size multiplier, 1.0 = 100%.
    pub size: f32,
    pub pos_x: i32,
    pub pos_y: i32,
    /// Overall overlay opacity, 0.0 – 1.0.
    pub opacity: f32,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            name: "Default".into(),
            crosshair: Crosshair::new(
                "Default",
                vec![{
                    let mut l = Layer::new(Shape::default_lines());
                    l.name = "Cross".into();
                    l
                }],
            ),
            size: 1.0,
            pos_x: 0,
            pos_y: 0,
            opacity: 1.0,
        }
    }
}

impl Profile {
    pub fn sanitize(&mut self) {
        self.name.truncate(40);
        self.size = if self.size.is_finite() {
            self.size.clamp(0.25, 6.0)
        } else {
            1.0
        };
        self.pos_x = self.pos_x.clamp(-8000, 8000);
        self.pos_y = self.pos_y.clamp(-8000, 8000);
        self.opacity = if self.opacity.is_finite() {
            self.opacity.clamp(0.05, 1.0)
        } else {
            1.0
        };
        self.crosshair.sanitize();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub crosshairs: Vec<Crosshair>,
    /// Ids of bookmarked built-in presets.
    pub bookmarks: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub settings: Settings,
    pub profiles: Vec<Profile>,
    pub saved: Saved,
    pub keybinds: Keybinds,
}

#[derive(Serialize, Deserialize)]
struct ProfilesFile {
    profiles: Vec<Profile>,
}

pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("CROSSHAIRZ_DATA_DIR") {
        return PathBuf::from(d);
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("CrosshairZ")
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("ignoring unreadable {}: {e}", path.display());
            // keep the broken file around instead of silently overwriting it
            let _ = std::fs::rename(path, path.with_extension("json.bad"));
            None
        }
    }
}

/// Write via a temp file so a crash never leaves a half-written config.
fn write_json<T: Serialize>(path: &Path, v: &T) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(v).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

impl Store {
    pub fn load_from(dir: &Path) -> Store {
        let settings: Settings = read_json(&dir.join("settings.json")).unwrap_or_default();
        let mut profiles = read_json::<ProfilesFile>(&dir.join("profiles.json"))
            .map(|f| f.profiles)
            .unwrap_or_default();
        let saved: Saved = read_json(&dir.join("saved.json")).unwrap_or_default();
        let keybinds: Keybinds = read_json(&dir.join("keybinds.json")).unwrap_or_default();
        if profiles.is_empty() {
            profiles.push(Profile::default());
        }
        profiles.iter_mut().for_each(Profile::sanitize);
        let mut store = Store {
            settings,
            profiles,
            saved,
            keybinds,
        };
        store
            .saved
            .crosshairs
            .iter_mut()
            .for_each(Crosshair::sanitize);
        store.settings.nudge_step = store.settings.nudge_step.clamp(1, 50);
        store.settings.active_profile = store
            .settings
            .active_profile
            .min(store.profiles.len().saturating_sub(1));
        store
    }

    pub fn save_to(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        write_json(&dir.join("settings.json"), &self.settings)?;
        write_json(
            &dir.join("profiles.json"),
            &ProfilesFile {
                profiles: self.profiles.clone(),
            },
        )?;
        write_json(&dir.join("saved.json"), &self.saved)?;
        write_json(&dir.join("keybinds.json"), &self.keybinds)
    }

    pub fn profile(&self) -> &Profile {
        &self.profiles[self.settings.active_profile]
    }

    pub fn profile_mut(&mut self) -> &mut Profile {
        let i = self.settings.active_profile;
        &mut self.profiles[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("czt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn store_round_trips_through_disk() {
        let dir = temp("rt");
        let mut s = Store::load_from(&dir);
        assert_eq!(s.profiles.len(), 1);
        s.settings.game_only = true;
        s.profile_mut().pos_x = 12;
        s.saved.bookmarks.push("dot-pin".into());
        s.keybinds.set(Action::ToggleOverlay, "ctrl+F5".into());
        s.save_to(&dir).unwrap();
        assert_eq!(Store::load_from(&dir), s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_file_falls_back_to_defaults() {
        let dir = temp("bad");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.json"), "{ nope").unwrap();
        let s = Store::load_from(&dir);
        assert_eq!(s.settings, Settings::default());
        assert!(dir.join("settings.json.bad").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let dir = temp("clamp");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("profiles.json"),
            r#"{"profiles":[{"name":"x","size":999,"pos_x":999999,"opacity":0}]}"#,
        )
        .unwrap();
        let p = Store::load_from(&dir).profiles[0].clone();
        assert_eq!((p.size, p.pos_x, p.opacity), (6.0, 8000, 0.05));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_action_has_a_default_bind() {
        let k = Keybinds::default();
        for a in Action::ALL {
            assert!(!k.get(a).is_empty(), "{a:?}");
        }
    }
}
