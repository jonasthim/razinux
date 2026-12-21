# Measured audio default profiles

The existing stock export fixtures came from the pinned original product factories and storage writers, executed in isolated reference sessions. Their product-specific investigations below record the source artifact versions and SHA-256, REA evidence and recovered routines, and independently observed original writer and export behavior. The default profiles preserve the previously mapped settings present in each measured stock export.

The Rust profile decoder projects the original exports into `ImportedHeadsetProfile`. The bundled `headset_stock_profiles.json` contains exactly those twenty decoded settings records with all mapped optional fields, preset banks, default and current gain curves, and selected states retained. It contains no vendor executable, raw profile envelope, original profile identity or hash. The measured data SHA-256 is `9c3ceb659d4aab0d8f2085db56bd0704b0bfe66943ebb272f39515cf7cefa206`.

| Product ID | Model | Original stock export SHA-256 | Original investigation |
| --- | --- | --- | --- |
| 1320 | Razer BlackShark V2 Pro | `5452424bc38908306d92f8ec0cd83c2930e1dc39a074814dd48814a478ceab93` | [Reference](blackshark-v2-pro-saved-playback-eq.md) |
| 1325 | Razer Kraken V3 Pro | `38a248622ec0765f7e1acf93ce5ac1da1da2b3a9508b46c7db5723c68033240e` | [Reference](headset-saved-eq-editor.md) |
| 1330 | Razer Leviathan V2 | `351948cfe5359b255922b7d9b0fca3fb078e02da87cd4925a66b11ff782d4bfa` | [Reference](leviathan-v2-saved-playback-eq.md) |
| 1331 | Razer Kraken V3 HyperSense | `f1b79a4dff496ee76a6978ca35d034da06919fac554921c22bfede314bb71849` | [Reference](kraken-v3-family-saved-playback-eq.md) |
| 1337 | Razer Barracuda Pro | `d7ffd3ab2f38d3268844070100c9d1af8efa8348844ccfde4e06b48a816cf507` | [Reference](barracuda-original-saved-playback-eq.md) |
| 1339 | Razer Barracuda 2.4 | `efc481e67fcd79a42bb5e5cdb7ac682249ce13f4479256848a262493f8bc346b` | [Reference](barracuda-original-saved-playback-eq.md) |
| 1353 | Razer Kraken V3 | `ef3f8de3eb77d5c4f59ad958d5fb6f52a9defa5fc4614d112893ca0e90e31090` | [Reference](kraken-v3-family-saved-playback-eq.md) |
| 1364 | Razer Kraken Kitty V2 Pro | `7f6117663c8220b6cb2ddc4381278ee9b4bdf8bd069e0c6238cb149653e6aa71` | [Reference](kraken-v3-family-saved-playback-eq.md) |
| 1365 | Razer BlackShark V2 Pro | `85c5ff893806d0af37eaf8bf9fd57d20bd0f95fe13fdc57dc7717c1518254df5` | [Reference](blackshark-v2-pro-saved-playback-eq.md) |
| 1370 | Razer Nommo V2 Pro | `b43e43b32769db7587ca6a642e40f41d5ae636f875e532a6576f2a42aad1da10` | [Reference](nommo-v2-saved-playback-eq.md) |
| 1372 | RAZER NOMMO V2 | `cce1a02605f0c4efb691af5eca8484433b2ed076a72e0e25cdfd90ca363067de` | [Reference](nommo-v2-saved-playback-eq.md) |
| 1374 | Razer Nommo V2 X | `c310f544778b934215e4d50b3377d6d5e64fe54056f87a76044d682d8138af57` | [Reference](nommo-v2-saved-playback-eq.md) |
| 1387 | Razer Kraken V4 | `4891e685a9614fb60814c54c52f2181f8ad9888d3b971bb9c6007d996d62ec21` | [Reference](headset-saved-eq-editor.md) |
| 1390 | Razer BlackShark V2 Hyperspeed | `1a72475fc019b11b666e2edfb21ff62f67aea431a58c607d310c8cd3c7c68786` | [Reference](headset-saved-eq-editor.md) |
| 1396 | Razer Barracuda X Chroma | `020db2cddf8d2061b8d60c0c728b32261f9c4b3a14140d9c8ffb43f4c8103bfd` | [Reference](barracuda-x-chroma-saved-microphone.md) |
| 1411 | Razer Barracuda Pro | `a680e1a61fda9bc021407bec8187707b88ed3ec6f4914fac4e3e577be3e2665d` | [Reference](barracuda-updated-saved-playback-eq.md) |
| 1412 | Razer Barracuda 2.4 | `aa7cabf28fe48fde96ef38263bbd25f7f13f1fd122b6ada11afbfd3ff8f957e0` | [Reference](barracuda-updated-saved-playback-eq.md) |
| 1427 | Razer Barracuda V2 Pro | `65ff613d38ac06d41d654d967e8798ebbc38802b58f2f07a47fb9c558752a063` | [Reference](barracuda-v2-pro-saved-playback-eq.md) |
| 1443 | Razer Leviathan V2 | `38d79e53a4f31455ba2b1c93ec45b2e407d60fdea8a587de4331cd7508bb7c14` | [Reference](leviathan-v2-saved-playback-eq.md) |
| 1459 | Razer Barracuda V2 X | `6dc4f46043daac052e5622bf00c1fe2d3ab1b7b68621acfff15eeda48940cce7` | [Reference](barracuda-v2-x-saved-playback-eq.md) |

The product-specific mapped playback and microphone settings also refer to the relevant [headset playback enhancements](headset-playback-enhancements.md), [microphone settings](headset-saved-microphone.md), [microphone EQ](headset-saved-microphone-eq.md), [Nommo subwoofer](nommo-v2-saved-subwoofer.md) and [Leviathan spatial and centre-focus](leviathan-v2-saved-spatial-audio.md) investigations. The imported profile types and existing validation enforce the scope of each model.

The existing New profile dialog lists those stock models through the shared dropdown. Selecting a model creates a local, unassigned profile with a fresh identity and opens the existing Audio editor after the workspace save succeeds. All twenty settings records are compared against the original stock import in the Rust tests, including workspace persistence and editor navigation. Neither device access nor live processing starts from profile creation. Model-specific runtime evidence continues to govern Apply to device.

The 1280 × 800 isolated X11 native trial scrolled the real Start from menu, selected the separately labelled Leviathan V2 1443 default, created the local profile without a reference import, opened its Audio editor, and verified the identical measured settings after a resident restart. No live route started. Receipt SHA-256 `32c7129c4da8cee1869af4be125b52d90c3474cf9ad846c11c632ccb8a64ad4c`; screenshot SHA-256 `93dc05ecb3f95839080e6a846f02dcb3dd1446a62b81b01de66002bc79e63080`.
