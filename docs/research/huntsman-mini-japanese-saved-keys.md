# Saved Japanese Huntsman Mini keys

Official product 617 middleware build 2609301509 has its own manifest and current renderer. The original source includes both a fallback geometry module and a specific Japanese layout selector. REA 6.7.0 recorded the selector, the Japanese geometry and the loader in `ev_a4c35ef6e54777928e1c4bf3ec84b53cad9fe59959fb7d601def92f4fd789486`. Original mapping and profile writer evidence is also retained in `ev_b1e68ff18d573d9823dbe7423a3fb90dbce5944ff7ee9a1403b5275875e4ab5f`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| Middleware manifest | `4a6d9897960166073cc82469565253f1e7c1f24908079832794b8e280161c52a` | Build 2609301509 |
| Middleware main | `250d957bf8bd8058ba057df5702bffd3b99934d738aa8c6f9b435708da21f643` | Module 26061 · `[141522, 173002]` |
| Middleware 6737 chunk | `5e4de807264b46cced1a844c41c9e5667e2fdea5589e95363675e1b5b5107606` | `eu` · `[1589608, 1600244]`; `yd` · `[1702705, 1706245]`; `Qu` · `[1655915, 1657531]` |
| Renderer main | `d7e03691a30980d752240e5455c8c4886ec77a1072085fb342b41c869c28129f` | Japanese geometry `[151855, 191865]`; selection `[191866, 191922]`; loader `[4466569, 4466873]` |

The original renderer's layout enum is 12 for Japanese. Running the actual webpack factory and layout-selection function twice produced the 65-control Japanese layout, including 63 ordinary inputs. The fallback layout has nine differing names, explaining the earlier mismatch with the middleware templates. The selected Japanese layout agrees with the original middleware template input names and HID values for the tested special keys, including Yen (137), Muhenkan (139), Henkan (138), Katakana/Hiragana (136), and Ro (135).

The original middleware assignment and export writers generated checksum-verified stock and changed files twice. The second captured run exercised the actual selected layout names and persisted twelve additional disabled inputs on the base layer. Each came from the original middleware template, including both Ctrl keys and the alternate punctuation labels. The Razinux geometry follows the original measured boxes in quarter-key units, including the Japanese Enter overhang. Japanese conversion labels use readable romanisations in the existing desktop font set. Both layers, linked macros and common Game mode settings are backed by the verified saved exports. The original executions were isolated from hardware. Physical application and saved lighting remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `compact-and-basic-keys/japanese-keys/layout-selector-runtime.json` | `d4d35cf596a90f68d8a190590fa1d968f67a208e1e2de661751fc5154389dc38` |
| `compact-and-basic-keys/japanese-keys/japanese-selected-exports.json` | `c03f86c66cdbd64c948a521e9ba355390f959ec802e76423e27ea62f153377e6` |
| `compact-and-basic-keys/japanese-keys/japanese-geometry.json` | `4379be4c0a04a50caa136f6817be7cf4c72c02b1cbdbad552ced6a7be1aaef8d` |
| `compact-and-basic-keys/japanese-keys/rea-layout-selector.json` | `38b936d653287821afc983469e85ee7361f02c04d0d22450db430a9fd6cfd782` |
| `compact-and-basic-keys/stock-profile-exports.json` | `aaea18bc0b03188dbd4a1708a1f79353fd8fa10cd26bfb86d63df7e015eac67c` |
| `compact-and-basic-keys/changed-keyboard-exports.json` | `a1595cf5e7853ee23d05797a209c6b39d0b390a2b60f385263b78f75740953af` |
| Isolated Linux desktop receipt, product 617 | `3c225663287f0fbdcc0e641d7e40eb7c6064bb7a84b32ce3dce348f2003b02c6` |

The isolated Linux desktop trial imported all sixteen saved assignments, saved Game mode from Keys, reset the base-layer A and Muhenkan assignments independently and preserved the second-layer mappings, other saved keys and macro links through resident restart. Device access was disabled.
