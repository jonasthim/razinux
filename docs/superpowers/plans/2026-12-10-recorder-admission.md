# Recorder input admission implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans for this inline task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add measured partial/clock observations and a bounded resident-side recording admission gate around the actual input child.

**Architecture:** Extend the native capture observations and strict private wire; reuse absolute-deadline CaptureSession operations in RecorderInput. The gate drains pre-start input and conditionally publishes a clock boundary, rejecting later backdated frames. Service/GUI recording follows this boundary; fullTask12 remains required.

**Tech Stack:** Rust, existing serde/nix/input-linux/process pool; enable nix0.30.1 time feature only, no new crate/version/schema.

**Spec:** `docs/superpowers/specs/2026-12-10-recorder-admission-design.md`, approved full design and Task12 of `docs/design/HANDOFF.md`.

## Global Constraints

- Never consult OpenRazer or use Logitech protocol/DSP; vendor behavior requires pinned Razer REA/runtime/hardware evidence. This task is measured Linux integration/project policy.
- Ordinary-user selected-node worker; GUI never opens input/USB. No host input/USB/uinput stream, live policy/package change, root app or physical writes in tests.
- InputObservation before<=after, sorted distinct Linux codes1..0x2ff; integer microseconds with checked sec/nsec conversion. Named private objects/original-byte duplicate checks.
- Body4096/frame65536,4096samples/frame,32samples/page unchanged. Original arming budget above0 and <=30s across spawn/allpolls; no relative-budget extension.
- Required Pending.partial_frame concerns Rust buffering only; no atomic key/queue or clean-start guarantee. Backdated post-start frames fail; no silent clipping/replay/reopen.
- Schema4/publishedalpha9 unchanged; no backward adapters. FullTask12/originalBASE552d894/1.0 stay open.

## Review Focus

- Partial/no-report and unread startup input must not become Started; metadata false is not universal queue emptiness.
- Snapshot/queue races, empty frames and same-microsecond boundaries must not publish pre-start input as a successful recording.
- Future/regressing/overflowing clock/state fields, maximum key lists and nested positional JSON must be rejected or bounded precisely.
- Multiple arming polls and frame pages must retain the original absolute deadline; successful admission must not expire ongoing capture under the old arming deadline.
- Loss, cancellation, malformed peers, guard/open errors and close must retire/reap only owned children; catalogue mode must never observe/open input.

### Task 1: Native observations, worker transport and recorder input gate

**Files:** create `crates/razinux-platform/src/input_capture/observation.rs` and focused tests; modify input_capture.rs/tests, platform Cargo.toml; extend input_worker protocol/server/host/client and existing tests for Pending/Observe; create `crates/razinux/src/input_worker/admission.rs` and `admission_tests.rs`, export RecorderInput/RecorderRead/RecorderWait. Update README/progress/research/parity, preserving immutable release notes. Private measurements in main `.analysis`.

**Interfaces:** InputObservation{before_us,after_us,codes}, validate(); LinuxInput::observe(); CaptureRead::Pending{partial_frame}. Private Operation::Observe{}→Reply::Observed{observation}; Pending{partial_frame}. CaptureSession::spawn_until/poll_until/observe_until use original Instant internally; public observe(timeout,cancel). RecorderInput::spawn(...arm_timeout...)/poll(timeout,cancel)/close(); RecorderRead::{Waiting(RecorderWait),Started{at_us},Input(CaptureRead)}; RecorderWait::{QueuedFrame,PartialFrame,HeldKeys(Vec<LinuxKeyCode>)}. Tests construct owned controlled-peer sessions through private helpers, not a public test mode.

- [x] Write RED observation tests: exact checked sec/nsec math/invalid/overflow, intervals/key bounds, and strict private shapes/max messages. Run targeted tests; expected missing API or demonstrable acceptance failure before implementation. Obtain native wide-frame facts before new partial-read fixtures.
- [x] Implement native observations via safe pinned nix time feature, then write RED partial-state assertions for existing frame-buffer cases and propagate the required field through actual worker/client. Run platform/input-worker focused checks; expected exact old frames/times with truthful partial metadata.
- [x] Write RED RecorderInput tests for pre-held/preclick/clean, queued and partial frames, no observation before complete drain, Held/Started progression, snapshot/report regression, backdated sample/report/emptyframe, exact boundary, original expiry/cancel/reaping and post-admission continued capture. Implement the gate using the same original Instants; expected all targeted cases pass without retries/clipping.
- [x] Freeze code; run actual UID1000 production platform/worker/RecorderInput against independent C under the owned kernel, including pre-held release/clean/wide and captured clock intervals. Root independently checks raw events/times, source/binary/kernel hashes and cleanup. Keep failures and reject mismatched comparisons.
- [x] Run fmt, strict locked Clippy, locked full workspace tests/build and four explicit native GUI checks; update evidence/progress and limitations. Expected all pass; no global recording/GUI integration or Razer/DSP conformance claim.
- [x] One fresh whole-milestone review on the most capable reviewer, one bounded Important/Critical RED→GREEN fix pass, no re-review; record Minor rulings/deferments.
- [x] Commit/push clean source, follow exact-source CI to terminal acceptance, archive this plan's ledger; continue resident/GUI/fullTask12 work without an approval checkpoint or premature1.0/release claim.

The single review found3Important and1Minor. One bounded correction pass has RED→GREEN regressions; the Minor measurement-scope wording is resolved. Final609tests/4nativeGUI checks and corrected production8case guest acceptance pass. Exact Rust commit538ea01 is integrated on main; CI48465905460/job148877743696 passed all19steps, including packages and isolated installer checks. FullTask12/1.0 and publicalpha9 stay unchanged.
