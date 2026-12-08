# Razinux design handoff

Razinux is a Linux desktop app for configuring Razer peripherals: an independent, reverse-engineered alternative to the vendor's Windows software. This folder is the complete design: 30 screens, the tokens and sizes behind them, the rules that hold them together, and an order to build them in.

- Editable design canvas: https://claude.ai/artifact/Cgkxegk6sbcYvzpeC9poUa
- Reference renders: `docs/design/screens/<Screen>.png`, 1280 x 800
- Exact markup and CSS for each screen: `docs/design/html/<Screen>.html` (static HTML, the source of every size and colour)
- Machine-readable: `docs/design/tokens.json`, `docs/design/screens.json`
- Art: `docs/design/assets/` (logo, three device drawings, icons)
- Proposed theme constants: `docs/design/theme.rs`

## Assumptions to confirm

- Toolkit is assumed to be Rust with egui/eframe, as in Logilux. Nothing in the design depends on it; if the project uses something else, replace `theme.rs` and the build notes and keep the rest.
- There is no Razinux repository in this handoff, so module paths (`src/ui/...`) are proposals, not existing files.
- All device data in the renders is sample data: model names, firmware numbers, battery level, slot counts, support levels, window classes, the setup commands and the hex reports.
- Save to profile and Apply to device are defined in Dock states as the designer's proposal; confirm the two-step model before building it.

## Rules

1. It is a desktop window, not a web page. Draw the 48 px title bar yourself (brand, profile switcher, daemon state, search, window buttons). The window never scrolls as a whole; only lists, tables and long panes scroll inside it.
2. Three layers: chrome (title bar, rail, side panes) on CHROME, cards on PANEL, controls on RAISED. Hairlines are 1 px LINE. Only the dock, toasts and dialogs cast a shadow. No gradients.
3. Be honest about support. Every device shows one of Fully mapped, Partly mapped or Recognised only, and every capability one of Full, Partial, Not yet or a dash. Never draw a working control for a capability that is not mapped; use the not-mapped template instead.
4. Changes are a draft until the user acts. The floating dock is the only place Discard, Save to profile and Apply to device appear. See Dock states.
5. Lighting is the one live preview: edits are sent to the device as a temporary effect while editing, and Discard restores what was there.
6. Controls come from the device's reported capabilities: zones, effects, polling rates, sensitivity range, button count, on-board slots, battery. Nothing about a model is hard-coded in a view.
7. Sentences and controls are Inter. Page titles and large numbers are Space Grotesk. Caps labels, indexes, units, commands and reports are JetBrains Mono.
8. States change fill, not effects: rest RAISED, hover HOVER, selected RAISED with an ACCENT icon or ACCENT stroke on ACCENT_TINT, disabled at reduced opacity. Keyboard focus is a 2 px ACCENT ring.
9. Device art is original line work, one drawing per device type, recoloured from ACCENT or the current lighting colour. No Razer logos, product photos, vendor lettering or Razer green. Do not copy the layout, wording or feature names of Razer Synapse; use the neutral names in these screens (Lighting, Second layer, Fn layer, Game mode).
10. The app says, in Settings, that it is an independent community project not made, endorsed or supported by Razer.

## Colour tokens

One dark theme. The accent is a user setting with four options: `#A594FF` (default), `#5CE1E6`, `#FFB547`, `#FF7A59`.

| Token | Value | Use |
|---|---|---|
| `BASE` | #09090C | Window ground |
| `CHROME` | #0C0C10 | Title bar, rail, side panes, bottom strip, segmented control well, code and log wells |
| `PANEL` | #111116 | Cards |
| `RAISED` | #191920 | Controls, selected rows, stage buttons |
| `HOVER` | #23232C | Hovered control, active segment, number chips |
| `LINE` | #1F1F27 | 1 px hairlines, card strokes, table rules |
| `LINE_STRONG` | #2E2E39 | Control strokes, slider rail, dot grid, toggle off |
| `TEXT` | #F3F3F6 | Primary text, slider thumb |
| `MUTED` | #A3A3B2 | Secondary text |
| `FAINT` | #8A8A99 | Caps labels, units, placeholders |
| `ACCENT` | #A594FF | Primary action, selection, focus ring, active nav icon |
| `ACCENT_INK` | #100E1F | Text and icons on ACCENT |
| `ACCENT_TINT` | #1B1830 | Selected tile fill, accent badge fill, recording banner |
| `OK` | #5FD9A6 | Connected, fully mapped, success |
| `OK_TINT` | #12261F | OK badge fill |
| `CAUTION` | #FFB547 | Partly mapped, needs action |
| `CAUTION_TINT` | #2A200F | CAUTION badge fill |
| `DANGER` | #FF7B6E | Failed writes, recording, destructive button fill |
| `DANGER_TINT` | #2A1614 | DANGER badge fill |
| `DANGER_INK` | #1F0B09 | Text on a DANGER button |
| `FLOAT` | #1C1C24 | Floating dock, toasts |
| `MODAL` | #15151B | Dialogs, search palette |
| `SCRIM` | #050508 at 68 % | Behind dialogs and search |
| `ART_BODY` | #18181F | Device art fill |
| `ART_STROKE` | #8E8E9C | Device art outline |
| `ART_DETAIL` | #5A5A68 | Device art inner strokes |
| `KEY_STROKE` | #3A3A47 | Key outline in the Keys view |

