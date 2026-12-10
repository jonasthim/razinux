# Rust Linux virtual-input adapter

Current source implements `razinux-platform::input_output`, an independent Rust
uinput boundary for future resident playback. Its real adapter passed an isolated
Linux guest observation as UID 1000. The macro GUI and resident executor are not
connected to it yet; GUI Test still displays demonstration output. This does not
establish full macro or physical-device support.

A later [C-only output-boundary measurement](linux-output-bounds.md) found that
a minimal six-axis descriptor splits a 256-sample write into 19 kernel reports;
larger tested bursts lost samples. That descriptor differs from the Rust
adapter's four axes. Its API frame bound is not a promise of one delivered
kernel packet, lossless 4096-sample output or compositor acceptance.

## Implementation boundary

The adapter takes explicitly named Linux EV_KEY codes and relative axes, without
Windows VK/scan, hook-flag, compiled-descriptor or HID conversions. Its immutable
capability list bounds keys to the inspected Linux KEY_MAX and axes to X, Y,
vertical wheel and horizontal wheel. Reserved key zero, empty capability sets
and oversized lists are rejected. Main Enter 28 and keypad Enter 96 are distinct.

One instance owns one original virtual device, with a nonzero instance suffix,
virtual bus identity and no Razer vendor/product identity. Effective root is
refused before device creation. The GUI and inventory do not call construction.
The descriptor becomes nonblocking; construction and use belong in an isolated
worker so the parent can retain its operation deadline.

A frame contains at most 256 events. The entire frame is checked before I/O,
including capabilities, duplicate downs and unowned ups. Held state changes only
after successful emission. Relative values retain their signed Linux units.
A writer error may follow partial delivery: it preserves the underlying error,
retires that virtual device and rejects subsequent emission without replaying
edges. This is explicit uncertainty, not a successful output acknowledgement.

Normal cleanup emits owned releases in bounded frames, in Linux-code order,
then closes the device. Drop also closes after a release error. That ordering
is local adapter policy, not recovered vendor stop ordering. Descriptor closure
is not an acknowledgement from a compositor or every possible kernel path.

Pinned `evdev 0.13.2`, with optional features disabled, provides safe uinput calls
and event emission while the platform crate continues to forbid unsafe code.
Its emit appends SYN_REPORT; the adapter does not append another sync. This new
MIT/Apache dependency avoids product ioctl/layout FFI. Actual locked-workspace notice collection succeeded for 309 packages, including
all seven additions. Exact-source release validation remains required.

## Actual kernel observation

The private guest executable linked the actual platform crate and the shipping
lock's selected dependency versions. Its product source digests, build inputs,
Rust compiler, generic Ubuntu 24.04 runtime libraries, initramfs, kernel and module
are retained. A private musl PID1 bootstrap checks its exact kernel-provided token
before privileged operations. Both bootstrap and Rust writer refuse ordinary
host invocation before input-device access.

QEMU used TCG, no network, disk, shared filesystem or host-device passthrough.
Guest infrastructure mounted only guest filesystems and loaded the copied
matching uinput module. The writer ran as UID 1000; the independent collector
verified that credential and the exact virtual-device name/ID and queried the
required key/axis bits. The query checks required bits, not absence of every
other capability. It opened that guest evdev stream before releasing the writer.
A second pipe acknowledgement required the collector to see all normal frames,
or the complete held-down prefix, before the writer closed/exited.

On Linux 6.18.67-1-cachyos-lts, uinput version 5, C event size 24/setup 92 and Rust
InputEvent size 24, the normal observation contained all 43 expected events:

| Stimulus | Observed event count, including synchronization |
| --- | --- |
| A down/up | 4 |
| Main/keypad Enter down/down/up/up | 8 |
| Left/right/middle/side/extra mouse button down/up | 20 |
| Relative X 16, Y −4, vertical wheel 1, horizontal wheel −1 in one frame | 5 |
| Hold A and left mouse button in one frame | 3 |
| Explicit owned release in one frame | 3 |

The writer exited 0, the tagged node was absent and the collector observed a
combined ENODEV/POLLHUP disconnection indication. No exact removal ordering is
inferred from that combined flag.

A separate abrupt-exit scenario acknowledged both down/sync frames, then exited 42
without Rust Drop or explicit releases. The independent stream contained seven
events: A-down/SYN, left-down/SYN, then kernel A-up, left-up and SYN with value 1.
The virtual node disappeared. Both QEMU children exited/reaped and a later check
found neither owned process. This supports cleanup on that tested kernel/process
exit path; it does not prove compositor delivery, forced kernel failure, overlap
between jobs or every operating-system version.

Seven ordinary-user Rust tests cover preflight atomicity, identity separation,
signed axes, frame bounds, partial-delivery retirement/no replay, original-error
preservation and owned cleanup. Ten offline guest-evidence tests reject missing
frames, lifecycle/ABI/credential mismatches, missing acknowledgement/disconnection,
panics and incomplete shutdown. Formatting, strict Clippy and 499 workspace tests
passed, with one intentionally ignored desktop test still handled separately by
CI. No host input or permission change was performed.

Private evidence is `linux-input-output/session-1796836275532`, with frozen source,
manifest, fixed argument files, raw serial streams, parsed results and post-run
acceptance digests. One independent review found a missing abrupt-cleanup check
in the reusable parser; a bounded correction now requires the exact retained
seven-event trace. Negative missing/changed-release cases fail, and both original
logs pass the corrected validator without another guest execution. Historical
parser snapshots and `verified-after-review.json` preserve that distinction.
Two earlier preparation builds stopped before any guest
launch: an omitted loader whitelist entry and a C warning were corrected; neither
is an accepted kernel observation. No private harness or reference artifact is
shipped as a product component.

## Remaining integration

The adapter is an OS boundary. Typed workspace input, global recording/triggers,
resident scheduling, cancellation/profile/disconnect ownership, installer input
access, actual desktop delivery and vendor playback comparison remain open.
Keep the [complete parity ledger](../parity.md), [native recorder findings](native-recorder-runtime.md)
and [implementation plan](../superpowers/plans/2026-12-09-linux-input-output-adapter.md)
separate from this scoped kernel acceptance.
