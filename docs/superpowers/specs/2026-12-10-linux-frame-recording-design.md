# Frame-preserving native macro recording

Continue approved handoff Task12 and the full continuous1.0 scope. The accepted
resident key recorder discards relative input. Add actual button/motion/wheel
recording, preserving the grouping and numeric precision measured in
[Linux relative motion](../../research/linux-relative-motion.md). This is Linux
integration policy, not recovered Razer coordinate/playback behavior.

## Approach

Store an entire native report as one macro step with ordered source-qualified
samples. Separate relative scalar steps would discard X/Y/wheel/button grouping;
flat start/end markers would expose malformed frame states throughout editing
and playback. A nested frame has one validation boundary and one output call.
Completed recordings use bounded byte chunks because one4096-sample frame can
exceed the64KiB socket envelope. Do not retain the old step-page protocol or add
migrations before1.0. No new dependency is required.

## Data and limits

- Add `StepAction::LinuxInputFrame(LinuxInputFrame)` and strict serde types in
  `workspace/linux_frame.rs`. `LinuxInputFrame.samples` contains
  `LinuxInputSample { at_us:u64, event:LinuxInputEvent }`.
- `LinuxInputEvent` is `Key { code:u16, down:bool }` or
  `Relative { axis:LinuxRelativeAxis, value:i32 }`. Keys retain Linux EV_KEY
  codes1..0x2ff. The six axis variants are X, Y, Wheel, HWheel,
  WheelHighResolution and HWheelHighResolution, mapped only to measured
  Linux codes0,1,8,6,11,12. Values are signed raw counts, never pixels/detents.
- A step's `at_us` is its report time; sample times are retained individually
  in the same macro-relative microsecond domain. Sample order is significant.
  Frames are nonempty, at most4096 samples; sample times are nondecreasing,
  at least the preceding step/report boundary, and at most their report time.
  Unknown fields/kinds, invalid key codes and invalid bounds are rejected.
- Keep65536 macro steps,256 held inputs and24h duration. Add a total65536 input
  sample budget: each ordinary step costs1, each native frame costs its sample
  count. Validate the whole macro before use. Native-frame Down/Up edges must
  respect ownership across the program; relative values never acquire a lease.
- Private workspace schema5 and session protocol8 deliberately refuse old
  versions unchanged. No adapter, migration or backward guarantee is added.
- The canonical CLI is `record-input`; remove the old `record-keys` dispatch
  instead of retaining a compatibility alias. Help names raw motion/wheel
  frames and idle/released-input admission.

## Recording and completion

- Extend the core Recorder through
  `push_linux_frame(samples:&[LinuxInputSample], report_at_us:u64)`; its input
  timestamps are absolute kernel-domain times. Validate/filter on a temporary
  state, then append one frame with times normalised to the first accepted
  sample. All accepted samples keep order/value/time; frames are not summed.
- A Recorder uses either existing focused-window edges or native frames. Reject
  mixed modes. Existing focused-window behavior remains the labelled GUI path.
  Native duplicate Downs, unowned Ups and autorepeat retain existing filtering
  policy; ignored input still advances the observed report boundary without
  inventing motion or establishing a first-sample origin.
- Reserve room for held releases within both step and sample limits. Native
  finish appends one grouped synthetic-release frame when necessary; no frame
  is added when nothing is held. Native finish rejects regressing/out-of-range
  clocks. This release frame is policy, not an observed kernel report.
- The resident accepts EV_KEY plus the six relative codes. MSC_SCAN remains
  auxiliary. Unsupported types/axes, loss, removal, invalid time or limits
  discard the entire draft and retire the actual worker. No retry/reopen/replay.
- External Stop retains its accepted observed-drain/original2s deadline and
  non-atomic boundary. Configured Stop Down excludes itself and the remaining
  samples. Preserve the preceding prefix as a frame at its original report
  time; finish at that report boundary. This explicitly changes the old
  sample-time key-only completion policy while retaining observed timestamps.
  Whole-frame timestamp validation still precedes control-prefix processing.