## Type

Three families, all OFL: Inter, Space Grotesk, JetBrains Mono.

| Role | Font | Size | Tracking | Notes |
|---|---|---|---|---|
| Page title | Space Grotesk SemiBold | 24 | -2% | One per page |
| Stage number | Space Grotesk SemiBold | 26 | 0 | Sensitivity stage value |
| Home device name | Space Grotesk SemiBold | 22 | -2% | Home tiles |
| Empty state title | Space Grotesk SemiBold | 20 | -2% |  |
| Profile card title | Space Grotesk SemiBold | 17 | 0 |  |
| Dialog title, macro name | Inter SemiBold / Space Grotesk SemiBold | 16 | 0 |  |
| Overview card value | Inter SemiBold | 15 | 0 |  |
| Brand | Space Grotesk SemiBold | 14 | -1% | Title bar |
| Section heading | Inter SemiBold | 14 | 0 | Card titles |
| Body, fields | Inter Regular | 13 | 0 | Line height 1.4 |
| Button, segment | Inter SemiBold | 12.5 | 0 |  |
| Hint, supporting | Inter Regular | 12 | 0 | MUTED |
| Badge | Inter SemiBold | 11 | 0 |  |
| Rail label | Inter Medium | 10.5 | 0 |  |
| Caps label, index | JetBrains Mono Medium | 10.5 | +8% | Uppercase, FAINT |
| Values, commands, reports | JetBrains Mono Medium | 11.5 | 0 | Tabular figures |

## Metrics

Logical pixels.

| Item | Value |
|---|---|
| Window default | 1280 x 800 |
| Title bar | 48 high, CHROME, 1 px LINE below; three columns: brand, profile switcher (200 wide), status + search + window buttons |
| Rail | 68 wide, padding 10 x 8; item radius 10, icon 20, label 10.5; Settings pinned to the bottom |
| Device side pane | 232 wide, padding 14, CHROME; art well 144 high, radius 12, dot grid |
| List pane (Macros) | 232 wide, same as the side pane |
| Page padding | 24 x 28 next to a side pane; 24 x 32 on full-width pages; 16 between blocks |
| Card | radius 12, padding 16, 1 px LINE on PANEL, 12 between children |
| Button | 32 high, radius 9, padding 12, 1 px LINE_STRONG on RAISED; icon-only 32 x 32 |
| Primary button | ACCENT fill, ACCENT_INK text |
| Ghost button | transparent, MUTED text; RAISED on hover |
| Text field, dropdown | 32 high, radius 9, 1 px LINE_STRONG on RAISED |
| Number field | 28 high, radius 8, mono value right-aligned, unit in FAINT |
| Toggle | 32 x 18, knob 12; on = ACCENT with ACCENT_INK knob; off = LINE_STRONG with TEXT knob |
| Slider | rail 4, thumb 14 TEXT, filled part ACCENT; number field to its right |
| Segmented control | container padding 3, radius 10, CHROME with 1 px LINE; item 26 high, radius 7, padding 11; active = HOVER |
| Badge | 20 high, radius 6, padding 7 |
| List row | 36 high, radius 9; selected = RAISED |
| Table | header 30 high, caps 10.5 FAINT; row 44 high with 1 px LINE on top; cell padding 12 |
| Key/value row | min 38 high, 1 px LINE on top; label MUTED left, value right |
| Number chip | 22 circle, HOVER fill, mono 11 |
| Stage | radius 14, 1 px LINE, dot grid of 1 px LINE_STRONG dots at 16 px pitch; 520 high on device pages, 304 high above the keyboard cards |
| Home tile | 360 wide; stage 360 x 280, radius 16; 34 between tiles |
| Effect tile | 36 high, radius 9; selected = ACCENT stroke on ACCENT_TINT |
| Colour swatch | 30 x 30, radius 8; selected = 2 px TEXT stroke |
| Sensitivity stage button | 92 high, radius 10; active = ACCENT stroke on ACCENT_TINT |
| Keyboard drawing | 16 x 6 units of 44 (key 40 + gap 4), key radius 6, case radius 14, 12 inset |
| Floating dock | radius 14, FLOAT with 1 px LINE_STRONG, 16 from the bottom, centred in the content area; shadow 0/14/36 at 55 % black |
| Dialog | radius 14, MODAL with 1 px LINE_STRONG, padding 20; shadow 0/24/60 at 60 % black; widths 440 (confirm), 520 (form), 600 (search) |
| Toast | 380 wide, radius 12, FLOAT with 1 px LINE_STRONG, same shadow as the dock |
| Focus | 2 px ACCENT ring, 2 px offset, on every focusable control |

