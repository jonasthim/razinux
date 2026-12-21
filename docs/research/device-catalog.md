# Reference device catalog

The official `https://apps.razer.com/synapse/dashboard/AvailableDevices.json` was acquired on 2026-12-08, SHA-256 `5b905dc2f3de21d56ad9bdebb7a6c8fd98ecd17c198ab5e7bb71f5ae5e920fe4`. It declares 336 distinct product IDs. Middleware manifests were requested only for those IDs using the route recovered from the background-manager source.

335 manifests were acquired (2,476,280 bytes in total). Product 680's middleware manifest returned HTTP 404. Its row remains unknown. Every successful acquisition retains URL, SHA-256, byte count and build/version; raw manifests remain private analysis inputs.

The 2026-12-13 refresh reproduced the index and each of the 335 available
manifests byte for byte. Product 680 still returned HTTP 404. The private
comparison receipt has SHA-256
`5e7762e49c313b1f1ccf6fb463b340dc93216cd1c8f34188b601b479d6e83c92`.
[Razer device index](https://apps.razer.com/synapse/dashboard/AvailableDevices.json)

[The catalog table](device-catalog.csv) contains all 336 entries. Names and icon-family labels are declared metadata, not tested capabilities. Product IDs are application catalog identifiers; receiver/BLE mappings are included only when declared. Do not infer physical USB identity for every entry from a catalog ID alone.

Observed icon families include mice, keyboards, keypads, systems, audio, speakers, earbuds, microphones, cameras, controllers, lighting/IoT, docks/accessories, monitors, cases, eGPUs and cooling/chair integrations. The icon labels are kept verbatim rather than silently dropping less common families.

Physical Linux readbacks cover the measured Naga Pro and Viper Mini features
described in the [compatibility ledger](../parity.md). An entry in this catalog
records its presence in Synapse. The ledger records which features Razinux
implements and verifies.

The native **Devices** page uses this pinned table even when the resident
is offline. Repeated display names within the same device type share a row.
Entries without a name show their catalogue ID, including product 680. The
page marks verified Naga Pro and Viper Mini readouts as **Partial**. Other
entries show **Recognised only** for catalogued model metadata. The
catalogue supplies no USB command routing or device-control authority.

## Shared middleware and model-specific boundaries

The 335 pinned manifests declare four middleware dependencies. A manifest can
declare more than one, and dependency versions differ within each group.

| Manifest dependency | Catalog entries that declare it |
| --- | ---: |
| `rz-middleware` | 156 |
| `rz-middleware-kb-blade` | 114 |
| `rz-middleware-audio` | 65 |
| `rz-middleware-injector` | 29 |

The dependency index checks the original SHA-256 per entry and keeps the
dependency name and revision. Its private receipt SHA-256 is
`84931adb3e3b64a3069d5b80106e85b862fec77a88fce574d1ec18f54aca9c1a`.
The vendor still served the same manifest bytes for the three references
below when checked on 2026-12-11. The dependency counts guide the order of
source comparisons. Protocol, HID interface and feature coverage each require
their own device evidence.

The [mouse control interface study](mouse-family-routing.md) records factory
configuration and driver bindings for Basilisk V3, Naga V2 Pro, Cobra Pro
and DeathAdder V3 Pro. Basilisk V3 declares interface 03. The other three
declare interface 00. Cobra Pro and DeathAdder V3 Pro share a middleware
revision and declare different on-board settings.

The [Viper V3 Pro saved performance replay](viper-v3-pro-performance.md)
covers product 192 DPI and the separate ordinary and in-game polling values.
The [saved button replay](viper-v3-pro-performance.md#saved-button-assignments)
covers eight inputs on both layers of the same product profile.

The [HyperSpeed and Orochi configuration study](hyperspeed-mouse-configurations.md) checks Naga V2 HyperSpeed, DeathAdder V3 HyperSpeed and both Orochi V2 catalogue variants. It records the distinct product factories, renderer options and Windows driver bindings.

### BlackWidow V4 and Huntsman V3 Pro

Both keyboard manifests declare `rz-middleware-kb-blade`, at different
revisions. The driver packages contain HID and keyboard-class INF files. Both
HID INF files declare interface 03 for their respective product. Their
keyboard-class bindings differ. BlackWidow V4 `1532:0287` declares interface
01, collection 01. Huntsman V3 Pro `1532:02a6` declares interface 00. These
are recovered Windows declarations. Linux descriptors, model capabilities
and successful commands still need independent observation.
[BlackWidow V4 manifest](https://apps.razer.com/synapse/products/647/mw/manifest.json) · [Huntsman V3 Pro manifest](https://apps.razer.com/synapse/products/678/mw/manifest.json)

REA 6.7.0 and Ghidra 12.1.4 decompiled the extracted x64 driver entry
paths and recovered calls to WDF's `WdfVersionBind` in both initialisers.
The device command handlers still require separate comparison.

| Driver | Published package | Extracted SYS SHA-256 | Initialiser and REA evidence |
| --- | --- | --- | --- |
| `RzDev_0287.sys` | 23.0.0.0 | `215722d6659847f4a060b4b64c920e37a196b9ccfe26ca7016ad60e874dc5e28` | `0x140007afc` · `ev_53bc088a93b035575be0d1f5acbf8afdb519c29eab088b0a9b4297455683bc3a` |
| `RzDev_02a6.sys` | 25.0.1.0 | `60034e6250365a9e572b3607601ac2f9424339df67ba35d157e4d2c50f856381` | `0x140008e6c` · `ev_847b1ce54fb40693094ee1b6a5bf8b8b11225f94a4578b31865aabdb1ff88b14` |

REA also resolved the device-add paths in these exact driver files.
Both register a device-add callback and create a KMDF filter device.
Their device contexts select separate startup routines through the first
slot of each device method table.

| Model | Device-add callback and filter creation | Device-context startup |
| --- | --- | --- |
| BlackWidow V4 | `0x14000d000` → `0x14000523c` · `ev_c9ffdcf617e52ce793430fcb59e41188e1349ab6257f00b02427424257c5dfc2` | `0x1400027b0` · `ev_efeb80263f7df7ac1ec6044685b552c5a7c4578cd19890c00df66ece5c5e03af` |
| Huntsman V3 Pro | `0x14000f000` → `0x1400058cc` · `ev_041001b1737788d3e9c0fd0ccdc21ad5eae9161ca1f3c64d7136eee63d763bf5` | `0x140002910` · `ev_451d6e67d309ab5c713d366133455393ff99a43ea7014f458baa10841a7620e4` |

Both startup routines inspect virtual keyboard and mouse configuration keys.
The Huntsman routine also checks `AnalogKeyDevice` and registers an internal
device control callback at `0x140004960`. The callback retrieves the device
context from the queue's device and delegates to a context method.
This identifies a Windows driver boundary for subsequent capture. The
Linux interface, actuation values, profile semantics and delivered input
still need runtime measurement. The scoped REA/Ghidra run used the pinned
WDF table and queue layout. Its private manifest SHA-256 is
`67ce3c9480b293b921b27d7d6eb220ddca81035f502423d5f21493fe241ab670`.
[WDF function table](https://github.com/microsoft/Windows-Driver-Frameworks/blob/b6191d9543441329154da32f7ab9bdd97228dd3c/src/publicinc/wdf/kmdf/1.15/wdffuncenum.h) ·
[WDF queue layout](https://github.com/microsoft/Windows-Driver-Frameworks/blob/b6191d9543441329154da32f7ab9bdd97228dd3c/src/publicinc/wdf/kmdf/1.15/wdfio.h)

The pinned protocol 2.5 middleware contains matching region discovery and
brightness read paths in the two products. REA examined those source ranges
in `ev_a3d09432f730db63f7f2c24cebe9a1b1399e6f6e601541da9e7dcb5b36fc51e0`.
Ranges are UTF-16 offsets with an exclusive end.

| Product and build | Protocol chunk SHA-256 | Region discovery, brightness getter and wrapper |
| --- | --- | --- |
| 647 · 2609301522 | `beac5bf0186d621f0a704a3d9f1162a33a56716ce1e07bddef899afe3b3f4e3e` | [82280,82676), [84749,85031), [206066,206333) |
| 678 · 2610210956 | `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440` | [79210,79604), [81776,82079), [207207,207472) |

The two pinned implementations ran in an offline Chromium renderer with a
fixture command endpoint. Both sent the same commands and decoded the same
results for an explicit region, the first reported region, an empty region
list and a refused region query. Region discovery uses class `0x0f`, command
`0x80`. Brightness uses class `0x0f`, command `0x84`, with profile and region
in the payload. This is a candidate for reusing the Rust lighting transport.
A live Synapse load check, Linux interface observation and physical readback
are still required. Replay SHA-256
`719a8ebb2459d4dcdfa50ae5907eebdfcb275d0911a5f6bdee8aea3c2a44ce4c`.

#### Huntsman V3 Pro Windows input reports

REA 6.7.0 and Ghidra 12.1.4 resolved the internal queue callback in the
same Huntsman driver package 25.0.1.0, whose SYS digest is recorded above.
The device context constructor installs its method table at
`0x14000b450`. The queue callback calls slot `+0x10`. REA mapped that
slot to file offset `0x9a60`, and the eight bytes at that offset resolve
to `0x140003600`.

| Boundary | Address | REA evidence |
| --- | --- | --- |
| Context constructor | `0x140004cf4` | `ev_502cd9b8726f49ae52e05fc08676424f735d6f6ab592298777a0e76a1b4b5fb2` |
| Queue callback | `0x140004960` | `ev_bd0f9aec3ccefdf1344884354de8d45cb10d15941ad9175634dd7bd531761ac4` |
| Queue callback's method table entry | `0x14000b460` | `ev_c975a86b2b2acc900b3f9f8084ebe3dc4e62450d3cfc2d4df0d9b3da58e228fa` |
| Internal request handler | `0x140003600` | `ev_9a0ed30913cd3fbd90eaafebad4cb3b88702b45165d6fe048ee67fa2277a4990` |
| USB transfer completion | `0x140003cd0` | `ev_0cc1dbffc7acdb5364b94497ede9a7b2d97131a689bacc083f783df916c4231d` |
| Report dispatch | `0x140003ee0` | `ev_ce93fcde6b176b8bb2d395eac70f3a6e76c0f80973293b0093a969325f532eb7` |

The internal handler registers a completion routine for USB request block
function `0x0009`, the bulk or interrupt transfer function. Completion
passes a successful transfer's buffer and length to method table slot
`+0x40`, which the driver file resolves to the report dispatcher.
[Microsoft USB transfer structure](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/usb/ns-usb-_urb_bulk_or_interrupt_transfer)

The dispatcher accepts buffers of 1–64 bytes. In its selector dispatch,
the paths beginning with `06`, `07` and `0b` share a context flag.
The first compares bytes by position. The second compares indexed
one-byte values. The third compares indexed values with two payload
bytes per entry. Changes reach the same callback slot. The indexed
paths also clear remembered entries removed from a subsequent report.
These are static properties of the Windows filter.

The first capture needs the installed driver and loaded module identity,
the actual USB endpoint and descriptor, and a trace pairing key travel
and release with the transfer buffers and delivered events. The buffer
formats, value units, firmware scope, actuation setters and Linux event
mapping have yet to be verified on a connected keyboard. No Rust parser
or keyboard control is enabled from this analysis. The private pointer
and artifact receipt in `huntsman-analog-queue-mzN2SG` has SHA-256
`8b2e41984e9427aa8efaf4d45042a85ab4f185e6d91ff4011a8c2dd7c6257b53`.

#### Huntsman V3 Pro actuation and Rapid Trigger commands

The pinned product 678 middleware is version 1.0.0, build 2610210956,
commit `a8f23747f722442bee6781851e03c090b58afd89`. Its manifest SHA-256 is
`24d2f94e9668daa771fbb11ee0dce1563425e40689d75cef3d71bd1b5702076a`.
REA 6.7.0 indexed the projected source in
`ev_75971254ab0745a2e090fa911d567f1cf7afcb54c183e6d096cd81746337419f`.
The static analysis is partial because some minified call and property
targets remain unresolved. The original UTF-16 ranges use exclusive ends.

| Retained chunk | SHA-256 | Recovered boundary |
| --- | --- | --- |
| Product main | `894ffd603f853376ca37adfed67f996684990fe5135002a6d84de3d7a213b26f` | [144641,145662) selects two-byte actuation and provides raw default parameters. |
| Shared keyboard chunk 6737 | `7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451` | [1917622,1919220) delegates profile edits to the on-board engine when the runtime reports no mapping conflict. |
| Protocol 2.5 chunk 1694 | `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440` | [184839,186111) encodes actuation, [186111,187360) encodes Rapid Trigger, and [71120,71795) decodes both replies. |
| Command table chunk 3159 | `d39a0c52bc9402a36f495e3e0a2fa7fb454b1ab87cdc77b9e692fdde2de62dac` | [4846,5047) names the four command descriptors. |

The vendor served byte-identical copies of the manifest and all four
chunks on 2026-12-12 UTC. This checks availability and file identity.
The installed Synapse process still needs its own module observation.
[Product 678 manifest](https://apps.razer.com/synapse/products/678/mw/manifest.json)

| Operation | GET | SET | SET row after the two context bytes |
| --- | --- | --- | --- |
| Actuation | `02:99` | `02:19` | Key selector followed by two big-endian thresholds, high then low |
| Rapid Trigger | `02:9a` | `02:1a` | Key selector, enabled byte, then big-endian up and down sensitivities |

The device methods accept up to 15 actuation rows or 13 Rapid Trigger
rows per request. GET rows supply the selector and zero-filled remaining
fields. Chromium 159.0.8154.58 loaded the pinned protocol through the
product path with a local USB fixture. Each of two runs recorded ten
paired feature reports through the claimed interface 03. Both replayed
the initial read, edit, independent read and restore for one fixture key.
When the simulated device kept its old state, both SET replies echoed
the requested change while the following GETs still returned the old
values. An over-limit read for either operation produced no report.

The independent verifier checked the original source ranges, request
context and fields, transaction correlation, checksums and separate
readback. Its SHA-256 is
`df171a899742b61bf9b973559682c296e2bbe4c81ca377813f1336320d987eba`
in private evidence `huntsman-actuation-VgHtWY`. The transferred bytes and
decoded values describe the offline device methods and authored replies.
The installed Synapse UI, physical profile and actuation units, accepted
ranges, persistence and Linux readback still need measurement.

#### Huntsman V3 Pro actuation editor values

The product 678 frontend entrypoint is `main.3b17f2db.js`, SHA-256
`67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0`.
Its bootstrap reports version 1.0.0, build 2610220325 and commit
`bb33a5361893abb917870d5128d18e9e62baf337`. REA 6.7.0 recorded the selected
code projection in
`ev_172e9d8350028c1d8e463f13383da1d892a77dc4ed6574beacfad59a841fa609`.
[Frontend manifest](https://apps.razer.com/synapse/products/678/ui/asset-manifest.json)

| Original UTF-16 range, exclusive end | Recovered behaviour |
| --- | --- |
| [4974633,4974709) | Product config declares raw minimum 1638, maximum 65535, unit 1638, default 19656 and minimum release threshold 256. |
| [687991,688794) | The converter rounds raw values to the nearest slider step and displays each step as 0.1 mm. It multiplies a chosen step by the product unit to get the raw value. |
| [5227969,5228301) | Editor initialisation chooses the product config and initializes both thresholds to the raw default. |
| [5882127,5883021) | Changing the actuation point keeps a lower custom release threshold or caps a higher one at the new actuation point. With custom release disabled it uses equal thresholds. During adjustment mode it requests a prompt and leaves the mapping alone. |

Two isolated Chromium 159.0.8154.58 runs executed the projected converter
and action with fixture editor state and dispatch callbacks. They produced
byte-identical observations. Raw 65520 and 65535 both displayed 4.0 mm.
Selecting that step produced raw 65520. An ordinary newly created per-key
default used raw thresholds 19656 and 18018, while initial editor state used
19656 for both. The projected edit passed raw 32760 and 8190 when the
custom release threshold was lower. It passed 8190 for both when lowering
the actuation point below the existing release threshold.

The private replay SHA-256 is
`8755210c1e89b6698f8daed54f843618b5f2af1dcc9830b3b27f6710fa73c65f`.

#### Huntsman V3 Pro actuation on-board routing

The product 678 middleware bootstrap selects
`obmEngineKeyboard.a4a4a8700046736d0f2c.js` for this registration. The chunk's
SHA-256 is `f4003c3faefea376970ebd82bfa5196b264dd2c6a88f098dcf60ec8a0fa37446`.
REA 6.7.0 recorded the selected projection under
`ev_45585f1b668079b497cbe5c1eb6bbea540db20b0ecb0cb5e06b67d69c5294df5`.
[On-board engine chunk](https://apps.razer.com/synapse/products/678/mw/obmEngineKeyboard.a4a4a8700046736d0f2c.js)

| Original artifact and UTF-16 range, exclusive end | Recovered behaviour |
| --- | --- |
| Chunk 6737 [1602001,1602576) and [1604320,1604891) | The collector accepts a normal-layer analog input with a firmware key mapping. For an explicit edit it maps `actuationPoint[0]` to `thresholdL` and `actuationPoint[1]` to `thresholdH`. |
| Chunk 6737 [1917622,1918388) | The task passes the slot and collected rows to the on-board engine. It skips the write when a mapping conflict is present. |
| On-board engine chunk [116215,117445) and [114792,114987) | The engine splits rows into batches, calls the device method with context byte 0 and the slot, and updates its cached assignments after an acknowledged batch. |

Two isolated Chromium replays passed the recorded editor values through the
pinned collector, task, on-board setter and device method. Fixture state
selected slot 2 and firmware selector 30. The SET payload began `00 02 1e`
and carried release 8190 (`1f fe`) before actuation 32760 (`7f f8`). A
simulated mapping conflict suppressed the write. A subsequent GET returned
the edited thresholds when the fixture accepted the edit. The cache also
recorded 32760 and 8190 when the fixture acknowledged the command but a
separate GET returned the original values. Both variants finished with
actuation 19656 and release 18018 in the final GET.

The earlier direct device-method replay supplied context byte 1 and fixture
threshold order. The on-board replay starts from a supplied mapping row
at the collector. Its private receipt SHA-256 is
`2ded5cdc250d082f9ea9c3ffdb69fdb4ee9b900d78661cf777b35883a7954586`.
The installed Synapse component, physical distance calibration, persisted
thresholds and Linux readback still need independent measurement.

#### Huntsman V3 Pro actuation in exported profiles

REA 6.7.0 recorded the frontend mapping, keyboard persistence and export
projection in
`ev_211fb78f83bcb76162e470cad6bdb9d21759447b50cee7a9445ed21608fc7454`.
The frontend and middleware hashes are pinned above. The checksum helper
comes from middleware chunk `432.9dd0afaa68cca8eab55d.js`, SHA-256
`d8d75b059035d566a876a7a374b9aa3bfe2fdcc280c7008ab2eff4ccc6d6404b`.

| Original artifact and UTF-16 range, exclusive end | Recovered behaviour |
| --- | --- |
| Frontend main [733752,736427) | Compiles the editor's actuation pair into Normal and Hypershift mapping rows for a new non-default key setting. |
| Chunk 6737 [1589409,1599922), specifically [1595304,1595503) | For this keyboard path, `QA` recomputes an analog row's release value as `max(actuation − unit, minimum)` before persisting the mappings. |
| Middleware main [151219,151600), chunk 6737 [1654810,1656414) and chunk 432 [36590,38489) | The stock profile contains a separate top-level actuation pair. The export task clones the saved profile, drops its generated `appEngine` field and hashes the payload. |

Two isolated Chromium runs fed the same edited key through the frontend
mapper, keyboard persistence task and writer. The mapper emitted raw
actuation 32760 and release 8190 in both layers. The saved per-key entries
contained 32760 and 31122. The top-level `actuationPoint` stayed 1.2/1.2.
The package inspector decoded the resulting `.synapse4`, verified its
sorted JSON checksum and preserved both representations. Replacing the
stored release value with 8190 without recomputing the hash caused the
inspector to reject the record.

Two follow-up replays supplied the saved Normal row to the pinned on-board
collector and setter. The SET payload carried release 31122 (`79 92`)
before actuation 32760 (`7f f8`). A simulated device that applied the
change returned those values. The other returned the original thresholds
after acknowledging the same SET. The private end-to-end software receipt
SHA-256 is `390ec547009a0fc1a275df2089763f893c725ee1d90711f61a9f02cf592d5683`.

The replays use fixture storage, dispatch handlers, keyboard mapping and
USB replies. A live Synapse export, firmware persistence and physical key
travel remain open. See [Razinux profile inspection](synapse4-profile-files.md).

#### Huntsman V3 Pro analog readback in the Rust lab

REA 6.7.0 recorded the on-board engine's read loop in
`ev_3050ddd1d4e955c31a15281d5ca5c236120d404997ee61c06636ecdb8729d290`.
The engine chunk pinned above selects context 0 and batches Rapid Trigger
in groups of 13 and actuation in groups of 15 at UTF-16 offsets
[90921,91847). The pinned protocol device class ran both maximum-size
getters in Chromium, using a local HID transfer fixture. Actuation used
77 payload bytes and Rapid Trigger used all 80. The captured request and
reply pairs appear in the
[Rust replay fixture](../../crates/razinux-protocol/tests/fixtures/huntsman-analog-read-replay.hex),
SHA-256 `7fb61b1bb5ca8021e4f6584a4b5544e68297b5936507ecf17b3bf5d72a2f78c2`.
The fixture replies are authored. The pinned encoder generated the requests.

The Rust `huntsman-actuation-lab` feature encodes those on-board getters
and reports raw actuation and release thresholds or the Rapid Trigger enable
byte and separate up/down values. Rust requires a correlated successful
reply, the requested context and slot, and an exact list of returned
selectors. It rejects empty, oversized and duplicate-selector requests.
Those checks are Razinux validation policy. The tests exercise both maximum
batch traces and malformed replies without opening any USB node.

```sh
cargo test -p razinux-protocol --features huntsman-actuation-lab --test huntsman_analog_reads
```

The lab slot reader now collects both settings for a caller-supplied
selector list. An isolated Chromium replay of the recovered on-board loop
used sixteen selectors and emitted Rapid Trigger batches of 13 and 3,
followed by actuation batches of 15 and 1. Two runs produced the same
wire trace. The private replay SHA-256 is
`0edbab2dedfda7bbe4c8ca5bc03b647f47b75544b09dc24a601c8dc24232090a`.

The Rust slot regression combines those four analog exchanges with the
separate Huntsman slot 3 metadata replay. It verifies all sixteen pairs
of rows. Rust reads the full slot metadata before and after the analog
batches. A changed record or malformed batch discards the snapshot.
The recorded values reflect one sequential read under matching slot metadata.
[Analog slot replay frames](../../crates/razinux-protocol/tests/fixtures/huntsman-analog-slot-replay.hex)

The resident slot lab can request both settings for the complete keyboard
layout. REA 6.7.0 recorded the original `_loadAnalogActuationFromDevice`
function at [90638,91921) in the engine chunk pinned above, under
`ev_ba132ff62a6a641329a278b1d672087440db2a9ba0b50c46771915a4916c2a30`.
The function takes every selector from the active `buttonIdList`. In an
isolated Chromium run that exact function called the pinned product 678
middleware for all 96 US selectors and 103 Nordic selectors. Each edition
emitted eight Rapid Trigger and seven actuation requests for slot 3.
The selector lists came from the corresponding edition observations and
USB replies were authored. Private receipt SHA-256 values are
`7d672478ad287a5e5326678ce6f5e0f18651e9df3fdee9b39e97c3ad9632f243` (US)
and `2724989880436e8e739d687c18fe0eea217d8a00f29336f4d824eeb2edf1168b`
(Nordic).

The Rust worker uses the reported Huntsman layout and checks the USB parent
at each exchange. It reads the full edition report on both sides of the
slot observation. The resident and client require the complete ordered
layout before returning raw per-key values. The first actuation wire word
is the release threshold (`thresholdH` in the vendor getter). The second
is the actuation threshold (`thresholdL`).

Independent Linux verification used a QEMU `dummy_hcd.0` device with the
recorded lab descriptor and simulated replies. The resident and worker
returned 96 US rows and 103 Nordic rows. Each sent 25 exchanges, including
15 getter pairs that matched the reference commands and payloads. A third
run changed the final firmware ID from 42 to 43 and discarded the entire
observation. All three sent zero device write commands. The private
acceptance SHA-256 is
`787126b30c8a7042dd382a4a2e314b5dc778b03fa4348669791c0ce13baa2238`.
Lab admission still requires the isolated USB connection. Physical Huntsman
admission and readback remain open.

#### Huntsman V3 Pro actuation edit in the Rust lab

Two isolated runs of the pinned collector, setter and read loop exercised
one slot 3 actuation edit at fixture selector 16. The setter sent the raw
release 31122 followed by actuation 32760. A complete read of sixteen keys
returned those values when the fixture accepted the edit. In the stale
variant the setter returned the same acknowledgement and the complete read
returned the baseline values. Both variants finished at release 1552 and
actuation 3088. The private replay SHA-256 is
`2dcddfbcc4e8a80c93c89aa1367238af4e3fcd732c270beb246a66287563b02b`.

The feature-gated Rust transaction re-reads both setting lists and the slot
metadata before sending the edit. It sends one SET and compares its reply
with the request. A separate complete read must show the requested pair,
the other actuation rows, the Rapid Trigger settings and the metadata.
An acknowledgement followed by stale or changed values leaves application
unconfirmed. Reverting the edit uses a separately staged transaction.
The replay covers the edit and restore, refusal of a stale draft before
sending SET, and rejection of an acknowledgement for another slot.
[Actuation edit replay frames](../../crates/razinux-protocol/tests/fixtures/huntsman-analog-edit-replay.hex)

The resident and worker lab also support a single explicit actuation edit
on a complete reported Huntsman layout. The observation token covers the
active USB parent, slot metadata and both setting lists. The worker
re-reads that baseline on Apply and verifies the reported edition again
immediately before SET. It independently re-reads the entire slot and
confirms the edition again before it reports success. The requested key must have a
mapped selector. The frontend configuration above supplies the raw
minimums of 1638 for actuation and 256 for release. The worker enforces
those minimums and `release <= actuation` as lab validation policy.

REA 6.7.0 recorded the original collector and on-board setter with the
complete slot loader under
`ev_fce076c329e255571388d3e56f7851fafc0dec0b15e1e26cc55f3194b5656195`.
The original ranges and product 678 build 2610210956 hashes are listed
above. The isolated Chromium replays used the captured US and Nordic
selector lists and a supplied `KEY_TAB` profile entry (selector 16).
The loaded middleware sent slot 3 release 31122 before actuation 32760,
then restored release 18018 and actuation 19656. It read both setting
lists at baseline, after the edit, and after the restore. The fixture
provided the device replies. Private replay SHA-256 values are
`2682ae76731567625d39208b72564f01e22fcc780078f7c9c7311b5b8a190e6a` (US)
and `5603cbe163c05fad6d8b7b48c63b04c9e32c7fd5f07d3fa15b0f330f60b32a21`
(Nordic).

Five independent QEMU `dummy_hcd.0` runs exercised the native client,
resident and worker. The US and Nordic runs applied and restored one
setting, preserved the rest of the slot and recovered its original
observation token. A changed firmware ID before SET sent zero writes.
An acknowledged SET with unchanged readback and a changed firmware ID
after SET both returned unconfirmed outcomes. The 667 exchanges included
411 analog getter and setter pairs matching the reference traces after
transaction normalisation. The private acceptance SHA-256 is
`e79f42e74943df2c3a845a09034bcca53235271cd1b7b8507966d122ae8edb71`.
Physical Linux admission, threshold readback and persistence remain open.

#### Huntsman V3 Pro Rapid Trigger edit in the Rust lab

REA 6.7.0 recorded the Rapid Trigger projection in
`ev_dccbe5f54d0ca336ce3839507e9066e430ced3b0c7012af5afd4f6523444cfab`.
In the pinned build 2610210956, shared chunk 6737 [1918388,1919220)
blocks conflicting mappings and calls the on-board setter twice for this
product path. The on-board engine [114988,116214) writes context 0 with
the selected slot, then updates its cache when the device method completes.
The [114739,114791) conversion rounds a sensitivity multiplied by 1638.
The shared collector clamps raw sensitivities to 1638–16380. See the
artifact hashes and collector ranges under actuation on-board routing.

Two byte-identical isolated Chromium runs exercised the collector and
setter for fixture selector 16 in slot 3. Each task sent two SETs with
identical payloads. The edit enabled Rapid Trigger with raw up 4914 and
down 6552. The restore disabled it with raw up 1638 and down 3276. One
fixture applied the values and the other returned the same acknowledgement
while leaving the readback unchanged. The cache adopted the acknowledged
values in both cases. The private replay SHA-256 is
`7cc10355e572de22024cec6b7fbfb6c4ab57d0d880a0eda8e2d0fe3b91597a6c`.

The Rust slot service applies the observed two-setter sequence for a
single Rapid Trigger edit in the isolated lab. It verifies both correlated
acknowledgements, then reads the entire slot and checks the edition again.
It requires the requested Rapid Trigger values, the original actuation
settings and all unrelated slot data. A failed acknowledgement ends the
operation without further writes. The worker refuses an edit if the baseline
token or edition changed. Non-binary enable values, broadcast selectors and
sensitivities outside the collector's bounds are excluded by lab validation.
[Rapid Trigger replay frames](../../crates/razinux-protocol/tests/fixtures/huntsman-rapid-edit-replay.hex)

REA 6.7.0 recorded the original Rapid Trigger task, setter and full slot
loader in `ev_300870a9274b1a8498318180834d7c57d1e5e7cfc7d8587cff57fadfbb2c69f4`.
Fresh isolated Chromium runs used the pinned product 678 middleware and
read the full US and Nordic lists at baseline, after enabling the setting,
and after restoring it. Both layouts used the observed `KEY_TAB` selector
16 with an authored profile entry in slot 3. Private replay SHA-256 values
are `850a92c1121dda7626e3dc5888c053f3aed7ceb72a427d09dac0407a2d3d0d97`
(US) and `7fdeff6646989d2820c306fbd2df4f115eb72069410f66777ecff13b39630ad3`
(Nordic).

Five Linux `dummy_hcd.0` runs exercised the native client, resident and
worker through 649 exchanges. The US and Nordic runs restored their whole
slot and original observation token. A changed edition before Apply sent
zero setters. Two acknowledged setters with unchanged readback and a failed
second acknowledgement both returned unconfirmed outcomes. The 402 analog
exchanges matched the reference requests and simulated replies after
transaction normalisation, with one intentionally changed acknowledgement.
The private acceptance SHA-256 is
`1d1f3729d833f798a3fd170d3991746b16006b4f1efde11c6d6d69ccce32bb65`.
Physical device admission, rapid triggering and persistence remain open.

#### Huntsman V3 Pro Snap Tap settings

The same build 2610210956 declares `killSwitch` in the product's on-board
capabilities. The product binds those capabilities at registration. The
shared Snap Tap task selects the keyboard KillSwitch path for this
configuration. The generic multi-pair commands also exist in the shared
protocol chunk. No generic multi-pair request was sent by this product
configuration in the replay.

REA 6.7.0 recorded the selected source in
`ev_41900547140cd6c0914abcd4bcf57aeff00db8a9030ded60e4f5a098e13b6eb2`.
The projection is partial at unresolved minified call and property targets.
The SHA-256 values for the original chunks are in the table above.

| Retained chunk | UTF-16 ranges, exclusive end |
| --- | --- |
| Product main | [145032,145152) declares the capability and [223450,223488) binds it to the on-board registration. |
| Shared keyboard chunk 6737 | [1888523,1890810) chooses the command path and selects the on-board slot. |
| Protocol 2.5 chunk 1694 | [193591,194424) builds the two commands and [73253,73397) decodes the setting. |
| Command table chunk 3159 | [7236,7292) declares the GET and SET descriptors. |

The GET uses `02:a1` with the slot and three zero bytes. The SET uses
`02:21` with the slot, enabled byte and two key selectors. The shared
task reads the mapped active slot, falling back to slot 1 when no mapping
is present. It compares the enabled byte and both key selectors with
the requested values before issuing a write.

The recovered task and pinned device methods ran together in an isolated
Chromium renderer. The fixture supplied profile storage, key selectors
and USB replies. On a simulated slot 3, enabling and restoring produced
one SET each. Reapplying the enabled value produced no SET once the
getter reported matching values. With no fixture slot mapping the same
operations addressed slot 1. In a separate run, a setter acknowledged
enabling the setting while the following independent GET still reported
it disabled. The reference task returned completion in that case.

The independent verifier checked the source ranges and all 24 paired
feature reports, including USB setup, command correlation and payload
bytes. The private receipt in `huntsman-snap-tap-Q1VsKJ` has SHA-256
`a87724383884c4527e7291d1047521ec1b0b41059e3d131cf9991c6d5695d7d3`.
Live asset loading, physical key selectors, simultaneous key behaviour,
hardware readback and persistence remain unverified. These results
apply to this pinned product configuration and do not establish the
behaviour of the generic multi-pair commands on other models.

#### Huntsman V3 Pro single-pair Snap Tap in the Rust lab

The pinned build 2610210956 reproduced the three original enable and
restore traces byte for byte. REA 6.7.0 recorded the same projected
functions again in
`ev_85accf1e1be87319c8fe60c36d6aff66da20facddfb985fae10e39be75071730`.
Two additional isolated runs changed an enabled pair from fixture
selectors 30 and 31 to 30 and 32, then restored it. Both runs matched
byte for byte. The stale fixture returned the requested pair in its SET
acknowledgement and the original pair in its next GET. The private pair
replay SHA-256 is
`72034a8a2817d2427d3332dc17f6e6dddfb87c9e73e5557cf00a9baa6e949f92`.

The feature-gated Rust lab requires an explicit slot and reads its
complete metadata before and after the Snap Tap GET. Staging requires
two distinct mapped selectors for a new or enabled pair. It can disable
an existing pair while preserving its raw selectors. Before sending one
SET, it rechecks the staged baseline. It verifies both the exact
acknowledgement and a separate GET under matching slot metadata. An
acknowledgement with unchanged readback or a changed profile leaves
application unconfirmed. Restore uses its own staged transaction.
These checks are Razinux validation policy.
[Enable and restore frames](../../crates/razinux-protocol/tests/fixtures/huntsman-snap-tap-replay.hex) ·
[Pair replacement frames](../../crates/razinux-protocol/tests/fixtures/huntsman-snap-tap-pair-replay.hex)

REA 6.7.0 recorded the original single-pair task and device methods in
`ev_ab887b63f29f7ba1dbda2e7451a087cbd54588e2dbf37cc887486ba48ff685a5`.
Fresh Chromium runs used the pinned product 678 middleware with the
observed catalogue selectors 31 (A), 33 (D) and 48 (C). The fixtures
supplied profile storage, device replies and the active slot. The toggle
replay enabled and restored A/D. The pair replay changed A/D to A/C
and restored A/D. The active slot fixtures used slot 3. The reference
sent zero setters when the requested setting already matched. Private
replay SHA-256 values are
`91393532cda963a9ca81d1b2432fbadf29cbcfc39e8986ea30ed3b6fdf6d214a` (toggle)
and `86a858a233a5c49e8312871ee5b0a334312efe2650f319518cfa97784219966d`
(pair replacement).

The native lab service verifies the USB parent at each exchange. Its
observation binds the device, slot metadata, reported edition and ordered
pair. Apply checks the token, verifies the edition before SET, and rechecks
both metadata and edition against the independent readback. A repeated
request with the same observation and settings reports them unchanged and
sends zero setters.

Five isolated Linux `dummy_hcd.0` runs exercised the native client, resident
and worker through 439 exchanges, including 51 matching reference Snap Tap
pairs after transaction normalisation. The US and Nordic runs enabled A/D,
reapplied it with zero setters, replaced the pair with A/C, and restored the
original disabled setting and token. An edition change before SET sent zero
writes. An acknowledgement with unchanged readback and an edition change
after SET reported unconfirmed outcomes. The private acceptance SHA-256 is
`39882d894ceaed542e47219560540c520edfc69795e67ba017b22d885d013dc0`.
The service remains limited to the isolated USB lab. Physical selector
identity, simultaneous key behaviour and persistence remain open.

#### Huntsman V3 Pro adjustment-mode control in the Rust lab

Shared chunk 6737 [1919220,1919289) in build 2610210956 sends selector
1 with mode 1 or 0 when asked to enable or disable adjustment mode.
Protocol 2.5 chunk 1694 [189816,190454) and command table chunk 3159
[5755,5893) encode `02:9f` GET and `02:1f` SET with two payload
bytes. The decoder at [72508,72615) reads the selector and mode.
The pinned artifact hashes are listed under the actuation commands.
REA 6.7.0 recorded the projection in
`ev_c682aefba8b4cebec1f9a05c45b96ca0e0ab99093e6b3d6f7b26de7bedf650f0`.

Two byte-identical isolated Chromium runs called the pinned handler
and then used the device getter to observe the result. The handler
returned immediately without returning the setter promise. The fixture
recorded GET, SET, GET, SET, GET on interface 03 for enter and exit.
One scenario applied the requested modes. The other echoed the same
acknowledgements while its independent GET still reported mode 0.
The private replay SHA-256 is
`ab4357885d48cb225080d8e99ce6d3ec75207c44d331cf7baafe8ecf8c0c7508`.

The Rust lab rechecks the previous mode, sends one SET only when the
requested mode differs, then verifies a separate GET. It validates the
selector, returned mode and response correlation. A stale baseline
emits no setter. An acknowledged request with mismatched readback
leaves the result unconfirmed. Exiting is a separate verified change.
[Adjustment-mode replay frames](../../crates/razinux-protocol/tests/fixtures/huntsman-adjustment-mode-replay.hex)

The replies were simulated. This verifies the control transaction
shape. Physical adjustment-mode notifications, firmware key behaviour
and Linux admission are still open. This lab path has no desktop or
shipping transport.

#### Huntsman V3 Pro adjustment-mode notifications

The pinned build 2610210956 loaded parser chunk 8278 through the
Protocol 2.5 hardware-event route in shared chunk 6737 [891074,891142)
and [898952,899036). The loaded parser SHA-256 is
`56b9fe0027fa58f6cc16e90c84f261b7621ef718f4819b6533032dc4bf06b4cf`.
Its [7085,7209) case reads bytes 2 and 3 of notification record 5,
event 66, as the actuation and Rapid Trigger flags.
[Pinned parser](https://apps.razer.com/synapse/products/678/mw/rzHardwareEventsProtocol25Parser.1341441d594d8d2b8189.js)

REA 6.7.0 recorded the loader, parser case and adjustment handler in
`ev_cdda75734f74515c0168588822b9c85f8f845830a0f82bfbbf104cfd60a3a7dc`.
In two byte-identical isolated Chromium runs, the loaded parser passed
authored bridge records to the recovered handler at shared chunk 6737
[1106326,1107103). The handler chose actuation when both flags were set,
emitted another enter event on a repeated active notification, and
finished the last entered setting once when both cleared. The factory
default guard suppressed entry for its pinned profile identifier.
The profile store and event queue were fixtures. The private replay
SHA-256 is
`f6bad70e2baa3ddb9182cc619e646d071e4f302351146c0cacdd4d600b1f3264`.

The Rust lab distinguishes enter and finish transitions and takes the
factory-preset result from its caller. It rejects truncated and non-binary
flags as validation policy. A separate capture is required to identify
the physical Huntsman interrupt endpoint and map Linux reports to the
vendor bridge payload.
[Notification replay cases](../../crates/razinux-protocol/tests/fixtures/huntsman-adjustment-notifications.json)

#### Huntsman V3 Pro on-board slot selection

The pinned build 2610210956 on-board engine [78172,78633) gets
capacity, occupied count and the ordered slot list before reading
individual profile metadata. Protocol 2.5 chunk 1694
[167761,168736) and [170636,171196) supplies the catalogue, active ID
and selection methods. The command descriptors are at [83484,84038).
The list decoder takes its entry count from the first byte and
selects that many following IDs. REA 6.7.0 recorded the ranges in
`ev_6f3f668bb3acc00200c2922b190157eed67bf72a8510ff26338ed1f023db98ca`.
The pinned protocol and engine artifact hashes are listed above.

The replay loaded the catalogue routine and the product's device
methods in Chromium. It queried `05:8a`, `05:80`, `05:81` and
`05:84` for capacity, count, list and active ID. The fixture
reported capacity 5, occupied slots 1, 3 and 5, and active slot 3.
The setter `05:04` selected slot 5 and then restored slot 3 in one
scenario. In the other scenario it acknowledged slot 5 while a
fresh getter still reported slot 3. Two runs matched byte for byte.
The private replay SHA-256 is
`f5efb25b52c1f40ef6912094c5c896752b5a46a5b764c741fac62297c21564bd`.

The Rust lab validates the list against the separate count and
capacity, preserves sparse IDs in returned order, and stages only an
occupied inactive slot. It rereads the inventory before writing and
requires both an exact acknowledgement and a separate read showing
the new active ID under the same inventory. It refuses to verify
selection when the acknowledgement is followed by stale readback.
[Slot selection replay frames](../../crates/razinux-protocol/tests/fixtures/huntsman-onboard-selection-replay.hex)

The transport and replies were simulated. The Synapse desktop route for
triggering selection, physical keyboard readback and persistence remain
open. The transaction is confined to the Rust lab.

#### BlackWidow V4 on-board slot selection

The current public product 647 manifest matched the pinned build
2609301522, SHA-256
`9456ae30d71314be07210aeb6856e2e2ab3c2831279ec65caba9c466192fd08b`.
The selected on-board engine uses the catalogue routine from base
chunk 9126, SHA-256
`49551d578c86b1ddc4949a819bbed6966b9eced8b30451d32ead334810aa34bc`.
Its [78732,79193) catalogue range matches the Huntsman source bytes.
The BlackWidow Protocol 2.5 chunk 6913, SHA-256
`beac5bf0186d621f0a704a3d9f1162a33a56716ce1e07bddef899afe3b3f4e3e`,
has its own getter and setter bodies at [167829,168780) and
[170554,171099), with descriptors at [86346,86900). REA 6.7.0 recorded
these ranges in
`ev_6a8718faa7fc4066c8b294de252af8bcf81e11bc588ade2168444508a3d88c0b`.

Two byte-identical isolated Chromium runs exercised the BlackWidow
catalogue and its loaded device methods with authored interface 03
replies. With capacity 5 and occupied IDs 1, 2 and 4, the firmware
fixture switched from active slot 2 to 4, then restored slot 2.
The stale fixture acknowledged slot 4 and still reported slot 2.
The private replay SHA-256 is
`90496693e19fd34eb7b59838f250d3775c7072f51d9cfe52a20210cb15d4d7a9`.
The Rust lab uses the same slot selection code for both keyboards
and replays each model's frames separately. Physical BlackWidow
firmware switching and readback remain open.
[BlackWidow slot selection replay](../../crates/razinux-protocol/tests/fixtures/blackwidow-onboard-selection-replay.hex)

### BlackShark V2 Pro (2020)

Catalog product 1320 declares two separate audio resources relevant here.
The common THX settings DLL 1.1.42.1 is
`5de7cbbcdb0ddb70e5622d6570fb2debb5186ae1182e693d4f212e5df1ec835a`.
The product APO installer 3.2.3.0 is
`d886eef784e9118e7718ad2ea4f621c416178b7ea64cbbe975896a644f3cf446`.
The current packages were downloaded and their sizes and hashes matched the
manifest. [BlackShark V2 Pro (2020) manifest](https://apps.razer.com/synapse/products/1320/mw/manifest.json)

REA/Ghidra separated the client methods `GetCurrentModeEQGains`
(ten-element array at `0x1800cacd0`, vector at `0x1800cb300`) and
`GetProcessingMode` at `0x1800cf080`. These are settings entry points.
The [product APO research](blackshark-v2-pro-audio.md) traces the separate
processing exports and records scoped Windows activation. Actual signal
processing and runtime outputs remain open.

- EQ array `ev_779221593791c27b64ec184e136ff35c10e71b56985f1ea2f06f5c732bd19db8`
- EQ vector `ev_c8a2a69ca50553775aa975161a8ab47d5a67cab7e274264d43003f288cb9b4fd`
- Processing mode `ev_167ae2b5f918e9b6157af46215631984050f0f48b6a0b380999684eb981fe1c2`

The [legacy and Pro mouse configuration study](legacy-pro-mouse-configurations.md)
records the six additional product configurations, their original saved export
handlers and native driver entrypoints.

The [digital keyboard family study](digital-keyboard-family.md) records
the saved configuration factories, profile handlers, key layouts and
Windows driver entrypoints for six additional keyboard models.

The [headset family equaliser study](headset-family-equalizer.md) records
BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4 saved profile factories,
original ten-band export handlers and five pinned native APO packages. All five
packages returned the same measured virtual Windows playback samples
as the existing BlackShark route. Their physical Linux endpoints remain open.

The [modern mouse saved performance study](modern-mouse-saved-performance.md) records
six additional current device factories, original profile writers and native
Windows driver entrypoints.

[Legacy wired mouse saved performance](legacy-wired-mouse-performance.md) covers ten additional catalogue products and records the differences between the pinned UI and middleware declarations. Product 152's middleware manifest has changed since the pinned catalogue snapshot. The saved source product identity selects the measured renderer capabilities; physical capability status remains separately scoped.

[Legacy wired mouse saved buttons](legacy-wired-mouse-buttons.md) records the current original per-variant renderer inputs, defaults, supported assignment choices and checked middleware exports, including the Naga X side group and Mamba Elite variants. The catalogue retains separate physical application status.


## Recovered USB model classification

On 21 December 2026 the full pinned catalogue was replayed against the
original background-manager classifier, from the exact
`index-42d42381.js` (SHA-256
`6bdad24882200cc2e778c8136681579737d1c6a5dbcd62615949a02b0f7a286b`).
The current catalogue reproduced the original hash above. REA evidence
`ev_44e25ae99603279a52d3e32e67097c576c8191e20f4c49d4c4dddd95af0e5816`
covers `getRazerDevices` [269696,271129], which obtains actual USB
descriptors, `_checkUSBDetail` [407860,411595], and helpers `jD`
[415883,415955] and `WD` [415955,416033].

The original classifier ran twice per candidate with the full catalogue and
synthetic USB descriptors. The resulting 409-record receipt, repeated in a
second independent invocation, had SHA-256
`487e9624a4d705dd115b2d7db96799389e02abc616e5907abd4084ab0a990db7`.
The results were 299 unique direct classifications, 96 unique dongle
classifications, seven BLE classifications, two ambiguous shared dongles
(0904 and 0a21) and five without an available match. The
[USB identity projection](usb-catalogue-identities.csv), SHA-256
`769f6a6cbb6c99c62089f43e95a9c6eae8c0f412c3f37f22fc80d6629fc72faa`,
retains the 395 unique direct and dongle matches. The seven BLE results
are excluded from the USB projection.

Razinux uses the projection only with an observed Razer USB parent to
supply a missing product name and label a recovered dongle association.
The operating system's product text takes precedence. Product 680 retains
its canonical classification without an acquired manifest name. Local
Linux observations on 21 December still exposed the Naga Pro wired
1532:008f and receiver 1532:0090, consistent with the classification.
The synthetic replay does not establish a paired receiver child, firmware
support, report interface selection or successful hardware application.
