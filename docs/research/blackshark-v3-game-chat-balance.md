# BlackShark V3 game/chat balance

The six measured V3 and V3 Pro reference renderers use a balance slider from 0 to 20 in integer steps, with 0 favouring game audio, 20 favouring chat audio and a factory default of 10. The original component and range input were executed twice per product. The callbacks emitted changes on mouse release and the reducer produced `ON_SET_GAME_CHAT_BALANCE_VALUE` events with the numeric balance. The original custom storage event declares `Storage_Global`, but its own writer updates the selected profile's `gameChatBalance.balanceMode`. The original generic dispatcher called this custom handler and the original exporter wrote the edited value. Razinux supports the measured exported setting and validates the integer range. The existing playback and microphone settings are retained.

The AudioValkyrie protocol helper uses request headers `5c 00 00` for read and `dc 00 01` for write, with one-byte responses `5c 01 01` and `dc 01 01`. The exact inherited general-message encoder and parser were exercised with inert synthetic responses for both route markers in all six products. The new Rust codec matches the request bytes. A setter acknowledgement does not constitute device readback. The physical receiver routing and applied balance require separate device-level validation.

REA 6.7.0 recorded the renderer, storage and packet projections in `ev_b2fdc9fd5713729450e879302267025f176b6b9080ae937ee1e83e034e6870c1`. The pinned manufacturer build and renderer/middleware SHA-256 values appear in the [BlackShark V3 playback enhancement investigation](blackshark-v3-saved-playback-enhancements.md), and the lazy packet chunk hashes appear in the [microphone transport investigation](blackshark-v3-microphone-transport.md).

| Product | Renderer, slider, configuration and reducer ranges |
| --- | --- |
| 1398 | `[5251571,5252896)`, `[5249962,5251531)`, `[4670562,4670570)`, `[4934538,4934964)` |
| 1401 | `[5238067,5239392)`, `[5236458,5238027)`, `[4670354,4670362)`, `[4921052,4921478)` |
| 2638 | `[5238965,5240290)`, `[5237356,5238925)`, `[4670871,4670879)`, `[4921932,4922358)` |
| 2641 | `[5236243,5237568)`, `[5234634,5236203)`, `[4758268,4758276)`, `[4919292,4919718)` |
| 4124 | `[5236868,5238193)`, `[5235259,5236828)`, `[4758605,4758613)`, `[4919899,4920325)` |
| 4126 | `[5236169,5237494)`, `[5234560,5236129)`, `[4758200,4758208)`, `[4919218,4919644)` |

| Product | Middleware custom event and validator | Wired getter/setter | Dongle getter/setter |
| --- | --- | --- | --- |
| 1398 | `[1404609,1405836)`, `[1405848,1405901)` | `[5150,5384)`, `[5414,5671)` | `[5155,5389)`, `[5419,5676)` |
| 1401 | `[1404614,1405841)`, `[1405853,1405906)` | `[5150,5384)`, `[5414,5671)` | `[5155,5389)`, `[5419,5676)` |
| 2638 | `[1404609,1405836)`, `[1405848,1405901)` | `[5158,5392)`, `[5422,5679)` | `[5163,5397)`, `[5427,5684)` |
| 2641 | `[1404614,1405841)`, `[1405853,1405906)` | `[5158,5392)`, `[5422,5679)` | `[5163,5397)`, `[5427,5684)` |
| 4124 | `[1404609,1405836)`, `[1405848,1405901)` | `[5154,5388)`, `[5418,5675)` | `[5159,5393)`, `[5423,5680)` |
| 4126 | `[1404614,1405841)`, `[1405853,1405906)` | `[5154,5388)`, `[5418,5675)` | `[5159,5393)`, `[5423,5680)` |

| Evidence artifact | SHA-256 |
| --- | --- |
| `rea-valkyrie-game-chat.json` | `f8fab90370728004788dddcf1b7ee0d5763408ceb78969874a64a1a0ea055143` |
| `v3-game-chat-renderer-runtime.json` | `61e555ff953a3bb226e5f6d8ed23b06709a2aeeb876a7983ad60c3eaa9f0d8b4` |
| `v3-game-chat-exports.json` | `8c3b2993e307ae263e0ef46c56bd46e235dcb92170e407df841a2b94c7198649` |
| `valkyrie-game-chat-packet-runtime.json` | `8f363687324e3123a6e9b82e2a7d93ddb43f28f7eb3ad3e0e5cea2993c5f231b` |

## Linux desktop acceptance

Six isolated native desktops imported the measured stock profile, edited the game/chat balance, verified Discard and saved the selected value before restarting the resident and GUI. The existing playback and microphone settings were retained. All twenty combined desktop scenarios for the 0.1.90–0.1.94 changes passed.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1398 | `9c9526d1da99d779e07334ec0e4ce4396338c786a2bd9e4966f0019729c3d109` |
| 1401 | `a887be063d5f065b58d76f2b74235b356bbb414799cf7a9b381baf398b0a4a5f` |
| 2638 | `c179dbbebe30758666c5925fa7fec190cde77f96eb0bee39c84baebdd27785ec` |
| 2641 | `dd8fbdc7d181b87985c8ef0a2ceb089a0061c979ca9c8583833480520a52393d` |
| 4124 | `4d0d7ad2acf3c0cb5765b3a38edccf425061fb98db118e2bcfe34e0ce93cefe6` |
| 4126 | `fa35439a231783cc6e3bf98f3183115f8090421ad0e965dcefde30846bb6c555` |