## Window shell

- Title bar: brand left; `PROFILE` caps label and the active-profile dropdown in the centre; right side has the daemon state (dot + Daemon), Search with a `Ctrl K` key hint, a divider and the three window buttons.
- Rail: Gear, Profiles, Macros, Devices, and Settings at the bottom. The active item is RAISED with an ACCENT icon.
- Device pages add the 232 px side pane: All gear back link, art well, name, connection line, numbered section links (01, 02...), and at the bottom the type line and support badge.
- Content area: everything to the right. The floating dock and the page live here; toasts and dialogs sit above the whole window.

## Device template

The side pane sections come from the device kind and its capabilities, so a new model needs data, not a new layout.

| Kind | Sections |
|---|---|
| Mouse | Overview, Performance, Buttons, Lighting, Device |
| Keyboard | Overview, Lighting, Keys, Device |
| Headset | Overview, Lighting, Audio, Device |
| Mat, dock, other | Overview, Lighting if it has zones, Device |

A section whose capability is `NotYet` still appears in the list and opens the not-mapped template (see Headset, Audio).

## Support vocabulary

| Label | Style | Meaning |
|---|---|---|
| Fully mapped | OK on OK_TINT | Device level: every capability the device has can be read and written. |
| Partly mapped | CAUTION on CAUTION_TINT | Device level: some capabilities work, some do not yet. |
| Recognised only | MUTED on RAISED | Device level: identified, nothing can be controlled. |
| Full / Partial / Not yet / dash | OK / CAUTION / MUTED text | Capability level, in the catalogue and on Device pages. The dash means the device does not have it. |
| Active, Selected layer, Selected key, Capture mode | ACCENT on ACCENT_TINT | State of this item. |
| Done / Installed / Connected | OK on OK_TINT | A check passed. |
| Needed / Not a member / Not mapped yet | CAUTION on CAUTION_TINT | The user can fix it or help map it. |
| Recording / Capturing | DANGER on DANGER_TINT with a dot | Something is being recorded right now. |

## Dock states

Save to profile stores the draft in the active profile and applies it; the daemon re-applies a profile when a device connects or the profile switches. Apply to device writes the draft now without saving, to try it out.

| State | Label | Buttons |
|---|---|---|
| Draft differs from the profile | N unsaved changes | Discard, Save to profile, Apply to device (primary) |
| Applied, not saved | Applied, not saved to Desktop | Discard, Save to profile (primary) |
| Saved | Dock hidden | Saving also applies, so there is nothing left to do |
| Device not connected | N unsaved changes | Discard, Save to profile (primary); Apply disabled |
| Capability not mapped | No dock | The page uses the not-mapped template and has nothing to save |

## Screens

