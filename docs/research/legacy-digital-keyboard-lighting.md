# Saved lighting for seven legacy digital keyboards

Current reference artifacts and product identities are pinned in the [legacy digital keyboard investigation](legacy-digital-keyboard-family.md). All seven middleware registrations declare `deviceUI.config.brightness.hasTwoMode` false. The original slider and switch callbacks were executed twice per product. The original storage handlers preserved the recorded 0–100 brightness events, including the independent disabled 100% setting, and produced checksum-verified profile exports. The renderer effect choices, control callbacks and reducer replay produce twelve standard effects with horizontal Wave orientation. Each model generated 40 checksum-verified exports covering effect selection, Wave and Wheel direction, Screen areas, custom colours, random colour, duration and audio gain.

Huntsman Elite (550) remains pending. Its pinned split renderer selects the default setup route from chunk 8677, then the ready view from chunk 9792. The second tab lazy route requests chunks 8535 and 1912. The original main resolver returned `static/js/1912.undefined.chunk.js` for the latter and the official endpoint returned HTTP 404. The route evidence SHA-256 is `2545f698cdfaaba6beac1a1b4bc800dc5ecfb9bdc616bba31f0e3960ea29cbaa`. The current reference lighting view requires another acquisition or runtime observation before admission.

REA 6.7.0 recorded the original brightness functions in `ev_8db66c8a05eb11be91753643b2758b403f6f6e32e5440750fe60a60165bf343b` and effect selectors, callbacks, reducers and writers in `ev_0a27ccf7b42fc0316199684ff76169cc16d5d40d8688b6f47f81aedb2133fb21`.

| Product | Renderer SHA-256 | Brightness constructor range | Effect selector range | Middleware SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- | --- |
| 515 | `dc194179f064b0f2d8c0ca7c0a53252da90630c6b3829b1ea146818e22f1ec86` | `[5630838,5631813)` | `[5721754,5721945)` | `4498c6235a9ab5f21425ee335cb3ef91ec0ea0d20efc981900855442b44bf5e8` | `Vc` · `[1578401,1582281)` | `Mu` · `[1637990,1640858)` |
| 521 | `350134b52c5f723652e924f024b1a2574819196b34694de8d2f7058f182c8f82` | `[5269453,5270428)` | `[5360364,5360555)` | `5381d9f20b250365c23fc83d5e093f3de54ffc33e8a1fcf9d0c7e5c0a7d8d6a9` | `Zu` · `[1588658,1592577)` | `Wc` · `[1648747,1651654)` |
| 551 | `e5d1429989482a8eeb8ba98e1c6f14888364dee5fa7ce9aec7a0e3d8d494e32b` | `[5542998,5543973)` | `[5633770,5633961)` | `ec75b8398cf608d2b8617310017230fef2b0ba77812b29d49e4a6126f862e094` | `NA` · `[1562166,1566047)` | `Ou` · `[1621666,1624532)` |
| 552 | `547067302ff0d95970e491bed22e15f31d09f5a5e609d150a789155b4f35af4c` | `[5464560,5465535)` | `[5556803,5556994)` | `df64bbf34045b90d99eae2f6228d354523036743a7a07d75b54ba84f33560641` | `Zu` · `[1588670,1592589)` | `Wc` · `[1648759,1651666)` |
| 579 | `6b4ed1817750d3100f321f394a44cf2997c2c6ead8096bf5fad0a8f89fe9387b` | `[5449794,5450769)` | `[5540956,5541147)` | `0b084d9303333526e26ac4df0f61d7b4b5cfc163c8f0ec856d91543a7fc6b8bc` | `NA` · `[1562174,1566055)` | `Ou` · `[1621674,1624540)` |
| 605 | `b51b487f9330097412dd6c3866074144e2b07b54cb3b94ce5d18d62bbe301d62` | `[5849645,5850620)` | `[5940556,5940747)` | `fe7865a6450fc189b85f11f662f9ed4af04957794c839ab207d2581799c71df0` | `Zu` · `[1588654,1592573)` | `Wc` · `[1648743,1651650)` |
| 606 | `18251e8eeda90e468aa084424fe578755db9c6a189d061a49def50cc09e1881a` | `[5677795,5678770)` | `[5770038,5770229)` | `50012f61e5d1c8c501f2281d539ee469414fba404c53698e244b5c93e8c09df6` | `NA` · `[1562360,1566241)` | `Ou` · `[1621860,1624726)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `a0ba63032907fc7c324cad109ca5b5bcee1be878b48f482b6f57a39d4b3192e2` |
| `keyboard-brightness-exports.json` | `f441c7d128c67b2f314b37f2848a084412439e6653f87c08a1f5741f6991bdd8` |
| `legacy-quick-effect-controls-runtime.json` | `61d289ef091b52e3f07d0695c7d5a7a25626e7fd82ebdae522eba5f3f25eda0a` |
| `keyboard-quick-effect-exports.json` | `d989c6edf2e82ef767b14b5fd248b306b4585a76a3deb6d09e5abc88ccdb99f5` |

Razinux exposes the saved brightness switch and integer slider and twelve measured quick effects for the seven admitted models. Saved lighting edits retain keyboard assignments and Game mode. Per-key effect execution, screen sampling and physical application remain pending.

## Linux desktop acceptance

Seven isolated 1280 × 800 desktop trials imported a disabled-100% original profile, enabled brightness, changed the level to 25% and saved Wave Left, Wheel anticlockwise and Screen Bottom. Each trial compared the complete workspace and reopened it after restarting the resident.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 515 | `fbaaa662d27d00e656e745df282c932d3c77ef69ef28a1e4b510863995bbc0f3` |
| 521 | `752a1895cde71d94eb89f056c753dd517d8ac557279cffb4107c9c9de2a1c5bc` |
| 551 | `8975f266f739abb1ae29ab5046af8973e8dcbe7d0a68ff7d9eac4e57a58b57e3` |
| 552 | `7199cc19eda1e7da2b3ef0272e9f158a5bd97749585678b7c4d77e92bc040d96` |
| 579 | `cc0a13914b1567865ef8ccccd9e5551b88e37e97bcdbe53ec5a676596938a9be` |
| 605 | `8e71e14edb37165ede8ba5426e284836be67d0d9a4a34353e55cd6bdcb4dbcba` |
| 606 | `347fa3c1f634459bdd3b4f6bfdcdd3dad39f49f910d6f197605e4ab0086b674e` |
