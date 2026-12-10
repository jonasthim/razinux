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

`InputObservation {before_us,after_us,codes}` brackets the independent-client
key-state operation with CLOCK_MONOTONIC reads, including descriptor setup,
ioctl, decoding and teardown. The wider interval can conservatively reject input
arriving during userspace work. Codes remain sorted distinct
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
The observation must begin at or after that report, and its complete interval
must fit the resident's own request/receipt clock window. The child inherits the
resident clock namespace. Inert state tests use private logical clock injection;
public spawn always uses the real kernel clock. Model/codec capacity still
permits maximum integers without admitting them as live timestamps.
Admitted input uses new bounded operation budgets. The process-spawn syscall
itself is not made time-bounded.

Every live poll error, including invalid timeout arguments, and cancellation,
expiry, malformed data, loss/end and close retire the owned session;
no automatic reopen/replay. Capacity stays held until collection. Public polls
expose Waiting/Started/raw input rather than a completed macro or durable save.
No GUI/public recording IPC is connected by this task.

## Corrected acceptance and review

Final local fmt/strict locked Clippy/build checks pass, with609 ordinary tests
(0 failed/1 ignored in109 groups) and four explicit native GUI checks. Owned
inert peers cover the startup states, partial/queued blockers, named/maximum
observations, clock regression, backdated samples/reports/empty frames, exact
microsecond equality, original expiry, post-start budgets and cleanup.

One fresh review identified three Important errors: invalid poll budgets left
capture live, an observation could overlap a drained report, and impossible
worker clocks could become origins. Retained RED→GREEN tests drove one bounded
correction pass. Every live poll error now retires; the observation must begin
at/after the drained report and fit the resident's complete request/receipt
clock window. Tests cover invalid budgets while arming/started and cancelled,
straddling intervals, futureMAX/past0 and collection while the object stays alive.
Pure codec/model maximum-value tests remain valid. The Minor interval-scope
wording was clarified. No second review was requested.

The corrected production CLI/RecorderInput and separate actual platform/worker
observations ran in one owned UID1000 guest with an independent C source and
observer. Eight cases covered pre-held, completed pre-open, clean, wide arming/
admitted input, removal, cancellation, close and direct observation. Pre-held
input waited, drained its release and started before new input. The200-key
queued Down/Up reports required Partial/Queued waits before admission; subsequent
wide input exposed partial=true until complete frames were available.

All eight admitted future frames and four direct reference wide frames matched
C samples/reports/timestamps exactly. Eight timed observations lay within the
independent C call bounds, matched stable before/after C key bits and retained
queued frames, including a mid-partial observation. Native removal returned
Unavailable/partial=false then Closed; cancellation returned ConnectionAborted
then Closed; explicit close stayed Closed. Invalid-budget/forged-clock branches
are inert test evidence, not native injected faults.

Root independently reconciled serial records,1228 packed C rows, all862 manifest
files and all267 live Rust/Cargo files. Private corrected evidence:
`linux-recorder-admission-corrected-1796873157194`. Measured CLI SHA-256:
`a9327cae7c896eab6d91d106c8ea60ad39e137ff80f5e5c9303c5dd54e5be53a`.
Raw serial SHA-256:
`afb61d7c814dcd903935032e8c413f8f342485b1301d7e301ba2003df3146774`.
The483-file corrected snapshot and precorrection861-file subject remain separate;
the latter is not proof of the review fixes. Public waiting states do not
independently count Observe calls; that branch rule has compiled-source and
inert expected-operation evidence, without ptrace, syscall or private-wire taps.

All eight subjects exited0 and were reaped; all eight identified UID1000 workers
disappeared. Eight authored sources were destroyed and16 C clients closed. The
supervisor and QEMU exited0 and were reaped. The guest had no network, disk,
shared filesystem or host-device passthrough. No failed guest attempt occurred.
No host input/USB/uinput stream, live permission/package change, root app or
physical setting write was tested. Exact Rust commit `538ea01` passed
[all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48465905460),
including package assembly, extracted binaries and isolated Fedora/Ubuntu
installer checks. FullTask12/1.0, global service/GUI recording and hardware/DSP equivalence remain
required. This is not a new public release.
