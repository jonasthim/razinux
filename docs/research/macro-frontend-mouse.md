# Retained Macro frontend: mouse conversion

Static REA inspection connects the [18 measured native mouse events](native-mouse-recorder.md)
to recorder/editor/compiler branches in a retained Razer Macro frontend. The
current UI has not been shown to load these exact frontend bytes. These findings
are recovered code, not measured current frontend behavior or Linux mappings.

## Subjects and trace support

| Subject | Identity and support |
| --- | --- |
| App Engine | Installed executable 4.0.896.29 and ASAR hashes match the [pinned reference](implementation-evidence.md). ASAR SHA-256 `e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec`. |
| Mapping bridge | ASAR entry `electron/modules/mapping_engine/win/index.js`, 197694 bytes, SHA-256 `32b0dab3a1a83a970b2501608d53c6544cab0c9a2b47054d7bd9a660fe4133c0`. Entry location and bytes were independently checked against the archive header. |
| Retained Macro frontend | Separately acquired `main.027c37dd.js`, 665337 bytes, SHA-256 `83b888b88ebafaf1b557339083bf9ca30cdf58d7a57d96bf971fc7e8cfdc6d47`. It is not claimed to be an ASAR entry; a separate frontend semantic version was not established. |
| REA analysis | REA 6.7.0 application record `ev_ea7e9c23f358d6f329e85ff9e4a37558c7b47fd52b9e20174656aa4f2cf1ce75`; file-backed module 4965 projection `ev_aafd30f76ce6e891b2f0573a3a1b7d53164ec3f905d4fb08c9c61fdadf28b66f`. Static/partial graph limits remain applicable. |

Eight new exact ranges and seven reused ranges were checked against the full
frontend bytes; no vendor JavaScript was evaluated. Private evidence retains
each range's hash, byte and UTF-16 locations, source index, canonical projection
and independent checks. No new native procedure was queried.

## Recovered branches

| Branch | Recovered behavior | Exact frontend byte range, end exclusive |
| --- | --- | --- |
| `m` direction helper and mode/template definitions | Vertical positive data selects editor button 8, nonpositive 9; horizontal positive 7, nonpositive 6. It tests sign, without extracting a wheel high word. Mode values are none 0/absolute 1/foreground 2/relative 3. | 173870–175186 |
| Standard recorded-item conversion | X-button actions 523/524 select button 4 only for data 131072; other data falls back to button 3. The measured X1/X2 values follow those branches. Wheel magnitude is discarded by direction selection. | 185820–188373 |
| Type 2 compiler | Wheel buttons 6–9 produce fixed descriptors with data 120/65416 and mouse IDs 2048/1024; they are frontend descriptors, not Linux event codes or observed native output. | 175217–177351 |
| Callback decoding/state reservation and `postRecordingEvent` | Earlier array members and the final item follow separate paths before being reserved/grouped. Enabled production grouping retains motion points and handles a group at the end of the array; mode none skips motion. | 562282–563143; 572013–574657 |
| Type 3 movement compiler | Modes 1/2 share coordinate normalisation against the primary monitor to 65535. Mode 3 divides stored coordinates by selected-monitor DPI scales, without calculating successive-point deltas. | 177354–178227 |
| Editor duration adjustment | Scales stored point times using the new/old duration; this is a separate editing transformation from untouched recording. | 209014–209398 |

The Type 3 compiler rounds each point's delay to milliseconds and accumulates
fractional rounding error, correcting only beyond ±1. The standard recorded-item
delay path also rounds seconds to three decimal places. Other fixed/random or
phased options and stop-source removal must be retained when comparing a whole
timeline. A raw microsecond recorder interval is not automatically an identical
compiled playback interval. Rust [microsecond intent](macro-timing.md) preserves
data as a deliberate project boundary; it is not native scheduler conformance.

With enabled standard movement recording, the two measured points would retain
times 125.873/128.254 ms in their buffer and form a group displayed as 0.254 s.
That is a prediction from retained code under stated mode/settings, not a
current UI observation. Callback display aggregation does not by itself prove
stored-event loss. JavaScript tick-ID arithmetic beyond 2^53 remains an unresolved
precision concern, not proof that this run lost an event.

## Current identity gap and next comparison

A read-only Windows query at 2026-12-09T23:27:27Z reconfirmed the installed App
Engine executable/ASAR hashes. Its ten processes had no debugging port/pipe
flags, and no TCP listeners were owned by those PIDs. No debugger was enabled,
application restarted, setting changed or input emitted in that identity query.
This verifies the queried files/process metadata; it does not identify loaded
Macro script bytes or prove that a retained frontend branch executed.

Shipped bootstrap `electron/main.js` (SHA-256
`8b88a8f24f8864c263343b0d33ac04c68455f278335a16e5f8f81b4ea7e2999c`,
bytes 9669–10109) conditionally appends debugging switches or removes them.
Its imported production `electron/buildConstants.js` (SHA-256
`45e8950fa10d2daabeca3bdb2e72d5284cda453d42f3512ad1a42e0b0977e9c3`)
sets console, remote debugging and debug-window gates false. The main bootstrap
is supported by reused REA record
`ev_b377d323795f8b4002b61d18211a20233aedaf13737ecc278a6290fec302f55f`;
the configuration values are independently hashed inert text reads of inventoried
assets, outside that record's selected AST scope. They are not a runtime
configuration evaluation. Other untraced diagnostics are not ruled out.

A further read-only query at 2026-12-09T23:35:00Z found the source-supported
profile and log paths. Profile metadata included Cache and Code Cache directories;
a filtered 400-line log tail contained Macro/dashboard navigation paths. Only
whitelisted URL paths/timestamps were exported, without raw log lines or query
strings. That is navigation history and directory metadata, not a loaded script
hash, cache-body interpretation or live JavaScript state.

Before attributing these branches to the current UI, establish its actual
frontend identity. Then compare a fresh owned Macro UI recording under measured
monitor/DPI state, recording mode, delay policy, macro type and stop source.
Retain raw input, editor events and the saved engine projection separately.
Compare X1/X2, wheel direction/magnitude, every mixed-array member, trailing
motion, grouping and timing across movement modes. Do not invent monitor data
or equate a mode's label with Linux coordinate semantics.

Native playback, physical/high-resolution inputs and Rust/Linux execution
remain separate acceptance. No mouse/wheel implementation was added from this
static trace. No Logitech protocol or DSP code is used.
