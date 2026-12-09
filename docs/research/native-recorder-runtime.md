# Native software-recorder observations

On 2026-12-09 an isolated Windows reference process exercised the pinned mapping
DLL's software-recorder lifecycle. That first experiment emitted no input and
read no input-item payload. A subsequent process recorded six controlled virtual
keyboard edges in an owned scratch window. These observations establish this
build's lifecycle and those recorded identities, not macro playback, complete
keyboard fidelity or Rust input support.

## Reference and scope

The installed `mapping_engine.dll` reported version 1.3.17.2 and matched SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The x64 process ran in the active interactive guest session. A successful PnP
query found no exposed Razer USB/HID device; each worker checked that again before
loading the native library. The Linux mouse was not transferred.

Before execution, 27 exact wrapper/renderer ranges, three subject hashes and ten
plain/decorated export names were checked. The owned harness kept delegate and
mode storage alive, copied callback strings immediately, pumped Windows messages
during waits, and retained independent monotonic callback timestamps. This does
not determine whether recording requires that caller-side pump.

The first embedded-script launch exceeded Windows' command length limit. A
subsequent directory check confirmed that no worker had run. The accepted attempt
used a copied, hash-checked script and a small supervisor with a pinned process
handle and bounded lifetime. It completed with child exit code 0; a later process
query confirmed that the owned PID was absent.

## Measured native results

| Operation | Observation |
| --- | --- |
| Initialize | Native completion callback received. |
| Activity before start | Native query returned 0. |
| Register recorder events | Success acknowledgement received. |
| Install callbacks | Separate success acknowledgement received; the Electron wrapper does not propagate this result. |
| Start `kSoftware` | Success acknowledgement and actual native started callback received. Callback mode was `kSoftware`, event type 0. |
| Activity during recording | Native query returned 1. |
| Stop | Success acknowledgement and actual native stopped callback received. Callback mode was `kSoftware`, event type 1. |
| Activity after stop | Native query returned 0. |
| Unregister and shutdown | Successful unregister and native shutdown completion received; process exited and was reaped. |

No callback-copy error was observed. Zero input-item notifications arrived during
the first deliberately idle interval; their payloads were not captured then.

The lifecycle tick difference was 428815 raw units, while the independent
10 MHz observer clock measured 0.4285093 seconds between callback observations.
This is consistent with microsecond ticks, but their unit, epoch and applicability
to recorded items remain unproven. Exact unsigned decimal values are retained.
Queue publication order is not used as a substitute for callback timestamps.

## Controlled key observation

The second owned process installed the same callbacks, awaited native start and
active state, then displayed its own window. Before each balanced key pair the
host independently confirmed that the window was foreground, belonged to the
live owned process and had no completed result. The worker also checked focus
while pumping messages. VirtualBox supplied keyboard scan-code pairs to that
guest only. No physical input device was attached or transferred.

The scratch window observed exactly six key messages, all while foreground.
The native recorder independently returned exactly six item callbacks with event
type 2. Each contained a one-element JSON array. Virtual key, scan code, edge and
extended identity matched the corresponding window message:

| Key | Virtual key | Scan code | Raw recorder down/up flags | Window extended bit |
| --- | --- | --- | --- | --- |
| A | 65 | 30 (`0x1e`) | 0 / 128 | Clear |
| Main Enter | 13 | 28 (`0x1c`) | 0 / 128 | Clear |
| Keypad Enter | 13 | 28 (`0x1c`) | 1 / 129 | Set |

These raw recorder flags differ from the statically recovered compiled-output
descriptor flag pairs 0/1 and 2/3. They are separate representations. Neither is
a Linux evdev key code, and neither scan code alone distinguishes both Enters.

A follow-up REA pass recovered the explicit frontend conversion: raw 0/128 maps
to editor edge values 0/1, and raw 1/129 maps to 2/3. The compiler emits the editor
state as its keyboard descriptor flag. The native keyboard hook copies raw
virtual-key, scan and flags fields unchanged. The frontend release path can
reuse the latest matching normalized makecode; simultaneous main/keypad Enter
pairing still needs a separate runtime observation. The inspected hook does not
reject injected flags itself, but this experiment establishes no `SendInput`
filtering behavior.

