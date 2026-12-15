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
polkit-agent and broader live udev/seat acceptance remain separate work; the
current local active-user observation is scoped below.

Razinux is still in development. The [alpha.20 prerelease](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.20) includes Debian, Arch and RPM packages with installer-managed access. The rule included in `packaging/70-razinux.rules` applies to every USB Razer HID product with USB parent vendor ID `1532`; it has no model or product-ID allowlist. It gives the active local desktop user access through the system seat manager. It does not require the GUI or user-session service to run as root.

Alpha.12 accepts the observed native udev 262 varlink socket alias as well as
the existing control interface. Scoped input refresh/removal handles the actual
sound-input topology without letting unrelated sound nodes block Razer event
maintenance. Matching targets still need observed metadata and revalidation;
there is no global input or uinput grant.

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

The event policy extension first shipped in alpha.11; alpha.10 downloads are
unchanged. Four Naga Pro USB event parents were observed with the matching vendor
field. The separately repaired installed-alpha.11 desktop retained its old
schema4 state and historical rule backup, started the matching resident and
showed devices in Gear as confirmed by the user. Local active-user access now
works for the eight observed HID interfaces: three Viper Mini `008a` and five
Naga Pro `0090`, attached to two actual USB parents. Gear still lists interfaces,
without physical-device grouping or mapped controls. These observations do not
establish inactive-seat revocation, physical GUI recording or other transports.
A valid installed rule, effective access, recording support and device
compatibility are separate facts.
[Implementation scope](superpowers/specs/2026-12-10-input-access-design.md)

## Access by transport

| Device path | Access policy | Current implementation |
| --- | --- | --- |
| USB HID, including USB receivers | Active local desktop user; packaged Razer vendor rule when the OS needs it | General USB/HID discovery; the existing rule covers all Razer USB HID product IDs |
| Bluetooth HID | Bluetooth pairing and the corresponding OS HID access policy | Razer-vendor HID metadata can be listed when the OS reports it; Bluetooth permission/control integration remains to be implemented |
| Input events for recording | Published active-seat rule matches input parent vendor `1532` | Narrowly scoped installer activation; inactive-seat ACL acceptance, physical GUI recording and other transports remain unverified |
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
preserves unknown conflicting rules and masks in `/etc`, `/run`,
`/usr/local/lib` and `/usr/lib`. Alpha.12 recognises only the two exact historical
installer-owned USB policy payloads at `/etc/udev/rules.d/70-razinux.rules`.
It archives recognised bytes under a collision-safe backup name before installing
the current policy, without overwriting an existing backup. Unknown overrides,
symlinks, unsafe ownership/modes and other conflicts remain protected and may
require administrator review. This is narrow installer-owned policy maintenance,
not general rule conversion or private-workspace migration.

### Restart the resident from Settings

Use **Settings → Daemon → Restart** to replace an idle service. The resident
checks that the request identifies its current instance and workspace and
comes from a fresh connection. It accepts the request when that connection
is the only client. The application opens the same saved workspace after
connecting to the replacement service. If the resident has already exited,
the button starts it through the ordinary per-user launcher.

A private X11 test replaced the published alpha.27 resident with the development
protocol 16 helper and retained the saved workspace. The test kept a second
client connected while Restart was pressed and observed that it continued to
receive replies. After it disconnected, Restart created a new resident. It
also recovered after the fixture stopped the resident. In each case the saved
workspace generation and document hash agreed. The test used private storage
and masked hardware access.

- Settings and alpha.27 transition receipt SHA-256 `5395befe9f9c243d963ddcf44a57107333a4668fd371e78ece4bd7d4853ef006`

### Keep the desktop in the system tray

Enable **Settings → Keep running in the system tray** to keep the desktop
available after its window closes. Open it again from the tray icon or the
normal Razinux launcher. The same desktop retains its page and drafts.
Closing the window still finishes pending saves and restores any lighting
preview. The tray menu can quit the desktop. The separate resident follows
its usual service lifecycle.

