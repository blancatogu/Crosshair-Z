# Research notes: how Crosshair X behaves

These notes describe the *behaviour* of the Windows app Crosshair X, as observed by
inspecting a locally installed copy with [rea](https://github.com/morluto/rea) (static
analysis and extraction of the packaged app; the app was never modified). They are written
in plain language so Crosshair Z can be designed from scratch.

**Clean-room rules.** No Crosshair X code, decompiled code, images, icons, sounds, presets,
names or branding were copied into this repository. Crosshair Z has its own name, logo,
presets, data model and share-code format. Where Crosshair Z does something differently, that
is stated in the *What Crosshair Z does* paragraphs.

**Method and limits.** Crosshair X is an Electron application (a Chromium window shell with a
web UI). rea identified it as such, inventoried its packaged archive (about 9,500 files, mostly
third-party libraries) and extracted the main-process script and the UI bundle for reading.
Everything below comes from reading that code statically. Nothing was run under a debugger,
so statements about *why* something works at the operating-system level are labelled as
inference where the app itself does not say.

## 1. The overlay window

**What it is.** The crosshair is drawn by a normal Electron window dedicated to the overlay,
not by hooking or injecting into games. It is configured as:

- **Transparent and frameless**, with no title bar and no taskbar button.
- **Always on top at the highest "screen-saver" level**, which on Windows puts it above
  ordinary topmost windows.
- **Not focusable**, so it never takes keyboard focus away from the game (the equivalent of a
  no-activate window).
- **Ignoring mouse events**, so every click passes straight through to whatever is underneath
  (click-through). In Windows terms this corresponds to a layered, transparent, topmost,
  tool-window-style, no-activate window.
- It is created hidden and only shown when the "simple overlay" display mode is selected; if
  anything tries to show it in another mode it is hidden again.

**Staying on top.** The app re-asserts the topmost level whenever the crosshair is toggled,
when the overlay is moved to a display, and whenever it finds the window is no longer marked
as topmost. There is no fast polling loop; it is event driven.

**Choosing a monitor.** The user picks a display from a list that shows a thumbnail of each
screen. The choice is remembered by display id and restored on the next start, falling back to
the primary display if that display is gone. The overlay window is sized to a fraction of the
display (there is a "limit crosshair size" option that keeps it smaller; during the tutorial it
is smaller still) and centred on the chosen display.

**DPI.** The app reads the scale factor of the display the overlay is on and, when the factor
is not 100%, applies the inverse zoom to the overlay page so the crosshair keeps the same
number of physical pixels instead of growing with Windows scaling. There is a setting to
ignore DPI scaling, and the compensation is recomputed when the overlay moves to another
display.

*What Crosshair Z does.* A native Win32 layered window covers the selected monitor, uses
exactly the style flags above (layered, transparent, topmost, tool window, no-activate), is
painted with `UpdateLayeredWindow`, and the process is per-monitor DPI aware. The crosshair
scales with the monitor's DPI so its physical size is consistent. Topmost is re-asserted once
per second.

## 2. Display modes

Crosshair X has three display modes:

1. **Simple Overlay** - the always-on-top, click-through window described above. It works over
   games running in windowed or borderless-windowed mode. It cannot be drawn over a game that
   owns the screen in true exclusive fullscreen.
2. **Game Bar mode** - a companion *widget for the Xbox Game Bar* that ships as a separate
   packaged Windows app extension. The desktop app launches the widget through the Game Bar's
   protocol link, then keeps a local inter-process connection open and pushes the complete
   crosshair state (layers, size, offset) to it. The widget reports status back: whether Game
   Bar is running, whether the widget is pinned and visible, whether it is click-through, and
   whether the game is using exclusive fullscreen. The app also shows a tutorial video for
   pinning the widget.
3. **Overwolf** - a third mode that delegates to the Overwolf overlay platform.

**Why Game Bar mode works over fullscreen games (inference).** Game Bar widgets are drawn by
Windows itself as part of the system's own in-game overlay, which is composited with the game's
output, rather than being a separate desktop window that has to out-rank the game. That is why
it can appear over many fullscreen titles where an ordinary topmost window cannot. The status
flag for exclusive fullscreen suggests it still has limits there.

*What Crosshair Z does.* Only Simple Overlay is implemented, and the README says plainly that it
works over windowed and borderless games only. A Game Bar widget is **not practical to add
here**: it needs a packaged, signed Windows app extension written against the WinRT Game Bar
SDK, a manifest and certificate story, installation through a package manager, and a separate
IPC channel. That is a project of its own and cannot be verified without the packaging
pipeline, so it is left out rather than shipped half-working. If it is ever attempted it should
live in its own optional crate.

## 3. The crosshair model

A crosshair is a stack of **layers** drawn in order. Layer kinds:

- **Model** (the line-style crosshair: lines, center element) - the main kind.
- **Shape** (rectangles/rounded rectangles).
- **Text**, including text arranged on a radius.
- **Image** (user pictures).
- **Draw** (freehand).

Properties exposed in the designer, by group:

- *Lines/model:* color, opacity, length, thickness, offset (the gap from the center), rotation,
  blur, angle, roundness, end-cap length and thickness.
