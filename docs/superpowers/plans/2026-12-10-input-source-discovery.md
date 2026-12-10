# Input source discovery implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans for this single inline task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add bounded read-only source discovery and require an observed-node stamp when opening a Linux capture.

**Architecture:** Platform metadata model/native scanner; exclusive frozen catalogue mode in the existing guarded input worker; bounded resident-side client and escaped CLI diagnostic. No GUI/public capture IPC or source permission integration yet.

**Tech Stack:** Existing Rust/serde/service/platform dependencies, no new dependency or workspace schema.

**Spec:** `docs/superpowers/specs/2026-12-10-input-source-discovery-design.md`, approved global `2026-12-08-razinux-design.md`, Task12 of `docs/design/HANDOFF.md`.

## Global Constraints

- Rust product; ordinary-user workers; GUI never opens input/USB. Never consult OpenRazer or reuse Logitech protocol/DSP code.
- Vendor semantics need pinned Razer REA/runtime evidence. This component is independently measured Linux metadata/process policy only.
- No event streams, uniq/serial or effective permission checks during discovery. No host input/USB/uinput opens, policy/packages or root app in tests.
- Bounds:512byte paths,256byte optional fields,256 sources,1024 scanned entries,4MiB document,512byte chunks. Existing body4096/frame65536 unchanged.
- InputSelection stamp is mandatory; no legacy unbound overload. Node cookie/kernel ID are not stable/unique physical identity. No auto reconnect or clean-start inference.
- FullTask12 BASE552d894d79dd2cbebb0b01d11d4dc0fe2003a97e and1.0 stay open. Publishedalpha9source7137ded/assets/tags stay unchanged.

## Review Focus

- A same-ID node replacing an event path must fail the old selection, without making an absolute uniqueness claim.
- Authored embedded/trailing LF and non-UTF8 metadata must survive; optional oversize/unreadable data cannot silently truncate or remove otherwise valid sources.
- Directory/root failures, source/scan/document limits and disappearing entries must not become healthy empty snapshots.
- Catalogue/capture modes cannot mix, snapshots cannot refresh mid-transfer, and malformed offsets/lengths/shapes/duplicates must retire the worker.
- One original deadline/cancellation governs the whole operation and reaping; discovery must never call capture open/read or imply effective permission/recording readiness.

### Task 1: Source scanner, bound selection, isolated snapshot and CLI

**Files:** create `crates/razinux-platform/src/input_sources.rs` plus focused native/tests submodules; modify platform input_capture/native to require InputSelection; reexport Selection from the platform in `crates/razinux/src/input_worker.rs`; add `input_worker/sources_client.rs` and catalogue tests; extend protocol/server/host/client helpers; add `input-sources [--json]` diagnostic/main route and appropriate tests/docs. Private Linux measurement/acceptance stays in main `.analysis`.

**Interfaces:** platform `InputNodeStamp {filesystem:u64,inode:u64,device:u64}`, `InputSelection {path:Vec<u8>,identity:InputIdentity,node:InputNodeStamp}`, `InputSource {selection,name:Option<Vec<u8>>,phys:Option<Vec<u8>>,capabilities:RawInputCapabilities}`, `InputInventory {sources:Vec<InputSource>,unavailable_entries:u32}`; strict serde named structs/validation; `discover_input_sources(sysfs:&Path,nodes:&Path)->io::Result<InputInventory>`; `LinuxInput::open(selection:&InputSelection)` compares fstat stamp then kernel ID. Worker `capture_sources(executable:&Path,pool:&WorkerPool,timeout:Duration,cancel:&AtomicBool)->io::Result<InputInventory>` trusts fixed sibling CLI, one fresh child/guard and fixed native roots. SourcesBegin→SourcesStarted{length}, SourcesRead{offset}→SourcesChunk{offset,bytes,finished}; one frozen document, no restart/interleave. Parent validates complete document before return. Diagnostics escape untrusted names/paths; JSON preserves bytes. No root/path override in the public CLI.

- [x] Write RED tests for framing-LF/raw metadata/limits/skips, observed-node mismatch and source-only versus capture-only worker states, frozen chunk transfer, invalid data/shapes/offsets/deadlines/cancellation/reaping; observe failures before code.
- [x] Implement the minimal platform model/scanner and mandatory descriptor-stamp check; update existing capture callers/tests with explicit observed stamps. Green targeted checks use inert/private fixtures and metadata only.
- [x] Implement exclusive frozen catalogue mode, strict codec/client, fixed-root ordinary-user CLI and escaped/JSON output; run targeted malformed/maximum/actual guarded child checks.
- [x] Freeze code and run actual UID1000 guest CLI/client against an independent C collector, including same-ID event-path reuse: old selection rejected, new selection opens only after guest-only access setup. Metadata discovery succeeds without evdev read access. Retain all failed attempts and cleanup receipts; root independently verifies subjects/raw values.
- [x] Run fmt, strict locked Clippy, locked workspace tests/build and appropriate native GUI checks; update evidence/progress/parity and API limitations.
- [x] One fresh whole-milestone review on the most capable reviewer, one bounded Important/Critical RED→GREEN fix pass, no re-review; record deferred Minor findings.
- [x] Commit/push clean source and follow its exact-source CI to terminal acceptance. No new public release or full parity claim is implied; continue the overall goal.

Review correction: the one-shot CLI uses `capture_sources_collected` to include confirmed retirement/collection under the original Instant; resident discovery remains asynchronous. Both Important findings have RED→GREEN tests; the Minor root wording is clarified. Corrected guest acceptance is independently checked. Exact source `c29a52c` is integrated into main and [all 19 CI steps passed](https://github.com/jonasthim/razinux/actions/runs/48456169968). Full Task12/1.0 remains open; published alpha.9 is unchanged.
