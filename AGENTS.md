# AGENTS.md

Razinux is a Linux desktop app for configuring Razer peripherals (mice, keyboards, headsets). It is an independent, reverse-engineered project and is not affiliated with Razer.

## Read this first

The UI is fully designed. Before writing or changing any interface code, read `docs/design/HANDOFF.md`. For the screen you are working on, also open:

- `docs/design/screens/<Screen>.png` for how it must look at 1280 x 800
- `docs/design/html/<Screen>.html` for the exact sizes, colours, spacing and wording (static HTML and CSS; treat it as a specification, do not ship it)
- `docs/design/screens.json` for the list of screens, their proposed module and behaviour notes
- `docs/design/tokens.json` for colours, type and metrics

If the design and this file disagree, the design wins for how things look and this file wins for how to work.

## Stack (assumed, confirm with the maintainer)

- Rust, one Cargo workspace: `razinux-core` (model, backend trait, mock backend), `razinuxd` (daemon that owns the USB devices), `razinux-gui` (egui/eframe app).
- The GUI never touches USB. It talks to a `DeviceBackend` trait; build and test against `MockBackend` first.
- If the repository already uses a different toolkit or layout, follow the repository and keep the design.

## Commands

Run these before you finish any task, and fix what they report:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Local storage limit

- Keep Razinux under 200 GB of local disk use in total. Count the main
  checkout, its analysis and release data, and all linked worktrees and
  build outputs. Count nested worktrees only once.
- Use the main checkout's `target` as the shared `CARGO_TARGET_DIR` for local
  worktrees. Disable incremental compilation for workspace verification to
  limit cache growth.
- Check disk use and allow for the next build or capture before starting it.
  Stop local generation before it can exceed the limit. Reclaim inactive,
  reproducible Cargo outputs when space is needed. Retain source, reference
  artifacts, physical captures and release evidence.

## Working rules

- Use REA on pinned Razer reference applications and drivers, and obtain direct
  runtime evidence before implementing new vendor behavior. Inspect actual
  Linux interfaces before creating interface fixtures. If required observations
  are unavailable, continue research and capture preparation rather than guessing.
- Distinguish recovered static facts, measured behavior, assumptions and deliberate
  validation policy. Synthetic tests and successful transfers do not establish
  driver/firmware equivalence, stable identity or successful setting application.
- Tie each vendor-specific implementation decision to artifact version/SHA-256,
  recovered function or source range/REA evidence ID, and the supporting runtime
  observation. Verify that retained frontend assets are actually loaded before
  treating their behavior as a fact about the current reference UI.
- Validate Rust/Linux behavior independently, including device readback and
  firmware/transport scope. For audio/DSP, compare reference inputs and captured
  outputs under recorded settings, formats and routing, with justified tolerances
  and latency measurements. UI labels and generic DSP tests prove no Razer
  algorithm equivalence. See `docs/research/validation-evidence.md`.
- Audit the required REA provider and its scoped environment before depending on
  it. Tooling may follow Logilux's approach; use Razer artifacts and independently
  recovered Razer contracts, never shared vendor protocol code.
- Build in the order given in `docs/design/HANDOFF.md` under Build order. One step per task; keep the app building after each.
- Every colour, size and radius comes from `src/ui/theme.rs` (start from `docs/design/theme.rs`). No literals in screen code.
- Reuse the shared widgets. If a screen needs something new, add a widget, do not style in place.
- Copy the wording in the HTML references exactly, including capitalisation. British spelling in UI text (colour, recognised).
- Controls are driven by the device's reported capabilities. Never hard-code a model's zones, rates, ranges or button count in a view.
- Never show a working control for a capability that is not mapped. Use the not-mapped template (`HeadsetAudio`).
- Nothing is written to a device until the user presses Apply to device or Save to profile. The lighting preview is the only exception.
- All data in the renders is sample data. Put it in `MockBackend`, not in views.
- Do not add dependencies without saying why in the task summary.

## Do not

- Do not use Razer logos, product photos, the Razer green, or wording and layouts copied from Razer Synapse. Device art is the original line drawings in `docs/design/assets/devices/`.
- Never consult, derive from, depend on or reuse OpenRazer code or documentation.
- Do not use Logitech protocol or DSP code as a Razer behavior reference. Shared
  analysis-tool setup is tooling only; other copyleft material requires licence review.
- Do not run the app as root, write udev rules, or send USB reports to real hardware from tests.
- Do not redesign. If a screen cannot be built as drawn, stop and say what blocks it.

## Done means

The task's screens match their renders, the acceptance checklist in `docs/design/HANDOFF.md` holds for what you touched, the three commands above pass, and the summary lists what was built, what was left out and why.
