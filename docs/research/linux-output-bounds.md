# Linux virtual-input output bounds

Native system playback remains unfinished. The current Rust output adapter's
256-event API bound does not establish one delivered kernel report. A separate
C-only experiment measured an experimental six-axis descriptor; it did not run
the Rust adapter, resident player or GUI Test.

## Measured kernel behavior

The guest used Linux 6.18.67-1-cachyos-lts, uinput 5, 24-byte input events, TCG,
one CPU and 512 MiB RAM. Its minimal descriptor advertised A, left mouse button
and six relative axes, without extra absolute or multitouch capabilities.
Writers and the independent observer ran as UID 1000. No host input, USB transfer,
network, shared filesystem or disk passthrough was used.

The writer sent one sample batch and a separate SYN_REPORT, matching pinned
evdev 0.13.2's ordering. Every tested write returned its full byte count.

| Authored nonzero relative samples | Observed samples | Kernel reports | Loss markers |
| --- | --- | --- | --- |
| 256 | 256, exact order/code/value | 19 | 0 |
| 512 | 275 | 21 | 1 SYN_DROPPED |
| 4096 | 1383 | 102 | 6 SYN_DROPPED |

The lossless 256-sample case contained 18 inserted SYN_REPORTs with value 1 after
14 samples each, then four samples and the explicit report with value 0.
A separate small case preserved signed/opposing/repeated values, high-resolution axes and signed
integer extremes. Two zero relative values were filtered by the kernel.

The observer read concurrently in batches of at most 128 events. These losses
describe that burst, reader and scheduling setup; they are not a universal
capacity limit. A successful write is not evidence that every consumer received
every sample. Earlier 200-sample input experiments advertised extra multitouch
capabilities and cannot establish the minimal descriptor's output behavior.

All 275 rows in the lossless 256-sample trace carried MONOTONIC 2,141,896 µs.
The sample write was bracketed 2,141,816..2,148,190 µs; the separate final report
write occurred 2,148,191..2,148,569 µs. The event timestamp therefore preceded that later write; it
must not be labelled delivery time. Independent read/write clock intervals were
retained.

Explicit release and abrupt writer exit 42 both produced the observed A/left
button ups. All four writers and four classifier children were reaped; owned
nodes disappeared, and QEMU exited 0 normally and was reaped. This establishes
the tested kernel cleanup paths, not compositor acknowledgements.

## Source interpretation

Upstream v6.18.67 estimates a packet from advertised relative/absolute and
multitouch capabilities plus fixed overhead. It appends a synthetic sync when
its value buffer fills. Ordinary explicit flush resets the cached timestamp;
the synthetic-buffer flush follows a different branch. These source facts are
consistent with the measured 14-sample boundaries and shared timestamp. They do
not establish byte identity with the patched CachyOS kernel. [Input core source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/input.c)

Evdev allocates a per-client ring from the device packet hint, rounded to a power
of two. Uinput accepts events individually within a write, permits rescheduling,
and checks supplied timestamps. Neither a full write nor a kernel timestamp is
an application-level delivery receipt. [Evdev source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/evdev.c),
[uinput source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/misc/uinput.c)

The exact fetched blobs and SHA-256 digests are retained privately. Kernel
source interpretation and direct runtime measurements remain separate evidence.

## Actual desktop classification metadata

A separate probe on Linux 7.3.8-1-cachyos with udevadm 262 created four temporary
virtual descriptors sequentially through pinned evdev 0.13.2. It emitted no input
events and opened no event-device streams. Existing ordinary-user uinput access
was used; no permission policy, rules or physical devices were changed.

Each descriptor had an exact nonce name and BUS_VIRTUAL identity 0006/0000:0000/v1.
Bounded udev processing and initialization checks bound properties to its current
sysfs path. Observations came from the installed udev/hwdb environment, including
existing input-remapper integration; they are not isolated input_id results.

| Descriptor | Present ID_INPUT_* properties |
| --- | --- |
| A + left button + four relative axes | KEY, MOUSE |
| A only | KEY |
| Wheel only | KEY |
| Ordinary keyboard whitelist + pointer buttons + six relative axes | KEY, KEYBOARD, MOUSE |

All four also had ID_INPUT=1. Missing properties are reported as absent rather
than inferred from intended capabilities. In particular, a macro-derived A-only
descriptor did not receive the keyboard tag. The broader keyboard/pointer
descriptor is a measured candidate for the output policy, not proof of actual
keyboard, pointer or application delivery.

The helper completed in 0.295 s; all four owned sysfs paths and device nodes were
removed. Its exact supervisor reported process-group disappearance and reaping;
numeric probe/udev child PIDs were not retained, so no independent numeric/global
process census is claimed. Root separately reconciled source/binary pins, all 28
sealed files, descriptor bitmaps, nonce/path/initialization records and flags,
and found no remaining nonce path or readable matching executable. The private
classification manifest SHA-256 is
`4c9b26f8f7b38f4ca72d69deec054407de8d6e368bfb725b761230433d8c4876`.

## Remaining acceptance

The guest's four udevadm 262 classification attempts terminated with SIGILL 4
before properties. No trap PC or guest CPU flags were retained, so the cause
is unproved. An ELF baseline note does not resolve it. No classification or
compositor support follows from those failed attempts.

The shipping Rust adapter still has four axes and a 256-event bound. Do not widen
it by assuming this C experiment proves lossless 4096-sample playback, silently
split/drop/rescale recorded frames, or advertise fictitious multitouch support
to enlarge buffers. Libinput/compositor handling, actual application delivery,
input-access installation, scheduling and vendor conformance remain open.

Root independently reconciled all 92 sealed files, packed source/delivered rows,
clock/write receipts, embedded init/module hashes, unchanged product source and
cleanup. The private packet is
`linux-output-wide-measure/session-1796908444008456926`, manifest SHA-256
`24a23ffa9835f8b6a34cdd23d45730139827e2e24543b0b98b232892e68a4824`.
This finding changes the playback plan; it is not a new working feature.

## Rust scheduler to uinput

The development runner prepares a complete Linux-native macro before opening
its output device. It accepts explicitly recorded EV_KEY codes and all six
Linux relative axes. The caller supplies the monotonic clock and trigger.
A recorded frame remains one output batch at its report time. Individual
sample offsets remain part of the recording. The runner releases its own
held keys on cancellation and drops the device after a scheduling or writer
failure.

An independent evdev reader in the owned Linux 6.18.67-1-cachyos-lts guest
observed an eight-key keyboard-only report end in a kernel-inserted SYN_REPORT
with value 1. The development runner sets its per-report maximum to seven
samples. It rejects the entire macro before opening uinput when a frame is
wider, a relative sample is zero, a key belongs to a different namespace,
or a press or release conflicts with the macro's owned inputs.

The ordinary-user guest writer used the Rust runner. The reader checked exact
event order, values, SYN_REPORT boundaries, signed motion, distinct main and
keypad Enter codes and both high-resolution wheel axes. Four cases passed:
Play once, the seven-key frame limit, explicit cancellation and release of a
While held trigger. Both cancellation cases emitted the two owned key-up
events and skipped the later authored frames. All four virtual devices were
removed and the QEMU processes reaped. The private receipt SHA-256 is
`70ba571c00e598853c52102c625828aa4e210c95669e31cf4359af6ed8af7209`.

This establishes the observed Linux evdev path. Desktop application delivery,
resident admission and triggers, wider native frames and Synapse playback
timing still require their own acceptance. The reference playback observations
remain in [Macro producer and activation observations](native-macro-playback-runtime.md).
