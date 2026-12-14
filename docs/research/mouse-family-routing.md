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
rates 125, 500 and 1,000 Hz. Cobra Pro's on-board polling flag is disabled
while its factory declares those three rates. DeathAdder V3 Pro declares
on-board macro persistence disabled. Basilisk V3 shares `rz-middleware`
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
