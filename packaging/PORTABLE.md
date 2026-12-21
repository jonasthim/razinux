# Razinux native inventory preview

This development build opens a cached native Razer HID interface inventory and preserves workspace intent through a resident Rust service. **Full Synapse compatibility is unfinished.** Reported interfaces do not yet establish physical/receiver-child identity or mapped controls. `--demo` opens the labelled sample mouse, keyboard and headset workflows. Neither mode writes hardware settings. The published alpha.5 release predates native GUI inventory and opens demonstration devices by default.

## Run

Published Linux x86-64 artifacts are built on Ubuntu24.04 with Rust1.95 and require glibc2.39 or newer, X11 or Wayland, libxkbcommon and OpenGL runtime libraries.

From the extracted portable archive:

```sh
./bin/razinux-gui
./bin/razinux-gui --demo
./bin/razinux --help
```

From a native package, launch `razinux-gui` from the application menu or terminal. Run it as your ordinary desktop user. Explicitly saved profiles/macros persist locally; Tile/List is a demonstration view preference. Saved workspace intent lives under `$XDG_STATE_HOME/razinux/workspace.sqlite3`, or `~/.local/state/razinux/workspace.sqlite3` when unset. Unknown or unreadable data is preserved with an explicit error. Native Setup reports cached service connectivity; metadata does not verify control-interface permissions. Demo Setup results remain labelled samples. A new native workspace starts empty. Existing stored profile intent is preserved.

The optional BlackShark playback EQ command uses the packaged Rust
plug-in, the locally supplied driver configuration and a gain file.
Run `./bin/razinux blackshark-eq --help` for the portable command or
`razinux blackshark-eq --help` after installation. With AppImage, pass
`--razinux-cli blackshark-eq --help`. The current audio session must
provide PipeWire and WirePlumber 0.5.18 or later.
[Playback command and configuration](https://github.com/jonasthim/razinux/blob/main/docs/research/blackshark-v2-pro-audio.md#selecting-a-playback-sink-from-the-cli)

The Leviathan V2 stereo route uses the same packaged Rust library and audio
session. Run `razinux leviathan-stereo --help` or `razinux leviathan-stereo
resident --help` for the selected-sink command. The flat route accepts the
native centre-focus level. The optional `--reference` and `--gains` pair enables
the verified native 31-band EQ with an exact locally generated speaker configuration.
Use `razinux leviathan-stereo import-reference SOURCE DESTINATION` to extract
the verified local table directly from either pinned official driver installer.
Use `--razinux-cli leviathan-stereo --help` with AppImage. Physical speaker and
saved-profile control remain in development.
[Leviathan playback command and configuration](https://github.com/jonasthim/razinux/blob/main/docs/research/leviathan-v2-stereo-path.md#non-flat-selected-sink-and-resident-route)


The desktop starts the sibling `bin/razinux` session helper when necessary, verifies its private endpoint and workspace identity, and leaves it running after window close. Keep the bundled binaries together. `./bin/razinux service status` and `./bin/razinux service stop` inspect or stop this service in your user session; they do not enable physical controls. Native startup enables isolated metadata monitoring; `service inventory` reads the cached observation and `service rescan` queues discovery. Failed discovery retains the previous observation with an error. If a protocol-compatible storage-only service is already running, stop it before reopening the native GUI. Before upgrading, close the GUI and stop the old resident service with its installed `razinux service stop` command.

Development builds can gracefully retire an idle protocol 8 resident that
owns the same workspace during initial desktop startup. This recovery is
limited to checking ownership and requesting shutdown. Private IPC and
workspace formats can change before 1.0.
[Upgrade recovery](../docs/device-access.md#recover-an-outdated-resident)

## Install

Install the `.deb` or `.pkg.tar.zst` through your distribution's normal package installer. The package carries the vendor-wide USB HID access policy and configures the root-controlled setup helper. Different administrator overrides are preserved and reported. The policy covers Razer USB HID product IDs; Bluetooth and other transport integration remain in development.

The portable installer included in this build sets up access independently:

```sh
sh packaging/install.sh
```

It installs under `~/.local` and requests normal administrator authentication only
for the fixed system-access operation. The running setup helper is pinned and
streamed into administrator-owned staging before that operation, without a
native-package prerequisite. Cancelling leaves existing application files
untouched. Alpha.7 required the native package first; the installer in this build removes
that prerequisite. Direct archive execution is available without
installation; device-node permission failures remain explicit. These development
packages are unsigned; verify the published SHA-256 sums before installation.

## Diagnostics and limits

`./bin/razinux devices` and `./bin/razinux hid-devices` enumerate OS metadata without sending device reports. A discovered device is not proof of feature support.

The separate `naga-status` command sends getter requests on Naga Pro USB008f/0090 control interfaces. It requires device-node access and does not change settings, pair devices or update firmware. See [device access](docs/device-access.md) before using it.

The macro recorder captures input while this window is focused, using frame timing. Test displays a bounded demonstration trace. Global capture, system playback, resident switching, physical mouse/keyboard/headset settings, host audio processing, integrations, onboard writes, firmware/pairing and complete device coverage are still in development.

Profile file browsing uses the XDG desktop FileChooser portal. A working `xdg-desktop-portal` with the desktop backend is needed; an absolute path can be entered directly when unavailable. Target-desktop chooser interaction still needs acceptance. [The compatibility ledger](docs/parity.md) preserves the full target. Nothing in this preview establishes full hardware parity.

Before1.0, APIs and data formats may change without compatibility adapters. Unreadable user files must be preserved and errors explicit.

## Verify and trace

`SHA256SUMS` beside the downloads verifies the release files. `FILELIST.sha256` verifies extracted portable contents. `release.json` records the exact source revision, target, compiler and support boundary. Third-party licence texts, Rust standard-library copyright notices and their provenance index are in `share/licenses/razinux/third-party`; first-party font notices are under `crates/razinux-gui/assets/fonts`.

Source and issues: [github.com/jonasthim/razinux](https://github.com/jonasthim/razinux). The app is an independent community project and is not made, endorsed or supported by Razer.

For a saved Leviathan V2 profile, the Audio editor’s Playback device tab imports a local verified reference and applies the saved stereo preset and centre focus to the selected compatible USB sink. The existing PipeWire and WirePlumber requirements apply.
