# Rust Linux input capture boundary

Current source adds `razinux-platform::input_capture` for an isolated resident
worker. The desktop and resident executor do not activate it yet. This is a
tested Linux transport, not completed global recording or vendor macro parity.

## Interface and integrity

Current source after alpha.9 requires the caller's observed node stamp as well
as an input path and expected kernel bus/vendor/product/version. The opened
descriptor must match filesystem/inode/device number before ID/clock ioctls.
[Discovery and selection evidence](linux-input-sources.md) describes the new API;
the guest comparisons below retain their original subjects and predate this change.
These tuples are match checks, not stable physical identity. Construction refuses
root, opens read-only/nonblocking/close-on-exec, rejects a final symlink and
checks the opened character descriptor and its ID. It requests CLOCK_MONOTONIC
and fails if the kernel rejects clock selection. Capture itself does not discover devices,
query serials, grab input, inject events or reconnect automatically.

Samples retain kernel monotonic microseconds and numeric Linux type/code/signed
value. Key interpretation distinguishes up/down/repeat and main/keypad Enter;
relative codes include high-resolution wheel codes without conversion. Other
samples remain uninterpreted. Windows VK/scan/hook flags and HID usages are
separate namespaces. SYN_REPORT terminates a frame and supplies its timestamp;
its undefined value is not interpreted as an edge.

Each call performs at most one 128-event read and buffers at most 4096 samples
per frame. Partial frames survive EAGAIN. The alpha.9 implementation also treated
EINTR as Pending; current unreleased source instead closes and returns the
original Interrupted error. Interruption made no empty-queue observation and
must not allow external Stop to finish while input remains unread.
SYN_DROPPED (including overflow
or clock-change loss), oversized frames,
invalid timestamps and time regression invalidate and close the capture. EOF
and ENODEV close it. ENODEV is labelled unavailable because removal and client
revocation can both cause it. The partial-frame flag concerns only samples
already buffered in Rust, without a claim about unread kernel data. Other
read errors close and preserve the original error. A caller must discard an
invalid recording; the reader never fabricates missing edges or motion.
Continuous mapping reconciliation remains a resident integration requirement.

Current-key snapshots use a separate evdev client reopened from the still-owned
descriptor through `/proc/self/fd`. This avoids reopening a possibly replaced
node path. Separate [removal/reuse probes](linux-input-sources.md#separate-key-state-removal-probe)
observed errors rather than replacement state, without a universal binding claim.
Crucially, EVIOCGKEY flushes pending key events on the client queried;
using the capture descriptor or a dup would lose events. A snapshot is still
not atomic with queued events and cannot restore lost timing or relative motion.
See the [kernel implementation](https://github.com/torvalds/linux/blob/v6.18/drivers/input/evdev.c).

The platform continues to forbid unsafe code. Pinned
[input-linux0.7.1](https://docs.rs/input-linux/0.7.1/input_linux/evdev/struct.EvdevHandle.html)
supplies safe raw reads and clock/ioctl calls; existing evdev0.13.2 supplies output
but exposes no public clock selection. Both newly resolved crates are MIT;
the actual notice collector retained all 311 dependency notices and both texts.

## Actual isolated-kernel comparison

An independent C collector first established monotonic event timestamps before
the Rust implementation. A later guest executable used the actual Rust capture
and output adapters as UID1000. The independent collector opened the same unique
virtual input device. Both clients selected CLOCK_MONOTONIC before output.

On Linux6.18.67-1-cachyos-lts/uinput5, normal capture matched all 43 events in
19 frames and every timestamp exactly against the C observer: A, separate main/
keypad Enter, five mouse buttons, X/Y and both ordinary wheel axes, and explicit
owned releases. The reader rejected a mismatched input ID; the guest inspected
its actual read-only/nonblocking/close-on-exec flags. A held-A snapshot did not
remove A's pending down event. After output-device closure, the Rust reader
reported ENODEV and then its terminal closed state.

In a second guest run the Rust reader matched the four-event held-A/left-button
prefix in two frames. The process then exited42 without explicit release; the
independent C collector retained the later kernel releases, seven events total.
The terminated Rust reader did not observe those later releases.

The first Rust attempt was rejected: its same-client snapshot removed queued
events and the frame comparison failed. The corrected independent-client
implementation passed the same stimulus. Historical failed and successful logs
remain separate. No missing event was waived to obtain acceptance.

Nine inert-source Rust tests cover frame/timing/code preservation, pending/
interrupts, loss, bounds, disconnect, errors and root refusal. Eight offline
evidence tests reject corrupted/missing frames, times, credentials, descriptor
checks and disconnect proof. Repeat/high-resolution/unknown-code interpretation
and synthetic queue-loss handling have unit coverage; those stimuli were not
produced by this particular kernel guest sequence.

The guest used TCG with no network, disk, shared filesystem or host-device
passthrough. The token-guarded bootstrap provisioned guest access only; no host
input node or permission was touched. Both QEMU processes ended. Private evidence
is `linux-input-capture/session-1796851071759` for the C timing baseline,
`session-1796851313281` for the rejected Rust attempt and
`session-1796851423276` for the corrected Rust/C comparison. After review,
`session-1796851828771` repeated both scenarios against the final source, with
observation-based loss/end reasons and clarified partial-frame scope. Manifests pin product
inputs, kernel/initramfs, binaries and selected dependencies. Controller snapshots
are explicitly labelled as retained after the run. No vendor binary is published.

Global recording, GUI source selection/consent, resident input/output
orchestration, trigger execution, cancellation, compositor delivery and native
admission/output remain [full-goal acceptance requirements](../parity.md).
