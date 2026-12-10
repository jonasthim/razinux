# Native GUI recording implementation plan

> **For agentic workers:** execute the single Handoff task12 capability in the
> existing isolated implementation worktree. Independent file ownership permits
> parallel implementation; root integrates and runs the shared acceptance once.

**Goal:** Record an explicitly selected global Linux input source from the native desktop.

**Architecture:** A dedicated resident client worker feeds a transactional editor
controller; the native desktop polls it and uses the existing themed modal and
Recording screen. The workspace worker remains the sole service launcher.

**Tech stack:** Existing Rust/egui/service client; no new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-10-native-gui-recording-design.md`.

## Global constraints

- Rust only; no OpenRazer or shared Logitech protocol/DSP material.
- Existing protocol8/schema5; no pre1.0 compatibility adapters.
- Handoff task12 only. Preserve theme/layout and explicit Save semantics.
- No hardware, VM, root, input access policy or physical device work in tests.
- No synchronous IPC/join in GUI frames; no service startup by capture workers.
- Reuse measured Linux APIs; no claim of vendor or physical equivalence.

## Review focus

- Slow or disconnected peers must not freeze UI or leave capture running.
- Changed source/refresh must invalidate consent and stale catalogue selection.
- Cancellation, source loss and malformed completion must restore the exact draft.
- Focus loss, navigation and close must not mix native and focused recordings.
- Completed frames and explicit Save must preserve timing and ownership intact.

## Task1: Native desktop selected-source recording

Independent lanes, with one integration/review gate:

- Worker: `recording_io.rs` owns one Client, bounded commands/events, heartbeat,
  catalogue expiry, progress polling, cancellation, terminal/Closed delivery.
- Editor/controller: `recording_control.rs`, `macro_editor.rs` own consent,
  status identity, original-draft rollback and atomic validated completion.
- Modal: `ui/screens/macros/recording.rs` selects observed UUIDs with escaped
  labels and unchecked consent; all styling comes from existing theme/widgets.
- Root: `app.rs`, `app/macro_actions.rs`, `main.rs`, macro screen module hooks
  connect native startup, actions, repaint, navigation and asynchronous close.

- [x] Write and observe focused behavioral RED tests in each lane, then GREEN.
- [x] Connect native construction and GUI actions; preserve explicit demo flow.
- [x] Exercise native source choice, consent, idle admission, focus loss,
  Stop/Cancel, completion, original-draft restoration and normal close using
  software peers; retain physical/reference gaps explicitly.
- [x] Run fmt, strict workspace Clippy, workspace tests/build and relevant native
  GUI checks once on integrated source; fix actual failures.
- [x] One fresh whole-capability review and one bounded correction pass.
- [x] Commit/push the accepted source and observe exact-source CI; update docs.

Full task12, physical device controls, releases and verified1.0 remain open.

Local acceptance:731 passed/0failed/1ignored across120 groups, four explicit
native GUI checks, fmt/strict Clippy/build pass. One review/correction pass is
complete. Exact source `3b3743e` passed all19 mandatory [CI gates](https://github.com/jonasthim/razinux/actions/runs/48550959250).
The initial pinned-Clippy failure and equivalent correction are retained.
This one capability is complete; full Task12, public release and1.0 remain open.
