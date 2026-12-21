# Saved playback equaliser for the updated Barracuda Pro and Barracuda 2.4

The current separately pinned product definitions for Razer Barracuda Pro (1411) and Razer Barracuda 2.4 (1412) expose standard and esports playback equaliser banks. Their current catalogue manifests use build 2611120910. The entry renderer routes resolve to different lazy chunks. The original page callback projections, equaliser bounds, middleware storage writer and profile exporter ran twice in independent offline Chromium contexts. The renderer declares 25 steps from −12 to +12 dB. Both products preserve the opaque Fortnite identifier `fortnite`.

REA 6.7.0 recorded the original factory, renderer and storage projections in `ev_13e6f285115d625f55ecade6a7a4215bf7d7c16568876f8ab547ffd1691fe053`.

| Product | Middleware manifest SHA-256 | Main renderer SHA-256 | Lazy route range | Bounds range |
| --- | --- | --- | --- | --- |
| 1411 | `2fbf1d333c55a5808a736d6df76b8efbf6f77ee5f2ddea80a38ba89363703e4c` | `7dd1b9ae80b0a2eeaa88aa37e48be866781e5cf9f5f9cabc9fa20330dce58b20` | `[2676247, 2676338]` | `[1624098, 1624138]` |
| 1412 | `598acbe48b95f6b3d44253970bf19ed28512a029104ceae26ee424e2993afeb5` | `d41ea47a7002ef03c3060b42faa9b1632737e711d9ddfef0f706542a65627639` | `[771471, 771560]` | `[396194, 396234]` |

| Product | Lazy renderer | SHA-256 |
| --- | --- | --- |
| 1411 | `627.21c2770d.chunk.js` | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` |
| 1412 | `980.69492ca4.chunk.js` | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` |

| Product | Middleware writer SHA-256 | Export writer range | EQ storage function range |
| --- | --- | --- | --- |
| 1411 | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5` | `[1673479, 1674712]` | `[1261477, 1262172]` |
| 1412 | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671` | `[1537641, 1538874]` | `[1895649, 1896344]` |

Razinux admits and edits both banks and their selected preset, default and current gain data through the existing saved Audio profile editor. The original 1337 and 1339 variants remain independently mapped. Other saved audio controls and physical endpoint routing, device application and DSP equivalence remain pending. The original callbacks were evaluated in isolation without starting the complete vendor application or operating USB.

| Evidence artifact | SHA-256 |
| --- | --- |
| `updated-ui-route-chunks.json` | `fe2de8a34921626e7a416420b594049eda637e975cd7c3a363ea5763db812e26` |
| `updated-ui-chunks-acquisition.json` | `f606f93a60b5a2e2795d48551f446644c61b386abab02d72987e3e8c562aed7d` |
| `ui-eq-bounds.json` | `58f7e4d5e6b65af48ad89a5be3f739cda5bed18f5707a8d6e8617078503b378a` |
| `stock-audio-exports.json` | `53356f30ddf93183345aa290c90b55cbcc555599d93f019fb79f360bcda39a51` |
| `custom-audio-exports.json` | `c368a2543df26eacffef32c49291ad3b6098d4bf8217cacd0a2ead615521c913` |
| `eq-editor-runtime.json` | `0ba979bbefe2506f157595eb96422b6aff62c254ceac3a888040179a1173d32b` |
| `edited-audio-exports.json` | `e7a9d754fa817070491d545218d295975ac486a76f69e5ced2fb0334f9caf279` |
| `rea-playback-eq.json` | `13dd43166b6f45c7f81bd92744d6c64eae38abc00529179feafb69774a971151` |

The isolated native desktop imported the Custom profiles, selected Movie, flattened and restored it, edited the Esports CS:GO band and confirmed both banks persisted after a restart. The 1411 scenario was rerun after the OCR harness misread the visible Stock profile title.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1411 | `2ab5dae810739d10590b6af10ba378e7303659198b9f544043e999d6333dd3c4` |
| 1412 | `c556c08897f9989f37eb0dbde50acb74cea7afeee31d43e27a840cd7d30691d7` |