A tray host must be available before closing can leave the desktop parked.
If the host disappears, a parked desktop reopens its window. On Plasma the
desktop checks the shell's registered tray host because the watcher can
still advertise a host after the panel has disappeared. [Plasma host](https://github.com/KDE/plasma-workspace/blob/v6.8.4/applets/systemtray/statusnotifieritemhost.cpp) · [Plasma watcher](https://github.com/KDE/plasma-workspace/blob/v6.8.4/statusnotifierwatcher/statusnotifierwatcher.cpp)

### Recover an outdated resident

Quit the app before upgrading. If it is parked in the tray, choose
**Quit Razinux** from the tray menu.
When reopened, alpha.62 replaces an idle alpha.60 or alpha.61 resident and
reopens the existing workspace. Let a busy resident finish its operation before
reopening the desktop. If Gear still reports an outdated resident, stop it
with its matching previous-version binary and choose **Rescan** to retry the
workspace load. Rescan protects drafts, recordings and pending operations.
[Current upgrade instructions](releases/v0.1.0-alpha.62.md)

Alpha.54 recognises current prerelease versions in the initial shutdown
exchange. It confirms the old resident owns the same workspace and is idle
before restarting it. This covers the alpha.52 and alpha.53 resident
processes that could stay open after a package upgrade.

Alpha.24 can replace an idle alpha.23 resident that owns the same workspace.
It checks the resident's identity and active client count, requests graceful
shutdown, then opens the workspace with the installed helper. A busy
resident or a different workspace stays in place. The verified upgrade
preserved the saved workspace in all three cases.

Alpha.20 can also recover from the alpha.12 upgrade failure.
During initial workspace loading it checks whether the protocol 8 resident
owns the expected workspace and reports no other active clients. It requests
graceful shutdown on that same connection and starts the installed helper once
the old endpoint closes. A busy resident or a different workspace requires
manual resolution. The recovery path leaves saved settings and workspace
formats untouched and applies only to the verified shutdown exchange.

The development desktop also handles an idle helper with the current session
protocol after its executable is replaced at the same installed path. It checks
the socket peer's executable identity and the workspace before requesting a
graceful shutdown. The matching installed helper must be executable. In a
private X11 test the development desktop replaced the published alpha.19
helper and reopened the same workspace. A busy helper, a different workspace,
and a helper started from another location stayed in use. The replay receipt
has SHA-256 `48c8785281647dd94202fe5075f6c713a0cdbfa9416fbda39af69e5e4ce1a54e`.

The rule must sort before the system seat-late access rule. Its `uaccess` policy
requires an active graphical session managed by logind; headless access needs a
separate installation policy. Do not solve an access error by launching the app
as root or making all device nodes world-writable.

Native package removal reloads udev and refreshes matching devices' seat access.
Deleting a rule file alone does not immediately revoke an existing device ACL,
and another installed policy may continue granting access. The portable
installer has no automatic policy-removal command. Remaining desktop polkit,
udev/logind and inactive-seat revocation checks remain separate from the local
active-user observation above.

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
ID1 and is labelled **incomplete**. The installed alpha.12 diagnostic also
read these fields on a cabled `1532:008f` running firmware 2.1. It reported the
same five DPI rows and incomplete profile list. Other firmware remains unverified. [Measurement details](research/naga-read-state.md)

Development builds also provide a wheel assignment diagnostic for the
wired Naga Pro. It checks firmware 2.1, mode 0/0, active profile 1 and
sideplate status 4 before displaying the slot 1 replies. The output shows
both the requested selector and the reported mode. On the measured mouse,
normal and Hypershift requests returned the same reported mode.
[Wheel assignment evidence](research/naga-button-assignment.md)

```sh
cargo run -p razinux -- naga-wheel-status --device /dev/hidrawN
```

Choose the Naga control interface from the general HID inventory; this command rejects other products or interfaces. Paths are assigned by Linux and may change after reconnecting. Read-only diagnostics still transmit getter requests, so the kernel may require read/write access to the HID node.

In alpha.18, open **Gear → Configure → Device → Read on-board slots** to see
slot usage on the wired Naga Pro. The diagnostic `naga-onboard-status` supports
firmware 2.1 in mode 0/0 with active profile 1. It reports the active ID,
profile count, ID list and maximum onboard profile capacity. The measured
mouse reported capacity 5, count 1 and a list with only ID 1.
[Wired profile evidence](research/naga-read-state.md#wired-onboard-profile-capacity)

```sh
cargo run -p razinux -- naga-onboard-status --device /dev/hidrawN
```

On the measured wired mouse, alpha.19 adds **Gear → Configure → Device →
Read battery**. For the command-line charge and power readouts, use the same
wired control interface.

```sh
razinux naga-battery-status --device /dev/hidrawN
razinux naga-power-status --device /dev/hidrawN
```

[Battery evidence](research/naga-battery.md) · [Power evidence](research/naga-power.md)

The diagnostic takes a private per-interface lock, revalidates device identity/generation and invalidates a failed session. Its bounded busy-response polling does not make a kernel ioctl cancellable. The [protocol notes](research/protocol-25.md) and [Naga reference record](research/naga-pro-reference.md) describe the evidence and remaining acceptance work. Successful discovery or a successful getter is not a full-compatibility claim.
