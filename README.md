# Razinux

An independent, open-source Razer peripheral manager for Linux, written in Rust.
Razinux targets full Synapse 4 compatibility. **Physical device controls are
still in development.** See the [compatibility ledger](docs/parity.md) for
coverage and remaining work.

![Razinux Gear screen listing two synthetic HID interfaces](docs/images/development/native-inventory.png)

Current Rust desktop build showing synthetic interface metadata in native
inventory mode.

## What you can use today

| Version | Desktop | Device diagnostics |
| --- | --- | --- |
| [Published alpha.11](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.11) | Native GUI and CLI selected-source recording, explicit consent, Stop/Cancel and transactional drafts; installers stage scoped Razer input-event access. Portable, DEB, Arch, RPM, AppImage and a pinned downloadable AUR recipe. System playback and physical controls remain unfinished. | The same expanded Naga Pro read-only diagnostic; no physical setting writes. |
| [Earlier alpha.10](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.10) | Native inventory, durable workspace and macro editing; selected-source CLI recording preserves Linux keys, buttons, motion and wheel reports. Portable, DEB, Arch, RPM, AppImage and a pinned AUR recipe. Private schema5 requires separate fresh state for older formats. GUI global recording and physical controls remain unfinished. | Expanded Naga Pro read-only diagnostics, measured on USB `1532:0090` firmware2.1; incomplete profile lists stay explicit. |
| [Earlier alpha.9](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.9) | Macro data and capture foundations with private schema4. | The same read-only diagnostic; no physical setting writes. |
| [Earlier alpha.8](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.8) | Installer and diagnostic preview with private schema2. | The same expanded read-only diagnostic; no physical setting writes. |

Older milestones are recorded in the [release history](docs/releases.md).

The desktop demonstrations cover draft settings, lighting previews, profile
management, focused-window macro recording and sample capture export. Macro
tests show demonstration output. The native inventory reports interface
presence. Stable physical and receiver-child identities, capability detection,
and hardware controls remain open. The Rust application has yet to write a
physical device setting. [Development progress](docs/progress.md)

The Naga Pro read-only diagnostic includes measured
class1 stages, sideplate and onboard profile/identity fields. The profile list
reports five entries but returns only one ID; the command labels it incomplete.
It includes a reported serial display line, which should be removed before
sharing output.
[Read-state evidence and limits](docs/research/naga-read-state.md)

## Downloads and installation

[Alpha.11 downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.11)
include x86_64 Debian, Arch and RPM packages, an AppImage and portable archive,
plus a checksum-pinned `razinux-bin` AUR recipe, complete AppImage runtime
source/relink materials, release notes and SHA-256 checksums. Every format uses
the same tested Rust binaries, built on Ubuntu 24.04 with Rust 1.95 and requiring
glibc 2.39 or newer and desktop graphics libraries.

The downloadable AUR recipe can be extracted in a clean directory and installed
on Arch with `makepkg -si`. No AUR registry entry is published yet, so installation
by package name through `yay` or `paru` is unavailable. Prereleases ship recipe
downloads; optional registry publication follows accepted stable releases, as in
Logilux. [Packaging and installation details](packaging/README.md)

Install the Debian, Arch or RPM package through your system package manager, then
open **Razinux** from the app launcher. The package installs and refreshes the
Razer USB HID and reported-vendor input-event access policy for the active desktop user. The desktop and its
resident service run as your ordinary user.

For the AppImage, grant execute permission with `chmod +x` and launch it.
Use `--appimage-extract-and-run` when FUSE mounting is unavailable; add
`--install-access` for its explicit administrator-authenticated access setup.
[AppImage and upgrade instructions](docs/releases/v0.1.0-alpha.11.md)

To try an extracted archive, run `./bin/razinux-gui` from its root. To install it
under `~/.local`, run `sh packaging/install.sh` as your ordinary desktop user.
The portable installer requests administrator authentication and sets
up device access independently, using the same fixed setup operation as
AppImage. A native Razinux package is no longer a prerequisite. [Installer details](packaging/README.md)

