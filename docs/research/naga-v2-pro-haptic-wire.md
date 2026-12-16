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

The Rust codec re-encodes each report from the recorded arguments and
checks its bytes against the original request. It reads the fixture
responses with length, checksum, transaction and command correlation.
A successful write reply is an acknowledgement. Slot-correlated reads
provide the settings observation. The Rust codec has no hardware routing
entry point and exposes no live write control.

## Independent Rust compiler

The pinned compiler projects canvas coordinates to integer percentages in
`O` `[1727539,1727707)`. For each direction it samples two quadratic arcs
at 50 subdivisions each and reduces the 101 samples by testing vertical
error against a threshold of 0.2. The sampling and reduction helpers are
in `[1727708,1728771)`. The original compiler `N` `[1728772,1729400)`
scales the retained points by the direction's tension and degrees per
step, uses the first retained maximum to set the index angle and emits
three fixed velocity factors. Production Rust keeps the intermediate
math in Float64 and rounds the output fields to Float32. Each direction
uses the coordinates, steps and tension supplied by the saved profile.
The linked flag goes in the metadata.

Two fresh offline Chromium 159.0.8154.58 contexts ran the recovered
projection and compiler with identical results. The 19 cases include the
independently authored and mirrored Synapse exports, output from 15
recorded renderer boundary gestures, and two deliberate edge inputs.
The edge inputs cover coincident projected X values, a flat curve,
half-step projection and zero tension. The differential test compares
projected control points, both index angles, every table value by its
Float32 bit pattern and each advertised point count. A second test
encodes the two exported curves into metadata, generator and table
reports and compares the complete write sequence with the earlier
bridge capture, including table identifiers, chunk offsets and checksums.
These observations came from software execution with zero physical USB
operations. The compiler rejects non-finite or out-of-canvas coordinates
and steps and tension outside the verified authoring ranges.

## Browsing mode and foreground applications

REA 6.7.0 recorded the original browser-mode functions in
`ev_edfe8b122f51a67c799759e840ca366be6f903e5888a9d72845099c4d3b6c2a6`.
The source is the same pinned product 167 middleware chunk identified above.

| Original function | Module and source range | Observed policy |
| --- | --- | --- |
| Foreground monitor `Zn` | 88928 `[1474213,1474740)` | Reads the active profile. It enqueues the lowercased foreground name only when that profile enables browsing mode. |
| Profile update `go` and foreground dispatch `ho` | 25947 `[1673059,1676258)`, `[1676258,1676610)` | Enabling saves the flag and waits for a foreground event. Disabling saves the flag and queues a clear with no foreground application. |
| Browser-mode worker `zo` | 96571 `[1872497,1873809)` | Removes literal spaces from saved Windows paths and compares their lowercased basenames with the event name. It reads the Windows wheel-line count, adjusts it for high-resolution scrolling if needed, reads the device flag, and writes only when the desired state differs. |
| Result parser `Pa` and browser-mode methods | 7755 `[795341,795433)`, `[913761,914052)`, `[914052,914390)` | Reads class `15` / command `88` and writes `15` / `08` with a one-byte payload. The setting is global. The read has no slot selector. Zero means off and any nonzero reply means on. |

Two isolated Chromium 159.0.8154.58 runs executed the foreground
subscription, task selection and wired command methods. They recorded
matching results for 15 scenarios. The harness supplied the profile
store, Windows setting calls and the Electron report bridge. It sent
zero physical USB requests.

On entry to a listed program, high-resolution scrolling requests one
line when the simulated Windows count differs. On exit it requests
three lines when the count is one and preserves other values. The
listed path `D:\Tools\Photo Viewer.exe` matched `PhotoViewer.EXE` and
the spaced foreground name took the exit path. A refused Windows
setting change prevented the device request. A later refused device
write left the preceding host change in place. A separate read detected
an acknowledged write that left fixture storage unchanged.

The Rust codec reproduces 20 captured browser-mode exchanges and the
separate verification query byte for byte. It exposes the decoded flag
and a distinct write acknowledgement. Linux sysfs reported vertical
`REL_WHEEL` and `REL_WHEEL_HI_RES` on interface 00 of the original
wired Naga Pro `1532:008f`. Naga V2 Pro event capabilities, Linux
foreground dispatch and live operation still need physical validation.

[Browser-mode replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-browser-mode.json)
SHA-256 `6f2dbfa041fa0334ae206e165d554ec62e952f9d907543d79d48da7c1454cc4a`.
The reference replay receipt has SHA-256
`a4a327a3a879c90d7bd246bf83f51950f65ef2e72b404b3a15256cbd2d7f0e29`.

The Linux observation found only the original wired Naga Pro `1532:008f`.
The Naga V2 Pro's physical interface, firmware, receiver, Bluetooth,
curves-to-firmware effect and power-cycle persistence still need testing.
The first connected test should begin with Linux descriptors and read-only
wheel queries on the observed control endpoint.

[Wire replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-haptic-wire.json)
SHA-256 `f33d1be1511d46931734000850d7c1e29080460e969749ef6d922ab7348771b1`.

[Compiler replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-haptic-curves.json)
SHA-256 `7f5954a73b4e21dfb67c2ebb31789fecbd9e5a9ed65e4de734ff48ba851cdbcf`.
The original compiler replay receipt has SHA-256
`533de5395612aa4908aea26671a4487f20df7b4742b1e113d17fab3a2d646a80`.
