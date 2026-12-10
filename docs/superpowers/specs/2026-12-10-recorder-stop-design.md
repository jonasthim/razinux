# External recorder Stop and Linux key namespace

This continues approved handoff Task12 under the continuous implementation
instruction. The accepted CLI can only finish on reserved F12. The approved app
has a Stop button, and a mouse source cannot generally emit F12. Add a real
connection-owned Stop path and a timed CLI consumer, preserving the full goal.

## Approach and evidence

Use the existing service/isolated worker. Stop is a request to drain available
complete frames under one deadline, then close and finish the draft. Closing
without draining would discard known queued input. Waiting for a future input
report forever would prevent stopping a quiet source. There is no atomic kernel
queue fence: a new owned-kernel prerequisite observed both actual Rust clients
return Pending{partial_frame:false} while C saw EAGAIN and a held A before SYN.
The later report delivered A with its report-time timestamp. Keep that scope
explicit; a false partial flag does not detect unreported kernel packets.

This is measured Linux integration/project policy, not newly recovered Razer
Stop semantics. The reference Macro UI has RECORD, but ownership/dirty state and
a safe recorder recovery path are not established. Do not start its recorder or
guess control-input exclusion. GUI connection follows this API; full mouse
movement/wheel, multi-source capture and installer access remain required.

## Contract

- Protocol7, workspace schema4, no pre1.0 adapters or new dependencies. Existing
  source consent/ticket identity, catalogue256, path512/name256, arm1s, live24h,
  frame4096 and step65536 bounds remain.
- Required `StopTrigger::{External{},Key{code}}` on Start, with code1..0x2ff.
  Status echoes that immutable trigger. A configured key's Down completes and
  excludes it and later samples; External reserves no key, including F12.
- Capture all Linux EV_KEY codes1..0x2ff without keyboard/button/scan translation.
  Preserve LinuxEvdev identities. MSC_SCAN remains auxiliary; repeat/unowned
  releases retain existing policy. Other event kinds still invalidate. This
  does not claim complete mouse/motion/wheel support.
- RecordingStop is allowed only after admission. It returns Stopping, or the
  existing Completed status. Repeated Stop never renews its original2s budget.
  Waiting requires Cancel; invalid Stop retires state instead of inventing a draft.
- Retain Pending.partial_frame across the trusted service port. While Stopping,
  each poll consumes at most one frame; complete frames are recorded normally,
  partial Pending waits, and nonpartial Pending finishes. In-flight/unreported
  packets are outside that observed drain boundary. A continuously nonempty or
  incomplete stream expires/discards rather than succeeding with a known partial.
- The fixed native driver supplies local CLOCK_MONOTONIC microseconds immediately
  before each stopping read. On the final nonpartial Pending, that earlier clock
  is the finish boundary. It must not predate the last consumed report; do not
  clip/regress times. Existing Recorder balances owned keys at that boundary.
  Configured key Stop may finish earlier while draining. Deadline/cancellation
  checks bracket clock and driver work. The driver receives the original absolute
  Instant; the native RecorderInput.poll_before keeps it through every worker page,
  without rebuilding a remaining Duration. Finish cannot clamp beyond duration limits.
- Peer reads/writes, unrelated requests and capture operations retain the first
  stop deadline, capped by the original resident duration deadline. Loss/removal,
  malformed state, clock error/regression, cancellation and timeout discard all
  recording state and retire owned workers. There is no retry/replay/reopen.
- The client binds one recording ID, trigger, monotonic phase/count and first
  stop deadline to its socket. Completed count is immutable; only an actually
  observed Completed status can retrieve data, in64-step pages. All requests
  during Stopping retain that deadline. Completed transfer gets its own15s budget.
  Validated local data survives final-page EOF by dropping the completed socket.
- CLI retains default F12 Stop. `--stop-after-ms N` requests external Stop after
  the first observed Recording phase; default with a timer reserves no key.
  `--stop-key CODE|none` explicitly chooses a trigger; none requires a timer.
  N is1..86400000, checked before connecting. It is a request timer, not a
  precise-duration guarantee. Stopping is visible on stderr; stdout is only the
  validated completed draft. No automatic save or permission change occurs.

## Verification

First add failing private-socket and driver regressions for stop/queue/partial,
clock/limit/cancel, trigger reservation, all Linux key codes, client state/count
binding, deadline nonrenewal and CLI controls. Use the actual packet prerequisite
before new kernel-boundary fixtures. Exercise the production service/CLI in an
owned UID1000 Linux kernel guest with independent C frames/times and cleanup;
never host input/USB/policy/package changes or physical settings. One fresh
milestone review, one bounded correction pass, workspace checks and exact-source
CI follow. No atomic-cutoff, vendor behavior, hardware or DSP equivalence claim.
