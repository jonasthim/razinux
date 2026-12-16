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

## Mode selection and cycling order

The pinned tasks `Wo` and `xo` in module 96571, recorded in the wire
reference above, handle active selection and ordering. Two fresh offline
Chromium contexts ran eight matching selection and ordering scenarios.
Choosing Fine detents used class `15` / command `00`, slot 1 and
ordinal 3. Reordering the enabled presets used `15` / `07` with
the new order and the **one-based position** of the selected preset.
The original worker rejected refused writes and skipped writing when
the requested preset was already selected. The cancellation scenario
issued no reports during the cancelled worker.

The independent reads showed two different ordinals after selecting
Fine detents. The order reply retained ordinal 2 and the active-stage
getter returned ordinal 3. Simulated no-change acknowledgements left the
old active selection or rotation in place even though Synapse completed
the task. The harness supplied synthetic device responses and made zero
physical USB requests.

Razinux takes the enabled presets from the saved profile in their saved
order. It re-reads the order and the active-stage getter for the observed
slot before writing. A changed rotation rejects an edit even when the
active preset still matches. When only the selection changes it sends
one active-stage setter. When the order changes it sends one order setter
with the desired active ordinal. Applying the same rotation and selection
issues no setter. After an attempted write, Razinux requires both readbacks
to match and reports a refusal, missing reply or unchanged result separately
from success. It issues no automatic restore or repeat on those paths.

These are validation rules around the captured setters. The tests reuse
the captured command bodies with their own transaction counter and
Linux-style zero report-ID replies. The caller still needs a verified
device generation and exclusive transport before routing this transaction
to a physical endpoint.

[Mode apply replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-wheel-mode-apply.json)
SHA-256 `936536c098331e5f193c095f3cfc1de782e26c405a901432df5c0c1425e20f6d`.
The original middleware replay receipt has SHA-256
`72cad6fb2743a3880d981a1e55f393ea02ef9eac0134ba2f575662ad7d3aeaaf`.

## Applying a custom curve

The custom stage worker `Vo` in module 96571 at `[1868979,1872311)`
writes metadata and generator settings before uploading clockwise,
counter-clockwise and velocity tables. The last table uses one chunk.
The methods and worker are covered by the pinned REA wire evidence above.

Two offline Chromium contexts exercised nine matching scenarios with the
original worker. The harness seeded previously recorded custom reports
or an empty metadata record, then exposed fresh getters after the worker
finished. The worker completed on an acknowledgement that left the old
curve intact, and also completed when a later counter-clockwise chunk
remained stale. A generator refusal stopped the upload after metadata had
changed. A synthetic 47-point clockwise capacity refused the last
clockwise chunk after earlier reports had already succeeded. Changing
one Float32 bit in a returned chunk preserved the apparent completion
of the original worker. Zero physical USB operations were performed.

The Rust transaction compiles the saved canvas points into custom stage 6.
It observes the slot with the device's reported table capacities, metadata,
generator settings and all populated table chunks. A zero metadata size
is an observation of an empty custom record. Existing records are read
through their reported lengths, checked against their table capacities.
Before sending any setters, the transaction repeats the baseline read,
checks the requested counts against the current capacities and skips
an upload when the complete curve already matches.

The transaction sends the original metadata, settings and chunk order.
It verifies the full record with fresh reads including bitwise Float32
comparison for each generator angle and table value. A write failure
identifies the attempted metadata, settings or table chunk. A readback
mismatch identifies the first differing part. The caller must pin the
device generation and provide exclusive transport. Changing the active
preset uses the separate mode-selection transaction. Linux control
endpoint and physical wheel behaviour still need verification.

[Custom curve apply replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-custom-wheel-apply.json)
SHA-256 `9ed4d304e9eb134e4111144e059197b9e15435f88679fe136b93029480ad7fd9`.
The original middleware replay receipt has SHA-256
`fd9d30a0c01dd80e3e7bce854164bdd37ef2723897a5f3d31310c21364278ddb`.

## Scroll acceleration

