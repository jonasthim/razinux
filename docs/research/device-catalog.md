# Reference device catalog

The official `https://apps.razer.com/synapse/dashboard/AvailableDevices.json` was acquired on 2026-12-08, SHA-256 `5b905dc2f3de21d56ad9bdebb7a6c8fd98ecd17c198ab5e7bb71f5ae5e920fe4`. It declares 336 distinct product IDs. Middleware manifests were requested only for those IDs using the route recovered from the background-manager source.

335 manifests were acquired (2,476,280 bytes in total). Product 680's middleware manifest returned HTTP 404. Its row remains unknown. Every successful acquisition retains URL, SHA-256, byte count and build/version; raw manifests remain private analysis inputs.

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
catalogue supplies no USB routing IDs and opens no device controls.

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
