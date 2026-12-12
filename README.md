<p align="center"><img src="docs/logo.png" width="120" alt="Crosshair Z logo"></p>

# Crosshair Z

An open-source crosshair overlay for Windows, written in Rust. Pick or design a crosshair,
and Crosshair Z draws it on top of your game: always on top, click-through, and never
stealing focus.

![Crosshair Z designer](docs/screenshot.png)

> **Not affiliated with Crosshair X or CenterPoint Gaming.** Crosshair Z is an independent,
> clean-room project: it shares no code, images, sounds, presets, names or branding with
> Crosshair X. See [docs/research.md](docs/research.md) for the behaviour notes it was designed from.

## Important limitation

The overlay is an ordinary always-on-top window. It works over **windowed and borderless
(windowed-fullscreen) games only**. A game in *exclusive fullscreen* owns the display, and the
overlay cannot be drawn over it. If your game has a "Borderless" or "Windowed fullscreen"
option, use that. There is no Xbox Game Bar widget mode; the research notes explain why it was
left out.

## Features

- **Overlay:** layered, transparent, topmost, no-activate, click-through Win32 window covering
  the chosen monitor, per-monitor DPI aware, topmost re-asserted every second.
- **30 original presets** in six categories (Classic, Dot, Circle, Tactical, Minimal, Chevron),
  with Discover / Browse / Saved tabs, search, bookmarks, and a randomizer.
- **Designer:** layers (lines with per-arm toggles and T-style, square/round dot, ring, chevron)
  with colour, opacity, outline, rotation and offsets; add, remove, reorder, hide, duplicate;
  a zoomed pixel preview over seven backgrounds. Straight edges are pixel-snapped so they stay crisp.
- **Share codes:** `CZ1:` + base64url of compact JSON. Self-contained and offline; paste one to import.
- **Global hotkeys** (work while the window is hidden): toggle overlay, next/previous saved
  crosshair, nudge up/down/left/right, reset position. All rebindable.
- **Settings:** size, position X/Y with steppers and reset, monitor, overall opacity, profiles,
  start minimized, minimize to tray, launch on startup, and optionally "only when a game window
  is focused" (a window filling its monitor, or a program from your list).
- **Persistence:** JSON files in `%APPDATA%\CrosshairZ\` (`settings`, `profiles`, `saved`, `keybinds`).

Default hotkeys: `Ctrl+Alt+Z` toggle, `Ctrl+Alt+[` / `]` previous/next, `Ctrl+Shift+Alt+Arrows`
nudge, `Ctrl+Shift+Alt+0` reset position.

## Build and run

You need Windows 10/11 and a recent stable [Rust](https://rustup.rs) toolchain.

```
cargo run --release -p crosshair-z
```

Or run `build.bat` to check formatting, lint, test and build in one go; it copies the exe to
`dist\crosshair-z.exe` (`build.bat fast` skips the checks).

Checks used by CI:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Set `CROSSHAIRZ_DATA_DIR` to keep settings somewhere other than `%APPDATA%\CrosshairZ`.
Command-line flags: `--minimized`, `--page <crosshairs|designer|keybinds|randomizer|settings|help>`,
`--export-logo <file.png>`.

## Layout

| Path | What it is |
| --- | --- |
| `crates/core` | Crosshair model, presets, randomizer, share codes, software renderer (`tiny-skia`), logo |
| `crates/app` | The Windows app: overlay window, `egui` UI, hotkeys, tray, persistence |
| `docs/research.md` | Plain-language notes on how Crosshair X behaves |

## License

MIT, see [LICENSE](LICENSE).
