# Native input frame recording implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans inline. One fresh reviewer checks the whole milestone, followed by one bounded Important/Critical correction pass.

**Goal:** Record Linux button/motion/wheel reports through the production resident and CLI without losing frame grouping, raw signed values or timestamps.

**Architecture:** Add one validated nested Linux frame action, transactional native Recorder mode and report-time playback callback. Replace completed-recording step pages with bounded byte chunks so wide frames remain transferable.

**Tech Stack:** Rust, existing serde/private Unix socket/isolated capture worker/egui. No dependency.

**Spec:** `docs/superpowers/specs/2026-12-10-linux-frame-recording-design.md`.

## Global constraints

- Approved handoff Task12 only; full originalBASE552d894/full1.0 stay open.
- Schema5/protocol8/no adapters; frame4096/total samples65536/steps65536/held256/duration24h. Result16MiB/chunks8192/one15s read deadline; original Stop2s remains through all finalisation.
- Six measured Linux relative axes only; no coordinate conversion, scaling, deduplication, vendor behavior, host input streams, physical writes or test policy changes.
- Native acceptance uses owned isolated UID1000 subjects with independent C; synthetic policy tests do not establish kernel/vendor equivalence. Alpha9 unchanged.
- Existing isolated worktree; continuous execution with the user's explicitly requested parallel implementation lanes, no routine design/checkpoint approval pauses. The explicit original Windows cold-start approval remains a separate pending requirement.

## Review focus

- A mixed wide report must retain every admitted sample/order/time and transfer even when its JSON exceeds64KiB.
- Error, budget exhaustion or rejected frame must leave no successful partial draft, silently flattened output or unrelated input release.
- Stop-key prefix and synthetic held releases must preserve the original report/finish boundaries, including after ignored rows.
- Chunks with changed identity/length/offset/count/deadline or final EOF must not corrupt or discard a validated recording.
- Editor time shifts, speed changes, multiple reports and failed grouped output must preserve intra-frame data and ownership.

### Task 1: Frame-preserving native recording

**Files:** create `razinux-core/src/workspace/linux_frame.rs` and core/model tests; split Recorder into `razinux-core/src/macro_runtime/recorder.rs` if needed; modify workspace validation, macro Player/output trait, recording/ipc types; service session/recording and client/control tests; CLI tests; store schema/tests; GUI macro StepForm/table/demo and tests; research/parity/progress/changelog.

**Interfaces:** `LinuxInputFrame.samples`, `LinuxInputSample{at_us,event}`, `LinuxInputEvent::{Key{code,down},Relative{axis,value}}`, six `LinuxRelativeAxis` variants; `StepAction::LinuxInputFrame`; `Recorder::push_linux_frame(&[LinuxInputSample],report_at_us)`; `MacroOutput::emit_linux_frame(&LinuxInputFrame)`; `RecordingChunk{recording,offset}` request and response with `total,bytes`; existing `Client::recording_steps` still returns a validated Vec<MacroStep>.

- [x] Write RED model/Recorder tests for measured ordered six-axis/mixed/wide reports, sample/report time bounds, strict shape, sample budget, duplicate/unowned edge filtering, no mixed modes and grouped synthetic releases. Observe missing API failures. Implement core frame types/validation/Recorder; focused tests GREEN.
- [x] Write RED Player/demo/editor tests: one grouped callback at report time, sample-budget yielding, potentially partial frame error retains owned releases, validated macro loops/speed, checked report-time shift retaining payload. Read required Macros renders/HTML/tokens before UI edits. Implement and run focused GREEN.
- [x] Write RED service/client/CLI tests for relative reports, exact prefix Stop/report finish, bad type/time/limits discard, actual Completed-only byte transfer, >64KiB payload, malformed/changed chunks and final EOF. Implement protocol8/chunk serialization within original deadlines; update source-compatible callers/tests and run GREEN.
- [x] Set schema5 with unchanged refusal of old formats; run focused persistence/real fresh-store checks. Freeze shipping code; obtain owned production CLI/service C comparison and independent root reconciliation, retaining real failures. No host events/USB/package/policy changes.
- [x] Run required fmt/strict locked workspace Clippy/tests/build and explicit native GUI checks; one fresh whole-milestone review, one bounded correction pass and appropriate final native revalidation if code changes. Update docs/ledger, commit/push and follow exact-source CI to terminal artifact/package results. Archive only this task workspace, continue full scope and releases.

**Commands and expected results:**

- `cargo test --locked -p razinux-core --test linux_frame_macros`: first fails on missing frame types/API, then all model/Recorder cases pass.
- `cargo test --locked -p razinux-core --test linux_frame_playback`: first fails on the missing grouped output callback/behavior, then all scheduler/ownership cases pass.
- `cargo test --locked -p razinux-gui --test macro_editor`: existing editor tests plus frame retention cases pass; unit StepForm tests also run with `cargo test --locked -p razinux-gui --lib`.
- `cargo test --locked -p razinux-service --test session_recording --test session_recording_stop --test recording_client_control`: new frame/chunk cases fail before their implementation and all pass afterward.
- `cargo test --locked -p razinux --test recording_cli --test recording_timer_cli --test resident_recording`: changed native-recording callers/CLI cases pass.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `cargo build --locked --workspace`: all exit0; test summary has0 failed.
- Task completion uses a private milestone collector that verifies these saved command results, explicit native GUI/store receipts, independently reconciled production guest acceptance, one review/correction record and exact-source terminal CI. The collector exits0 only when all are present. Save it before using `task-done`.
