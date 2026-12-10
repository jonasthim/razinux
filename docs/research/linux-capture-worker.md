# Isolated Linux capture worker

Alpha.9 includes a dedicated ordinary-user input-worker role around the
accepted [Linux capture transport](linux-input-capture.md). The resident-side
Rust API supervises an actual CLI child through the existing
[worker pool](../runtime-workers.md). GUI recording and resident input/output
orchestration are still required; this component does not enable global capture.

## Ownership and wire boundary

`razinux::input_worker::CaptureSession` takes an explicitly selected byte path
and expected Linux input ID. Current source after alpha.9 also requires the
observed filesystem/inode/device stamp before capture opens; its separate
[metadata catalogue](linux-input-sources.md) uses an exclusive worker mode.
The production frame comparisons below predate that API addition and retain
their original subjects. Its caller supplies a trusted fixed sibling CLI;
no public IPC selects an executable or arbitrary shell command. The private
CLI role refuses root and verifies/arms the existing parent-death guard before
serving. The client confirms that guard before its one open operation.

Open remains read-only, nonblocking, close-on-exec and no-follow at the final
node. It matches the opened descriptor's kernel input ID, not stable physical
identity. Capture mode does not discover, grab, inject, automatically reconnect or perform vendor
scan-code conversion. The service library keeps its platform-independent design.

The existing 4096-byte worker body and 65536-byte outer-frame bounds remain.
Paths retain Unix bytes, including non-UTF8 values, with an explicit 512-byte
private selection limit. Raw samples retain integer microsecond times and
numeric Linux event type/code/signed value. `SYN_REPORT` is represented by the
existing frame boundary timestamp; its raw value is not part of that interface.

Complete input frames can hold up to 4096 samples. A response carries at most 32
samples. Every page fixes the frame ID, total count, report time and next offset;
the client publishes only a validated complete frame. It rejects inconsistent
identities/times, oversized/nonprogressing pages, backwards timestamps and
embedded report/loss markers. Private selection/sample JSON requires named
objects; positional arrays, duplicate fields and unknown fields cannot change
the wire shape silently.

One absolute deadline covers each open handshake or complete logical-frame
exchange, rather than resetting per page. Cancellation, malformed replies and
uncertain pipe failures retire the owned child; no consuming read is replayed.
Pool capacity/generation ownership includes retiring children until reaped.
The process-spawn syscall itself is not made time-bounded by this API.

`Pending` is distinct from loss/end. Loss, unavailable/EOF and Rust-buffered
partial-frame information remain explicit. Terminal replies retire the client;
later polls return `Closed` locally and snapshots fail. Key snapshots use the
transport's independent evdev client and remain non-atomic with the queue.

## Measured Linux prerequisites

Before defining the new worker fixtures, owned Linux 6.18.67 LTS/uinput 5 guests
compared the actual platform reader with an independent C collector. A paced
40-key sequence on a keyboard-only virtual device formed ten eight-sample
frames. A synthetic composite advertising the same keys plus 16 multitouch slots
formed two 40-sample frames. Only key edges were emitted; no touch, host device,
vendor semantics or compositor delivery was tested. Every captured sample,
timestamp and frame boundary matched between Rust and C in those paced runs.
The wide frame provides a real case exceeding the worker's 32-sample page.

An earlier unpaced keyboard attempt lost input for Rust while C retained all
rows; it is retained as a rejected comparison. A separate queued-startup probe
found that selecting `CLOCK_MONOTONIC` after A-down cleared immediate readability
to `EAGAIN`, then delivered `SYN_DROPPED` with the later A-up/report. Independent
monotonic and unswitched realtime clients retained both edges. A successful
open/clock acknowledgement or an empty read therefore does not prove a clean
recording start. This component preserves terminal loss; it invents no resync
or startup-admission algorithm.

Later [actual startup observations](linux-capture-startup.md) separately exercise
pre-held, completed pre-open and clean source states through the platform and
production worker. They retain the same state-versus-queue distinction and do
not revise the clock-switch/loss prerequisite above.

Private `linux-input-capture-worker-measure-1796859833333` retains source/binary/
kernel hashes, raw traces, failed attempts, exact QEMU arguments and cleanup.
These are platform prerequisites, not proof of the new child's paging behavior.
The production child/client was then measured separately, as described below.

