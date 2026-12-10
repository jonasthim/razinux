# Isolated input capture worker implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Connect the accepted Linux capture transport to the resident architecture's bounded ordinary-user child supervision.

**Architecture:** Add a dedicated fixed input-worker role using the existing WorkerPool, framed private pipes and parent-death guard. A typed client opens one selected input node, obtains independent key snapshots and returns complete raw Linux frames through 32-sample pages under one absolute operation deadline. No Razer event conversion is introduced.

**Tech Stack:** Existing Rust/serde/service/platform dependencies; no new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-08-razinux-design.md`, input/service architecture; Task12 of `docs/design/HANDOFF.md`; accepted `docs/research/linux-input-capture.md` and `docs/runtime-workers.md`.

## Global Constraints

- Rust product; GUI never opens USB/input nodes. Service library remains independent of platform/HID dependencies.
- Never consult OpenRazer or reuse Logitech protocol/DSP code.
- Preserve raw Linux numeric domains and CLOCK_MONOTONIC microseconds. Kernel input ID match is not stable physical identity.
- Root refusal before device access; readonly/nonblocking/CLOEXEC/NOFOLLOW native open, no grab, injection, discovery or automatic reconnect.
- Existing worker body4096/frame65536 bounds and reaper ownership remain unchanged.
- No tests access host input/uinput/USB or change host policy/packages. Actual adapter acceptance uses the owned Linux guest.
- Vendor semantics require pinned Razer REA/runtime evidence. This step implements project process/transport policy; it does not guess mouse/keyboard conversions.
- Full Task12 BASE552d894d79dd2cbebb0b01d11d4dc0fe2003a97e and1.0 remain open; GUI recording/resident orchestration/output integration remain required.

## Review Focus

- A frame spanning many pages must retain every event/timestamp and terminate on mismatch, empty progress, wrong offset/ID or an oversized response.
- One deadline/cancellation covers the full logical frame and open handshake; no operation may reset it per page or replay after uncertain reads.
- Parent exit, child exit, malformed protocol and dropped client must close only owned resources and retain pool permits until reaping.
- Terminal loss/end/partial-frame information and non-atomic key snapshots must remain explicit; startup SYN_DROPPED cannot become successful empty capture.
- Selected byte paths and raw numeric fields must roundtrip without UTF-8 conversion, implicit key mapping or unsafe host test access.

### Task 1: Typed parent/server plus actual child entry

**Files:** create `crates/razinux/src/lib.rs`, `input_worker.rs` and `input_worker/{protocol,server,host,client,tests}.rs`; modify `main.rs` for the private fixed role; add serde support to the four existing platform transport value types; add guest/integration evidence and current docs.

**Interfaces:** public Rust `input_worker::{Selection, CaptureSession}`; `CaptureSession::spawn(executable: &Path, pool: &WorkerPool, generation: &str, selection: Selection, timeout: Duration, cancel: &AtomicBool)` and `poll(timeout,cancel)->io::Result<CaptureRead>`, `key_state(timeout,cancel)->io::Result<Vec<LinuxKeyCode>>`. Caller supplies a trusted fixed sibling executable, never a public-IPC selected command. Selection retains absolute byte path up to512bytes and expected InputIdentity. Private CLI `--internal-input-worker EXPECTED_PARENT` refuses root and verifies/arms parent guard before serving. Hello must confirm guard; one open per child. Pending/frame/lost/end/closed/key replies are typed; raw frames max4096 samples, pages max32, frozen ID/count/report-time/offset and cross-frame monotonic validation. Any failed typed exchange retires the child; terminal results close the client and subsequent polls return Closed. No schema/macro format change.

- [x] Write RED tests for page roundtrip/worst-case body bounds, snapshots, malformed/invalid transitions, terminal states and parent deadline/cancellation/reaping; observe failures before implementation.
- [x] Implement the minimal typed worker/client and production CLI route, using existing supervision and native transport. Label all inert fault fixtures.
- [x] Verify parent/server tests and actual guarded CLI lifecycle without host devices.
- [x] Run actual UID1000 production child/client in the owned Linux guest against an independent C observer; compare complete frames/times, snapshot queue preservation and disconnect. Preserve startup/frame-width measurements and limitations.
- [x] Run locked workspace fmt/strict Clippy/tests/build and native checks appropriate to the new CLI/library. Update research/progress/parity and evidence index.
- [x] One fresh milestone review, one bounded Important/Critical RED→GREEN correction pass, no re-review loop. Record deferred Minor findings.
- [x] Commit/push and follow exact-source candidate/package CI. No public release or full parity claim is implied by this component.

Final local acceptance:558 workspace tests/0failed/1ignored in105groups, strict
Clippy/fmt/lockedbuild and four explicit native GUICLIchecks. Onefreshreview
found twoImportant; onebounded RED→GREEN pass fixes top-level/outerMessage
positional shape bypass and stale relative-deadline conversion. No re-review.
Final actual UID1000guest parent+productionCLI repeats normal43rows/19frames,
40+40sampleframes, snapshot retention/removal/live-drop/abrupt cleanup.
Snapshot f27223c84d03e383a9ff8a744b3baa2449abba70a6482e97d5bf41c5df50c59d;
CLI48b1dd12d947c42b995c3c23fee12ebed42d9cefd221e579a897e10b42909561.
Raw pipe pages were not independently tapped. Abruptchildexit0/signal0; no
SIGKILLcausal claim. No newdependency/schema/physicalwrite. Exact-source
CI8a1b9c1 passed all19steps in run48438559762/job148783798628, including
candidate assembly and isolated Fedora/Ubuntu package/installer acceptance.
All558ordinary tests plus4native tests passed. Artifact16352360871 ZIPdigest
6ed0bf2b942cee8ca5603545d57bb3fcb0f27bcd25719b4f510b115c3dcd6872.
This is a candidate result, not a public release or physical/global-input acceptance.
