# Prompts for Codex

Paste one at a time, in order. Each maps to a step in the build order in `HANDOFF.md`.

## 1. Workspace and theme

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 1: Workspace and theme: Cargo workspace, `theme.rs` from `docs/design/theme.rs`, bundled fonts, tokens as constants.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 2. Model and mock backend

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 2: Model and mock backend: the types in Data model, a `DeviceBackend` trait, and a `MockBackend` that serves the three sample devices in the renders. Everything after this runs without hardware.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 3. Window shell

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 3: Window shell: custom title bar, rail, device side pane, floating dock, toasts, dialog and scrim.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 4. Shared widgets

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 4: Shared widgets: button variants, badge, toggle, slider with number field, segmented control, dropdown, effect tile, swatch, number chip, card, key/value row, table, stage with dot grid.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 5. Device art

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 5: Device art: mouse, keyboard and headset painters from the SVGs, with a colour parameter.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 6. Home

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 6: Home: tile view, list view, empty state, First run.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 7. Mouse

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 7: Mouse: Overview, Performance, Buttons, Lighting, Device, Not connected.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 8. Keyboard

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 8: Keyboard: Overview, per-key Lighting with layers, Keys, Device.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 9. Headset and the not-mapped template.

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 9: Headset and the not-mapped template.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 10. Profiles with app switching, import and delete dialogs; Macros with recording.

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 10: Profiles with app switching, import and delete dialogs; Macros with recording.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 11. Supported devices, Settings, capture mode, search palette.

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 11: Supported devices, Settings, capture mode, search palette.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

## 12. Real backend

```
Read AGENTS.md and docs/design/HANDOFF.md. Do build step 12: Real backend: replace the mock with the daemon client, one capability at a time, each behind the same trait.
Use the renders and HTML references named in docs/design/screens.json for the screens involved. Stop after this step and summarise what you built, what you left out and anything in the design you could not follow.
```

