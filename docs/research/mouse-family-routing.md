# Mouse control interfaces and on-board settings

The four Synapse 4 middleware manifests were fetched from Razer on
2026-12-14. Their bytes matched the retained catalogue. REA 6.7.0 examined
the product factories in `ev_8d192de930d0c181eb46e60c9b552a6d77ab772f41d7ba67e3e5f9785b7d45b3`.
The factories are pinned below with ranges in UTF-16 code units and exclusive ends.

| Model and middleware build | Manifest SHA-256 | Original entry script SHA-256 · factory and range |
| --- | --- | --- |
| [Basilisk V3, 153](https://apps.razer.com/synapse/products/153/mw/manifest.json) · `0.0.14` / `2610140936` | `e818fb2065b64b58c96d9c4fc5af5358461e5549aea1ea42a19e94c96eb60505` | `bd9378b78754c01c45d0065baa7a7c99e671bfeddafdfdb54f49c70930df00b3` · `20783` [219607,233523) |
| [Naga V2 Pro, 167](https://apps.razer.com/synapse/products/167/mw/manifest.json) · `1.0.0` / `2611130638` | `a351e2da1d014e89a3d45242a656c277974d0bd603ba529b925d64bf77fc4f12` | `860536234caba8bf840d3f7fc7dbfc828a809866c791aeef79a885d2cb6c9920` · `20783` [235827,256707) |
| [Cobra Pro, 175](https://apps.razer.com/synapse/products/175/mw/manifest.json) · `1.0.0` / `2611250617` | `44a221dd5fc468b72a2dbbadf36889b113a24f556ccc2bcc3e4e30b2bd623119` | `d16cac2b2a6f293224c4e00c1357c1248e61718901745efac18c47ac57701ba4` · `3298` [144560,155317) |
| [DeathAdder V3 Pro, 182](https://apps.razer.com/synapse/products/182/mw/manifest.json) · `1.0.0` / `2611250617` | `ef3b852499825863dc37a9afa33273e914ad36bf45667e36f98abf48ae3de40b` | `d376c8a7338f9c0927a72360e746a76ecd6bebe4e855cc1d2e3309fcbdeed2a6` · `3298` [7141,16135) |

## Product configuration and Windows bindings

Two fresh offline Chromium `159.0.8154.58` runs per model executed the
original factory and its three declared startup chunks. Each pair returned
the same configuration. A stubbed Electron bridge recorded 25 subscription
registrations and one window-version call per run. It executed no callbacks
and performed zero USB operations. Installed Synapse loading and native
Windows I/O still need measurement.

| Model | Renderer `claimInterface` | DPI values declared by the factory | On-board slots and polling flag | Modern Windows INF declarations |
| --- | ---: | --- | --- | --- |
| Basilisk V3 | `03` | 100–26,000 | 4 · enabled | `0099` has Dkm USB MI01, MPos USB MI00 and a separate HID MI03 binding |
| Naga V2 Pro | `00` | 100–30,000 | 4 · enabled | `00a7` and `00a8` have Dkm USB MI01 and MPos USB MI00. The separate BLE Dkm INF binds HOGP PID `00a9` |
| Cobra Pro | `00` | 100–30,000 | 4 · disabled | `00af` and `00b0` have Dkm USB MI01 and MPos USB MI00. The separate BLE Dkm INF binds HOGP PID `00b1` |
| DeathAdder V3 Pro | `00` | 100–30,000 | 1 · enabled | `00b6` and `00b7` have Dkm USB MI01 and MPos USB MI00 |

All four factories declare 50 DPI increments, separate X/Y axes and polling
rates 125, 500 and 1,000 Hz. Cobra Pro's factory declares its on-board
polling flag disabled. The middleware enables profile polling during startup
and checks the live connection before selecting a getter.
[Cobra Pro control routes](#cobra-pro-performance-control-routes)
DeathAdder V3 Pro declares on-board macro persistence disabled. Basilisk V3 shares `rz-middleware`
revision `1464a85119198ae06532cdc6ea662387e79cb99c` with Viper Mini, whose
[wired Linux capture](viper-mini-dpi.md) used interface 00. Cobra Pro
and DeathAdder V3 Pro share revision
`6292bb88f463040eb7707145d7a8da38b6badf92` and declare different on-board
capabilities. Naga V2 Pro declares revision
`0e55a8f4ce0aa52299a856c6f4185099b248ef74`.

The INF rows record hardware bindings, including the separate Windows HID
and USB namespaces. The Windows BLE instance ID contains
`_DEV_VID&02068E`. Linux USB vendor `1532` applies to the USB bindings.
The first Linux capture for each transport should record the physical parent,
firmware, HID descriptors and actual control interface before exercising a
read-only getter. Profile and assignment support also require readback,
input delivery and restoration on the physical device.

The [Basilisk V3 wheel replay](basilisk-v3-scroll.md) traces the separate
mode, acceleration and Smart Reel routes through interface 03. It records
which slots each write addressed and compares acknowledgements with fresh
fixture reads.

## Native driver evidence

REA 6.7.0 with Ghidra 12.1.4 and JDK 27.0.1.1 decompiled the x64 lower
filter entry points. Three entries call the resolved `FxDriverEntryWorker`.
Cobra Pro calls an unresolved worker at `0x140007afc`. These functions
establish entry-path provenance. USB dispatch and configuration transfer
semantics still require separate evidence.

| Model · installer filename and SHA-256 | Extracted lower SYS SHA-256 | PE entry and REA evidence |
| --- | --- | --- |
| Basilisk V3 · `PID0099Drv_v0.1.5.0.exe` `5c25ba25453f5f73175e0aa1f5812c3ea0e77ec3c5550f1301a77edbf93685cf` | `88749670a107bb61860020aa428eed6fd0ac8081d8316eee05332f430c7a24d2` | `0x140001184` · `ev_49d8d1f9650e667c52bc746a7a27f054f7ac8c6069eb22e5ee9af3c44bba913a` |
| Naga V2 Pro · `PID00a7Drv_v0.1.1.0.exe` `735c9ea94eefa934cfd8cb42db52e9470fae319f257c96daee3df1802a1eabd7` | `508309ff476bfab8562289d95408f6146933cab07230267ecffb00356bb77f19` | `0x140007ae0` · `ev_f790921a4ad3da61f7e4896591b2c319dbd84361cfc2aaa4b4c526db6ff83c5a` |
| Cobra Pro · `PID00afDrv_v23.0.1.0.exe` `42344acf4cb85e5649f2f41d6efa40505b3a5232e2c4e9ae9edcd17415b934ff` | `6ed30fbcf633a2b48e5cf34808b662dbb3ef05ef43174374f26ac44f447bcb27` | `0x140007ad0` · `ev_ba0b0cd1dd9b60448a2547b91e2cea979140ba3e1b1330a406c38afa0e72a76d` |
| DeathAdder V3 Pro · `PID00b6Drv_v0.1.1.0.exe` `b565b0ec4c1c83096c954fd227f6f17c34747d858735dbcfd4299ba893a81e1a` | `cd01cb4fd7706a225c5a0f5cd0e0ca95e25e9fdfec12d85e31ec95246c04d34b` | `0x140007ae0` · `ev_2866632d919d2a7dc5a261e73457b8bbcaa7cce2b8a1aef8713269922ac3167b` |

The extracted BLE installers are Naga V2 Pro `PID00a9Drv_v0.1.1.0.exe`
(`c15a0af886ecfe99dd1758905b53cd63ce31d5ab782fb53f8c66612173cf3fe2`)
and Cobra Pro `PID00b1Drv_v23.0.1.0.exe`
(`2517efe637b19867b41240363fc002b650dfda8850c65b573b681172ab434e40`).

The private verification receipt checked all six installers, all 12 startup
chunks, the four exact factory ranges, 29 INF entries, four driver entry
results and eight offline renderer runs. Its SHA-256 is
`32c103407a218f871550dd2dded92489d0b14dc9976d913e7bd7ac9b81572fd8`.
The renderer receipt SHA-256 is
`667eaf23fc9c1ca65f481bf9ca0f2b8d6407be553ea9aeb18904eb2b7701d210`.
No Linux device routes or capabilities are enabled by this study.

## Cobra Pro performance control routes

The product 175 middleware startup callback in the entry script above
registers `rzDevice25` with dual-link support, overrides the on-board
polling flag, and enables the high-speed polling feature. The isolated
Chromium replay executes these registration calls against the original
injector. It supplies the fixture container and connection state, then
runs the original constructor selection, HID collection selection and
report exchange. The Electron bridge supplies inert simulated hardware
responses. Two runs produced identical receipts and sent zero USB reports.

| Fixture connection | Constructor and claimed interface | Observed polling request for slot 3 |
| --- | --- | --- |
| Cabled Cobra Pro, product 175 | `rzDevice25`, interface 00 | Class `00`, command `8e`, two-byte body |
| Cobra Pro USB receiver, product 176 | `rzDevice25DualLinkMouse`, interface 00 | Class `00`, command `8e`, two-byte body |
| Cobra Pro routed through a high-speed master fixture, product 241 | `rzDevice25DualLinkMouse`, the master's fixture interface 03 | Class `00`, command `c0`, two-byte body |

The dock's interface number in this table came from the fixture's master
descriptor. The original constructor propagated that value. In all three
cases the first data byte was 3, the slot passed to the polling getter.
The active-DPI and stage-bank reads instead pass a class ID. For the class 3
fixture their class and command bytes were `04 85` and `04 86`, with request
sizes 7 and 80. The original middleware decoded the fixture's
1600 × 800 DPI and its two complete stage rows. Both polling responses
included a selector and a rate code. The receiver and dock used different
rate tables.

The supporting functions in the pinned
`6259.186f1added26d01c782a.js` have the following UTF-16 ranges, with
exclusive ends. The artifact SHA-256 is
`f252d0224b8c94ae96631739dc378a401a496423b0e690a7a1af24a2bd9874c3`.

| Function | Module and range |
| --- | --- |
| Connection constructor selection `W` | 87887 [2293892, 2297645) |
| Standard and high-speed polling selector `Ne` | 87887 [2311851, 2312228) |
| High-speed route predicate `Ze` | 96183 [2260405, 2260967) |
| Interface and container matching `connectHidDevice` | 9077 [985309, 987958) |
| Report encoder and sender | 87969 [785490, 785784), [790061, 794591) |
| Active DPI and stage reads | 87969 [811677, 811769), [811869, 812214) |

REA 6.7.0 parsed the two bounded JavaScript projections. Evidence
`ev_48a0ed10437d19989fdef4013bf7bda1e7b9de1688ad3a5d6baf1cd4eb8386b6`
and view
`ev_4d5a3704c25f7a53ad6a43cd31e80efd78a7b24c83aa89aae8665d2210013669`
preserve their source and analysis boundaries. The byte-identical
middleware replay receipt has SHA-256
`3ac7620a1c6bf87bbbbf8b15eae2e0ba0682b5c89ec25d715af2ac8bef860815`.

### Cobra Pro Windows role selection

The `00af` installer contains the same x64 image for both Dkm and
MPos. The Dkm INF has SHA-256
`91dc3d018d88add25288fdc6d499e8455a7efd97710626bf37e00c79d1a381c2`;
the MPos INF has SHA-256
`d968513f1474c41a4c83a5a3f25254d1bbcb7871769f4ea70bd336c07f6bef46`.
The corresponding image hash appears in the driver table above.

| Decompiled function | Address and REA evidence |
| --- | --- |
| Driver role initialiser | `0x1400027b0` · `ev_677c91b4eb0903f69c0fe587325288d4e40f706c45e73925786807aacdad0a36` |
| DWORD registry query | `0x1400072b8` · `ev_13bfdec1d0bab997c7dc596b3360bd4d39d136e3b2e64f0b89b547355b488969` |
| Control child creation | `0x140004904` · `ev_1a0118bda7c15f26e4c6333308206947210beffbd01ec63a2591d63e48f7c161` |

Two isolated Linux x86-64 runs executed the original role branch
[0x140002b67, 0x140002cda) and registry helper. The harness supplied
registry results and dispatched the WDF query to a local fixture. The Dkm
USB MI01 preset produced mask `0x18`, MPos USB MI00 produced `0x80`,
and both queried the same eight names. A synthetic ControlDevice registry
value produced `0x01`. Zero and missing values left the mask clear.
The native runs stopped before child creation and generated identical
receipts with SHA-256
`6fdaf25a8f1312b56fd48f3d41977acc1962fc51a600ecba64fa09051227d7c4`.
This establishes how the Windows image interprets those registry flags.

### Linux validation boundary

The Rust frame test re-encodes the
[reference requests](../../crates/razinux-protocol/tests/fixtures/cobra-pro-performance-wire.json)
and decodes the replay's fixture responses. It verifies all three
connection traces, request correlation and the class-3 boundary of the
existing Naga stage-bank decoder. The fixture SHA-256 is
`0243050937f40b69202590a758d468c8b19acf48219feb9c25bbe0907397c291`.

Only the wired Naga Pro was present on Linux during this work. Physical
Cobra Pro interfaces, on-device setting readback and Bluetooth routing
remain open. The first physical USB check should record the complete
device parent, interface and report descriptors before issuing a
read-only request on the observed control endpoint.

[HyperSpeed and Orochi receiver performance routes](hyperspeed-receiver-routes.md) records the distinct product 180, 148 and 224 constructor and polling routes with isolated reference fixtures.
