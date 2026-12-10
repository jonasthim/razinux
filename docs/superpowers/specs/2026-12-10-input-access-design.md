# Installer-managed Razer input-event access

The accepted native recorder opens selected Linux event sources as the ordinary
user. Packages currently stage only Razer USB hidraw access. Complete the same
installer-owned policy with active-seat access to input events whose reported
input vendor is 1532. This implements the user's existing request that access be
installed by every installer; it adds no vendor device protocol or GUI flow.

## Evidence and approach

Root inspected four current Naga Pro 0090 event nodes. Their input parents expose
`id/vendor` 1532 and USB bustype 0003. The installed system rule uses nested
`ATTRS{id/...}` syntax. These are measured interface facts, not Bluetooth or
all-device compatibility evidence. Current workstation access does not prove a
new install's access policy.

Append `SUBSYSTEM=="input", KERNEL=="event*", ATTRS{id/vendor}=="1532", TAG+="uaccess"`
to the single embedded/staged `70-razinux.rules` payload. Retain the existing USB
hidraw rule. Transport restriction would needlessly exclude matching input
interfaces; global input/uinput permission or input-group membership would grant
unrelated access. Use the existing authenticated helper and package lifecycle.
No migration adapter or old-rule overwrite is added before 1.0.

## Activation and ownership

Keep policy-file no-follow, owner/mode, precedence/conflict and atomic-install
protections. Enumerate `/sys/class/input/eventN`, validate canonical event/parent
shape and read that input parent's `id/vendor`. Refresh only observed matching
event nodes with fixed udevadm arguments: action change, subsystem input, exact
sysname and exact canonical syspath. Revalidate before issuing each command;
hot-unplug must not broaden selection. Metadata failure or path substitution
must not be treated as a healthy empty selection. Keep the existing scoped USB
hidraw refresh, reload and ten-second settle.

The Rust helper owns install activation. Debian, Arch/AUR and RPM final removal
hooks need equivalent event selection because the helper may already be gone.
Preserve package-specific upgrade and failure semantics. All formats continue
staging identical bytes; portable/AppImage authentication remains pinned to the
running helper. No host rule installation, triggers, input stream, physical USB
operation or elevation is authorised for tests.

## Acceptance and limits

Tests use private sysfs-shaped fixtures based on observed interfaces and inert
udevadm command logs. Cover matching/unrelated vendor, malformed event name,
non-event node, missing vendor/parent, changed canonical target, disappearance,
refresh failure, final removal versus upgrade, and byte-identical staged policy.
Run udevadm verify on the source rule without triggering devices. Retain existing
installer conflict/ownership/mode/symlink tests and workspace checks.

Actual active/inactive graphical-seat ACL changes and removal require a live
owned udev/logind seat; until measured, document them as unverified. Policy
installation, effective access, recording support and device compatibility are
separate facts. This capability remains within Handoff Task 12 and does not
complete native playback, all devices or 1.0.
