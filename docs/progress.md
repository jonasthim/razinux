# Development progress

Razinux is working toward verified Synapse 4 parity in Rust. The
[compatibility ledger](parity.md) tracks the full scope and evidence by feature.

## Latest published release

[0.1.0-alpha.6](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.6)
is the native inventory preview from `3af6125`. The desktop reads cached Razer
HID interface metadata through background IPC and isolated service workers.
It distinguishes waiting, unavailable, disabled and successfully empty scans,
retains previous observations after errors, and starts new workspaces empty.
Saved workspace intent survives normal close and service restart. `--demo`
retains labelled sample controls; `--smoke-test` uses isolated samples.
Physical device controls remain unconnected.

The integration reviewer accepted the correction pass at `6140059`. Versioned
checks passed 463 ordinary software tests plus the explicit display-storage
regression, strict Clippy and locked builds. Exact-source CI and publication
passed. All five public portable/Debian/Arch assets match the accepted candidate;
checksums, provenance, notices, package payloads, staged installer and extracted
GUI/helper close/reopen/resident reuse/restart checks passed again on downloads.
[Release evidence](releases.md#published-native-inventory-preview--010-alpha6)

## Next development work

REA/Ghidra has decompiled the native HID send/get handlers and mapping-engine
storage path. The recovered contracts distinguish transfer completion,
in-memory mapping updates and physical readback. See the
[native decompilation findings](research/native-control-boundaries.md).

Current source also includes a pure Naga normal-stage codec with bounded
decoding and full-bank readback comparison. Its nine software tests cover the
recovered wire contract; physical stage control remains unconnected and
unverified. [Stage-bank evidence](research/protocol-25.md#normal-dpi-stage-banks)

Recover and implement complete model/state contracts, connect physical device
identity, capabilities and observed settings to the native backend, and verify
explicit Apply/readback workflows. Resident input, profiles, remaining device
families and every full-parity row remain part of the 1.0 goal. Protocol analysis
and software fixtures establish contracts; they do not prove physical support.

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