Before upgrading, close the GUI and stop the old resident service with
`razinux service stop`. Alpha.11 retains schema5/protocol8 from alpha.10 and preserves unsupported schema2/3/4 files unchanged;
it cannot open them. Keep the old file and use a separate private
`XDG_STATE_HOME` directory to start fresh. No migration is provided before1.0.
[Upgrade details](docs/releases/v0.1.0-alpha.11.md#downloads-and-private-formats)

## Build and run the current source

Use Rust 1.95 or newer, a C compiler and Linux desktop development libraries.
The [CI workflow](.github/workflows/ci.yml) lists the Ubuntu build dependencies.
Build the whole workspace so the desktop can launch the sibling `razinux`
helper when needed.

```sh
cargo build --locked --workspace
./target/debug/razinux-gui
```

Use the demo flag to open the labelled sample devices.

```sh
./target/debug/razinux-gui --demo
```

Use `./target/debug/razinux-gui --smoke-test` for an isolated, timed launch
with sample data. To inspect reported interfaces from the CLI, run
`./target/debug/razinux devices` or `./target/debug/razinux hid-devices`.
`naga-status` is a separate query command for specific Naga Pro USB
interfaces. [Device access and diagnostics](docs/device-access.md)

## Record one Linux input source

Run the matching ordinary-user service with `razinux service run`, then in a
second terminal:

```sh
razinux recording-sources
razinux record-input --source /dev/input/eventX --consent --stop-after-ms 5000 > draft.json
```

Use a source actually listed by the service; keep it idle and release its
keys/buttons before admission. The result is an unsaved JSON draft. The timer
requests Stop rather than promising an exact cutoff. Recording access to the
selected event node is required; the installed USB HID rule does not grant it.
GUI global source selection and system playback remain unfinished.
[Recording behaviour and limits](docs/releases/v0.1.0-alpha.11.md)

## Compatibility and development

Full parity includes automatic profile switching, assignments and Hypershift,
global macro recording and system playback, model-specific controls, Chroma,
audio and microphone processing, integrations, onboard memory, pairing and
firmware. Each feature needs its own software and physical acceptance where
applicable. [Compatibility ledger](docs/parity.md)

Reference work now retains actual saved-macro and shortcut projections. In its
first controlled activation attempt, the scratch window received no macro A edges
after the trigger. Successful native playback remains unverified. [Measured boundaries](docs/research/native-macro-playback-runtime.md)

[Implementation evidence](docs/research/implementation-evidence.md) links source
boundaries to pinned Razer artifacts, recovered functions, direct observations
and remaining assumptions. Current installed native hashes have been rechecked.
[Rust/Linux and hardware/DSP acceptance](docs/research/validation-evidence.md)
remain independent requirements; no DSP-equivalence result is established.

Published alpha.10 includes the measured [Linux capture transport](docs/research/linux-input-capture.md),
[isolated worker](docs/research/linux-capture-worker.md),
[source selection](docs/research/linux-input-sources.md),
[admission boundary](docs/research/recorder-admission.md) and
[frame-preserving CLI recorder](docs/research/linux-frame-recording.md).
Eight production guest cases,700 ordinary tests and the release checks passed.
Its private workspace format is schema5; older formats are preserved and refused.

Alpha.11 ships [global source recording in the native GUI](docs/research/native-gui-recording.md)
with explicit consent, admission/progress, Stop/Cancel and complete draft rollback.
Its 743 workspace tests, strict Clippy, formatting and build pass. All 19
[exact-source CI gates](https://github.com/jonasthim/razinux/actions/runs/48571868525)
and the preview/upgrade/public-download checks pass. Current installers also stage
scoped active-seat input-event access for reported Razer vendor `1532`; exact-node
activation preserves administrator overrides. [Access scope](docs/device-access.md)

Actual physical GUI recording, active/inactive-seat ACLs, multi-source capture,
system playback and physical controls remain unverified or unfinished.

Saved macros retain [explicit key identities](docs/research/macro-key-identity.md)
and [integer microseconds](docs/research/macro-timing.md), with exact decimal
millisecond editing. Pre-1.0 migrations are not provided.

Prereleases ship at tested milestones. APIs and data formats may change before
1.0. Razinux reports unreadable workspace data and preserves the files.
[Release policy and history](docs/releases.md)

See the [documentation index](docs/README.md) for runtime details, design
references and contribution checks. Razinux is independent of Razer and is
licensed under the [MIT License](LICENSE).
