# Resident global key recording

This page retains accepted key-only checkpoints through protocol7.
Current source is the [native frame recorder candidate](linux-frame-recording.md)
with `record-input`, protocol8/schema5 and relative input. The older commands
and acceptance results below describe their original checkpoint.

Unreleased source adds an ordinary-user resident service/CLI key recorder.
Published alpha.9 binaries do not contain these commands. GUI recording still
uses focused-window input and GUI Test still produces demonstration output.

## Use and scope

Build the current source, stop the older resident service with its matching
binary and run the new service from an active desktop session:

```sh
razinux service run
```

In another terminal, inspect metadata and explicitly choose the source:

```sh
razinux recording-sources
razinux record-keys --source /dev/input/eventX --consent > draft.json
```

Replace the placeholder with a path from the fresh observation. Selection is a
transient path/ID/node-stamp match, not stable physical identity. No event stream
opens during discovery. `--consent` authorises global key capture from the
selected source for that connection. Release keys before starting; the original
open/admission budget is1s. Timeout requires an explicit restart. Stderr reports
Waiting, Recording and completion. F12 stops and is excluded from the draft.
Process exit/disconnect cancels; no retry or automatic recording restart occurs.

Current development also adds external Stop and a timed CLI consumer:

```sh
razinux record-keys --source /dev/input/eventX --consent --stop-after-ms 5000 > draft.json
```

The timer starts when the client first observes Recording. It requests Stop;
it is not a precise-duration guarantee. With a timer, no key is reserved by
default, so F12 can be recorded. `--stop-key CODE` reserves a Linux EV_KEY code
instead; `--stop-key none` requires a timer. The timer accepts 1..86400000 ms
and a key accepts 1..0x2ff. Stopping is reported on stderr. This Stop extension
passes 649 workspace tests, four GUI checks and six actual service/CLI guest cases
after one review/correction pass. Exact source `a6e9a83` passed
[all19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48486160225),
including package assembly, extracted binaries and isolated installer checks. The older
629-test/19-step CI results below refer to the earlier F12 path.

Stdout receives completed draft-step JSON only. This does not save a GUI macro,
modify the workspace or assign/play the result. GUI consent/source selection,
editing the resident draft and explicit durable Save remain the next integration
work. Do not treat this JSON as an implemented workspace import format.

The current path preserves Linux EV_KEY codes 1..0x2ff in `LinuxEvdev` identities,
including mouse buttons and higher key codes, with integer microsecond offsets.
It excludes only a configured Stop key, ignores repeat and
unowned releases under the existing Recorder policy, and balances held keys at
Stop. MSC_SCAN is auxiliary metadata. Relative/absolute movement and other
unsupported events invalidate the entire key-only draft;
they are not silently omitted. Full mouse/motion/wheel recording remains required.

Permission checks happen on the actual selected open. The existing installer
policy grants Razer hidraw access, not evdev event access. An inaccessible source
returns an error. This change installs no policy, changes no permissions and
does not make the application root. Installer-managed input access remains open.

## Ownership and bounds

Private session protocol 7 refuses older protocol versions; workspace schema 4 is
unchanged. No pre1.0 adapter is provided. A source ticket is issued from a frozen
catalogue and is valid only on that socket, for 15 s. Public Start supplies a
ticket/consent/Stop trigger, never an executable or arbitrary path. The resident fixes its own
CLI and opens the retained observed selection through the existing guarded child.

Only one live recording is allowed per service. Catalogue size is256, with
512-byte paths/256-byte names and one source per response. Recorded input retains
the existing4096-sample frame/65536-step bounds and24h maximum, independently
bounded by admitted kernel time and resident elapsed time. Late Stop invalidates
instead of clamping. Loss, removal, malformed frames, unsupported samples and
clock regression discard the draft. A configured Stop key preserves earlier
samples, excludes itself and later samples, and releases owned keys in the draft.

External Stop is allowed after admission. The service enters Stopping and drains
available complete frames under one original 2 s deadline. Rust-buffered partial
frames must complete; a continually nonempty or partial stream expires and
discards. Duplicate Stop, Pings, peer reads/writes and worker pages cannot renew
the deadline. The native driver receives the original absolute deadline.
Potentially blocking unrelated work is refused on a live recording connection
and discards its draft; use a separate connection for workspace/inventory work.
The first nonpartial Pending finishes at a local CLOCK_MONOTONIC reading taken
immediately before that poll. A regressing, late or failed clock discards instead
of clipping; the existing Recorder balances owned keys at this finish boundary.
Success is checked against the original deadline again after finalisation and
driver retirement. Every observed stopping clock must be nondecreasing,
independently of earlier queued reports. An interrupted native read discards
with its actual error; it cannot masquerade as an empty-queue Pending.

