//! Global hotkey registration (`global-hotkey` crate).

use crate::config::{Action, Keybinds};
use global_hotkey::hotkey::HotKey;
use global_hotkey::GlobalHotKeyManager;
use std::collections::HashMap;
use std::str::FromStr;

pub struct Hotkeys {
    manager: Option<GlobalHotKeyManager>,
    registered: Vec<HotKey>,
}

impl Hotkeys {
    /// Must be created on the thread that runs the window message loop.
    pub fn new() -> Hotkeys {
        let manager = match GlobalHotKeyManager::new() {
            Ok(m) => Some(m),
            Err(e) => {
                eprintln!("global hotkeys unavailable: {e}");
                None
            }
        };
        Hotkeys {
            manager,
            registered: Vec::new(),
        }
    }

    /// Replace all registrations with `binds`. Returns the id map and per-action errors.
    pub fn apply(&mut self, binds: &Keybinds) -> (HashMap<u32, Action>, Vec<(Action, String)>) {
        let mut ids = HashMap::new();
        let mut errors = Vec::new();
        let Some(mgr) = &self.manager else {
            return (ids, vec![]);
        };
        let _ = mgr.unregister_all(&self.registered);
        self.registered.clear();
        for action in Action::ALL {
            let text = binds.get(action);
            if text.is_empty() {
                continue;
            }
            match HotKey::from_str(text) {
                Ok(hk) => match mgr.register(hk) {
                    Ok(()) => {
                        ids.insert(hk.id(), action);
                        self.registered.push(hk);
                    }
                    Err(e) => errors.push((
                        action,
                        format!("{} could not be registered: {e}", pretty(text)),
                    )),
                },
                Err(e) => errors.push((action, format!("invalid hotkey '{text}': {e}"))),
            }
        }
        (ids, errors)
    }
}

/// `ctrl+alt+KeyZ` -> `Ctrl + Alt + Z`
pub fn pretty(bind: &str) -> String {
    if bind.is_empty() {
        return "Not set".into();
    }
    bind.split('+')
        .map(|p| match p {
            "ctrl" | "control" => "Ctrl".to_string(),
            "alt" => "Alt".into(),
            "shift" => "Shift".into(),
            "super" | "meta" | "cmd" => "Win".into(),
            k => {
                if let Some(c) = k.strip_prefix("Key").filter(|c| c.len() == 1) {
                    c.to_string()
                } else if let Some(d) = k.strip_prefix("Digit") {
                    d.to_string()
                } else if let Some(a) = k.strip_prefix("Arrow") {
                    a.to_string()
                } else {
                    match k {
                        "BracketLeft" => "[".into(),
                        "BracketRight" => "]".into(),
                        "Minus" => "-".into(),
                        "Equal" => "=".into(),
                        "Comma" => ",".into(),
                        "Period" => ".".into(),
                        "Slash" => "/".into(),
                        "Backslash" => "\\".into(),
                        "Semicolon" => ";".into(),
                        "Quote" => "'".into(),
                        "Backquote" => "`".into(),
                        other => other.to_string(),
                    }
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

/// Translate an egui key press into the code name `HotKey::from_str` understands.
pub fn code_name(key: eframe::egui::Key) -> Option<String> {
    use eframe::egui::Key;
    let name = key.name();
    if name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) {
        return Some(format!("Key{}", name.to_ascii_uppercase()));
    }
    if let Some(d) = name.strip_prefix("Num").filter(|d| d.len() == 1) {
        return Some(format!("Digit{d}"));
    }
    if name.starts_with('F') && name[1..].chars().all(|c| c.is_ascii_digit()) && name.len() > 1 {
        return Some(name.to_string());
    }
    Some(
        match key {
            Key::ArrowUp => "ArrowUp",
            Key::ArrowDown => "ArrowDown",
            Key::ArrowLeft => "ArrowLeft",
            Key::ArrowRight => "ArrowRight",
            Key::Home => "Home",
            Key::End => "End",
            Key::PageUp => "PageUp",
            Key::PageDown => "PageDown",
            Key::Insert => "Insert",
            Key::Delete => "Delete",
            Key::Space => "Space",
            Key::Tab => "Tab",
            Key::Enter => "Enter",
            Key::Minus => "Minus",
            Key::Equals => "Equal",
            Key::OpenBracket => "BracketLeft",
            Key::CloseBracket => "BracketRight",
            Key::Backslash => "Backslash",
            Key::Semicolon => "Semicolon",
            Key::Comma => "Comma",
            Key::Period => "Period",
            Key::Slash => "Slash",
            Key::Backtick => "Backquote",
            Key::Quote => "Quote",
            _ => return None,
        }
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_binds_parse() {
        for a in Action::ALL {
            let k = Keybinds::default();
            assert!(HotKey::from_str(k.get(a)).is_ok(), "{a:?}: {}", k.get(a));
        }
    }

    #[test]
    fn pretty_names() {
        assert_eq!(pretty("ctrl+alt+KeyZ"), "Ctrl + Alt + Z");
        assert_eq!(pretty("ctrl+shift+alt+ArrowUp"), "Ctrl + Shift + Alt + Up");
        assert_eq!(pretty(""), "Not set");
    }
}
