# Native desktop global input recording

Status: published in [alpha.11](../releases/v0.1.0-alpha.11.md).
Earlier alpha.10 retains selected-source CLI recording and focused-window GUI
recording. Alpha.11 connects the accepted resident recorder to the native GUI;
it does not change the device protocol, private schema5 or session protocol8.

## User path

In native mode, Record opens a source picker. Choose an observed input source,
read the global-input notice, explicitly consent, and start. Metadata discovery
does not open an input stream. Consent begins unchecked and is cleared by source
changes, Refresh and catalogue retirement. Source names and raw path bytes are
escaped for display; UUIDs from that same live connection select the source.

Source selection is temporary: the worker conservatively retires it after14s
against the service's15s catalogue lifetime. An empty picker means there is no
selectable observation; it is not proof that Linux has no input devices. Refresh
obtains a new observation and requires consent again. Observation proves neither
permission to capture nor stable physical identity.

Keep the source idle and release its keys/buttons during admission. Waiting is
distinct from Recording, and elapsed recording time starts only when Recording
is first observed. Focus loss does not end native recording. Toolkit events
cannot enter its frames. Progress reports counts; complete steps appear after
Stop and the validated transfer.

Choose Stop button or F12 on the selected source. F12 is excluded when reserved;
it has no effect if that source cannot produce F12. Stop is available after
admission; Cancel also works while waiting. Button-based Stop can include the
selected source's interaction with Razinux itself. No input grab is added.

Stop stages the complete frame program in the editor draft. Save remains
explicit. Cancel, source loss, invalid replies and premature disconnect restore
the previous selection and entire draft, including a draft replaced by New
macro. Late completion cannot override cancellation intent. Navigation and
normal window close discard unfinished capture and wait asynchronously for the
owned worker's socket cleanup. An in-flight bounded request can delay cleanup;
UI frames perform no IPC or thread joins.

Demonstration mode retains its focused-window recorder. Test continues to emit
labelled demonstration output. It does not inject system input.

## Evidence boundaries

This is Linux project integration policy, not newly recovered Synapse behavior.
It reuses the measured [source catalogue](linux-input-sources.md),
[admission boundary](recorder-admission.md),
[capture worker](linux-capture-worker.md) and accepted
[frame recorder](linux-frame-recording.md). Previous independent kernel/C
measurements remain scoped to those components.

New tests use the actual private service/client with authored software input,
held private peers, and the actual egui editor/modal. They establish software
integration, cancellation and GUI state behavior. They do not measure physical
devices, new kernel behavior, permission installation, vendor conformance or DSP.
The maximum catalogue layout test uses256 authored names/paths at1280x800.
731 workspace tests (0failed/1ignored), four explicit native GUI checks, fmt,
strict Clippy and the build pass. A single independent review and correction
pass resolved contradictory phase/trigger wording and off-screen keyboard focus.
The latter regression uses actual toolkit Tab navigation, not a pre-frame focus
request that changes egui's previous-focus bookkeeping.

Implementation: `razinux-gui/src/recording_io.rs`, `recording_control.rs`,
`macro_editor.rs`, `app/native_recording.rs`, and `ui/screens/macros/recording.rs`.
The workspace worker remains the sole service launcher; capture uses one
existing verified client with no reconnect/replay. Progress is coalesced by
phase; terminal events are retained until polled. Close/Cancel have an
out-of-band priority signal, and terminal delivery follows client teardown.

Multi-source capture, full key/layout conversion, live input-permission
activation acceptance, system/resident playback and physical vendor acceptance remain
open requirements. No new dependency or backward compatibility adapter is added.

## Exact-source CI checkpoint

Source `3b3743e7f20f43668686d47041060e3c23a85725` passed
[run48550959250](https://github.com/jonasthim/razinux/actions/runs/48550959250), job149167523180, attempt1.
All19 original mandatory gates succeeded; all24 steps are terminal. Only the two
cache-save steps were skipped after exact restores. Tests report731 passed,
0failed and1ignored; native GUI checks, extraction, Fedora RPM and Ubuntu
portable/AppImage installer boundaries passed. The ten-file candidate artifact
is16408976873,78573929bytes, archive SHA-256
`7e2bba04f08775f8bef6430b8bab090e52d3647ff9718877b2bc48db51eead45`.
This is a retained CI candidate, not a new public release or physical acceptance.

The preceding `81c053e` run failed Rust1.95 Clippy on a negated Option expiry
predicate; later gates were skipped. The equivalent `is_none_or` spelling fixed
that failure. The failed run does not count as acceptance. Exact cache restores
are observed; no pipeline speedup is inferred.

## Alpha.11 publication

Exact source `d7e21e0` passed 743 tests and all 19 mandatory CI gates, then preview,
upgrade/removal and publication acceptance. All ten public downloads match the
executed candidate/preview. The installer now stages scoped Razer input-event
access; live active/inactive-seat ACLs and physical GUI recording remain
unverified. [Release evidence](../releases.md#published-native-gui-recording-and-access--010-alpha11)
