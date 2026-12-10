# Recorder Stop implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans inline. Follow checkbox steps.

**Goal:** Add bounded external completion, configurable stop controls and the complete Linux EV_KEY namespace to resident recording, with a timed CLI consumer.

**Architecture:** Keep service-owned guarded capture. A Stopping phase drains available complete frames under one original deadline; the fixed native port supplies its kernel-domain finish clock. Client state binds identity/trigger/phase/count and deadlines.

**Tech Stack:** Rust, existing serde/nix clock/WorkerPool/private Unix socket/core Recorder. No new dependency or workspace schema.

**Spec:** `docs/superpowers/specs/2026-12-10-recorder-stop-design.md`.

## Global Constraints

- Protocol7/schema4/no pre1.0 adapters. Source/ticket consent unchanged, catalogue256/path512/name256/arm1s/live24h/frame4096/steps65536/page64/result15s retained.
- Stop has one2s deadline across polls/duplicate Stop/other RPC/partial frames. No automatic retry/replay/reopen; loss/error discards.
- All EV_KEY1..0x2ff remain LinuxEvdev, configurable key or External trigger; no vendor/physical or motion/wheel support claim.
- Pendingfalse is not an atomic kernel fence. No host input/USB/root app/policy/package change in tests; authored guest grants only.
- Never OpenRazer or Logitech protocol/DSP. Full Task12/originalBASE552.../1.0 remain open; alpha9 unchanged.

## Review Focus

- Queued frames and Rust partial frames must not be discarded by a successful Stop; hidden kernel packets must not be claimed detected.
- Stop repeats, idle readers/writers, pings and cumulative driver work must not extend the first deadline or revive retired input.
- A late/regressing/failed finish clock or duration boundary cannot yield a clipped successful draft.
- Client trigger/identity/phase/completed totals cannot change across status or data; final-page EOF cannot lose validated local data.
- Timed external capture must record F12 and Linux button/advanced codes, while configured stop keys are excluded precisely; unsupported axes remain explicit failure.

### Task 1: External completion and complete EV_KEY capture

**Files:** core recording/ipc types; service recording port/session/client/deadline integration and tests; native resident port/CLI and tests; docs/evidence/progress/parity/changelog. Keep responsibilities focused; split capture state/client helpers if needed.

**Interfaces:** StopTrigger::{External{},Key{code}}, RecordingPhase::Stopping, RecordingStatus.stop; RecordingStart.stop, RecordingStop{recording}; Driver.poll(until,cancel)/clock_us(cancel), RecorderInput.poll_before(until,cancel), Read::Pending{partial_frame}; Client.start_recording(source,consent,stop), stop_recording(id), recording_steps(&observedCompleted); private per-socket control state.

- [x] Obtain and independently reconcile native packet-boundary prerequisite before new boundary fixtures. Write RED service Stop/queue/partial/clock/trigger/deadline tests; observe missing API/behavior failures.
- [x] Implement service/core protocol7, bounded drain, full EV_KEY preservation and fixed native clock/partial bridge. Run focused tests green, preserving all old recording cases with explicit triggers.
- [x] Write RED client/CLI tests for immutable state, single deadline, timer/trigger validation and completed-result recovery. Implement state binding and timed CLI, then focused green.
- [x] Freeze shipping code; verify actual service/CLI Stop with independent C in the owned kernel, queued/held/partial/unsupported/clock-bound scopes and cleanup. Root reconciles raw data/source/binaries/manifests, retaining failures.
- [x] Run fmt/strict locked Clippy/full workspace tests/build/four native GUI checks; one fresh whole-milestone review and one bounded Critical/Important correction pass, no re-review.
- [x] Update documentation, commit/integrate exact code, follow CI terminal checks, archive only this plan workspace; continue GUI/access/motion/playback/releases/full1.0.
