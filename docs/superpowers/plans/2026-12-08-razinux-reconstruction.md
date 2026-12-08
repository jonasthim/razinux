# Razinux Reconstruction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Recreate Synapse 4 completely in Rust, with independently recovered application and device behavior and a verifiable feature ledger.

**Architecture:** A native Rust desktop and user-session service implement contracts recovered from a pinned Windows reference. Independent Rust transport and protocol components support the device features; the full reference inventory drives subsequent subsystem plans.

**Tech Stack:** Rust, native Linux device interfaces, REA CLI 6.7.0, Windows 11 reference VM. Desktop toolkit and versioned IPC/storage dependencies are selected after reference screen and service inventory.

**Spec:** ../specs/2026-12-08-razinux-design.md (user approved 2026-12-08).

## Global Constraints

- All product code is Rust: desktop, service, protocol adapters, input processing, lighting and audio components.
- Do not read, derive from, depend on, or reuse OpenRazer code or documentation.
- Full feature compatibility remains the acceptance target throughout incremental development.
- The connected Naga Pro is an early hardware validation target, not a reduction of the application or device scope.
- Static analysis alone is not runtime proof.
- Installation authority does not automatically authorize detaching the user's active mouse.
- Execute inline in this session; the user has approved continuation. Do not reopen the approved design or introduce another permission gate for routine implementation.

## Review Focus

- Report-ID-prefixed replies: status and command offsets must match the pinned source for both 65 and 91-byte replies.
- Truncated/unknown-length replies: reject them without indexing past their bounds or reporting success.
- Matching status with a different command: preserve the reference mismatch result and never apply the wrong transaction's observation.
- Disconnected/malformed sysfs entries: discovery must skip disappearing or incomplete devices and preserve other real devices.
- Feature support presentation: discovery and implemented packet parsing must never be shown as complete device support.

## File map

- `docs/research/2026-12-08-discovery.md`: artifact origin, hashes and retained Evidence IDs.
- `docs/parity.md`: all reference-discovered features, their scope, implementation and verification gaps.
- `docs/research/reference-screen-map.md`: observed screens, state transitions and module boundaries.
- `.analysis/evidence/`: complete local analysis records, excluded from public source.
- `crates/razinux-protocol/src/lib.rs`: independent protocol modules.
- `crates/razinux-protocol/src/protocol25.rs`: source-backed protocol 2.5 status classification.
- `crates/razinux-protocol/tests/protocol25.rs`: byte-level regression fixtures derived from the pinned contract.
- `crates/razinux-platform/src/lib.rs`: OS integration facade.
- `crates/razinux-platform/src/discovery.rs`: read-only Linux USB enumeration.
- `crates/razinux-platform/tests/discovery.rs`: temporary sysfs fixture tests covering disappearance and malformed entries.
- `crates/razinux/src/main.rs`: initial executable and honest local device inventory; later native desktop entry.
- `README.md`, `LICENSE`, `.gitignore`, `Cargo.toml`, `Cargo.lock`: source distribution, dependencies, scope and reproducible builds.

## Task 1: Pin and install the full reference

**Consumes:** Official installer SHA-256 e4eabf1a0cf030b773a1a14ed22f4cb337c5f85638863260215b6315d83eb570 and the approved Windows VM.
**Produces:** Versioned App Engine/Synapse/Chroma snapshots, Evidence IDs, observed screen map and an exhaustive initial parity ledger.

- [x] Download the official bootstrap and inspect its resources/managed installer core using REA.
- [x] Resolve production discovery and release manifests from the recovered contract.
- [x] Identify version 4.0.896 and download App Engine, Synapse and Chroma module installers.
- [x] Verify each module against the official manifest's checksum; retain SHA-256 separately.
- [x] Statically extract App Engine; normalize Windows path components into a separate tree with a per-file provenance manifest.
- [x] Run focused REA analysis on actual main/preload/service/USB/WebSocket source paths. Retain the package's native ASAR integrity contradictions explicitly; never treat those bytes as trusted code for Linux execution.
- [x] Complete Windows installation via official package arguments and verify file/registry versions and running reference. App Engine/Synapse installed; Chroma companion remains separately pending.
- [ ] Inspect and record initial/empty/device/profile/macro/module/settings flows.
- [ ] Acquire the actual Synapse and Chroma application payloads and model packages; distinguish these from the shell and bootstrap.
- [ ] Trace missing native/managed boundaries with the provider required by their actual artifact formats.
- [ ] Record all discovered feature requirements, including companion/module/cloud boundaries and physical evidence still needed.

