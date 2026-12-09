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
| [Published alpha.6](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.6) | Cached native inventory of Linux-reported Razer HID interfaces, an empty new workspace and durable saved profiles/macros. Use `--demo` for labelled sample settings workflows. | Discovery runs in isolated workers; the limited Naga Pro getter diagnostic isolates device queries in its own worker. |
| [Older alpha.5](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.5) | Labelled mouse, keyboard and headset demonstrations with resident workspace persistence. | Earlier Linux USB/HID discovery and limited Naga Pro getter diagnostic. |

The desktop demonstrations cover draft settings, lighting previews, profile
management, focused-window macro recording and sample capture export. Macro
tests show demonstration output. The native inventory reports interface
presence. Stable physical and receiver-child identities, capability detection,
and hardware controls remain open. The Rust application has yet to write a
physical device setting. [Development progress](docs/progress.md)

## Downloads and installation

[GitHub Releases](https://github.com/jonasthim/razinux/releases) provides
x86_64 Debian and Arch packages, a portable archive, release notes and SHA-256
checksums. Binaries are built on Ubuntu 24.04 with Rust 1.95 and require glibc
2.39 or newer and Linux desktop graphics libraries.

Current packaging source also generates RPM, AppImage with its complete runtime
source/relink companion, and a checksum-pinned `razinux-bin` AUR recipe archive.
These are newer than alpha.6 and have not been released; no AUR entry is
published, so `yay`/`paru` installation is unavailable. Remaining package
acceptance and publication are tracked in the
[packaging plan](docs/superpowers/plans/2026-12-09-packaging-alignment.md).

Install the Debian or Arch package through your system package manager, then
open **Razinux** from the app launcher. The package installs and refreshes the
Razer USB HID access policy for the active desktop user. The desktop and its
resident service run as your ordinary user.

To try an extracted archive, run `./bin/razinux-gui` from its root. To install it
under `~/.local`, run `sh packaging/install.sh` as your ordinary desktop user.
The portable installer requires the trusted `/usr/bin/razinux-setup` helper
provided by a native Razinux package and requests administrator authentication
to refresh device access. [Installer details](packaging/README.md)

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

## Compatibility and development

Full parity includes automatic profile switching, assignments and Hypershift,
global macro recording and system playback, model-specific controls, Chroma,
audio and microphone processing, integrations, onboard memory, pairing and
firmware. Each feature needs its own software and physical acceptance where
applicable. [Compatibility ledger](docs/parity.md)

Prereleases ship at tested milestones. APIs and data formats may change before
1.0. Razinux reports unreadable workspace data and preserves the files.
[Release policy and history](docs/releases.md)

See the [documentation index](docs/README.md) for runtime details, design
references and contribution checks. Razinux is independent of Razer and is
licensed under the [MIT License](LICENSE).
