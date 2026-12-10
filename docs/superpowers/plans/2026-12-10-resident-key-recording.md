# Resident key recording implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans inline. Follow checkbox steps.

**Goal:** Deliver service-owned global key recording with explicit source consent and a usable CLI.

**Architecture:** A platform-independent provider port connects connection-owned service recording state to the fixed CLI's existing isolated worker. Tickets select frozen observations; completed drafts are paged, never automatically saved.

**Tech Stack:** Rust, existing serde/private Unix socket/core Recorder/WorkerPool. No new dependency or workspace schema.

**Spec:** `docs/superpowers/specs/2026-12-10-resident-key-recording-design.md`.

## Global Constraints

- Protocol6, schema4, no backward adapter. Alpha9 downloads unchanged.
- Source catalogue256, path512/name256 bytes,15s catalogue/result expiry,64steps/page, one service recording, existing2s peer idle deadline.
- Linux keys1..255, F12=88 reserved Stop, MSC_SCAN auxiliary; unsupported input invalidates. Preserve microseconds/namespace and never silently clip loss.
- Consent before open; fixed source/executable selected by resident only. No host input/USB/policy/package changes/root application in tests.
- Never OpenRazer/Logitech protocol or DSP. Full Task12/original BASE552d894/1.0 remains open.

## Review Focus

- Reused/foreign/expired source tickets and duplicate Start must not open another stream.
- Disconnect/shutdown during arming, capture or completed retrieval must destroy only owned state.
- Stop in a mixed frame must preserve its earlier keys and exclude stop/later rows, including held-key balancing.
- Clock regression, unsupported motion, loss or malformed provider data must not expose a successful partial macro.
- Maximum catalogues/steps and slow clients must remain bounded and not starve other service requests.

### Task 1: Resident recording path and CLI

**Files:** core recording IPC types; service recording provider/state/client and server integration/tests; CLI production provider/commands; docs/evidence/progress/parity/changelog.

**Interfaces:** service `recording::{Provider,Source,Driver,Read,Frame,Sample}`; Server.with_recording(provider); Client.recording_sources/start_recording/poll_recording/recording_steps(&RecordingStatus)/cancel_recording. Public tickets UUID; internal Source opens its frozen selection; no path/executable in public Start.

- [x] Write RED real-socket provider tests for the above review focus, source consent, states and paging; run and observe missing API.
- [x] Implement core protocol6 and bounded per-peer state/client, keeping source/provider calls outside global locks; run focused tests green.
- [x] Add actual fixed-worker adapter and consent-gated CLI; RED adapter tests against measured Linux sample shapes, then green. Explicit error for unmapped input, no vendor conversion.
- [x] Exercise production service/CLI/worker with independent C in an owned kernel guest, retain hashes/raw data/cleanup and independently reconcile results.
- [x] Run fmt/strict locked Clippy/full workspace tests/build/four native GUI checks; one fresh review and one bounded correction pass.
- [x] Update documentation, commit/integrate exact code, follow CI terminal checks, archive only this plan workspace and continue GUI integration/full1.0.

Accepted code2d7220ce0eed3a402c37f7646b93f5e15d50195f:629ordinary0fail1ignored/4nativeGUI/fmtstrictlockedClippybuild; seven actual production guest cases/all780 files/all495 frozen sources independently reconciled; exactCI48472096771/job148898600458 all19SUCCESS. One fresh review/one fixpass resolved4Important+1Minor. FullTask12/originalBASE552.../1.0 remainopen, alpha9unchanged.