Task 1 continues alongside the source-backed independent components below; its unknowns are not grounds for speculative behavior or a full-compatibility claim.

## Task 2: Reconstruct protocol 2.5 status semantics

**Evidence input:** App Engine 4.0.896 `electron/Protocol/protocol25.js` and `electron/Protocol/protocol25Const.js`; retain a separate focused REA record before implementation.
**Produces:** `get_command_send_status(data: &[u8], command: [u8; 2]) -> CommandStatus`; `is_set_device_mode(data: &[u8]) -> bool`; `is_led_matrix_rgb_effect(data: &[u8]) -> bool`; `is_chroma_effect(data: &[u8]) -> bool`; `is_led_state(data: &[u8]) -> bool`.

- [x] Write literal tests for 90-byte status/command offsets 0/6/7 and 91 or 65-byte offsets 1/7/8.
- [x] Assert status bytes 0,1,2,3,4,5 map to NewCommand, Busy, Success, Failed, Timeout, NotSupported; unknown statuses and unsupported lengths map to Failed.
- [x] Assert a mismatched class/command maps to NotSupported regardless of the status byte.
- [x] Assert device-mode classification requires payload size 2 at offset 5 (90 bytes) or 6 (prefixed), class 0 and command 4.
- [x] Assert lighting classifiers match only [3,10], [15,2] and [3,0] in the corresponding command positions.
- [x] Include all short lengths 0..65 and unknown lengths around 90/91; distinguish valid 65 from invalid 64/66.
- [x] Run `cargo test -p razinux-protocol` and observe failure before adding the implementation.
- [x] Implement the pure Rust contract with one checked layout helper; do not add device writes or claim hardware support.
- [x] Run the protocol tests and strict clippy; record reference scope in module documentation.
- [x] Commit this independently reviewable component with its tests and provenance note.

## Task 3: Real Linux device inventory

**Consumes:** Linux sysfs USB device directories.
**Produces:** `discover_usb(root: &Path) -> io::Result<Vec<UsbDevice>>`, `discover_razer_usb(root: &Path) -> io::Result<Vec<UsbDevice>>`; `UsbDevice { sysfs_name: String, vendor_id: u16, product_id: u16, manufacturer: Option<String>, product: Option<String> }`.

- [x] Test a mixed-vendor fixture; Razer filter matches vendor 0x1532 only.
- [x] Test valid hexadecimal IDs with newlines, malformed IDs, absent optional strings, USB interface directories without IDs, and a disappearing device directory.
- [x] Test deterministic ordering and root-level errors. Discovery must not read serials or hardware state unnecessarily.
- [x] Observe failing tests before implementation.
- [x] Implement std-only read access, handling per-device disappearance without losing healthy siblings.
- [x] Run tests, then compare the CLI's actual 1532:0090 observation with the independent host sysfs read.
- [x] The output says discovered/untested and does not present unavailable controls.
- [x] Commit with README build/run instructions and the open parity ledger.

## Task 4: Reference-derived desktop and service plan

**Consumes:** Task 1 screen map, REA contracts and actual model/schema inventory.
**Produces:** Separate detailed plans for desktop/service/storage, profiles/assignments/macros, device families, lighting, audio and integrations.

- [ ] Fix the native Rust toolkit after testing the reference-derived interaction needs.
- [ ] Define typed IPC, capabilities and separate draft/saved/applied/observed states before the first controls.
- [ ] Map every observed screen/control to a Rust implementation task and a reference/hardware acceptance check.
- [ ] Design fresh-install end-to-end paths with no fixture-seeded bypass of onboarding.
- [ ] Write the exact persistence/profile/macro/import contracts recovered from the reference, with tests for cancellation and state transitions.
- [ ] Implement complete vertical paths; retain unimplemented requirements in the ledger.
- [ ] Review each subsystem against the full approved spec before expanding its plan. Empirical discoveries change implementation details, not the approved full compatibility scope.