This is an observed drain boundary, not an atomic kernel queue fence. A separate
owned-kernel C prerequisite found a held A and EAGAIN before SYN while both actual
Rust capture APIs returned Pending with `partial_frame:false`. The later SYN
delivered A with a timestamp inside the later report write interval. Pending
therefore cannot detect an unreported kernel packet. Root independently checked
the 570 sealed files, frozen source, raw events, clocks and cleanup in private
`linux-input-packet-boundary-1796879365663`. Genuine Rust partial-frame fixtures
instead use the previously measured 201-row report split over 128/73 reads.

The client binds ID, Stop trigger, monotonic phase/count and first Stop deadline
to the socket. Waiting cannot contain recorded steps. Only an observed Completed
status retrieves data. Completed status fixes the exact step count; a changed page total is rejected.
External completion requires observed admission and a Stop request on that socket;
a configured key may complete after admission without an external Stop request.
Once the full local draft is validated, EOF during redundant cleanup cannot lose
it: the CLI drops the completed connection and prints the draft.
Completed steps transfer in 64-step pages and expire after 15 s without a recording
request. The existing 2 s peer idle/frame timeout retires abandoned connection-owned
state. The original 1 s arming deadline also bounds idle reads/writes and unrelated
requests while Waiting. Driver returns are checked against the original resident
deadline before accepting admission or completion. Disconnect and service shutdown drop the owned capture; the worker pool
retains process capacity until collection. No automatic replay occurs after an
uncertain start, poll or cancellation.

## Evidence status

This is Linux integration/project policy, not newly recovered Razer behavior.
It builds on [measured source observations](linux-input-sources.md),
[startup behavior](linux-capture-startup.md) and the independently checked
[admission boundary](recorder-admission.md). Linux UAPI constants identify EV_KEY1,
EV_MSC4/MSC_SCAN4 and KEY_F12=88. Configurable Stop/key-only policy is deliberate;
it is not claimed as Synapse semantics.

Real private-socket tests with inert authored providers cover consent/ticket
ownership, service exclusion, disconnect/shutdown cleanup, stop prefixes/held-key
balancing, paged results, malformed/lost/unsupported input and duration/step limits.
After one review/correction pass, 629 ordinary tests (0 failed/1 ignored),
strict Clippy/fmt/build and four native GUI checks pass. Exact Rust commit
`2d7220c` passed [all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48472096771),
including package assembly, extracted binaries and isolated Fedora/Ubuntu installer
checks. This source candidate is separate from the published alpha.9.

## External Stop production acceptance

Six cases exercised corrected source `a6e9a83`, the actual ordinary-user service,
fixed CLI/capture child and public Client in the isolated Linux6.18.67/uinput5
guest. Root independently matched both completed drafts and actual timed CLI
stdout against packed C input events. The queued case retained A Down/Up and B
Down, then synthesized B Up at the finish boundary. The wide case read exactly
128+73 rows for one 201-row report, retained 200 Downs and synthesized 200 Ups.
Each reconstructed synthetic time lies inside the independent C interval around
the final production poll. This bounds the operation; C did not directly observe
the internal clock call, syscall count or Rust partial flag.

The timed CLI captured all eight Down/Up edges for A, F12, BTN_LEFT272 and higher
key584, preserving LinuxEvdev identities and exact C timing. With recording polls
withheld after Stop, 47 Pings and47 duplicate Stops did not renew the original
budget. The worker was observed gone2,013,411µs after the independent C Stop-return
receipt, before the old poll failed. That includes scheduler/watch granularity;
it is not a hard-real-time retirement guarantee. No completed draft was retrieved.

Removal after a confirmed two-step draft and Stop caused discard. Owner
disconnect while Stopping retired its worker. Three fresh explicit Start/open
and Cancel sequences succeeded after expiry/removal/disconnect; these recovery
checks did not poll for admission or complete another draft.