- Required `RecordingStatus.reports:u64` counts complete successfully consumed
  driver reports, including filtered reports. It never counts admission, Pending
  or synthetic releases; overflow discards. Clients reject regression and any
  Completed count change. The CLI drains progressing reports without an idle
  delay, yields1ms after64 progressing polls, and backs off10ms on no progress.
  Every iteration still checks the timer and retains the original Stop budget.

## Transfer and client validation

- Replace `RecordingSteps` wire operations with
  `RecordingChunk { recording, offset:u32 }`, where offset is bytes.
  The response carries the same identity/offset, immutable `total:u32` byte
  length, and `bytes:Vec<u8>` of min(8192,remaining) bytes. Total is1..16MiB;
  a completed empty recording encodes `[]`. No payload is exposed before an
  actually observed Completed status on that socket.
- Freeze the completed Vec<MacroStep> JSON once, before retiring finalisation
  state. Bound serialization and retain the original Stop deadline through
  serialization, worker retirement and publication of Completed. Result reads
  keep one original15s deadline across all chunks.
- The client binds identity/status/trigger/count/deadline as before, verifies
  exact offsets/chunk lengths and immutable bounded total, then decodes and
  validates the entire vector. Its step count must equal observed Completed.
  Native frames must be balanced, use no reserved Stop key, and start with
  their first meaningful sample at0; the first report may be later than0.
  Final-page EOF cannot discard a fully validated local recording.
- Require named event maps and string axes as well as named frame/sample/step
  maps. Keep the active operation deadline through the first Completed socket
  write, including backpressure; later requests use the completed-data window.

## Playback and editor integration

- Add `MacroOutput::emit_linux_frame(&LinuxInputFrame)` with an explicit
  unsupported default; do not silently flatten frames into individual writes.
  Player schedules one frame at the step's report time, preserving its payload.
  Before a potentially partial write it owns every potentially pressed key;
  success commits final held state, failure stops and retains release duties.
- Grouped output returns `FrameOutputError::Unsupported` only for a guaranteed
  no-write result; restore the pre-call lease set in that case. `Uncertain`
  retains potential Down leases for cleanup. Neither case replays the frame.
- Potential cleanup candidates can exceed the simultaneous-held limit after
  an uncertain frame. Release at most256 candidates per cancellation call,
  rotate failed attempts behind untouched candidates and retain pending state
  until every release succeeds. Do not replay the failed frame.
- Count frame samples against the per-poll work budget; a single bounded frame
  may run alone to preserve its atomic output call. Validate/precompute the
  full schedule before triggering, and never burst-replay missed cycles.
- Demonstration output implements the grouped call and remains labelled.
  Native output/resident playback and GUI source/consent wiring remain full
  goal requirements, not claims made by this milestone.
- Preserve existing Macros screen layout/theme. A frame row identifies Linux
  input and sample count. Its existing step dialog edits the report time by
  shifting every sample equally with checked arithmetic; retain sample payload
  and reject moves before zero. Do not offer an empty frame creation control.
  Group contents are retained, not converted to focused-window labels.

## Validation and remaining scope

Use the actual measured16 frames/244 samples before any Linux frame fixture.
TDD covers schema/model/ownership/sample budgets, transactional recording,
prefix Stop/report timing, byte transfer over64KiB, malformed chunks/counts,
final EOF, scheduling/error/cancellation and editor shifts. Exercise the changed
production CLI/service in an owned UID1000 guest against C, including six-axis,
mixed button, wide, held finish, Stop prefix, loss/removal and oversized-result
transfer. Independently validate the new code/binaries and cleanup.

One fresh whole-milestone review and one bounded Important/Critical correction
pass follow, then required workspace/native checks, exact-source CI and docs.
Published alpha9 remains immutable. Full source selection/access installation,
GUI global recording, absolute/foreground motion, multi-source capture,
closed-window execution, physical controls, hardware/DSP equivalence and1.0
remain open. No Razer or Logitech protocol is invented or shared; never consult
OpenRazer.
