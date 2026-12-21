# Modern Huntsman analogue saved profiles

The current Synapse product manifests identify Huntsman V3 Pro 8KHz (719, latest firmware 1.3.0.0) and Huntsman Signature Edition (728, latest firmware 1.2.0.0). Their original renderer and middleware assets were pinned by digest and loaded as isolated JavaScript factories in Chromium 159.0.8154.112. REA 6.7.0 recorded the original stage callbacks in `ev_99b384bf4e58d98a3a312b6f600d7b8639c0fc3577668151d9b550d97774a661` and the continuous Rapid Trigger and Snap Tap profile writers in `ev_b0ce6d2fde2a5279d947ba5826424fab2ccd33d6f14ec4f7ea96ff4c33d0ff60`. The middleware assignment and export sources were pinned separately.

| Product | Renderer main SHA-256 | US layout factory range | Middleware core SHA-256 | Assignment writer range | Export writer range |
| --- | --- | --- | --- | --- | --- |
| 719 | `4e8b306ff39863da11e3f45300e9d9b5e44fae12eb135213cb5fd93a0b38acf1` | `[83774, 156203]` | `a9ec5ebd3cc1cc273e92aea4da524c2e5feea435be39ed8ad7e2529adaafff41` | `QA` · `[1594611, 1605652]` | `Tu` · `[1663001, 1664605]` |
| 728 | `6e753c583f81118c302292bdeaa06ed83681d759ee6cffaecb0a3283c182d2d9` | `[84465, 140321]` | `7aa38e06aae21e936d1f9436f52ad7cfb18acaa2d77ec2bba9bc5e8dd57538dc` | `tu` · `[1263601, 1274171]` | `ju` · `[1329548, 1331152]` |

Both measured US layouts expose ordinary analogue inputs at the 102 full-size and 82 tenkeyless positions respectively. The windows and Fn rows are display-only in the admitted editor. The original factory initialises the converter with a step of 1638 raw units, a default of 19656, minimum actuation 1638 and maximum 65535. Actual original two-stage callbacks enforce a ten-step difference between stages, with a default deeper threshold of 36 and maximum step 40. Changing primary to 30 moves secondary to 40. Moving secondary to 15 moves primary to 5. The original middleware normalises each stored release threshold to the primary raw threshold minus one step, subject to its minimum. Both layers exported the changed A mappings and E Rapid Trigger thresholds with a valid original checksum twice. The measured Signature Edition Rapid Trigger UI callback emitted independent press and release values 3 and 4 and continuous state changes. The 8KHz product's original mapper and writer independently emitted and stored the same settings. Its separate Rapid Trigger widget callback remains pending.

| Product | Continuous writer | Snap Tap writer |
| --- | --- | --- |
| 719 | `Zd` · `[1776686, 1777407]` | `KA` · `[1592212, 1592854]` |
| 728 | `hp` · `[1440838, 1441559]` | `JA` · `[1261161, 1261764]` |

Original renderer Snap Tap actions for 728 supplied a pair E/F and enabled state. Both original middleware writers preserved the pair, priority and enabled state and the Continuous Rapid Trigger flag in their checksum-verified exports. The application-engine compilation boundary in this isolated measurement returned a controlled placeholder. No firmware operation was executed. Rust retains the verified saved fields and admits ordinary inputs for the corresponding model, leaving Lighting and Game mode unavailable until their separate writers are verified. Firmware persistence, special controls and physical application remain pending.

The loaded shared mapping editor's `saveTwoTapChanges` was independently analysed by REA in `ev_40a8f3c65f2461b7dac047b39b904b0e6f7fb064cd4e80cff9c063040de680ce`. The 719 chunk SHA-256 is `26eba7385477e1dda22f81c451402ea6cd743af8a4a26fae9b57d7743c63eff2`, range `[43092, 46966]`, and the 728 chunk SHA-256 is `7dd3b09901968010a4d97925f1b219ed4cb33d3638238fb03f78a8d3c60aab8b`, range `[43161, 47035]`. Running the exact callback with the original converter and existing mappings twice per model mirrored a changed primary threshold of 40950 to both layers while maintaining their distinct second-stage assignments and thresholds. This independently supports the shared primary threshold behavior of the Rust editor.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `719/manifest.json` | `5ed5bc6f5ca7fe7ff26356917544c4280e48092cc92884b9481a7d7bcbb8813d` |
| `728/manifest.json` | `e6d7242d80f6fe62cc800a62dba3355c1cd8a583dc542554f065de1d86443b08` |
| `analog-converter-runtime.json` | `ec4a6c6df4b591e8912299a06401399ee1dd0e46534df1f7cfe6372352d3121a` |
| `modern-analog-mapper-runtime.json` | `b43a61abd6a45dfe911b0e263bdb37bc60637b872118e3847abe4b994bde9430` |
| `modern-analog-shared-save-runtime.json` | `728103f80fb798e8ce251539146d6e5f9a078129003b1e616a3f77f53d192006` |
| `rea-modern-analog-shared-save.json` | `de2a6ad13e356a2b989b62109b7a413a0cc6604427597f8f5a462e310c293766` |
| `modern-analog-stage-runtime.json` | `7126e29ff52ddc928cac5b4cd49015a8f69cf243a2278bdd83e50e63e2b0c375` |
| `modern-analog-stage-exports.json` | `bb1688e1fee98b2dc85d3a773ec25f88add31194b70ca5406c156220221c1417` |
| `modern-analog-global-exports.json` | `ce88467e9ed072c5d08b016fec7dd45f963cd147bf9ef89a39d8b653b7dfcdd4` |
| `modern-rapid-ui-runtime.json` | `bc9909ace4b057a810b6d9dfe1c1f35c262297006e983a84fefb53b2e0da7074` |
| `ui-layout-runtime.json` | `3c9d01cd83403d20f188d5ca6841effd1c3be2a35675d5e903fd37e538770439` |
| `changed-analog-global-719.synapse4` | `64c23035716ee60157aa03f6a07f3ea9bb15754d86a6f81a07abf32fe0d62e06` |
| `changed-analog-global-728.synapse4` | `61796d73f9d70967bac4fd6233ea5d765a3389116bd567bdcc2fffda83547223` |

Formatting, Clippy, workspace tests and build passed. An initial workspace regression exposed an incorrect `InvalidData` error for an unrelated product, and restoring the existing `InvalidInput` result resolved it. Two isolated desktop trials imported the actual exports, changed the shared first-stage actuation on both layers, disabled Continuous Rapid Trigger and Snap Tap, checked Discard and compared the full saved workspace after resident restart. The first automated actuation selection tried a dropdown entry outside the visible scroll range. The corrected trial selected the visible 0.4 mm value. Device access was disabled.

| Desktop trial | SHA-256 |
| --- | --- |
| Huntsman V3 Pro 8KHz | `926f377d4a35ae81ad7ea336e0d8bc50c4e662a6be9865493415caa6ab6955f6` |
| Huntsman Signature Edition | `55f97090753265eeaf21b47c5b50255810cf884a1800ab71f9e2dab8d231266e` |
