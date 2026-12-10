# Resident global key recording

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

Stdout receives completed draft-step JSON only. This does not save a GUI macro,
modify the workspace or assign/play the result. GUI consent/source selection,
editing the resident draft and explicit durable Save remain the next integration
work. Do not treat this JSON as an implemented workspace import format.

The first path preserves Linux codes1..255 in `LinuxEvdev` identities, with
integer microsecond offsets. It excludes F12 controls, ignores repeat and
unowned releases under the existing Recorder policy, and balances held keys at
Stop. MSC_SCAN is auxiliary metadata. Mouse button codes, relative/absolute
movement and other unsupported events invalidate the entire key-only draft;
they are not silently omitted. Full mouse/motion/wheel recording remains required.

Permission checks happen on the actual selected open. The existing installer
policy grants Razer hidraw access, not evdev event access. An inaccessible source
returns an error. This change installs no policy, changes no permissions and
does not make the application root. Installer-managed input access remains open.

## Ownership and bounds

Private session protocol6 refuses older protocol versions; workspace schema4 is
unchanged. No pre1.0 adapter is provided. A source ticket is issued from a frozen
catalogue and is valid only on that socket, for15s. Public Start supplies a
ticket/consent, never an executable or arbitrary path. The resident fixes its own
CLI and opens the retained observed selection through the existing guarded child.

Only one live recording is allowed per service. Catalogue size is256, with
512-byte paths/256-byte names and one source per response. Recorded input retains
the existing4096-sample frame/65536-step bounds and24h maximum, independently
bounded by admitted kernel time and resident elapsed time. Late Stop invalidates
instead of clamping. Loss, removal, malformed frames, unsupported samples and
clock regression discard the draft. The stop frame preserves earlier samples,
excludes F12 and later samples, and releases owned keys in the draft.

Completed status fixes the exact step count; a changed page total is rejected.
Once the full local draft is validated, EOF during redundant cleanup cannot lose
it: the CLI drops the completed connection and prints the draft.
Completed steps transfer in64-step pages and expire after15s without a recording
request. The existing2s peer idle/frame timeout retires abandoned connection-owned
state. The original1s arming deadline also bounds idle reads/writes and unrelated
requests while Waiting. Driver returns are checked against the original resident
deadline before accepting admission or completion. Disconnect and service shutdown drop the owned capture; the worker pool
retains process capacity until collection. No automatic replay occurs after an
uncertain start, poll or cancellation.

## Evidence status

This is Linux integration/project policy, not newly recovered Razer behavior.
It builds on [measured source observations](linux-input-sources.md),
[startup behavior](linux-capture-startup.md) and the independently checked
[admission boundary](recorder-admission.md). Linux UAPI constants identify EV_KEY1,
EV_MSC4/MSC_SCAN4 and KEY_F12=88. Reserved Stop/key-only policy is deliberate;
it is not claimed as Synapse semantics.

Real private-socket tests with inert authored providers cover consent/ticket
ownership, service exclusion, disconnect/shutdown cleanup, stop prefixes/held-key
balancing, paged results, malformed/lost/unsupported input and duration/step limits.
An initial broad run passed623 ordinary tests (0 failed/1 ignored), strict
Clippy/fmt/build and four native GUI checks. Additional completed-result validation
passed its focused test afterward. Production guest comparison, fresh review and
final exact-source checks remain pending. These software tests do not establish
physical device behavior, vendor playback/cancellation or DSP equivalence.

One fresh review identified four Important issues and one Minor wire-conformance
issue. One correction pass has targeted RED→GREEN regressions for arming expiry,
completed-draft recovery, immutable counts, late completion and positional bodies.
Final full-source/production acceptance remains pending; no second review loop.
