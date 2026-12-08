# Razinux

An independent, open-source Rust reconstruction of Razer Synapse 4 for Linux, driven by REA analysis of the shipped application and comparison with a Windows reference.

**Development is underway. Full Synapse compatibility is not implemented.** The current executable enumerates Razer USB devices; it cannot yet configure them. The protocol crate reproduces selected source-backed reply-classification behavior. A discovered device is not a supported device.

## Build and inspect connected devices

Requires Rust 1.85 or newer. The implemented components have no external crate dependencies.

```sh
cargo build --workspace
cargo run -p razinux -- devices
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Discovery reads Linux USB sysfs and needs no root access. It does not open device nodes, read serial numbers or send hardware commands. Device names are displayed with control characters escaped. `devices --sysfs-root PATH` supports diagnostics against a supplied sysfs tree.

## Reconstruction scope

The approved goal is the complete app: UI workflows and lifecycle, profiles, assignments and Hypershift, macros, model-specific controls, Chroma, audio and microphone features, integrations, onboard memory, pairing and firmware where the reference exposes them. The complete [design](docs/superpowers/specs/2026-12-08-razinux-design.md), [plan](docs/superpowers/plans/2026-12-08-razinux-reconstruction.md) and [parity ledger](docs/parity.md) track that scope.

Product code is Rust throughout. OpenRazer is excluded as a code and documentation reference. Existing Razer assets and binaries are retained only as local analysis inputs; they are excluded from this source repository.

The pinned reference includes App Engine package 4.0.896; the installed Synapse frontend reports 4.0.86.2610281118. Component versions are recorded separately. See [discovery notes](docs/research/2026-12-08-discovery.md) and [protocol provenance](docs/research/protocol-25.md).

## Source layout

- `crates/razinux-protocol`: independently reconstructed wire-behavior contracts.
- `crates/razinux-platform`: native OS integration, initially read-only Linux USB discovery.
- `crates/razinux`: executable, initially device-inventory diagnostics.
- `docs`: approved design, plans, evidence provenance and compatibility gaps.

Native desktop, background service and further device functionality follow the recovered reference contracts. Tests distinguish static contract checks, runtime comparisons and physical-device acceptance.

MIT licensed. This project is independent of Razer.
