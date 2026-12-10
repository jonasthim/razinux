# Recorder input admission

This continues approved Task12 toward global recording and resident execution.
It adds the admission boundary around the existing resident-side input client.
Service/public-IPC/GUI recording and native vendor conversion remain subsequent
required integration; this component does not redefine the full1.0 goal.

Direct GUI reads violate ownership. Treating Ready/Pending or a current-key
snapshot as history contradicts the measured startup cases. The chosen approach
keeps one explicitly selected guarded child and admits a stream only after an
observed queue boundary and zero-key snapshot. This is project validation policy,
not recovered Razer admission or an atomic kernel guarantee. The approved full
design/continuous execution opt-out covers these routine architecture choices.

Prerequisites: `docs/research/linux-capture-startup.md` records six actual
platform/worker cases on sourcec29a52c, independently checked against C: pre-held
A yields an Up-only frame, completed pre-open input yields no history, and empty
current state can coexist with queued Down/Up. The prior queued clock-switch
probe still applies. A separate owned-kernel wide-frame observation will establish
actual native partial reads before their new fixtures are accepted.

## Native observations and wire

`InputObservation {before_us:u64,after_us:u64,codes:Vec<u16>}` records safe
CLOCK_MONOTONIC reads before/after the existing independent-client key-state
operation, including descriptor setup, ioctl, decoding and teardown. It preserves
sorted distinct Linux codes1..0x2ff and requires
before<=after. It remains non-atomic with the event queue. The wider interval can
conservatively reject input arriving during userspace decoding/teardown.
The live client additionally brackets its request with the resident's inherited
CLOCK_MONOTONIC and requires the complete child interval to lie within that
causal window. Pure codec/model capacity tests may still represent u64::MAX;
inert state-machine fixtures inject logical clock windows privately, while the
public spawn always fixes the real kernel clock. Conversion from
seconds/nanoseconds uses checked arithmetic and truncates to integer microseconds.
Enable only the existing pinned nix0.30.1 `time` feature; no new crate or version.

`LinuxInput::observe()` returns that interval/state. `CaptureRead::Pending`
becomes `Pending {partial_frame:bool}`: only whether Rust already buffers samples
without their report. False makes no claim about unread kernel data or clean
startup. The worker's Pending reply retains this required field; Observe returns
one named observation. Catalogue mode cannot request it. Duplicate/unknown or
positional shapes fail closed on original bytes. Existing4096body/65536frame,
4096samples and32samples/page limits remain; maximum observations fit4096bytes.

## Resident-side gate

`RecorderInput::spawn(executable,pool,generation,selection,arm_timeout,cancel)`
starts one observed-node capture. The trusted executable/ordinary-user/parent
guard rules remain. One original Instant covers spawn handshake and all arming
polls, above0 and at most30seconds. Per-poll timeouts are capped by it. Existing
duration methods delegate to absolute-Instant helpers; no stale relative-budget
handoff may extend the original deadline. Process spawn itself is not bounded.

`poll(timeout,cancel)->io::Result<RecorderRead>` returns:

- `Waiting(QueuedFrame)` when a complete pre-start frame was consumed/discarded;
- `Waiting(PartialFrame)` when Rust still buffers an incomplete frame;
- `Waiting(HeldKeys(Vec<LinuxKeyCode>))` after a Pending/nonpartial result and a
  nonempty observation;
- `Started {at_us}` after Pending/nonpartial and an empty observation, using its
  after_us as the proposed recording boundary;
- `Input(CaptureRead)` thereafter, preserving complete raw frames/loss/end.

Each arming poll consumes at most one complete logical frame or one Pending plus
one observation. Observation clocks cannot regress across arming retries or
predate the latest drained report. No pre-start frame is exposed as recording.
After Started, every sample/report must be >=at_us. A backdated frame is an
admission race: retire and return an error, never silently clip it or fabricate
edges. Any later loss still invalidates the eventual recording. Microsecond
equality follows the observed clock resolution, not a sub-microsecond guarantee.
This conditional boundary does not promise that future input cannot be lost.

Every live poll error, including an invalid timeout argument, as well as
cancellation, expiry, loss/end or explicit `close()` retires the owned
child; no reopen/replay. Closed polls return Input(Closed) locally. Successful
admission ends only the arming deadline; later capture polls keep their own
bounded operation budgets. Pool ownership includes asynchronous retirement until
confirmed collection. No automatic reconnect, permission grant or physical write.

## Acceptance

Inert tests pin partial buffering, clock arithmetic/model limits, exact wire
shape/mode, worst sizes, startup states, backdated/empty frames, clock regression,
one original deadline, cancellation/loss/end and child cleanup. Actual ordinary-
user kernel acceptance uses independently collected pre-held/clean/wide frames,
clock/state intervals and process receipts on the new production subject. No
test opens host input/USB/uinput or changes host policy/packages. One fresh
whole-milestone review and one bounded correction pass follow implementation.
Keep full Task12 BASE552d894 and1.0 open; alpha.9 assets/schema4 stay unchanged.
