# Installer integration

The alpha.46 downloads include x86_64 portable, Debian, Arch, RPM and
AppImage builds, a checksum-pinned `razinux-bin` recipe, and the AppImage
runtime source and relink materials. All ten public files match the accepted
build. The public binary recipe pins the verified Arch package. The AUR
registry listing is pending.
[Alpha.46 downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.46)

On a wired Naga Pro, open **Gear → Configure → Device → Read battery** for
the reported charge percentage. The CLI also offers battery and power
diagnostics.
The packaged device pages report measured settings. `--demo` opens labelled
sample workflows. Target desktop authentication and inactive-seat access
still require validation.

Close the GUI and stop the old resident with the matching previous-version
`razinux service stop` before updating all components. On Arch and Fedora,
upgrading from alpha.45 to alpha.46 preserved the saved workspace through
package removal. Use a
separate private `XDG_STATE_HOME` to start fresh when an older format is
unsupported.
[Package upgrade evidence](../docs/releases.md#published-saved-naga-pro-action-and-shortcut-edits--010-alpha46)

The native package owns `/usr/bin/razinux-setup`, installs `70-razinux.rules` under `/usr/lib/udev/rules.d`, and runs `razinux-setup install-access` during configuration and upgrades. That fixed Rust helper reuses the packaged rule, reloads udev, triggers hidraw children of Razer USB parents and exact input-event nodes with input parent vendor `1532`, and waits up to ten seconds for events. It reports refresh failures and retries even when the file is already installed. Removal hooks refresh access after removing the packaged policy. GUI and user-session service never run as root.

The independently written rule covers all Razer USB HID product IDs by matching `idVendor=1532` on the USB parent. It does not depend on USB event properties being copied to hidraw. It grants the active seat user access; it does not make devices world-writable. Alpha.11 also matches input-event parent `id/vendor=1532` without a transport restriction for selected-source recording. Alpha.10 contains only the earlier USB hidraw rule. No global input or uinput grant is added. Input-event seat transitions remain unmeasured, and Bluetooth/control integration still needs separate validation.

The helper preserves unknown rules and masks at every udev priority location (`/etc`, `/run`, `/usr/local/lib`, `/usr/lib`), refuses symlink traversal and unsafe ownership/modes, and atomically creates new policy without replacing concurrently created files. Alpha.12 archives only the two exact historical installer-owned USB payloads at `/etc/udev/rules.d/70-razinux.rules`, using collision-safe backup names without replacing existing backups. Unknown administrator overrides remain protected.

Access activation accepts the observed native udev 262 varlink socket alias and
actual sound-input topology while retaining exact-target metadata/revalidation.
A separately repaired installed-alpha.11 desktop has active-user access to the
current eight Razer HID nodes; inactive-seat revocation and physical GUI recording
remain unverified. [Access scope](../docs/device-access.md)

The current development GUI uses the desktop's XDG FileChooser portal for profile and capture file browsing. A working `xdg-desktop-portal` and desktop-specific backend are needed for that chooser; entering an absolute file path remains available if it is absent. Portal failures are explicit. The GUI uses D-Bus without a new native shared-library dependency. Real chooser interaction on target desktop sessions remains separate acceptance work.

## Portable or source installation

Current source supports a standalone portable or source installation. Build the
complete workspace, then use:

```sh
cargo build --locked --workspace
sh packaging/install.sh --binaries "$PWD/target/debug"
```

This installs binaries, a launcher, original icon and licence notices under
`~/.local`. `--prefix /absolute/path` selects another user-owned prefix. The
launcher points to that installation explicitly; prefixes containing reserved
desktop Exec escape characters are rejected. Before copying application files,
the installer calls `razinux-setup request-access`. That ordinary-user helper
pins `/proc/self/exe` and streams the same open file through polkit into private
administrator-owned staging. A digest check precedes the fixed `install-access`
operation. No executable pathname in the user prefix is reopened as administrator.
Cancellation or failed activation aborts before replacing the user installation;
retrying also refreshes an already installed policy. The GUI and service remain
unprivileged. This build includes the standalone flow; alpha.7 retained its
native-package prerequisite.

## Start at desktop login

The development desktop can register **Start Razinux when I log in** in
Settings. The enabled entry opens the desktop through the current installation
when the desktop session starts. Razinux creates the entry only when the
switch is turned on and removes its entry when the switch is turned off.
Settings preserves entries edited externally. Standard installations and
portable builds use the current executable. An AppImage entry uses the saved
AppImage and its extraction launcher. After moving a portable installation or
replacing an AppImage at a new path, cycle the switch to register that path.
[Desktop Application Autostart Specification](https://specifications.freedesktop.org/autostart/latest/)

The entry is `org.razinux.Razinux.desktop` under `$XDG_CONFIG_HOME/autostart`,
defaulting to `~/.config/autostart`. Its `TryExec` points to the chosen launcher.
The verified 1280 × 800 X11 run used a private config directory and a portable
location containing a space, percent sign and accented letter. It exercised
opt-in, the systemd XDG generator, GIO launch of the exact entry, survival of
the setting after relaunch and opt-out. The unit test covers the AppImage
command. The X11 receipt in `login-startup-current/desktop-6` has SHA-256
`31ab8be8560e08e3e62249440101e1dfff2327ef0a94442ca91313976118efb3`.
[Desktop Entry Exec specification](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html)

## Stage a native package without system changes

```sh
cargo build --locked --workspace
stage=$(mktemp -d)
sh packaging/install.sh --binaries "$PWD/target/debug" --destdir "$stage"
```

The staging root must be an existing empty private absolute directory. This writes the payload under its `usr` subtree, installs no live system rules, invokes no authentication and never runs the GUI or hardware diagnostics. The helper also offers `stage-access --root ABSOLUTE_DIRECTORY` for policy-only packaging. Automated tests use temporary roots and controlled stand-ins for package-hook external commands.

`arch/PKGBUILD` builds a development VCS package with `makepkg`; `arch/razinux.install` performs normal package-manager integration. `debian/postinst` and `postrm` supply the corresponding configure/remove hooks. `razinux-dist` builds the Debian ar/control/data structure and an Arch archive with its package metadata and install hooks. Do not copy hooks from another project or rely on another application's permission package.

## Assemble release candidates

The portable installer, native packages and AppImage carry the same AppStream
metadata. The software centre entry launches `org.razinux.Razinux.desktop`.
Release CI validates the assembled files offline.
[AppStream desktop metadata](https://www.freedesktop.org/software/appstream/docs/sect-Metadata-Application.html)

```sh
cargo fetch --locked --target x86_64-unknown-linux-gnu
cargo run --locked --release -p razinux-dist
```

Run at a clean repository root. Required build tools include GNU tar, gzip, zstd, ar and sha256sum. Package validation tests also require pacman, fakeroot and bsdtar (Ubuntu packages pacman-package-manager, fakeroot and libarchive-tools). The production command builds the locked executables itself and consumes Cargo JSON artifact paths, including a custom CARGO_TARGET_DIR. It refuses stale binary versions, non-regular payload files, incomplete dependency notices and existing output names. It never authenticates, installs a native package or changes live permissions. `dist` contains the portable archive, native packages, release manifest and SHA-256 sums. Native package hooks perform access refresh only when a user actually installs the package through the OS package manager.

The VCS recipe assembles a complete candidate during build(), then extracts its native payload during fakeroot package(). Dependency and Rust standard-library notices therefore follow the same path as release packages. Run `makepkg` from `packaging/arch` with its install script present; the initial recipe targets x86_64. No live installer is called under fakeroot.

## Binary AUR recipe

The release also includes `razinux-bin-VERSION-aur.tar.gz`, containing
`PKGBUILD`, `.SRCINFO` and `razinux.install`. Like Logilux's binary recipe, it
pins an exact published release asset and SHA-256 rather than building Git main.
Razinux uses its already assembled Arch archive as that source, preserving the
same tested binaries, setup helper, access rule and complete licence notices.
`makepkg` installs only its native `usr` payload; package metadata is excluded,
and the reviewed install hook remains owned by the resulting package.

The Arch version removes the Cargo prerelease hyphen; the source URL retains the
exact release tag and filename. The recipe preserves binaries with `!strip` and
declares the current glibc 2.39 baseline. CI verifies `.SRCINFO` against actual
`makepkg`, accepts the expected cached asset, rejects a corrupt one, and stages
the package under fakeroot without running installation hooks or changing the
host. Local release tests now also need `makepkg`.

This is newer than alpha.6; that immutable release's assets are unchanged.
Generating or downloading the recipe does not publish an AUR entry. No Razinux
entry was returned by the AUR package API during the 2026-12-09 audit. Optional
AUR publication and remaining target-desktop checks are tracked
in the [packaging alignment plan](../docs/superpowers/plans/2026-12-09-packaging-alignment.md).
The intended publishing policy matches Logilux: recipe downloads for prereleases,
and optional authenticated AUR updates only after explicit stable publication.

## RPM packages

The Rust assembler now also creates an unsigned x86_64 RPM from the same native
payload and three tested binaries. Its RPM version uses `~` for prereleases;
the download filename retains the Cargo version. The package requires glibc 2.39
and the Fedora desktop libraries, owns its private documentation/licence trees,
and includes the access policy and fixed setup helper. Installation refreshes
access through that helper. Final removal refreshes the remaining Razer HID
children and matching input-event nodes; retiring an old package during an upgrade skips removal activation.
Offline/container environments explicitly defer activation when udev is absent.

`rpm`0.30.2 is pinned as a distribution-only dependency for RPM headers, CPIO and
digests; only payload and gzip features are enabled. Its complete notices include
the additional MIT notice embedded in its CPIO implementation. Fixed source
timestamps and payload order are tested for reproducibility.

CI independently queries RPM metadata/digests, then runs
`scripts/validate-rpm-container.sh dist` in a fresh Fedora container, recording
the resolved image digest. It installs through DNF, verifies files, runs a private
display smoke test as an ordinary user, and removes the package while preserving
private workspace data. This never installs on the development host. Clean
Fedora installation, ordinary-user GUI smoke, removal and private-data
preservation passed exact-source CI at `b14d495` and `837f9ce`. The first run had
found missing `runuser` in the minimal test container; the harness explicitly
installs its Fedora `util-linux` dependency. Actual alpha6-candidate to alpha7 RPM upgrade/removal passed on disposable Fedora,
including ordinary-user GUI saved generation/document preservation across
upgrade. That earlier removal gate checked path/sentinel retention, rather
than database byte identity. Current versioned-upgrade tooling independently
requires the declared new schema and checks old/fresh database digests after
removal. [Alpha.8 → alpha.9 acceptance](https://github.com/jonasthim/razinux/actions/runs/48446725195)
passed the explicit schema2 refusal, fresh schema4 reopen and old/fresh database
checks after removal. This tests
that particular pair without a pre1.0 compatibility promise. Live desktop udev
activation remains separate.

The Fedora gate also runs the packaged EQ worker from both the installed
RPM and the AppImage as an ordinary user. A private PipeWire server and
built-in copy filter exercise filter removal and a server restart on the
same socket. The worker must reject the old graph cookie even when the
replacement sink reuses its serial. The Windows signal comparison and
physical headset acceptance have their own evidence.
[PipeWire copy filter](https://pipewire.pages.freedesktop.org/pipewire/page_module_filter_chain.html) · [BlackShark playback evidence](../docs/research/blackshark-v2-pro-audio.md#selecting-a-playback-sink-from-the-cli)

## AppImage

The pinned zlib1.3.2 source tarball uses its
[official GitHub release asset](https://github.com/madler/zlib/releases/tag/v1.3.2).
Its source version, 1502830-byte size and SHA-256 pin are unchanged from the
earlier fossils URL. CI rejected three undersized responses from that endpoint;
local checks subsequently retrieved identical pinned bytes from both origins.
The response contents from CI were not retained, so their exact cause is unknown.
Input acquisition still rejects mismatched bytes and uses fresh bounded files.

Alpha.8 includes an AppImage and complete corresponding runtime
source/relink companion from the same tested native binaries. The entry point
selects the desktop, CLI or setup executable without forwarding an installer
request to the GUI. A resident service launched from an AppImage uses its own
private extraction under the workspace state directory. Closing the window
does not retire that extraction; service stop does. Failed startup terminates
the owned wrapper process group and cleans its cache.

The explicit installer requests polkit authentication. For every installation it
opens the kernel's running setup executable (`/proc/self/exe`), hashes that
pinned file and streams the same open file through authentication. The elevated
fixed system shell receives it into a private administrator-owned directory,
verifies the digest and executes only `install-access` with a clean environment.
The saved AppImage filename is never reopened or executed as administrator.
Native package-manager hooks call their installed helper directly; explicit
native, portable and AppImage authentication uses the same running-file stream.
`APPIMAGE` and `APPDIR` do not select a file to elevate. Software
tests check the actual helper bytes streamed across the boundary, dispatch,
private cache selection, cancellation and command construction without host
authentication, installation or hardware access. The downloaded public alpha.7
AppImage passed private-display normal GUI close/reopen, resident reuse, service
stop/restart, extraction cleanup and saved intent checks. Clean Ubuntu
administrator success/cancellation and activation retry passed for the versioned
alpha.7 source, including the revised running-helper stream. Real desktop
polkit-agent interaction, FUSE mounting and live udev activation remain separate
acceptance checks.

The runtime is independently built from pinned official type2-runtime and
library sources, including LGPL libfuse. All34 source/archive/patch inputs and
the official build tool have pinned HTTPS URLs, sizes and SHA-256 digests.
Acquisition is explicit. Current source retries a failed or mismatched download
at most three times in fresh named files, verifying the original size and SHA-256
before promotion. Persistent failure reports the asset and expected/actual
verification details; an existing corrupt cache entry is preserved and rejected.
Assembly compiles from the exact unpacked source
companion offline as an ordinary user, verifies the unchanged runtime source
and closed linker inputs, then rebuilds/relinks a deliberately changed FUSE
version as acceptance. The production image uses the baseline runtime.

The source/relink companion is checksummed beside the image and embedded inside
its licence directory, preserving full per-file notices. The image includes
complete runtime/library texts and original artwork rasterised to PNG. The
pinned tool uses zstd; its expected16-byte runtime MD5 field is allowed to change
while all other runtime bytes are checked. Build-tool versions, source/recipe
hashes and the source companion's hash appear in release provenance. This does
not make the Rust GUI glibc-independent: the glibc 2.39/desktop library baseline
still applies.

```sh
cargo fetch --locked --target x86_64-unknown-linux-gnu
cargo build --locked -p razinux-dist
./target/debug/razinux-dist --fetch-appimage-tools target/appimage-tools
./target/debug/razinux-dist --appimage-tools target/appimage-tools
```

Assembly requires a clean source checkout and the build prerequisites in
[the runtime source guide](appimage/README.md), plus `rsvg-convert`. Locally it
uses an ordinary-user network namespace. CI prepares an Ubuntu build-tools
container and selects its immutable image ID through
`RAZINUX_RUNTIME_BUILDER_IMAGE`; runtime compilation/relinking runs with network
disabled and only its private build directory mounted. The tool container is
prepared without sending the repository, target cache or private analysis as a
Docker build context. Default native-only assembly remains available to the
Arch VCS build without AppImage toolchain prerequisites.

Grant execute permission before launching the explicit installer:

```sh
chmod +x Razinux-0.1.0-alpha.19-x86_64.AppImage
./Razinux-0.1.0-alpha.19-x86_64.AppImage --install-access
```

Add `--appimage-extract-and-run` when FUSE mounting is unavailable.

Offline setup installs the fixed rule and explicitly defers activation until a
live desktop session. A failed live refresh remains a retryable failure even
when the rule is already present. The GUI/session never run as administrator.

## Release previews and publication

The [release guide](../docs/releases.md#current-release-workflow) describes
authored per-version notes, exact successful main CI reuse, manual previews and
draft-first immutable publication. Notes are included in each candidate's
checksums and native documentation. An optional manual AUR workflow is prepared
for accepted stable releases with a dedicated identity and verified host keys;
current prereleases cannot pass that gate. No AUR key or live entry is required
to build or download a recipe.

Alpha.12 passed all 19 mandatory exact-source CI gates, nonpublishing preview and
Fedora alpha.11 → alpha.12 schema5 upgrade/removal checks. Its tagged publisher
failed on GitHub HTTP 500 after an empty draft existed; the same draft was
completed with the accepted ten assets and verified before publication. Fresh
public downloads and AUR source verification passed. All 65 normalized runtime
companion members, runtime prefix, recipe, tools and manifest match the prior
independent source/relink proof. The new builder-image ID differs; reuse is
scoped to matching content, without claiming an independent rebuild of that
image. [Alpha.12 release evidence](../docs/releases.md#published-window-resizing-and-installed-session-recovery--010-alpha12)
