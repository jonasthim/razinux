# Development progress

Razinux is working toward verified Synapse 4 parity in Rust. The
[compatibility ledger](parity.md) tracks the full scope and evidence by feature.

## Latest published release

[0.1.0-alpha.5](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.5)
is the resident workspace preview from `f9a28fb`. The shipped desktop opens
labelled demonstration devices. The resident service persists saved profile
and macro data across normal window close and service restart. Linux USB/HID
discovery and the limited Naga Pro getter diagnostic are available in the CLI.

Public portable, Debian and Arch x86_64 artifacts matched the tested CI
candidate. Checks covered checksums, extraction, staging, package metadata,
ordinary-user launch and workspace retention. Full package installation on
target desktop sessions remains open. [Release evidence](releases.md#published-resident-workspace-preview--010-alpha5)

## Current source (unreleased)

Normal desktop startup reads cached Linux Razer HID interface metadata through
background IPC. The CLI and resident service own isolated discovery workers.
The desktop exposes inventory freshness and failures and starts new native
workspaces empty. Saved workspace changes persist. `--demo` opens labelled
sample controls and `--smoke-test` uses isolated samples.

The `ebdd9e8` checkpoint passed its source CI checks. A subsequent integration
review identified prerelease blockers in enumeration error handling,
retention of the last observation across service restart, desktop client
cancellation and startup coordination, and smoke-test storage isolation.
The correction pass now passes the ordinary software suite plus an explicit
isolated display regression, strict Clippy, build,
private smoke-storage checks and normal GUI close/reopen/service-restart checks.
The same reviewer accepted the correction pass at `6140059`. The ordinary
suite passes 463 tests, and CI explicitly runs the additional display regression.
Alpha.6 preparation is underway; exact-source CI and packaged-artifact acceptance
remain before publication. [Checkpoint CI](https://github.com/jonasthim/razinux/actions/runs/48269194692)

## Acceptance still open

- Verify discovery and reconnects on physical hardware. Establish stable
  device and receiver-child identities, map capabilities, and verify
  device-specific reads, writes and readback. The Rust application has yet to
  write a physical device setting.
- Complete resident lifecycle, automatic profile switching, global
  recording and system playback. Exercise package installation, upgrades,
  uninstall and native file chooser interaction on target desktop sessions.
- Implement and verify the remaining Synapse device families and feature
  areas, including Chroma, audio and microphone processing, integrations,
  onboard storage, pairing and firmware. [Full parity scope](parity.md)
