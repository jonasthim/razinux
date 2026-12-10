# Linux device access for Razer devices

Razinux targets the full Razer device catalogue and feature set across device families and transports. General discovery and permission setup are model-independent. Current feature coverage is tracked separately in the [compatibility ledger](parity.md) and [device catalogue](research/device-catalog.md); those documents distinguish the target from verified implementations.

## Normal installation

Run Razinux as your ordinary desktop user. If Linux already grants access to a
device, no additional permission setup is necessary. Native packages install and
refresh their access policy automatically. Alpha.8 also lets the portable
installer request administrator authentication and install access independently,
without a native-package prerequisite. It pins the running setup helper and
streams that open file into administrator-owned staging for the fixed operation;
it never reopens a user-prefix pathname as administrator or elevates the GUI.
Cancellation leaves the application installation untouched, and permission or
activation failures remain explicit. Alpha.7 required a native package before
portable installation.

The AppImage offers explicit `--install-access` setup through administrator
authentication. It pins the running setup executable, streams those same bytes
into administrator-private staging and verifies them before the fixed operation.
The GUI and resident service stay unprivileged. Use `chmod +x` on a fresh download
and `--appimage-extract-and-run` when FUSE mounting is unavailable. Installer
cancellation/success/retry checks passed in disposable Ubuntu; real desktop
polkit-agent and live udev activation remain separate acceptance work.

Razinux is still in development. The [alpha.11 prerelease](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.11) includes Debian, Arch and RPM packages with installer-managed access. The rule included in `packaging/70-razinux.rules` applies to every USB Razer HID product with USB parent vendor ID `1532`; it has no model or product-ID allowlist. It gives the active local desktop user access through the system seat manager. It does not require the GUI or user-session service to run as root.

Applications can benefit from permissions installed by other software. For example, on the development workstation, Solaar already supplies a Logitech access rule, so Logilux needs no additional manual rule there. That existing Logitech rule does not grant Razer access. This is an operating-system permission difference, not a Razer-only application requirement.

## Discover connected devices

```sh
cargo run -p razinux -- devices
cargo run -p razinux -- hid-devices
```

`devices` lists Razer USB identities from sysfs. `hid-devices` lists all Razer-vendor HID interfaces reported by the OS, regardless of product ID, interface number or reported bus. It includes unknown models and clearly marks feature support as unverified. Neither command opens a control session or sends device reports. An empty inventory does not prove that no Razer device is connected: an interface may be unavailable, use another transport or require a different identity mapping.

Discovery, permission to open an interface and implemented feature support are separate checks. Giving an application access to a device does not implement its protocol.

Published alpha.10 also offers `razinux input-sources [--json]` for Linux input
metadata and `razinux recording-sources` for a consented recording selection.
The [metadata diagnostic](research/linux-input-sources.md) reads no event stream
and does not check effective read access. Recording opens only the selected
source after consent and admission checks.

Alpha.11 connects recording to the native GUI and extends the same
installer policy with `uaccess` for `/dev/input/event*` nodes whose input parent
reports vendor `1532`. This event rule has no model or transport allowlist. It
does not grant access to unrelated input devices or `/dev/uinput`. Installer
activation and native-package final removal refresh only observed matching
event nodes, alongside the existing USB hidraw targets. Every format stages the
same policy bytes through its existing setup path.

This policy extension ships in alpha.11; alpha.10 downloads are unchanged. Four current Naga Pro USB
event parents were observed with the matching vendor field; other transports
and actual active/inactive-seat ACL changes remain unverified. A valid installed
rule, effective access, recording support and device compatibility are separate
facts. See the [implementation scope](superpowers/specs/2026-12-10-input-access-design.md).

## Access by transport

| Device path | Access policy | Current implementation |
| --- | --- | --- |
| USB HID, including USB receivers | Active local desktop user; packaged Razer vendor rule when the OS needs it | General USB/HID discovery; the existing rule covers all Razer USB HID product IDs |
| Bluetooth HID | Bluetooth pairing and the corresponding OS HID access policy | Razer-vendor HID metadata can be listed when the OS reports it; Bluetooth permission/control integration remains to be implemented |
| Input events for recording | Current-source active-seat rule matches input parent vendor `1532` | Narrowly scoped installer activation; live seat ACL acceptance and other transports remain unverified |
| Other USB control interfaces | Backend-specific access for the actual interface | Remains part of the full device/backend implementation |
| Audio, microphone and video interfaces | Existing desktop audio/video APIs and their OS permissions | Host processing and family-specific controls remain tracked in the compatibility ledger |

A USB-only hidraw rule cannot serve as a universal permission policy for every transport. Each backend must use the OS interface appropriate to that device, while the app remains unprivileged.

## Repair a permission failure during development

Use the installer setup operation when opening a selected interface fails with
a permission error and an appropriate policy is missing:

```sh
cargo run -p razinux-setup -- request-access
```

This requests administrator authentication for the fixed access-policy operation.
The application and resident service remain ordinary-user processes. The helper
preserves conflicting rules and masks in `/etc`, `/run`, `/usr/local/lib` and
`/usr/lib`; it does not overwrite an administrator's file. An older manually
installed rule may therefore require administrator review before the current
payload can be installed. No automatic rule migration is provided before 1.0.

The rule must sort before the system seat-late access rule. Its `uaccess` policy
requires an active graphical session managed by logind; headless access needs a
separate installation policy. Do not solve an access error by launching the app
as root or making all device nodes world-writable.

Native package removal reloads udev and refreshes matching devices' seat access.
Deleting a rule file alone does not immediately revoke an existing device ACL,
and another installed policy may continue granting access. The portable
installer has no automatic policy-removal command. Real desktop polkit, live
udev/logind activation and inactive-seat revocation remain acceptance work.

## Model-specific development diagnostics

The `naga-status` command is a Naga Pro protocol diagnostic, separate from general discovery and the all-device product scope. It accepts USB `1532:008f` or `1532:0090`, control interface0. Published alpha.7 queries firmware, device mode, DPI class0, global polling and polling profile1. Alpha.8 also queries reported serial, edition, sideplate, active onboard profile, profile count/list and normal class1 DPI stages, then observes the mode again. It does not expose setting writes, pairing or firmware updates.

```sh
cargo run -p razinux -- naga-status
cargo run -p razinux -- naga-status --device /dev/hidrawN
```

Alpha.8 prints the device's reported serial as display text; remove that
line before sharing diagnostic output. This serial is not a verified stable
receiver/child identity. The added getters were measured on USB `1532:0090`,
firmware major/minor2.1, in mode0. The profile list reported5 but supplied only
ID1 and is labelled **incomplete**. Other firmware and `1532:008f` remain
unverified for these additional reads. [Measurement details](research/naga-read-state.md)

Choose the Naga control interface from the general HID inventory; this command rejects other products or interfaces. Paths are assigned by Linux and may change after reconnecting. Read-only diagnostics still transmit getter requests, so the kernel may require read/write access to the HID node.

The diagnostic takes a private per-interface lock, revalidates device identity/generation and invalidates a failed session. Its bounded busy-response polling does not make a kernel ioctl cancellable. The [protocol notes](research/protocol-25.md) and [Naga reference record](research/naga-pro-reference.md) describe the evidence and remaining acceptance work. Successful discovery or a successful getter is not a full-compatibility claim.
