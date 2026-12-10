# Resident key recording

This continues approved handoff Task12 and the continuous implementation instruction.
It adds an actual ordinary-user service/CLI recording path, followed by GUI integration
in the next task. Full motion, wheel, playback and Synapse parity remain required.

## Approach and evidence

The service owns the session and guarded input child. The GUI/CLI receives metadata,
progress and completed draft steps over its existing private socket. Opening input
in the GUI would conflict with the approved architecture. A connection-scoped source
ticket binds the exact frozen selection; public requests cannot provide a path or
executable. No automatic reconnect or capture replay occurs.

This is Linux integration and project policy, not new recovered vendor behavior.
Existing measured input/source/admission evidence applies. Linux UAPI defines EV_KEY1,
EV_MSC4/MSC_SCAN4 and KEY_F12=88. The first path records Linux key codes1..255,
retaining the LinuxEvdev namespace. F12 is reserved for Stop; it is excluded from
the draft. Button codes, relative/absolute movement and other unsupported events
invalidate this key-only recording rather than being silently lost. MSC_SCAN is
auxiliary metadata; autorepeat is ignored under the existing Recorder policy.
An explicit source choice and consent are required before opening any stream.

## Session contract

Add protocol6 (no pre1.0 compatibility adapter), leaving workspace schema4 unchanged.
Source discovery is opt-in metadata only: at most256 entries, bounded byte name/path,
one entry per request. Tickets expire after15s and belong to that connection.
Only one live recording per service is permitted. Start consumes the catalogue;
duplicate Start cannot replay an uncertain open. Driver work uses bounded timeouts
and the service shutdown cancellation flag. The existing peer2s idle/frame timeout
closes abandoned sessions; no recording continues after disconnect.

RecordPoll performs one bounded admission/capture operation. Waiting, Recording,
Completed and step count are explicit; no draft is durable. F12 Down completes at
its kernel timestamp after processing earlier samples in the same frame; later
samples and the stop key are excluded. Existing Recorder balances held keys.
Loss, removal, malformed/unsupported events, cancellation, clock regression and
duration/step limits invalidate the draft and drop the driver. Cancel discards it.
Completed steps are retrieved in pages of64 and remain private to that connection;
no server-side auto-save. Completed data expires after15s without a request.

The CLI lists source paths without opening streams. A separate command with an
explicit byte path and `--consent` starts recording from a fresh catalogue, polls until
F12, and writes completed steps as JSON to stdout. The frozen path/stamp is a fresh observation,
not persistent identity. Permission errors explain installer/active-session access;
the app never changes permissions or runs as root. The current installer grants
hidraw access only; no input-access readiness claim is added.

## Verification

First test real private-socket sessions with inert authored providers: consent,
ticket ownership/expiry, service exclusion, startup, stop prefix, clocks, loss,
limits, unsupported events, paging, disconnect and shutdown cleanup. Then exercise
the production adapter/service/CLI in an owned Linux kernel guest with independent
C observations, never host input streams, host policy changes or hardware writes.
Run the workspace checks, one fresh milestone review and one bounded correction
pass, then exact-source CI. Record recovered facts, measured behavior, project
policy and unverified hardware/DSP equivalence separately in public documentation.

The production open/admission budget is1s; each later poll is bounded by500ms.
Release keys before Start; a timeout requires an explicit restart. Both the
admitted kernel interval and resident elapsed time enforce the24h duration cap.
No late Stop is clamped into a successful draft. CLI stderr distinguishes Waiting,
Recording and Completed; stdout contains completed draft JSON only.
