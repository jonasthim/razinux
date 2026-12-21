# Huntsman V2 Analog and V3 Pro Tenkeyless saved Game mode

The current renderer exposes the per-profile Game mode editor for products 614 and 679. Its original connected widget is instantiated without the `gameModeButton` prop in source ranges `[5818009, 5818026]` and `[5722815, 5722832]` respectively. REA 6.7.0 recorded the original `changeGameMode`, toggle, focus and shortcut callbacks in `ev_9e08c329db4b7ebf665e01fb774d828b4e5a0609855ddf05e99f5f5d9335fb2f`.

| Product | Middleware build | Manifest SHA-256 | Renderer main SHA-256 | Change callback |
| --- | --- | --- | --- | --- |
| 614 | 2610211000 | `e476a44c99cea79db319a09fb4c976d88e6939b90e7cbe7e5eb5c5b480955df4` | `90c264859c815662c1ee030570d387d522fc537988933e5d21d1025c9b25cdbf` | `[5724269, 5724908]` |
| 679 | 2610210954 | `c89b60febf926c33cb8a242610f6371fe83b7ca3d0ad5773b9423b29157f7d2c` | `da8adf5d7f79145c033a5c74ea93bf7fdfeaf886998822f66e407aa36b5f66df` | `[5623061, 5623700]` |

Two isolated executions for each renderer verified enabling Game mode sets the Windows lock, Alt+Tab and Alt+F4 settings toggle independently, focus-only selects state 2, disabling clears the Windows lock but retains the focus preference and re-enabling restores state 2. The original widget emitted the same behaviour across both models. The final callback payload was passed to each original middleware writer and exported twice with valid record checksums.

| Product | Middleware SHA-256 | Game mode writer | Exporter |
| --- | --- | --- | --- |
| 614 | `569e08d31a65252f715b8aa46bf2ef7cf5ff99fb5646d40149adc9f93b31edc6` | `vd` `[1376091, 1379627]` | `ju` `[1329593, 1331197]` |
| 679 | `89fbde19b63e811a3a23310b236fd075244c95591f6bb5ee76ecfcde9eeff567` | `yd` `[1381602, 1385142]` | `Qu` `[1334812, 1336428]` |

The runtime also confirmed that products 719, 720, 721, 728, 740, 741, 742, 746 and 756 declare global Game mode through their original configuration modules. Their writers maintain a separate device-level enabled state alongside saved profile options. These products still require separate global-state implementation and runtime validation. The two legacy products now use the existing saved profile Game mode editor. The original engine and hardware task boundaries were inert, with zero physical device operations. Lighting and live hardware application remain pending.

| Artifact | SHA-256 |
| --- | --- |
| `legacy-analog-game-ui-runtime.json` | `064b439f3dab870fbff2632ff6c35376bdf6ed07f25877270f25b4d56a30b4ed` |
| `legacy-analog-game-mode-runtime.json` | `27ac5f5f9dc14f97fe0e81a052467695c40f288dbfe8861493e2b31715cee549` |
| `rea-legacy-analog-game-ui.json` | `e005d3f2730404f5aef7fe82ba066d33177b402aea3e71a0594430c2915bbfb7` |
| `changed-legacy-analog-game-mode-614.synapse4` | `514fd63f6baef299f800969810c97090cc43ac0459ec1cafc44aec3ed0b12106` |
| `changed-legacy-analog-game-mode-679.synapse4` | `d7b570eb6c6b6a4f86d90d8aba59ecabab3df46f4780d65af57043e89ef7463d` |

Two isolated native desktop trials imported the original exports, verified Discard, saved Game mode off with the retained focus preference and shortcut options, restored the enabled mode, and verified persistence across a resident restart. USB devices were disabled. The desktop acceptance receipts are `7101194434445da2be80ea24e2e19f35e28482488575f7650982d3dddce741e2` for 614 and `82bafde35833ff1bfa13163b94fa2bbc4c5e9ec341f76565c78101c6e117ae05` for 679.