REA 6.7.0 recorded the original acceleration worker and command methods in
`ev_a84c8cab4acae340d22c0e068582bc653b1317a2fc3a03ff36d9b48af3c385ea`.
The worker `io` in module 96571 `[1840101,1840987)` uses `oo`
`[1839962,1840101)` to resolve the destination slots. The profile accessor
`O` in module 14957 `[2257400,2257530)` reads the first associated onboard
slot. The worker always includes slot 1 and adds the associated slot when
it is positive and distinct. The `setScrollVirtualAccelerationState`
method `[877741,878193)` sends class `02` / command `16` with two bytes,
the slot and state. The getter `[877408,877741)` sends `02` / `96`. The
result parser `Wn` `[776210,776264)` returns both the slot and the raw
state byte.

Two isolated Chromium runs recorded ten matching cases using the original
product factory, worker and framed command methods. Enabling or disabling
acceleration writes slot 1 before the distinct onboard slot. Saved
associations of 0 and 1 both yielded a single slot-1 write. Cancellation
before the worker started issued no writes. A second-slot refusal left
the first slot changed. A second-slot acknowledgement with unchanged
storage still completed the original worker. Separate getters exposed
that mismatch. The getters also accepted a supplied wrong-slot echo and
noncanonical state byte as raw data. All replies were supplied by the
inert bridge harness. No physical USB operations occurred.

The Rust transaction requires a caller-pinned profile context and device
generation. It reads the default and associated slots before writing,
checks that the baseline still matches and writes only the values that
need changing. It validates the echoed slot and the 0/1 state. After any
acknowledged setters it reads all admitted slots again. Partial writes
and differing readback remain visible to the caller. A retry begins
with a fresh observation. The Linux endpoint, physical setting and
resulting scroll acceleration still require validation.

[Acceleration replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-wheel-acceleration.json)
SHA-256 `b56b6514eb3e0de2187a8d9f41a906b61ae421c01f8208e4fb8f78a59b513d56`.
The original middleware replay receipt has SHA-256
`2bb3f7148a4b8124bf95b0936d8cf97f927b539baa2ccca0ff7038c21fcf42b5`.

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

### Applying the global browsing flag

An expanded replay ran 21 scenarios through the same pinned foreground
monitor, settings dispatcher and wired worker. The original software matched
lowercased executable names, including a non-ASCII name. It ignored the
saved display label, preserved a forward-slash path as a whole value and
cleared the flag for a missing list. Saving the enabled preference produced
no report until a focus event. Saving the disabled preference still queued
a check when the flag was already off. The replay read the flag independently
after each setter. Four fresh offline Chromium runs produced the same
result and issued zero physical USB operations.

