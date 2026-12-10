# Razinux documentation

Start with the [project README](../README.md) for downloads, installation and
source commands.

| Topic | Where to look |
| --- | --- |
| Release and development status | [Development progress](progress.md), [release history and policy](releases.md), [changelog](../CHANGELOG.md) |
| Device and feature coverage | [Compatibility ledger](parity.md), [reference device catalogue](research/device-catalog.md) |
| Installation and diagnostics | [Installer integration](../packaging/README.md), [Linux device access](device-access.md) |
| Resident service and discovery | [Isolated device workers](runtime-workers.md) |
| Linux input source discovery | [Metadata-only CLI, observed-node selection and evidence](research/linux-input-sources.md) |
| Foreground application research | [KWin window selection, native Wayland and XWayland identities, and foreground snapshot measurements](research/linux-foreground.md) |
| Mouse/wheel transport research | [Actual Linux frame, high-resolution wheel and loss measurements](research/linux-relative-motion.md) |
| Native frame recorder | [Alpha.10 grouped input, byte transfer and current limits](research/linux-frame-recording.md) |
| Desktop development | [UI handoff](design/HANDOFF.md), [implementation status](design/IMPLEMENTATION.md), [1.0 work plan](superpowers/plans/2026-12-08-handoff-to-1.0.md) |
| Reference and protocol evidence | [Discovery notes](research/2026-12-08-discovery.md), [installer boundary](research/installer-reference.md), [protocol provenance](research/protocol-25.md), [native decompilation](research/native-control-boundaries.md), [Naga Pro reference](research/naga-pro-reference.md), [measured Naga read state](research/naga-read-state.md), [polling rates](research/naga-polling.md), [button assignment](research/naga-button-assignment.md) |
| Implementation provenance | [Artifact/function/runtime evidence index](research/implementation-evidence.md), [independent hardware and DSP validation](research/validation-evidence.md) |
| Macro and Linux input boundaries | [Saved key identity](research/macro-key-identity.md), [microsecond timing](research/macro-timing.md), [isolated input capture](research/linux-capture-worker.md), [Recovered macro contracts](research/macro-execution-boundaries.md), [native recorder observations](research/native-recorder-runtime.md), [mouse/wheel observation and limits](research/native-mouse-recorder.md), [retained frontend trace](research/macro-frontend-mouse.md), [saved-macro activation observation](research/native-macro-playback-runtime.md), [Rust Linux output adapter](research/linux-output-adapter.md), [isolated kernel observation](research/linux-input-kernel.md), [Windows driver boundaries](research/native-driver-boundaries.md) |

## Contribution checks

Run the workspace checks before proposing changes. Resolve vendor behavior from
pinned REA artifacts and direct observations before deriving fixtures; identify
synthetic faults and project policy explicitly. Inspect actual Linux interfaces
before their fixtures, and capture physical acceptance separately. The ordinary Linux
suite needs Python 3 for controlled subprocess fixtures and `dbus-daemon` for
private-bus tests; the Arch recipe declares both as check dependencies.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The display-based storage regression is opt-in locally and mandatory in CI.
With Xvfb and xauth installed, run:

```sh
cargo test --locked -p razinux-gui --test cli -- --include-ignored
```

This starts only an isolated software preview with private XDG storage. Ordinary
workspace tests do not require a display server.

When a change affects what users can install or use, update the README and
[development progress](progress.md) with the same change. Record capability
evidence in the [compatibility ledger](parity.md) and verified release artifacts
in the [release history](releases.md). Keep published release notes tied to
their exact artifacts.