For these six events, payload `time` was zero on the first event and exactly
equalled each subsequent item callback tick minus its predecessor: 10166,
937576, 11132, 954918 and 21272. The independent observer's corresponding gaps
were approximately 0.00947, 0.93760, 0.01106, 0.95499 and 0.02123 seconds. This
supports the renderer's microsecond interpretation for these relative times.
It does not establish scheduling precision, first-event delay preservation,
batch behavior, clock changes or a playback timing contract. REA also shows that
the keyboard hook's relative subtraction uses 32-bit arithmetic. Long gaps,
wrapping and the serializer's exact signedness outside the observed range remain
unmeasured.

Item ticks and lifecycle ticks have different domains. The first item tick was
`13441308207078615`; the start tick was `10587529505`. Native REA traces separate
function-pointer slots: the item producer anchors `GetSystemTimeAsFileTime / 10`,
adds an elapsed-clock delta and refreshes the anchor above 60,000,000 elapsed
units. Windows [FILETIME](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-filetime)
counts 100-nanosecond intervals since 1601 UTC, so the anchor is in microseconds.
This establishes an elapsed-adjusted wall clock; lifecycle ticks instead use
the elapsed-clock path directly. Its runtime-selected counter backend remains
unresolved. Its correspondence with the observer's monotonic clock divided by
ten is measured, not proof of that backend. Do not subtract a lifecycle tick
from an item tick.

Exact item values exceed JavaScript's safe integer range; the harness retained
unsigned decimal strings rather than rounding through floating point. A renderer
batch-adjustment branch uses `parseInt` and Number arithmetic. Its possible
precision loss is statically visible, while the actual shipped FFI carrier and
rounding behavior remain unmeasured.

Stop and inactive state were acknowledged, unregister/shutdown completed, the
owned child exited with code 0 and a later process query confirmed its absence.
No callback-copy error, item-count overflow or lost-focus failure was reported.
A later active-session `GetAsyncKeyState` check found neither A nor Return held.

## Native analysis provenance

The focused REA 6.7.0/Ghidra 12.1.4 follow-up retains 42 canonical records over
15 decompiled functions and 11 exact JavaScript ranges. Their subjects, record
digests and 22 relevant native byte ranges were independently checked. Key
anchors include keyboard serialization/32-bit subtraction
`ev_29249acca44ccd604e2a891cdb24f0deacd01302d854cc353cb3fb0bfdd46a51`,
clock slots `ev_c3e0899a8eb0e9c167a91d4f9b0bb8a1b5070adbd9c058cb239397ea065d23c1`,
item wall-clock production
`ev_296078e7d07e8956da4b45e835dbd21bc5242251bccb0ef0712ee99b55051296`
and lifecycle callers
`ev_710463b0d009d7e389e0e8f46ffc8e2460481a6b50c1a4ae053321fa46045f99`.
The owned static-analysis session closed and its processes exited.

## Limits and next observation

Each observation used one SDK instance, not a frontend exclusivity or cross-process
ownership test. They made no explicit device-registration, profile, mapping-disable, storage,
playback or physical-setting call. Initialisation may create internal helper
objects; their absence is not inferred from that API list.

Private `macro-reference-contracts-20261209` evidence retains the ABI index,
worker/supervisor hashes, readiness, native results, raw files, exit observation
and manifest. No vendor code is included in source or releases.

Trace the selected elapsed-counter backend and compare the compiled output with
actual native playback. A subsequent [software mouse observation](native-mouse-recorder.md)
retains 18 injected events, signed wheel DWORDs, motion batching and a full-tag
attribution limitation. Other keys/layouts, physical mouse sources, held/repeated
input and remaining filtering/batching paths need separate observations. Preserve the distinction between recording and
native macro playback/cleanup, which still needs its own reference trace.
See [macro contracts](macro-execution-boundaries.md),
[Linux kernel observation](linux-input-kernel.md) and the [compatibility ledger](../parity.md).