All15 direct children were reaped,21 sampled product PIDs and nine capture workers
disappeared, the resident stopped normally, and supervisor/QEMU exited0 and were
reaped with no adoptions. The guest had no network/disk/shared filesystem or
host-device passthrough. Apps remained UID1000; infrastructure grants applied only
to authored nodes. No host input stream, permissions/package change or physical
setting write occurred.

Private `linux-recorder-stop-accept-1796882964399` retains771 sealed files.
Root checked every file,502 frozen Git blobs and281 current Rust/Cargo files,
raw serial/428 C rows, draft data, clock intervals, embedded binaries and cleanup.
Production CLI SHA-256:
`a0a798f6ca6034e2c2af9ed93da3b3f76061146e9c6a07c51672eba78dafe653`.
Raw serial SHA-256:
`7f532d6fde7b067acd13565e0e00eb2354632b54ab28e8935b4a10f30fe974ff`.
One private postprocessing assertion initially grouped three recovery helpers by
mode instead of child; its failure and correction remain retained. Root's checker
also corrected a C write/read phase-name assumption and an unperformed recovery
admission assumption against the raw receipts. No product/helper/binary change or
additional guest run followed. One fresh review found five Important issues;
all have RED→GREEN regressions in one correction pass, with no second review.

This establishes authored guest Linux behavior. Target-desktop permission/GUI
integration, Razer runtime conformance, physical hardware and DSP equivalence
remain separate requirements. Published alpha.9 is unchanged.

## Earlier F12 production checkpoint

Seven cases exercised the actual UID1000 service, fixed CLI/guarded child and
normal public Client in an owned Linux 6.18.67/uinput 5 guest. The catalogue worked
while an independent event open returned EACCES; missing and false consent
failed. The real `record-keys` command completed four steps. A pre-held source
waited, drained its release, admitted and completed four more.

For both successes, independent packed C events determine the three retained
key edges and F12 Stop boundary. The two sets of four draft steps match those
edges/times plus one held-key release synthesized at Stop. Later samples in
the same stop frame are excluded even when their timestamp equals Stop. These
are draft releases under project policy, not physical or injected releases.
Root independently reconstructed both outputs from 38 raw C rows, including
pre-start/cleanup rows, rather than treating every raw row as a recorded step.

Removal and an authored unsupported ABS_MT_POSITION_X event, each after a
confirmed two-step draft, returned discard errors without Completed. The helpers
did not request completed pages afterward. Overflow-loss was not injected in
this run. Killing the actual recording CLI retired its capture worker while
the resident remained healthy; fresh explicit sessions recovered.

An owner issued 24 normal Pings without any RecordPoll. Its opened worker
disappeared 998,361 µs after the C start-return receipt, before owner disconnect;
the old poll then failed BrokenPipe and a fresh session recovered. This is a
bounded observed expiry near 1 s, not a hard-real-time scheduling guarantee.
The controller enclosed Start with independent monotonic readings.

All 19 direct children were reaped; all 26 sampled production PIDs and nine
capture-worker PIDs disappeared. The service stopped normally. Supervisor and
QEMU exited0 and were reaped; no adopted children remained. One early process
sample caught PID73 before exec with inherited service argv. The later exact
worker-argv/source-FD predicate and observed PPID identify it as the worker;
it was not a second resident service.

Private `linux-resident-key-recording-harnessfix-1796877396004` retains 780
sealed files. Root checked every manifest file, all 495 frozen source files against
Git2d7220c, all 276 live Rust/Cargo files, raw serial/packed events, completed JSON
and the embedded initramfs binaries. CLI SHA-256:
`41e5a0ef5ea0339ae3a942660a462364744c7927b0c8f28f6f94196b213cbd6b`.
Raw serial SHA-256:
`e1f85465f8f0de4021e2d21c08876980128aa212ab3adf8f90dd09f25030d608`.
The first private helper build lacked its local core dependency; that pre-guest
failure remains separately sealed. The corrected helper added that measurement
dependency only. A postprocessing assertion initially mistook the pre-exec
sample for final argv; the failure and corrected classification remain retained.
No product change or additional guest run followed either harness correction.

The guest had no network, disk, shared filesystem or host-device passthrough.
Infrastructure granted access only to authored guest nodes; apps stayed ordinary
users. No host input/USB stream, host permission/package change or physical
setting write was used. Target-desktop permission/installer integration, GUI
recording, native vendor playback/cancellation and hardware/DSP equivalence remain
open. One fresh review found four Important and one Minor issue; all have
RED→GREEN regressions in one correction pass, without a second review loop.
