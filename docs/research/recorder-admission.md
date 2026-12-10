# Recorder input admission

Current source adds `input_worker::RecorderInput` around the ordinary-user
capture child. This is a resident-side boundary for later service/GUI recording;
it does not enable global recording, source consent, permissions or playback.
It follows alpha.9 and changes neither those downloads nor schema4.

## Evidence and policy

The [startup observations](linux-capture-startup.md) distinguish current key
state from queued history. Pre-held A can yield only Up after open; a completed
pre-open press/release leaves no history; an empty later snapshot can coexist
with queued Down/Up. The [clock-switch probe](linux-capture-worker.md#measured-linux-prerequisites)
also shows why Ready/Pending is not a clean-start guarantee.

A later owned Linux6.18.67/uinput5 stress source advertised 200 distinct keys
plus64 multitouch slots for packet capacity, while emitting only keys. Each
Down/Up frame had200 keys and one report. Independent native reads split201
rows into128+73; both actual capture APIs returned Pending, Frame200, Pending.
All four Rust frames/timestamps matched C exactly. This supports exposing
Rust's existing partial buffer. No touch, physical Razer behavior, Rust syscall
trace or private wire capture is claimed. Private prerequisite
`linux-input-capture-wide-1796871130079` pins source1b6a8c6, all552 files,
raw402 rows, arguments and cleanup.

The chosen rule is project policy, not recovered Razer behavior or atomic
queue/state reconciliation:

| Observation while arming | Result |
| --- | --- |
| Complete queued frame | Discard it as pre-start input; wait. |
| Rust-buffered partial frame | Wait; do not query state or publish a start. |
| Pending without a Rust partial, then held keys | Report those observed keys; wait. |
| Pending without a Rust partial, then zero keys | Publish the observation's ending clock as a proposed start. |

Every subsequent sample/report must be at or after that boundary. A backdated
frame fails/retires instead of being clipped or inventing a press. Same-microsecond
equality follows the observed resolution, not sub-microsecond ordering. Any
later loss still invalidates the eventual recording. This is not a quiet-window
or resynchronisation algorithm and cannot promise future input is never lost.

## Native observations and supervision

`InputObservation {before_us,after_us,codes}` brackets the existing independent-
client key-state ioctl with CLOCK_MONOTONIC reads. Codes remain sorted distinct
Linux1..0x2ff; the validated interval remains non-atomic with the queue. Checked
seconds/nanoseconds arithmetic truncates to integer microseconds. The pinned
nix0.30.1 gains its safe `time` feature; no new crate, lockfile package/version
or workspace format is added.

`Pending {partial_frame}` and its required private reply field describe only
samples already buffered in Rust without their report. False makes no claim
about unread kernel data. Observe requires a named nested object; positional
arrays, duplicates and unknown fields fail closed. Maximum observations fit
the unchanged4096-byte body; outer frames remain65536 bytes, complete input
frames4096 samples and reply pages32 samples.

The trusted fixed sibling CLI, observed-node selection, root refusal and parent
guard remain. One original Instant covers spawn/open and all arming polls,
above0 and at most30seconds. Per-poll budgets cannot extend it. A poll consumes
at most one logical frame, or one Pending plus an observation. Observation
clocks cannot regress across retries or predate the latest drained report.
Admitted input uses new bounded operation budgets. The process-spawn syscall
itself is not made time-bounded.

Cancellation, expiry, malformed data, loss/end and close retire the owned session;
no automatic reopen/replay. Capacity stays held until collection. Public polls
expose Waiting/Started/raw input rather than a completed macro or durable save.
No GUI/public recording IPC is connected by this task.

## Current acceptance status

Initial fmt/strict locked Clippy/build checks pass, with606 ordinary tests
(0 failed/1 ignored in109 groups) and four explicit native GUI checks. Owned
inert peers cover the startup states, partial/queued blockers, named/maximum
observations, clock regression, backdated samples/reports/empty frames, exact
equality, original expiry, post-start budgets, cancellation and cleanup. The
nested positional observation initially bypassed the model shape; retained RED
tests drove its explicit named-object guard.

Actual new-subject guest acceptance and the fresh whole-milestone review are
in progress. Earlier wide/startup subjects are prerequisites, not proof of the
new admission implementation. No host input/USB/uinput stream, live permission/
package change, root app or physical setting write is tested. FullTask12/1.0,
hardware and DSP equivalence remain required.
