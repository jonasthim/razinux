# Macro microsecond intent implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Preserve measured sub-millisecond intervals in authored, recorded and saved macro intent.

**Architecture:** Store integer microseconds in macro steps and use the same monotonic unit at recorder/player boundaries. The existing editor still displays milliseconds, with exact decimal conversion. Private workspace schema 4 refuses previous formats without modifying them.

**Tech Stack:** Existing Rust workspace, serde, SQLite, egui; no new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-08-razinux-design.md`, Task12; `docs/design/HANDOFF.md`, Macros and MacrosRecording; `docs/research/implementation-evidence.md`.

## Global Constraints

- Rust product; GUI never owns USB or system input/output.
- Never consult OpenRazer or share Logitech protocol code.
- Use pinned Razer REA evidence and direct runtime observations before vendor behavior.
- No backward compatibility adapters before 1.0; preserve unsupported files.
- No tests opening host input/USB or changing host policy.
- Whole-millisecond handoff wording and layout remain unchanged.
- Full Task12 BASE552d894d79dd2cbebb0b01d11d4dc0fe2003a97e and 1.0 remain open.

## Review Focus

- Fractional intervals survive recording, serialization, editing and playback without premature delivery.
- Invalid decimal text and delays beyond 24 hours fail without changing a draft.
- Regressing or overflowing playback clocks stop future downs and preserve release ownership.
- Existing authored samples retain their millisecond meaning; packet capture timestamps remain milliseconds.
- Schema 2/3 files are refused unchanged; no released alpha8 asset is relabelled.

### Task 1: Preserve macro timing through the complete intent boundary

**Files:** core workspace model/validation and macro_runtime; service workspace_repository and tests; GUI macro_editor, macro_actions and macros screen/table; macro-specific fixtures and tests; current status/research docs.

**Interfaces:** `MacroStep { at_us: u64, action }`, `StepAction::DelayUs(u64)`, `MAX_DURATION_US = 86_400_000_000`. Recorder and Player clock inputs are monotonic microseconds. GUI helpers parse at most three decimal millisecond places without floating point; toolkit seconds are checked before conversion to microseconds. Repeat yield remains a deliberate 1000us project policy, not recovered native cadence.

- [x] Write RED tests for exact sub-millisecond recorder/playback/serialization, clock horizon and editor decimal roundtrip/rejection; schema 4 boundary.
- [x] Observe failures before implementation.
- [x] Implement explicit units, checked cycle horizons and exact editor conversions; scale existing millisecond fixtures explicitly. Do not alter packet capture units.
- [x] Run targeted tests, locked workspace fmt/Clippy/tests, isolated native storage/editor checks and a private GUI smoke. No host device access.
- [x] Record artifact version/hash, canonical REA functions, measured observations and remaining unknowns in research docs. Native recording precision does not establish native playback fidelity.
- [x] Obtain one fresh whole-milestone review and make one bounded correction pass.
- [x] Commit/push the verified milestone and follow exact-source CI; keep parity/release gates explicit.

Accepted Rust commit 9c10fd782f5948963eedab766de381072902d8a3: 542 ordinary tests,
0 failed/1 ignored in 102 groups, four explicit native CLI checks, private schema2/3
preservation/fresh4 restart and smoke. One fresh review/one bounded Important fix;
one Minor identity-only 42us fixture issue deferred. Exact-source CI 48427235316/
job 148744002365 passed all 19 steps, including candidate package/install gates.
Artifact 16345952900 ZIP digest bdff3f5aaa7fc48fb4d7dd516b28dbe7f84553b1313a604942cc592c643607b1.
No versioned RPM upgrade or new public release. Full Task12/1.0 remains open.
