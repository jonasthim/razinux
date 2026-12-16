# Naga V2 Pro haptic wheel protocol reference

The pinned Synapse 4 product 167 middleware 1.0.0, build 2611130638,
uses protocol 2.5 command class `0x15` for the haptic wheel. The
[model routing study](mouse-family-routing.md) records the manifest and
Windows driver hashes. The product entry `main.1aa0156ace0044792ebd.js`
has SHA-256 `860536234caba8bf840d3f7fc7dbfc828a809866c791aeef79a885d2cb6c9920`.
The original startup call at `[273090,273161)` registers `rzDevice25`
with dual-link support. The product factory `[235827,256707)` declares
interface 00 for product 167 and different product IDs for its receiver
and Bluetooth connection.

REA 6.7.0 recorded the original wheel tasks, frame methods and wired
constructor in `ev_6d220cd0ba9f3650229b101c5af509e437c76c94a109f9b14f37f4d5e8e49d1c`.
The middleware chunk `763.5faeb72e96d4b11b6951.js` has SHA-256
`eac70267215e9123b3beab219a1c468e988664e099428bd2ba52c4cd6a3d7fcd`.
Ranges below are UTF-16 offsets with an exclusive end.

| Original function | Module and range | Replayed behaviour |
| --- | --- | --- |
| Frame builder, reply correlation, command sender | 7755 `[808797,809091)`, `[810326,813369)`, `[813369,817899)` | The connect bridge receives a 91-byte query with a zero report-ID prefix. Later feature exchanges carry a 90-byte report body and supply report ID separately. |
| Active stage getter and setter | 7755 `[905881,906816)` | `80`/`00`, length 2. Requests and replies contain the slot and the one-based active ordinal. |
| Ordered stage getter and setter | 7755 `[912773,913761)` | `87`/`07`, length 9. The original task removes disabled rows, keeps their order and numbers the current row in the enabled list. |
| Generator setting getter and setter | 7755 `[909132,910526)` | `83`/`03`, length 80. Angle fields are little-endian Float32. Table lengths are big-endian unsigned words. |
| Generator table getter and setter | 7755 `[910526,911864)` | `84`/`04`, length 80. The slot, stage and direction identify the table. The offset and point count are big-endian. Each angle/current or speed/factor pair uses two little-endian Float32 values. |
| Generator table budget getter | 7755 `[911864,912391)` | `85`, length 6. Three unsigned words report the clockwise, counter-clockwise and velocity capacities. |
| Custom metadata getter and setter | 7755 `[914390,915774)` | `89`/`09`, length 80. The setter carries size 40, linked and active flags, numeric settings and quantised curve points. |
| Active stage task `Wo`, ordered stages task `xo`, custom task `Vo` | 96571 `[1867089,1867812)`, `[1867992,1868793)`, `[1868979,1872311)` | The active selection task reads its first slot and skips writes when the requested ordinal matches. The ordered stage task writes active ordinal and preset IDs. The custom task writes metadata, settings, clockwise chunks, counter-clockwise chunks and velocity factors in order. |

Two isolated Chromium runs recorded eight matching traces. The harness
supplied the connect bridge and simulated feature responses. The original
product factory, tasks, renderer-generated curve values, protocol object
and report sender ran before that bridge. No USB reports reached hardware.
The reordered preset case wrote slots 1 and 3. The fixture supplied
separate reported ordinals for the last order payload and the explicit
active-stage getter after a selection change. The independent and linked
curves produced distinct clockwise and counter-clockwise tables. Their
velocity table contained three pairs in both runs. Refusing the generator
settings stopped the task after the metadata write. Cancellation before the
worker started issued no writes. An acknowledgement with simulated storage
left unchanged still completed the original task. A separate read showed
the unchanged state.

The custom compiler first converts canvas coordinates using the projection
`O` `[1727539,1727707)`. The sampling and reduction helpers `[1727708,1728771)`
feed `N` `[1728772,1729400)`, which prepares the directional tables and index
angles. This task exercised the original compiler end to end. The Rust
codec takes those numeric fields as inputs. An independent Rust compiler
can use the recorded tables to check its numerical output before device
application is enabled.

The Rust codec re-encodes each report from the recorded arguments and
checks its bytes against the original request. It reads the fixture
responses with length, checksum, transaction and command correlation.
A successful write reply is an acknowledgement. Slot-correlated reads
provide the settings observation. The Rust codec has no hardware routing
entry point and exposes no live write control.

The Linux observation found only the original wired Naga Pro `1532:008f`.
The Naga V2 Pro's physical interface, firmware, receiver, Bluetooth,
curves-to-firmware effect and power-cycle persistence still need testing.
The first connected test should begin with Linux descriptors and read-only
wheel queries on the observed control endpoint.

[Wire replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-haptic-wire.json)
SHA-256 `f33d1be1511d46931734000850d7c1e29080460e969749ef6d922ab7348771b1`.
