# Razinux documentation

Start with the [project README](../README.md) for downloads, installation and
source commands.

| Topic | Where to look |
| --- | --- |
| Release and development status | [Development progress](progress.md), [release history and policy](releases.md), [changelog](../CHANGELOG.md) |
| Device and feature coverage | [Compatibility ledger](parity.md), [reference device catalogue](research/device-catalog.md) |
| Installation and diagnostics | [Installer integration](../packaging/README.md), [Linux device access](device-access.md) |
| Resident service and discovery | [Isolated device workers](runtime-workers.md) |
| Desktop development | [UI handoff](design/HANDOFF.md), [implementation status](design/IMPLEMENTATION.md), [1.0 work plan](superpowers/plans/2026-12-08-handoff-to-1.0.md) |
| Reference and protocol evidence | [Discovery notes](research/2026-12-08-discovery.md), [protocol provenance](research/protocol-25.md), [Naga Pro reference](research/naga-pro-reference.md) |

## Contribution checks

Run the workspace checks before proposing changes. Use software fixtures for
device behaviour and capture physical acceptance separately.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

When a change affects what users can install or use, update the README and
[development progress](progress.md) with the same change. Record capability
evidence in the [compatibility ledger](parity.md) and verified release artifacts
in the [release history](releases.md). Keep published release notes tied to
their exact artifacts.
