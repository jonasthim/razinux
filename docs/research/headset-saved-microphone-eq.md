# Saved headset microphone equaliser

The pinned standard microphone equaliser renderers for BlackShark V2 HyperSpeed (1390), Kraken V4 (1387) and Kraken V3 Pro (1325) were recovered and executed twice per product. The BlackShark and Kraken V3 Pro expose Default, Mic boost, Broadcast, Conference and Custom, with a reset control and integral −12 to +12 dB band editing. On Kraken V4 the original rendered graph receives `isReadOnly` and exposes only Mic boost, Broadcast and Conference. The three models have different original preset gain values.

The renderer constructs the ten saved band rows at 31, 63, 125, 250, 500, 1000, 2000, 4000, 8000 and 16000 Hz. The separately recovered middleware device configuration declares ten different frequencies from 125 to 6000 Hz. Razinux displays and retains the measured renderer profile values for saved editing. The physical frequency mapping and DSP algorithm require separate endpoint validation.

Original selector and graph callbacks, renderer reducers, the non-mixer task writer and the software profile-handler writer were exercised twice. Both original storage paths agreed on all 25 selected or edited profile states. Each of those states was exported and checksum-verified with the original exporter. Reset selected Custom with a flat curve. Changing from Custom to a preset retained the independently saved custom bands. No physical USB or audio endpoint operations took place. REA 6.7.0 recorded the original source projections in `ev_2369cc68b551817c908658ab312baae4d42c4c41e8f45592c2a911e0ac855b46`.

| Product | Renderer SHA-256 | Renderer controller range | Original reducer range |
| --- | --- | --- | --- |
| 1325 | `92aef475cbf3a7062121fb2843f729aae7c4f7cb273a31aaf2b8d728c8b06006` | `[5747506,5750552)` | `[5159375,5159720)` |
| 1387 | `7d0d473c99b83fb2562a89fa35010f7fdf5f57858733dbe91d8596409f98bb67` | `[5457063,5460109)` | `[4927242,4927832)` |
| 1390 | `0b1ddef0b07ca1c3338067243d6875f53f6bbe00fa09048d9aa2920ceca17227` | `[5502679,5505725)` | `[4795334,4795665)` |

| Product | Middleware writer SHA-256 | Non-mixer task writer | Software storage event |
| --- | --- | --- | --- |
| 1325 | `fbd19c9724864192921b19fceff5f2ea96e926b339ca34676b0500460b923347` | `[1600634,1602182)` | `[1204388,1205110)` |
| 1387 | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | `[1319355,1320899)` | `[793024,793740)` |
| 1390 | `2e863f5ff2195f8ba22469cfb31729f8f51c6169e828cede83ad9319af16a2f3` | `[1600682,1602230)` | `[1204597,1205319)` |

| Evidence | SHA-256 |
| --- | --- |
| `mic-eq-renderer-runtime.json` | `955253506ed7d8335c19dff9282124a91b641d832ecd3f86ee10bc8a5446edb5` |
| `mic-eq-exports.json` | `68fd5327420ee7b14b49f8ba8e4662cd46ee2aecf150aa60f62c1eef8e15424b` |

The Rust model keeps the selected preset and the separate stored custom and current values. Saved edits preserve the existing `currentBands` observation. Invalid or unobserved microphone band layouts leave the other imported profile settings available. The read-only Kraken V4 model rejects custom edits. The separate firmware equaliser store and physical device application remain pending.

## Linux desktop acceptance

Three isolated desktop trials imported a reference saved custom playback equaliser. All three saved the microphone Conference preset and verified the complete workspace after restarting. The BlackShark and Kraken V3 Pro trials also changed the 125 Hz editor band to +12 dB while retaining the other preset values. The Kraken V4 trial confirmed the microphone equaliser band editor was read-only. The selected Microphone page stayed open after saving.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1325 | `bbf6a48b765e29a0962a78a8d1ba8ab28207640ad78fe086aebc6ab749a23fc9` |
| 1387 | `e378d32226290dcc0e0bdc00d848ac89001206b3ba4c3935ed98d08c2e41d570` |
| 1390 | `80eabaaabef3d81be21127f1ffe7bf2ce8f84693965f54826e6456da50d4b447` |
