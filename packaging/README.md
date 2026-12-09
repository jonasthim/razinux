# Installer integration

Razinux is in development. There is no verified 1.0. [0.1.0-alpha.6](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.6) is the published native inventory preview with portable, Debian and Arch artifacts. CI and all downloaded public assets passed checksum, provenance, extraction, staging and ordinary-user native smoke checks. Candidate and public GUI/helper binaries passed normal close/reopen, resident reuse and service restart with saved intent unchanged. Physical controls remain unconnected; `--demo` exposes labelled sample workflows. Full package installation on target desktop sessions remains separate acceptance work.

The native package owns `/usr/bin/razinux-setup`, installs `70-razinux.rules` under `/usr/lib/udev/rules.d`, and runs `razinux-setup install-access` during configuration and upgrades. That fixed Rust helper reuses the packaged rule, reloads udev, triggers hidraw children of Razer USB parents, and waits up to ten seconds for events. It reports refresh failures and retries even when the file is already installed. Removal hooks refresh access after removing the packaged policy. GUI and user-session service never run as root.

The independently written rule covers all Razer USB HID product IDs by matching `idVendor=1532` on the USB parent. It does not depend on USB event properties being copied to hidraw. It grants the active seat user access; it does not make devices world-writable. Bluetooth and other transports still require their separate backend integration.

The helper preserves different rules and masks at every udev priority location (`/etc`, `/run`, `/usr/local/lib`, `/usr/lib`), refuses symlink traversal and unsafe ownership/modes, and atomically creates new policy without replacing concurrently created files.

The current development GUI uses the desktop's XDG FileChooser portal for profile and capture file browsing. A working `xdg-desktop-portal` and desktop-specific backend are needed for that chooser; entering an absolute file path remains available if it is absent. Portal failures are explicit. The GUI uses D-Bus without a new native shared-library dependency. Real chooser interaction on target desktop sessions remains separate acceptance work.

## Portable or source installation

Install the native package through your system software installer first to establish the root-controlled access helper. Then a portable archive, or a full source build, can use:

```sh
cargo build --locked --workspace
sh packaging/install.sh --binaries "$PWD/target/debug"
```

This installs binaries, a launcher, original icon and licence notices under `~/.local`. `--prefix /absolute/path` selects another user-owned prefix. The launcher points to that installation explicitly; prefixes containing reserved desktop Exec escape characters are rejected. The installer invokes only the trusted `/usr/bin/razinux-setup` through the system authentication agent, including refresh retries. It refuses to elevate a binary in the user-writable prefix. A missing native helper or failed authentication is an explicit installation error, never a successful permission setup claim.

## Stage a native package without system changes

```sh
cargo build --locked --workspace
stage=$(mktemp -d)
sh packaging/install.sh --binaries "$PWD/target/debug" --destdir "$stage"
```

The staging root must be an existing empty private absolute directory. This writes the payload under its `usr` subtree, installs no live system rules, invokes no authentication and never runs the GUI or hardware diagnostics. The helper also offers `stage-access --root ABSOLUTE_DIRECTORY` for policy-only packaging. Automated tests use temporary roots and controlled stand-ins for package-hook external commands.

`arch/PKGBUILD` builds a development VCS package with `makepkg`; `arch/razinux.install` performs normal package-manager integration. `debian/postinst` and `postrm` supply the corresponding configure/remove hooks. `razinux-dist` builds the Debian ar/control/data structure and an Arch archive with its package metadata and install hooks. Do not copy hooks from another project or rely on another application's permission package.

## Assemble release candidates

```sh
cargo fetch --locked --target x86_64-unknown-linux-gnu
cargo run --locked --release -p razinux-dist
```

Run at a clean repository root. Required build tools include GNU tar, gzip, zstd, ar and sha256sum. Package validation tests also require pacman, fakeroot and bsdtar (Ubuntu packages pacman-package-manager, fakeroot and libarchive-tools). The production command builds the locked executables itself and consumes Cargo JSON artifact paths, including a custom CARGO_TARGET_DIR. It refuses stale binary versions, non-regular payload files, incomplete dependency notices and existing output names. It never authenticates, installs a native package or changes live permissions. `dist` contains the portable archive, native packages, release manifest and SHA-256 sums. Native package hooks perform access refresh only when a user actually installs the package through the OS package manager.