### Home

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Home · Your gear | `screens/Main.png` | `src/ui/screens/home.rs` | Tile view. One tile per connected device: stage with art, type, name, status line, support badge, Configure. A tile opens that device's Overview. Bottom strip: active profile on the left, the first capability that is not mapped on the right. |
| Home · List view | `screens/HomeList.png` | `src/ui/screens/home.rs` | The same devices as table rows. Remember the Tile/List choice locally. |
| Home · No devices | `screens/HomeEmpty.png` | `src/ui/screens/home.rs` | No supported device found. Check permissions opens First run, Supported devices opens the catalogue, Rescan asks the daemon to enumerate again. |
| Home · First run, permissions | `screens/Setup.png` | `src/ui/screens/setup.rs` | First run and permission repair. Three checks, each with a status badge and a command with Copy. Check again re-runs the checks. The commands in the render are placeholders: show the project's real ones. |
| Search (Ctrl K) | `screens/Palette.png` | `src/ui/screens/shell.rs` | Opened with Ctrl K from anywhere. Searches devices, device sections and actions. Up and Down move, Enter opens, Esc closes. The scrim covers the whole window including the title bar. |
| Notices | `screens/Toasts.png` | `src/ui/screens/shell.rs` | Stacked at the bottom right of the window, 380 wide. Dot colour: ACCENT for information, OK for success, CAUTION for a partial apply, DANGER for a failed write. Failures stay until dismissed and offer Try again; the rest time out. |

### Mouse

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Mouse · Overview | `screens/MouseOverview.png` | `src/ui/screens/mouse.rs` | Stage shows the art in the current lighting colour. Each card opens its section. Show the battery card only when the device reports a battery. |
| Mouse · Performance | `screens/Mouse.png` | `src/ui/screens/mouse.rs` | Performance. One to five sensitivity stages, one active; the slider edits the selected stage. Polling rates, sensitivity range and lift-off options come from the device's capabilities, not from constants. Show the Power card only for wireless devices. |
| Mouse · Buttons | `screens/MouseButtons.png` | `src/ui/screens/mouse.rs` | Numbers on the diagram match the table rows. Each row is a dropdown of assignment kinds. Base layer / Second layer switch. Left click must stay assigned to at least one button. |
| Mouse · Lighting | `screens/MouseLighting.png` | `src/ui/screens/lighting.rs` | Zone, effect tiles in a 3 column grid, colour swatches with hex field, brightness, period. Show only the fields the chosen effect uses. The stage art takes the chosen colour. Edits are previewed on the device as they happen. |
| Mouse · Device | `screens/MouseDevice.png` | `src/ui/screens/device.rs` | Information, maintenance actions and the per-capability support list. Shared template for every device type. |
| Device not connected | `screens/Disconnected.png` | `src/ui/screens/device.rs` | Replaces the page when the open device goes away. The side pane stays, dimmed, with Not connected. Edit saved settings opens the pages against the profile. |

### Keyboard

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Keyboard · Overview | `screens/KeyboardOverview.png` | `src/ui/screens/keyboard.rs` | Same template as the mouse overview, with the keyboard drawn in its current lighting. |
| Keyboard · Lighting | `screens/Keyboard.png` | `src/ui/screens/lighting.rs` | Per-key lighting. The preview draws every key in its resulting colour. Layers stack; the top layer wins per key. Click or drag across keys to set which keys the selected layer covers. The right card edits the selected layer. |
| Keyboard · Keys | `screens/KeyboardKeys.png` | `src/ui/screens/keyboard.rs` | Click a key to select it. Assignment type, then what it does when tapped and when held. A dot marks remapped keys; the table lists them with a reset button. Base layer / Fn layer switch. |
| Keyboard · Device | `screens/KeyboardDevice.png` | `src/ui/screens/device.rs` | Same template as the mouse Device page. Layout and polling rate are dropdowns. |

### Headset, a partly mapped device

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Headset · Overview, partly mapped | `screens/Headset.png` | `src/ui/screens/headset.rs` | Overview of a partly mapped device. Mapped sections look normal; the unmapped one is a CAUTION card. The help card starts a capture. |
| Headset · Lighting | `screens/HeadsetLighting.png` | `src/ui/screens/lighting.rs` | The same Lighting component as the mouse, with headset zones. |
| Headset · Audio, not mapped (template) | `screens/HeadsetAudio.png` | `src/ui/screens/device.rs` | Template for any section that is not mapped yet, on any device: what is missing and its state, a plain sentence on what still works, and the capture call to action. |

