# Saved lighting for the further Ornata, Huntsman and BlackWidow products

The [saved key and Game mode investigation](remaining-digital-keyboards-iii.md) records the current original manifests, middleware and renderer entry scripts. The original lighting constructor, callbacks, reducers and writers were recovered from those same pinned artifacts. REA 6.7.0 recorded the brightness paths in `ev_2eb2f30c65c6753f19725cd47f32dc5ec1195277f0d868451ee70f8341305d9d` and quick effects in `ev_1448313867da00680fc74c513bea7c50dbe84121864d973b13639c938d29f33e`.

| Product | Renderer SHA-256 | Brightness constructor | Effect selector | Middleware SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- | --- |
| 660 | `002d589678c1e9cfb529cb15ab4727280fa6b49991f393fc0a446a8f4af03c94` | `[5776354, 5777329]` | `[5867265, 5867456]` | `e1951c987b10f73cbb8bffd9b49d287391573cbe734404791b428fc497d88ee8` | `NA` · `[1562209, 1566090]` | `Ou` · `[1621709, 1624575]` |
| 673 | `a346db3925a3a77bd74ba8e7af977e209e94d42a6250f87d6c2375db02f266e8` | `[6014467, 6015442]` | `[6105378, 6105569]` | `b1adf5274a50ff388fb34daefdad0912e7fb32fe4e50c7aad80c8ae29cf1e78e` | `NA` · `[1562188, 1566069]` | `Ou` · `[1621688, 1624554]` |
| 674 | `7b2d123f3fcc57f4cb6f8c80237be8ff1d1120a0e3626d8ba1b84856058926a4` | `[5897833, 5898808]` | `[5988732, 5988923]` | `ba81911a7b5d0c639c2d0b6304b46a448fb0313dff726d7c9178ade6ce63cf06` | `NA` · `[1562291, 1566172]` | `Ou` · `[1621791, 1624657]` |
| 689 | `d8ea93361c30d3aca8f481f74d2beda6464c0d120a19b483f5773d0bb843e720` | `[5296897, 5297872]` | `[5387003, 5387194]` | `6a3292e03328f4271b1b4e247b8889965d223fb7da8cb8e6ed0ccfb9c2ec99c9` | `NA` · `[1562383, 1566264]` | `Ou` · `[1621883, 1624749]` |
| 2596 | `363739e11fcbb980f9400d73e168a8816a0a255c5b9841a9f834e856a567c176` | `[5521769, 5522744]` | `[5611880, 5612071]` | `e4fb32509e8844c020ffd05db992da06b630dab9abad3ca4f927c06bb1e39c9f` | `NA` · `[1241156, 1245037]` | `Ou` · `[1300656, 1303522]` |

The original brightness callbacks ran twice, producing integer slider and switch events for 25%, 0% and 100%. The original middleware writer reproduced enabled and disabled states independently of the stored level. The original export handler generated checksum-verified disabled-100% profiles for all five models.

The original effect selectors and callbacks expose different choices for each product. The reducers, middleware writers and exporters reproduced every measured selection and parameter update twice, generating checksum-verified profiles.

| Product | Measured quick effects | Original selection and parameter events |
| --- | --- | --- |
| 660 | Static, Breathing, Spectrum, Audio Meter | 10 |
| 673 | Eleven standard digital keyboard effects (excluding Wheel) | 37 |
| 674 | Static, Breathing, Spectrum, Audio Meter | 10 |
| 689 | Twelve standard digital keyboard effects | 40 |
| 2596 | Twelve standard digital keyboard effects | 40 |

Razinux exposes each model’s measured effect choices and parameters in saved profiles, preserving ordinary-key assignments and Game mode. It keeps products with the same display name separate. Physical application, per-key layers and real audio or screen sampling remain pending. The runtime captures were isolated from hardware.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `third-lighting/legacy-brightness-runtime.json` | `16b55d68295a7fc7d56013bccc33fdae902330a6cc7b891fdd258acd53d4c172` |
| `third-lighting/keyboard-brightness-exports.json` | `89afe373b96163db1037b630f7d12811a9353c37291474c4bb134a5c9ea7794a` |
| `third-lighting/legacy-quick-effect-controls-runtime.json` | `6df8d098e999b8ad150cdb642c64f7dda2c621a06c62506833f92c135590bc72` |
| `third-lighting/keyboard-quick-effect-exports.json` | `1ab499ca590539b38564ddb672ed38e7344d0a9258b471e379ae65fb5e8efd42` |
| `third-lighting/rea-brightness.json` | `a16b76dc8b1b3f98cedf852bd8b2b120676a6e5b67d889b86d5e1e012e07b235` |
| `third-lighting/rea-effects.json` | `3a4d776256cedc408ee8ec0f03856a5338e369dd5dcb6a8c997a9743c3c83d34` |
| Isolated Linux desktop receipt, product 660 | `e6a3528a93a4e8f85c2ca7e40bd47c19e9203fe73307ab496dae6912742c61e4` |
| Isolated Linux desktop receipt, product 673 | `03d21b8a1e74b1315cd8932c91428a72942d37afddcce6b1e018a19e2232a87a` |
| Isolated Linux desktop receipt, product 674 | `b64470108a4a6dbe7e26c88dd441baee061ee9ef8804a92910f5d6541c6a9d3b` |
| Isolated Linux desktop receipt, product 689 | `a79796b8fecf8366a519e6650713ec09c4f8a8575ff9411a76db8d9f9ff7331d` |
| Isolated Linux desktop receipt, product 2596 | `fdf171d2d5898da65ed8de147334ab00b0e8b05ac00e9253d5716af76d636a03` |

All five isolated Linux desktop trials verified import, explicit brightness save at 25%, preservation of other settings and resident restart. Both Ornata V3 X products saved Audio then Spectrum. Product 673 saved Wave Left and Screen Bottom. The two tenkeyless products additionally saved Wheel anticlockwise. Device access was disabled.
