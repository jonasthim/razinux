# Native service and desktop implementation

Implements the approved complete-app design incrementally; it does not reduce its compatibility target. Execute inline with superpowers:executing-plans and the existing isolated worktree. No renewed design-approval gate is required.

**2026-12-08 handoff update:** [HANDOFF.md](../../design/HANDOFF.md) supersedes this plan's UI appearance and execution order. Use its original purple visual design, neutral wording and supplied art. The GUI is `razinux-gui`. Implement against `MockBackend` before connecting a real daemon in handoff step 12. Existing storage, framing and research work remains useful, but the private IPC task below is deferred while following that build order. See [adoption status](../../design/IMPLEMENTATION.md).

## Decisions and boundaries

Use eframe/egui 0.38 for native rendering. A private layout study compiled and rendered the captured tab/card/slider structure under Xvfb with Glow. The study is excluded from product source and sends no device commands. Its default widgets require custom styling and layout refinement before visual parity; full macro/key-map/lighting/accessibility comparisons remain acceptance work. eframe 0.38 requires Rust 1.95, so the complete native application will require that compiler version. Existing protocol/platform crates remain independently buildable with their earlier MSRV where dependency resolution permits.

The product desktop talks only to a Rust user-session service. It does not own device transports or macro execution. Closing a window leaves service state alive. The service uses the existing checked Naga transport; other device families remain explicit unknown capabilities until their contracts are implemented.

Keep intent and observations separate: editing a draft does not modify a saved profile; saving a profile does not assert hardware application; an acknowledgement is not an independent readback. The current Linux raw selector values differ from the Windows profile display, so exposing setting writes requires completing that selector/mode trace and controlled hardware verification.

## Shared contracts and files

- `crates/razinux-core`: serializable internal profile/settings/device/operation types; no UI or OS dependencies. Internal format versioning is independent of vendor import/export compatibility.
- `crates/razinux-service`: transactional SQLite profile repository, typed IPC server/client and resident device operations.
- `crates/razinux-desktop`: native navigation, device/profile/macro/module/settings workflows backed by the service.
- `docs/research/`: exact reference contracts, screen map and operation-specific evidence.

IPC version 1 uses a four-byte little-endian length prefix and a bounded JSON body (maximum 65536 bytes). Requests/responses carry request IDs. Reject unknown versions, oversized/truncated frames and nonmatching peer UIDs. The socket and runtime tree are private to the current user. Avoid unbounded connection/thread growth. Device operations serialize through one owner and move kernel-blocking work off the UI thread; full cancellation requires worker-process isolation rather than pretending a thread timeout cancels an ioctl.

## Task 1: Profile intent and transactional persistence

- [x] Define a versioned internal `Profile` with stable ID, display name, device-family identity, typed Naga intent and revision. Preserve unsupported vendor data only in separately identified import material; do not imply an internal JSON file is a Synapse-compatible export.
- [x] Write literal tests for profile creation, update, independent duplicate, deletion, missing records, duplicate names, revision conflict and reopening persistent storage. Observe RED before implementation.
- [x] Use SQLite transactions and prepared parameters. Migrations validate schema version; reject newer unsupported schemas without rewriting them. Bound imported/stored documents.
- [x] Do not seed tests past onboarding: initial list is empty; tests call the same creation API used by IPC/UI.

## Task 2: Private IPC and resident lifecycle

- [ ] Define typed request/response messages and operation errors; intent mutations and observations have separate variants.
- [ ] Test real Unix socket framing, size bounds, truncation, version rejection, request correlation and disconnect/reconnect before implementing handlers.
- [ ] Verify peer identity using kernel credentials; create a private socket without clobbering another live service or unrelated filesystem object.
- [ ] Wire profile handlers to the actual repository and device enumeration/query handlers to the actual platform layer. No fixture-seeded production device/state list.
- [ ] Demonstrate two client connections observe the same saved profile and that closing a client does not stop the service.

## Task 3: Native navigation and profile workflows

- [ ] Reproduce the captured application tabs, device sub-tabs, profile selector/menu, floating assignment editor and empty states using independently created assets.
- [ ] Implement empty-install profile creation, rename, duplicate, delete, reconnect and saved/draft/disconnected states against real IPC.
- [ ] Device pages show actual discovered identity and observed state. Enable a setting only when its operation/capability is implemented and accepted for that transport.
- [ ] Test keyboard navigation, text input, resize/scroll, contrast and accessibility; capture and inspect the actual native app at reference dimensions.
- [ ] Reconstruct DPI/stages, polling, lighting, power, calibration, mapping and memory controls from exact recovered contracts, including failure/readback state.

## Task 4: Complete application expansion

The original approved plan and parity ledger retain macros, Hypershift and all assignments; per-application switching; all device families; Chroma/Studio/integrations; audio/microphone/spatial/haptic processing; account/cloud/content; pairing/firmware and packaging. Create precise subsystem plans from their evidence, implement complete user paths, and compare them with the reference. The 336-entry catalog is an inventory source, not a supported-device list.

Each completed vertical path needs passing meaningful tests, fresh code review at the appropriate integration point, observed native UI validation and named physical/reference evidence where required. No full-compatibility claim is permitted while a required row remains partial or unverified.