### Profiles

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Profiles | `screens/Profiles.png` | `src/ui/screens/profiles.rs` | One card per profile with a summary line per device. The active profile has an ACCENT border and badge. Devices with on-board memory get a slot strip below. |
| Profiles · App switching | `screens/ProfilesRules.png` | `src/ui/screens/profiles.rs` | App switching. Rules are checked top to bottom; the last row is the fixed fallback. Pick a window fills the window class from the next window the user clicks. |
| Profiles · First profile | `screens/ProfilesEmpty.png` | `src/ui/screens/profiles.rs` | No profile saved yet. |
| Profiles · Import | `screens/ProfilesImport.png` | `src/ui/screens/profiles.rs` | Dialog over Profiles. Lists the devices in the file and whether each is connected, and asks what to do when the name exists. |
| Profiles · Delete confirmation | `screens/ProfilesDelete.png` | `src/ui/screens/profiles.rs` | Confirmation dialog. Cancel is the default button; Delete profile is DANGER. The text says what happens to app rules and on-board copies. |

### Macros

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Macros | `screens/Macros.png` | `src/ui/screens/macros.rs` | List pane on the left, steps table in the middle, playback options on the right. Assigned to links to the button or key that runs the macro. |
| Macros · Recording | `screens/MacrosRecording.png` | `src/ui/screens/macros.rs` | While recording: badge with elapsed time, Stop is the primary button, the banner explains what to do, the last table row says it is listening. Other macros in the list are not selectable. |
| Macros · None yet | `screens/MacrosEmpty.png` | `src/ui/screens/macros.rs` | No macros yet. |

### Devices and settings

| Screen | Render | Proposed module | Behaviour |
|---|---|---|---|
| Supported devices | `screens/Catalogue.png` | `src/ui/screens/catalogue.rs` | Supported devices. One row per model with a support word per capability area and an overall status badge. Filter by type and search by name. |
| Settings and diagnostics | `screens/Settings.png` | `src/ui/screens/settings.rs` | General toggles, daemon status and permissions, and the entry to capture mode. Carries the not-affiliated line. |
| Settings · Capture in progress | `screens/Capture.png` | `src/ui/screens/capture.rs` | A capture in progress. Left: the three steps and the marks made so far. Right: live reports, a field naming the next change, Mark now. Stop and save writes a file; nothing is uploaded. |

## Navigation

- Rail: Gear -> Home; Profiles -> Profiles; Macros -> Macros; Devices -> Supported devices; Settings -> Settings.
- Home tile or row -> that device's Overview. Overview cards -> the matching section. All gear -> Home.
- Profiles tabs: Profiles, App switching. Import opens the import dialog.
- Settings -> Start capture -> Capture. Any not-mapped page -> Start a capture -> Capture.
- Macros -> Record -> Recording -> Stop -> Macros. Macro's Assigned to -> the device's Buttons or Keys page.
- Setup is shown on first run when a check fails, and from Home (empty) and Settings (Fix).

## Data model

What the screens need from the core. A proposal, to be reconciled with any code that already exists.

```rust
// Proposal for razinux-core. Names are suggestions; shapes are what the screens need.
enum DeviceKind { Mouse, Keyboard, Headset, Mat, Dock, Other }
enum Support { FullyMapped, PartlyMapped, RecognisedOnly }
enum CapLevel { Full, Partial, NotYet, Absent }
enum Capability { Lighting, Sensitivity, PollingRate, LiftOff, Buttons, Keys, Macros, Battery, OnboardProfiles, Audio }
enum Connection { Usb, Dongle, Bluetooth }

struct Device {
    id: DeviceId, model: String, kind: DeviceKind, connection: Connection,
    connected: bool, battery_pct: Option<u8>, firmware: Option<String>,
    support: Support, capabilities: Vec<(Capability, CapLevel)>,
    limits: Limits,              // dpi range and step, polling rates, zones, effects, button count, slots
}

struct MouseSettings {
    dpi_stages: Vec<u16>,        // 1..=5
    active_stage: usize, separate_xy: bool,
    polling_hz: u16, lift_off: LiftOff, asymmetric_cutoff: bool,
    sleep_after_min: u8, low_battery_pct: u8,
    buttons: [Vec<Assignment>; 2],   // base layer, second layer
    lighting: Vec<ZoneLighting>,
}
enum Assignment { Mouse(MouseAction), Key(KeyCode), Macro(MacroId), Media(MediaKey), CycleStage, HoldLayer, Disabled }
struct ZoneLighting { zone: ZoneId, effect: Effect, color: Rgb, brightness_pct: u8, period_ms: u16 }
enum Effect { Off, Static, Breathing, Spectrum, Wave, Reactive, Starlight, Audio, Screen }

struct KeyboardSettings {
    layers: Vec<LightLayer>,     // drawn bottom to top, last wins per key
    keymap: [Vec<KeyRemap>; 2],  // base layer, Fn layer
    game_mode: bool, polling_hz: u16, layout: Layout,
}
struct LightLayer { effect: Effect, keys: KeySet, color: Rgb, speed_pct: u8, brightness_pct: u8, direction: Direction, enabled: bool }
struct KeyRemap { key: KeyCode, on_tap: Assignment, on_hold: Option<Assignment> }

struct Profile { id: ProfileId, name: String, devices: Vec<(DeviceId, DeviceSettings)> }
struct AppRule { label: String, window_class: String, profile: ProfileId, enabled: bool }
struct Macro { id: MacroId, name: String, steps: Vec<Step>, run: RunMode, speed_pct: u16, keep_delays: bool }
enum Step { KeyDown(KeyCode), KeyUp(KeyCode), MouseDown(u8), MouseUp(u8), Delay(u32) }
struct Capture { device: DeviceId, reports: Vec<Report>, marks: Vec<Mark> }

trait DeviceBackend {
    fn devices(&self) -> Vec<Device>;
    fn read(&self, id: DeviceId) -> Result<DeviceSettings>;
    fn apply(&self, id: DeviceId, settings: &DeviceSettings) -> Result<ApplyReport>; // per-capability outcome, for the partial-apply toast
    fn preview_lighting(&self, id: DeviceId, lighting: &[ZoneLighting]) -> Result<()>;
}
```