The VCS recipe assembles a complete candidate during build(), then extracts its native payload during fakeroot package(). Dependency and Rust standard-library notices therefore follow the same path as release packages. Run `makepkg` from `packaging/arch` with its install script present; the initial recipe targets x86_64. No live installer is called under fakeroot.

## Binary AUR recipe

Current source also assembles `razinux-bin-VERSION-aur.tar.gz`, containing
`PKGBUILD`, `.SRCINFO` and `razinux.install`. Like Logilux's binary recipe, it
pins an exact published release asset and SHA-256 rather than building Git main.
Razinux uses its already assembled Arch archive as that source, preserving the
same tested binaries, setup helper, access rule and complete licence notices.
`makepkg` installs only its native `usr` payload; package metadata is excluded,
and the reviewed install hook remains owned by the resulting package.

The Arch version removes the Cargo prerelease hyphen; the source URL retains the
exact release tag and filename. The recipe preserves binaries with `!strip` and
declares the current glibc2.39 baseline. CI verifies `.SRCINFO` against actual
`makepkg`, accepts the expected cached asset, rejects a corrupt one, and stages
the package under fakeroot without running installation hooks or changing the
host. Local release tests now also need `makepkg`.

This is newer than alpha.6; that immutable release's assets are unchanged.
Generating or downloading the recipe does not publish an AUR entry. No Razinux
entry was returned by the AUR package API during the 2026-12-09 audit. Automatic
AUR publication, AppImage and remaining distribution lifecycle checks are tracked
in the [packaging alignment plan](../docs/superpowers/plans/2026-12-09-packaging-alignment.md).
The intended publishing policy matches Logilux: recipe downloads for prereleases,
and optional authenticated AUR updates only after explicit stable publication.

## RPM candidates

The Rust assembler now also creates an unsigned x86_64 RPM from the same native
payload and three tested binaries. Its RPM version uses `~` for prereleases;
the download filename retains the Cargo version. The package requires glibc2.39
and the Fedora desktop libraries, owns its private documentation/licence trees,
and includes the access policy and fixed setup helper. Installation refreshes
access through that helper. Final removal refreshes the remaining Razer HID
children; retiring an old package during an upgrade skips removal activation.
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
Fedora acceptance is pending the corrected CI run; the first run installed and
verified the RPM, then found missing `runuser` in the minimal test container.
The harness now explicitly installs its Fedora `util-linux` dependency. Live desktop udev and
real version-to-version upgrades remain separate acceptance work.

## AppImage preparation

Current source includes an AppImage entry point and explicit `--install-access`
dispatch, but no accepted AppImage release is available yet. The entry point
selects the desktop, CLI or setup executable without forwarding an installer
request to the GUI. A resident service launched from an AppImage uses its own
private extraction under the workspace state directory. Closing the window
does not retire that extraction; service stop does. Failed startup terminates
the owned wrapper process group and cleans its cache.

The explicit installer requests polkit authentication. For an AppImage it
elevates the system shell first, creates a private administrator-owned extraction
directory there, then runs the image's fixed setup operation. Native or portable
invocations continue to require the root-controlled native helper. An unrelated
`APPIMAGE` inherited from a terminal is ignored. Software tests check dispatch,
private cache selection, cancellation and command construction without host
authentication, installation or hardware access. Actual AppImage extraction,
administrator success/cancellation and clean resident lifecycle still need
container acceptance before publication.

The official type2 runtime statically links additional libraries, including
LGPL libfuse. AppImage publication is gated on complete notices, corresponding
source/relink materials and a validated runtime build. A downloaded runtime's
top-level MIT notice alone is not the licence closure.

## Release previews and publication

The [release guide](../docs/releases.md#current-release-workflow) describes
authored per-version notes, exact successful main CI reuse, manual previews and
draft-first immutable publication. Notes are included in each candidate's
checksums and native documentation. An optional manual AUR workflow is prepared
for accepted stable releases with a dedicated identity and verified host keys;
current prereleases cannot pass that gate. No AUR key or live entry is required
to build or download a recipe.