Razinux derives a target from the imported profile and an executable name,
or from an explicit preference save. It keeps Windows name matching at
that boundary. Observed Linux identities are window classes or app IDs and
need a Linux association before they can select an imported executable.
See [Linux foreground observations](linux-foreground.md#foreground-state-and-the-class-stored-in-a-rule).

The global flag transaction re-reads the baseline, skips a redundant write
and verifies any acknowledged change with a fresh query. A changed baseline,
refused write, failed readback or acknowledged-but-unchanged flag has a
separate result. A caller must pin the device generation, profile and
foreground context. Applying Linux scroll settings and dispatching live
foreground changes still require platform validation.

[Foreground policy replay](../../crates/razinux/tests/fixtures/naga-v2-browser-policy.json)
SHA-256 `3ad53a5e30d9545a7c1503670c27e61e1fbd64fe157f0f3f9ce5883f0533bd28`.
[Global flag transaction replay](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-browser-apply.json)
SHA-256 `c39ead8830c967ef2ece809c1184e1d3ab3d4716a65423ac33034cf1adba9548`.
The original middleware replay receipt has SHA-256
`6b79465765b7f164c3c33fa34f7e543ba058c32b7d06d908676bc92560c29a77`.

## Receiver routing and the App Engine bridge

The pinned product registers dual-link support. Two fresh offline Chromium
runs exercised the actual Synapse constructor selection, Windows HID
candidate selection and wheel methods. All five successful fixture routes
sent the same 33 report bodies, including the transaction wrap after 30.
They decoded the same supplied responses. The harness supplied Windows HID
enumeration and synthetic replies. It performed zero physical USB operations.

| Fixture path | Attempted control collection and open PID | Send PID | Receive PID | Result |
| --- | --- | --- | --- | --- |
| Cable | 00 · `00a7` | `00a7` | `00a7` | `rzDevice25` |
| Ordinary receiver | 00 · `00a8` | `00a8` | `00a8` | `rzDevice25DualLinkMouse` |
| Paired master, numeric fixture interface | 02 · `00b7` | `00b7` | `00a8` | `rzDevice25DualLinkMouse` |
| Paired master, interface map fixture | 03 · `00b7` | `00b7` | `00a8` | `rzDevice25DualLinkMouse` |
| Receiver with only a different numbered collection | 00 · no match | — | — | No collection opened |
| Receiver with a Windows unnumbered collection | 00 · `00a8` (listed interface −1) | `00a8` | `00a8` | Windows selector used its unnumbered fallback |

The master PID, paired topology and interface numbers in the two paired
rows were fixture inputs. The original constructor forwarded them. The
open used the backing PID, while the paired patch set the logical device
PID back to `00a8`. The send wrapper used the backing PID and omitted
the report-ID argument. The inherited receive wrapper carried the
logical PID and report ID zero.

REA 6.7.0 recorded the renderer projection in
`ev_158f8c6702e74e96dd4291ec85bdc87470ad9eca5d6c326aadf3059c5f12ef41`.
Ranges in the same pinned middleware chunk are UTF-16 offsets with an
exclusive end.

| Original operation | Module and range |
| --- | --- |
| Constructor registry and connect dispatch | 96204 `[2263424,2265650)`, `[2267301,2271090)` |
| Paired identity patch | 34340 `[1259086,1259578)` |
| Receiver connect and send | 48320 `[975399,976634)`, `[976634,979809)` |
| HID candidate selection | 75548 `[1009661,1012310)` |
| Inherited receive | 7755 `[810326,813369)` |

The isolated App Engine 4.0.896 bridge replay executed the original
send and receive cases with inert native HID handles. The verified ASAR
has SHA-256 `e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec`.
Its packed member `electron/UsbRzDeviceAction.js` matched both the ASAR
integrity hash and the extracted source, SHA-256
`8b12335811b55ca3642085e96d80d296db73548c6635177d39fef1d350695707`.
REA evidence
`ev_2e5662ac15fd5abd20e07c9209666e8e9c66aa7485ab6f67f17df7fb36ac652c`
covers the send and receive cases `[10659,14442)` and the key and map
lookups `[32367,33442)`.

For the ordinary receiver, both actions resolved the same exact fixture
handle and App Engine passed report ID zero to the native boundary. In
the paired fixture, the outgoing request selected the master and the
incoming request first tried the logical mouse's keyed handle. With
only the master in the map, the receive fell back to the master. With
the logical mouse in the map, it used that mouse's handle. With neither
an exact logical match nor a supplied USB instance ID, the fallback
selected the first entry in the container, including an unrelated
fixture handle. In these paired trials App Engine supplied the fixture
interface number as the native report ID. The bridge stripped the
native reply's first byte before returning the report body.

The Rust test matches all 33 ordinary-receiver frames, including the
custom tables, the browser flag readback and transaction wrap. Linux
device selection and nonzero report IDs for paired hardware still need
independent validation. The Windows container fallback identifies a
candidate in the simulated map and provides no Linux identity evidence.

[Receiver replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-v2-pro-receiver-wheel.json)
SHA-256 `15b19c719db79668fddf322d8d9606bff450ae45a719a929d302e19a313333db`.
The original renderer replay receipt has SHA-256
`a765c9c1b3b88442c27fe35b4fad7eddf02efb9467da84b52d0686c9ca5d2215`.
The App Engine bridge receipt has SHA-256
`db4c2ed50b05e4c3660f0646d6373dbddefdf93b7089ee83f33d94834fb230fa`.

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