## Task 5: Recover protocol 2.5 frames and correlated replies

**Consumes:** Naga middleware build 2611161215; REA `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`, selected main/chunk 7846; source-backed local AST projections.
**Produces:** `Protocol25Encoder::encode(header: [u8; 3], payload: &[u8], packet_size_override: Option<u8>) -> Result<[u8; 90], EncodeError>` and `decode_reply(data: &[u8], sent: &[u8; 90]) -> Result<Reply<'_>, ReplyError>` in `crates/razinux-protocol/src/frame25.rs`.

- [x] Before implementation, test literal 90-byte frame headers, zero padding, payload truncation to the declared size, checksum XOR over bytes 2 through 87, and reserved byte 89.
- [x] Test transaction sequence 0 through 30 then 0, including rejection without advancing on invalid sizes.
- [x] Test a positive packet-size override; zero override retains header size. Reject sizes above 80 before encoding.
- [x] Test 90-byte replies and report-ID-zero-prefixed 91-byte replies; reject other lengths, other report IDs, oversized payloads and corrupt checksums.
- [x] Test exact transaction/class/command correlation before interpreting status or payload. Preserve busy/failed/unsupported status without promoting it to success.
- [x] Run tests RED, implement independent Rust, then verify workspace tests and strict Clippy.
- [x] Document that extra reply validation is deliberate fail-closed behavior; hardware acceptance remains pending.

## Task 6: Naga protocol operations and Linux HID transport

**Consumes:** Task 5 frames, exact Naga middleware operation contracts and actual Linux hidraw/sysfs identity.
**Produces:** independently encoded firmware/DPI/polling operations, model-aware validation and a bounded read-only diagnostic path before exposed setting controls.

- [x] Retain exact command headers, byte order, raw selector fields, response decoding and command routing evidence before implementation. Complete software/onboard selector state-machine interpretation remains in Task 4.
- [x] Write literal command/reply fixtures; observe RED then GREEN for firmware, active DPI and profile polling.
- [x] Discover hidraw entries using USB ancestry and interface identity; never choose a control node from a friendly name alone.
- [ ] Add Linux feature-report transport with checked lengths, device revalidation and serial command ownership; reject disconnected/replaced nodes. Bounded busy-read attempts are implemented; kernel ioctl cancellation remains open for service isolation.
- [x] Surface permission errors without claiming device support. Prepare the minimal Linux access setup as a concrete reviewable change if required for physical tests.
- [ ] Compare actual read-only responses against the pinned Windows reference, recording firmware and transport. Only then validate controlled setting writes and readback.

Tasks 5/6 are additional independently recoverable protocol work while Task 1/4 continue. They do not replace the required native desktop, resident service, persistence, complete feature inventory or other device families.

## Completion gates for the overall project

The detailed plans following Task 4 must cover every row in the approved spec: lifecycle and UI; profiles; assignments and Hypershift; macros; mouse/keyboard/keypad and other family-specific controls; Chroma; playback/microphone/spatial/haptic processing; modules, account/cloud/content and SDKs; onboard memory, pairing and firmware; packaging and installation.

For each required feature, verify reference behavior, implement independent Rust behavior, compare outputs/state transitions, and validate on the relevant hardware/transport where required. Complete native UI/service lifecycle, clean install/upgrade/uninstall, documentation and source release checks. Full compatibility remains unachieved while any required row is partial, blocked, unverified or omitted.

## Plan self-review

Spec coverage: all families and lifecycle requirements are retained in the overall completion gates; Task 4 creates focused implementation plans once their observed contracts exist. Tasks 2 and 3 are bounded independent deliverables, not a replacement for the complete application. API names and signatures above are the shared contract. Each Review Focus item has an explicit owning test.