## Build order

Each step should leave the app building and runnable with the mock backend.

1. Workspace and theme: Cargo workspace, `theme.rs` from `docs/design/theme.rs`, bundled fonts, tokens as constants.
2. Model and mock backend: the types in Data model, a `DeviceBackend` trait, and a `MockBackend` that serves the three sample devices in the renders. Everything after this runs without hardware.
3. Window shell: custom title bar, rail, device side pane, floating dock, toasts, dialog and scrim.
4. Shared widgets: button variants, badge, toggle, slider with number field, segmented control, dropdown, effect tile, swatch, number chip, card, key/value row, table, stage with dot grid.
5. Device art: mouse, keyboard and headset painters from the SVGs, with a colour parameter.
6. Home: tile view, list view, empty state, First run.
7. Mouse: Overview, Performance, Buttons, Lighting, Device, Not connected.
8. Keyboard: Overview, per-key Lighting with layers, Keys, Device.
9. Headset and the not-mapped template.
10. Profiles with app switching, import and delete dialogs; Macros with recording.
11. Supported devices, Settings, capture mode, search palette.
12. Real backend: replace the mock with the daemon client, one capability at a time, each behind the same trait.

## Acceptance checklist

- [ ] Each screen matches its render in `docs/design/screens/` at 1280 x 800 for layout, spacing, colour and wording.
- [ ] Every colour and size comes from the theme module; no literals in screen code.
- [ ] The app builds and every screen is reachable with the mock backend and no hardware attached.
- [ ] No control is shown for a capability the device does not report as mapped.
- [ ] Nothing is written to a device before the user presses Apply to device or Save to profile, except the lighting preview.
- [ ] Every icon-only button has an accessible name and a hover label; every control is reachable by keyboard and shows the focus ring.
- [ ] Text contrast is at least 4.5:1 on its background.
- [ ] No Razer logo, artwork, green brand colour or Synapse wording appears anywhere, and Settings carries the not-affiliated line.
- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass.

## Open points

- Toolkit is assumed to be Rust with egui/eframe, as in Logilux. Nothing in the design depends on it; if the project uses something else, replace `theme.rs` and the build notes and keep the rest.
- There is no Razinux repository in this handoff, so module paths (`src/ui/...`) are proposals, not existing files.
- All device data in the renders is sample data: model names, firmware numbers, battery level, slot counts, support levels, window classes, the setup commands and the hex reports.
- Save to profile and Apply to device are defined in Dock states as the designer's proposal; confirm the two-step model before building it.
- Renders use the linked fonts where the renderer had them and close fallbacks elsewhere; trust the token tables over pixel-measuring type in a PNG.
- Not drawn: mat and dock pages, a keyboard Performance page, macro step editing, export profile, minimum window size behaviour, light theme.
- Protocol work is out of scope here. OpenRazer documents much of the Razer USB protocol but is GPL-2.0 licensed: reading it for understanding is one thing, copying code or tables from it puts Razinux under the same licence. Decide the project's licence before Codex touches protocol code.
