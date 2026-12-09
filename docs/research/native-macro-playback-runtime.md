# Macro producer and activation observations

The shipped Synapse UI now supplies exact producer data for one saved, balanced
keyboard macro and its **Play once** shortcut assignment. In one controlled
activation attempt, the scratch window received no macro A edges after the
trigger. Successful vendor playback remains unverified.

## Reference and scope

The experiment used the installed App Engine 4.0.896 and its loaded
`mapping_engine.dll` 1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The reference process remained in the same pinned process epoch throughout.
The guest exposed no matching Razer USB/HID PnP device. The Linux mouse was not
transferred, and no physical setting was written.

Starting from empty Macro and Global Shortcuts lists, the UI created one macro,
added a keyboard function, configured A, saved it and assigned it to Play once.
Configuring the down row also updated its paired up row. The UI-generated macro
GUID, complete native store values and successful callbacks were retained from
the running application's logs. A separate observer loaded no vendor DLL.

## Measured producer data

| Boundary | Observation | Interpretation limit |
| --- | --- | --- |
| Saved macro | Windows scan code 30, compiled flags 0 then 1, followed by a virtual delay of 20 ms; mouse movement mode `none` | Stored producer representation; emitted timing was not measured |
| Editor duration | The balanced pair displayed 0.000 seconds | This display does not describe the stored virtual tail delay |
| Shortcut entry | Entering F8 produced the label Ctrl + Shift + F8 | These are the observed UI's trigger requirements |
| Native shortcut projection | Scan code 66, modifier value 1536, paired input flags 0/1 and variants with unit ID absent, 0 and 43981 | Preserve this native namespace separately from Windows hotkey masks, HID usages and Linux event codes |
| Once output | Down references the saved macro GUID with repeat 1, toggle 0 and flag 0; up has disabled output | Compilation and storage acknowledgements do not establish native admission or execution |

Both store writes completed with result 1 and an empty reason. The complete
payloads remain private. These observations supplement the
[recovered producer contracts](macro-execution-boundaries.md); they do not prove
the scheduler's delay, repeat, queue, stop or release semantics.

## Controlled activation attempt

An owned Windows scratch window first received an independent A down/up pair.
After that baseline was acknowledged, the host checked the observer's process
epoch, session, window ownership and foreground state before sending one balanced
virtual-keyboard Ctrl/Shift/F8 chord. The observer retained monotonic timestamps
at a measured Stopwatch frequency of 10,000,000 ticks per second.

The window received eight edges: the two baseline A edges and six trigger edges
(Ctrl down, Shift down, F8 down/up, Shift up, Ctrl up). Every edge had owned
foreground state. No A edge arrived in the trigger phase during the two-second
post-completion observation tail. The trigger's F8 down/up interval in this trace
was approximately 0.237 ms; other hold durations were not tested.

This establishes an input-only negative observation in this setup. It does not
establish that every no-device activation fails, that a Razer device would make
it succeed, or that playback cannot occur through another qualified input path.
The reference UI itself states that Global Shortcuts work with Synapse-enabled
device inputs. Qualification of the observed virtual keyboard remains unresolved.

The observer exited and was reaped; a later query found its process and window
absent. A, Ctrl, Shift and F8 were released both before observer shutdown and at
the later check, without recovery input. The probe shortcut and macro were
removed. UI-issued empty projections for both stores completed with result 1
and an empty reason. This does not query native running-macro or pressed-key
counts, or establish cancellation of an admitted macro.

## Enabled-state boundary

A bounded REA/Ghidra pass recovered twelve procedures around `isMappingEnabled`,
enable/disable task submission and callback adaptation. The getter reads bit 0
of one process-local module byte. Enable/disable require a worker and device
manager before dispatching virtual manager methods. A [subsequent static pass](native-input-enable-disable.md)
recovered the USB input-interface task scheduling and manager event signalling;
completed cancellation, key release and successful output remain unresolved. External callback delivery also has a
separate module gate; a missing callback cannot identify the failed stage alone.

After the activation attempt and probe cleanup, a read-only observation matched
the getter's nine mapped instruction bytes to the pinned source and read its
single flag byte using `PROCESS_VM_READ`. It reported `isMappingEnabled = true`
at 19:02:03 UTC. No vendor export was invoked and no flag was changed. This later
snapshot does not establish the flag's value during the 18:47 activation attempt
or identify its cause. The flag also does not establish effective device mappings.

## Evidence and remaining work

The private runtime index binds the exact producer values, callbacks, independent
window trace, focus checks, worker source pin, cleanup observations and later
flag read. Controller source snapshots are explicitly retained after the run;
the observer worker was hash-checked before execution. Nineteen offline checks
reject missing baseline/focus/release proof, mismatched subjects or projections,
empty macros, disabled-only mappings and relabelling the later flag snapshot.
They preserve the negative classification and do not count baseline A as output.
A correction receipt binds the final validator while preserving the original
records and earlier validation sources.

The twelve native function ranges and their canonical REA IDs were independently
checked against the pinned PE bytes. Getter evidence includes
`ev_785b2ecb69f9d5a0e44e108f9625378b8ea0c698a95663ee75185d1231b01b4f`
and `ev_4448494ba56ca0dae679e8c8e9c22df7c740bd03865e80faebe4c31b863ac85e`.
The owned provider and decompiler processes were closed and reaped. Vendor
payloads, screenshots and decompiler bodies remain outside public source.

Successful activation and native output, typed key fidelity, ordinary/extended
keys, mouse units, scheduler timing, repetition, overlap, cancellation and
profile/disconnect transitions remain required. These observations enable no
Rust physical controls or GUI/resident playback. The full
[compatibility ledger](../parity.md) remains open.
