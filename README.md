# Razinux

An independent, open-source Rust reconstruction of Razer Synapse 4 for Linux, driven by REA analysis of the shipped application and comparison with a Windows reference.

**Development is underway. Full Synapse compatibility is not implemented.** The executable enumerates Razer USB devices and provides a Naga Pro query diagnostic. Setting controls and the native desktop are still being built. A discovered device is not a supported device.

## Build and inspect connected devices

Requires Rust 1.95 or newer for the full workspace, including egui/eframe 0.38. Linux HID access uses hidapi's native Rust backend and basic-udev.

```sh
cargo build --workspace
cargo run -p razinux -- devices
cargo run -p razinux -- hid-devices
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Discovery reads Linux USB sysfs and needs no root access. It does not open device nodes, read serial numbers or send hardware commands. Device names are displayed with control characters escaped. `devices --sysfs-root PATH` supports diagnostics against a supplied sysfs tree.

For `naga-status`, see [Linux device access](docs/device-access.md). This separate command sends query requests through the actual USB control interface; it requires device-node access and reports failed operations explicitly. Read-only here means no setting changes, pairing or firmware updates.

The supplied [UI handoff](docs/design/HANDOFF.md) now defines the desktop's appearance and build order. Step 1 provides theme constants, bundled OFL fonts and a native bootstrap window; it does not yet contain the designed screens or device controls. Run it with `cargo run -p razinux-gui`. The GUI crate has no device-transport dependency. The model and mock backend precede screen work; real backend integration follows in step 12. See [implementation status](docs/design/IMPLEMENTATION.md).

## Reconstruction scope

The approved goal is the complete app: UI workflows and lifecycle, profiles, assignments and Hypershift, macros, model-specific controls, Chroma, audio and microphone features, integrations, onboard memory, pairing and firmware where the reference exposes them. The complete [design](docs/superpowers/specs/2026-12-08-razinux-design.md), [plan](docs/superpowers/plans/2026-12-08-razinux-reconstruction.md) and [parity ledger](docs/parity.md) track that scope.

Product code is Rust throughout. OpenRazer is excluded as a code and documentation reference. Existing Razer assets and binaries are retained only as local analysis inputs; they are excluded from this source repository.

The pinned reference includes App Engine package 4.0.896; the installed Synapse frontend reports 4.0.86.2610281118. Component versions are recorded separately. See [discovery notes](docs/research/2026-12-08-discovery.md) and [protocol provenance](docs/research/protocol-25.md).

## Source layout

- `crates/razinux-protocol`: independently reconstructed wire-behavior contracts.
- `crates/razinux-platform`: native OS integration, initially read-only Linux USB discovery.
- `crates/razinux`: device inventory and Naga query diagnostics.
- `crates/razinux-core`: typed profile intent, separate from observations.
- `crates/razinux-service`: transactional profile storage and bounded IPC framing; resident IPC remains unfinished.
- `crates/razinux-gui`: native bootstrap, shared theme and bundled font faces.
- `docs`: approved design, plans, evidence provenance and compatibility gaps.

Native desktop, background service and further device functionality follow the recovered reference contracts. Tests distinguish static contract checks, runtime comparisons and physical-device acceptance.

MIT licensed. This project is independent of Razer.