- *Outline (model, shape, text):* color, opacity, thickness, blur.
- *Position:* X and Y per layer, plus an overall layer size.
- *Shape:* width, height, rotation, corner radius, color, blur.
- *Text:* font family, size, weight, letter spacing, color, blur, rotation, radius.
- *Image:* opacity, width, height, rotation.
- *Shared:* color and opacity across a multi-selection.

Layers can be multi-selected, highlighted, hidden and reordered, and there is a live preview
with an animation toggle. Crosshairs can animate in response to triggers tied to the fire,
aim and reload actions, and a global switch turns animations on or off.

**Crispness.** The app ships an update specifically about "crisp lines", uses vector (SVG-style)
output with crisp-edge hints, and uses pixelated scaling for bitmap previews. The aim is lines
that land on whole pixels instead of blurring across two.

*What Crosshair Z does.* A smaller, fixed model: lines (per-arm toggles, T-style, gap), square
or circle dot, ring and chevron layers, each with color, opacity, outline, rotation and X/Y
offsets; an overall opacity; no text, image, freehand or animation layers. Rendering is done in
software; axis-aligned geometry is snapped to whole pixels and drawn without anti-aliasing,
while circles and arbitrary rotations are anti-aliased.

## 4. Settings

- **Size** is a multiplier on the whole crosshair (default 1), with an option to cap it, plus
  optional keyboard shortcuts to scale it up and down.
- **Position** is an X/Y offset from the center of the screen, with named saved positions and
  optional shortcuts to move it (arrow keys or WASD).
- **Show only in-game.** One setting hides the crosshair unless a game is the active window.
  Detection uses a bundled database of well-known game executable names (a large list), user
  added custom games, and operating-system hooks that report when the foreground window or a
  process changes. Individual games can be excluded. A profile can also be tied to a process
  so the matching profile switches on automatically, with an option to hide the crosshair
  whenever that process is not focused.
- **Startup.** Launch with Windows (a standard login item), start minimized, what happens on
  close (minimize), and the destination (taskbar or system tray), plus a hardware acceleration
  toggle. The app also warns about games running as administrator, since an unelevated overlay
  and input hooks may not reach elevated windows.

*What Crosshair Z does.* Size is a percentage (25-600%), position is pixel X/Y from the monitor
center with stepper buttons and reset, overall opacity, monitor select, start minimized,
minimize to tray, launch on startup (a per-user Run entry) and an optional "only when a game
window is focused". Without a database of games, Crosshair Z treats a focused window as a game
when it fills its whole monitor or when its program name is in a user-editable list.

## 5. Keybinds

Actions the app offers:

- *Global shortcut* (default Alt+Shift+Z) to toggle the app/crosshair.
- Toggle, show or hide the crosshair; toggle or show a saved crosshair; load a crosshair
  (each can be bound per crosshair so a key switches to that design).
- *Fire* (hold) and *reload* (press) actions, which drive animations; *aim* (hold), by default
  right mouse button. Fire defaults to left mouse button.
- *Randomize crosshair* (default F9).
- System actions: scale up/down and move left/right/up/down (and WASD variants).
- Controller triggers and buttons can be bound to the same actions.

Each binding has a type (press or hold), an enabled flag, a PC key plus modifiers, and an
optional controller key.

**How they are registered.** The app uses a native input module that listens to keyboard and
mouse input system-wide (a low-level hook rather than the standard hot-key registration), plus
separate native modules for Xbox and DualSense controllers. This is what lets it see mouse
buttons, key *release* (hold actions) and controller input.

*What Crosshair Z does.* Press-only actions registered with the operating system's standard
global hot-key facility (the `global-hotkey` crate): toggle overlay, next/previous saved
crosshair, nudge up/down/left/right, reset position. Hold actions, mouse-button binds and
controller input are out of scope. Hotkeys keep working while the window is hidden in the tray.

## 6. Profiles, saved crosshairs and sharing

- **Preferences** live in a JSON file in the app's per-user data folder, alongside a folder for
  the crosshair store and a separate JSON file for locally detected games. Settings cover the
  UI state, keybinds, selected display mode and the current profile id.
- **Profiles** are records with an id and name, the crosshair size, the offset, a default
  crosshair, a full set of keybinds, an optional associated process, and a "hide when
  unfocused" flag. The current profile id is stored in preferences.
- **Saved crosshairs** are the layer lists described above, with their own ids and names.
- **Sharing.** Sharing does **not** produce a self-contained code. The app asks a web service
  for a short *share code* that resolves, on the vendor's website, to the stored layer model
  (the share link is the site address plus the short code). Importing therefore needs the
  network and the vendor's service. There is also a community browser and a mod-hosting
  integration for publishing.

*What Crosshair Z does.* Four JSON files in `%APPDATA%\CrosshairZ\` (settings, profiles, saved
crosshairs, keybinds), written atomically, tolerant of corrupt files (a bad file is set aside
and defaults are used). Share codes are **self-contained and offline**: the text `CZ1:` followed
by URL-safe base64 of compact JSON of the crosshair, validated and clamped on import. The
format is our own and is not compatible with Crosshair X.