## Current acceptance scope

Inert driver and controlled-process tests cover complete/maximum frame transfer,
frozen offsets, malformed states/shapes, explicit loss, snapshot validation,
shared deadlines, cancellation, guard rejection and reaping. A private regular
file exercises the actual CLI's non-input rejection without opening host input.
The 4096-sample/worst-case integer fixtures test project wire bounds, not a claim
that the measured Linux device emitted such a frame.

This boundary implements independent process/transport policy. Razer recorder
and frontend semantics remain separately indexed in the
[implementation evidence](implementation-evidence.md). Physical devices,
startup admission, source selection/permissions, global recording, triggers,
closed-window execution and full 1.0 acceptance remain open. No new dependency,
workspace schema or physical setting write is introduced by this component.

## Production child/client observation

An ordinary-user Rust parent used the actual CaptureSession library and actual
compiled CLI in three owned guests, alongside the independent C collector:

| Scenario | Observed boundary |
| --- | --- |
| Normal | 43 collector rows in 19 frames matched the parent's frame boundaries, every non-report sample and every timestamp. An independent key snapshot retained the queued A-down. Source removal returned Unavailable/partial=false, then Closed; a later snapshot returned BrokenPipe. Pool count reached zero and the identified worker PID disappeared. |
| Wide frame | Two 40-sample frames matched C intact through the compiled parent/worker pair with its 32-sample reply bound. Dropping the active session returned pool count to zero and the worker PID disappeared while the source was still owned. Individual pipe messages were not independently observed. |
| Abrupt parent | Parent read four rows in two frames, then exited 42. C retained seven rows including later releases. Guest PID 1 reaped the identified CLI child with exit 0/signal 0. Do not infer that the death signal caused termination or that the dead parent read the later events. |

Private final `linux-input-capture-worker-accept-final-1796861544558` retains
the corrected source snapshot, exact commands, ABI/process receipts, raw serial
data and ten inert negative checks. Root independently compared parent frames
with C events/times, verified source/binary and raw-artifact hashes, and checked
isolation arguments and QEMU absence. All three guests exited and were reaped.
The earlier successful subject and prerequisite failures remain separately retained.

The final snapshot's 460 tracked/untracked nonignored files matched the live
worktree through both release builds. Root rechecked every hash before updating
these notes. Snapshot manifest SHA-256:
`f27223c84d03e383a9ff8a744b3baa2449abba70a6482e97d5bf41c5df50c59d`.
The measured corrected production CLI SHA-256 is
`48b1dd12d947c42b995c3c23fee12ebed42d9cefd221e579a897e10b42909561`.
This observation is not the final release artifact or physical-device acceptance.

One fresh review identified two Important issues. The single bounded correction
requires named objects at typed-body roots and in the shared Message envelope,
preventing positional enums/envelopes from bypassing nested shape validation.
It preserves duplicate-field rejection on original bytes. The parent now passes
its original Instant into `ProcessWorker::exchange_until` and both deadline pipe
adapters, avoiding a stale remaining-duration handoff that could extend the
logical operation. Completion checks also observe expiry/cancellation.

Both corrections have retained RED→GREEN tests. A deterministic expired-instant
case observes only the owned child anonymous pipe: it sees zero request bytes,
a timeout and eventual permit release. This is separate from the normal-path
guest comparison; malformed-message and expiry cases were not independently
exercised in those guests. The final guest runs repeated the three scenarios
against the corrected actual CLI/client. No second review was requested.

Final local fmt/strict Clippy/locked build and 558 ordinary workspace tests pass
(0 failed/1 ignored in 105 groups), plus four explicit native CLI/storage tests.
Exact Rust commit `8a1b9c1` passed [all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48438559762),
including candidate assembly, extracted artifacts, disposable Fedora RPM
installation/removal and Ubuntu installer/resident checks. The retained artifact
is a candidate, not a public release or physical/global-input acceptance.
Full Task12/1.0 stays open.

The component is included in [alpha.9](../releases.md#published-macro-data-and-capture-foundations--010-alpha9)
from `7137ded`, after separate versioned package/public-download acceptance.
The guest measurements above remain tied to their own recorded subjects; they
are not fresh physical or global-input measurements of the release binaries.
