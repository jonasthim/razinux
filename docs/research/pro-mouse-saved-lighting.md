# Saved lighting for older and modern Chroma mice

The pinned original product modules declare standard software quick effects for Naga Trinity (103), Viper Ultimate (122), DeathAdder V2 Pro (124), Viper 8Khz (145), Cobra (163) and Basilisk V3 X HyperSpeed (185). All six expose Static, Breathing, Spectrum, Reactive and Audio. Five also expose Tidal. The Cobra has no Tidal selection in its measured standard configuration. The original effect author, parameter callbacks and reducer were executed twice per product. The resulting original middleware profile writes and exports retained each measured setting. No physical peripheral was accessed.

The original brightness controls and storage writer were separately executed for each product. The original slider accepts integer percentages 0–100, and setting 0 disables brightness. The toggle retains the stored percentage, including the disabled 100% state exercised in the original writer exports.

REA 6.7.0 captured the original author, reducer, selected control and storage writer source projections in `ev_1c01aaa9097c36dbaf968345fdb73287fb49afe1c5fc16521156efd2daca5128` and `ev_5e2f44158a44f4e6f1c05ef6bfa7e15e4facdaaab8d08ebe725d76f803276666`. The original product artifact and loaded renderer acquisition scope are documented in the [legacy Pro mouse research](legacy-pro-mouse-configurations.md) and [modern mouse performance research](modern-mouse-saved-performance.md).

| Product | Renderer SHA-256 | Effect reducer range | Middleware SHA-256 | Quick effect writer range | Brightness writer range |
| --- | --- | --- | --- | --- | --- |
| 103 | `1a2d36152c06d1c65e1dab7680643249d89ca90bdab150747ab8c1a408e8c982` | `[4600528,4601670)` | `055a41847e8e47d68aed1f3e50bdd8d7258be8e5df8cf29e331c1689b90710bc` | `xt` · `[1550833,1554421)` | `at` · `[1508966,1511766)` |
| 122 | `7e7981b896cbd63b7ad3e742066695372b2efdeace905f14c672587b36afaa52` | `[4568284,4569426)` | `9427304230cbe941604fb5606daa63e668b681f3e90ca5597349cfe22b6727b9` | `xt` · `[1602518,1606106)` | `at` · `[1560637,1563437)` |
| 124 | `694a757d4630e7b8d9cac538640ed8801d91b4b2d889f7facdf37eb2f0dba420` | `[4565063,4566205)` | `114230c15c2df484af2ae244d8652b07031eecbe2793250489e2fe6ed78b65fc` | `Kt` · `[1559051,1562639)` | `at` · `[1517184,1519984)` |
| 185 | `ee56eab671285511b3826c737175290499301c0bb0a65c5d86632ae99b191859` | `[4602882,4604024)` | `ff8948de4757cb07b47747f49c7504d5807e24a83bab75d950a852074b552fe4` | `Wt` · `[1563279,1566894)` | `at` · `[1521077,1523895)` |
| 145 | `7e4f81617c78022412a31e7838ef32c9482a5b04f69998be1a82238b13804d6d` | `[4548544,4549686)` | `d80f6f5040ba47ba1b275ed5bb9f6f4aaa1294307c8bbbc0fa5023a8389894e0` | `Wt` · `[1561614,1565229)` | `at` · `[1519412,1522230)` |
| 163 | `031c1d772a4b3b13dd7667f4675a12c7a5ead622b66c9a76cafff8d4ea053c9a` | `[4567986,4569128)` | `28c295a2f7e0ce33692c89877ac8bf5d39f10983a712ee541e3f5266fc927a22` | `Wt` · `[1600969,1604584)` | `at` · `[1558767,1561585)` |

| Reference family | Runtime evidence | SHA-256 |
| --- | --- | --- |
| Legacy/Pro | `ui-lighting-config-runtime.json` | `a64019a15c725dfc4c836755e689347e6e76603da1e1a76275cabebbd902eff9` |
| Legacy/Pro | `legacy-brightness-runtime.json` | `cb8451972071eb590a6826f95e1f619b98c503ca4b16559918c85177019882ca` |
| Legacy/Pro | `legacy-brightness-exports.json` | `99e4bb54eb9ac122981e79d19530d99cd17e37624df287a96a89b385dba0658f` |
| Legacy/Pro | `legacy-quick-effect-controls-runtime.json` | `5d8031e3816e0a8ad1386050c3c5728c95a2513ecea2072cdf5cddc8c8da93d1` |
| Legacy/Pro | `legacy-quick-effect-custom-exports.json` | `450dfa3acf7ac40fc6ed49a8af32d15efca6b428be3e8b5bb44be70a6ad22676` |
| Modern | `ui-lighting-config-runtime.json` | `8cd3852c8d13623dd6cd74485acd4c1f301128b731fd5d394c83c9147f09c00f` |
| Modern | `legacy-brightness-runtime.json` | `1fe79e24a7adfdeab8fe3d6fc8f0ce0be4f2f7b02af4db88ba5d9cbb56ad9665` |
| Modern | `legacy-brightness-exports.json` | `5946fbfb526503b1cf56a8263fda086cf2d120b97d669de4f5b87f6af5c4db2a` |
| Modern | `legacy-quick-effect-controls-runtime.json` | `b27fb683ad50b658536c0ed62647225f8e52ab950c6ed556f6a3150f5a8e23aa` |
| Modern | `legacy-quick-effect-custom-exports.json` | `74a38202e2a6dbc85f9e449ac6b397cfaa62f64f96c77367c157441cc46cb271` |

Rust imports and edits the recovered saved effect selection, explicit model choices and brightness. It keeps existing assignments and performance data intact. The original custom effect and brightness exports are retained as checksum-verified test fixtures. Physical Chroma execution, device-specific effect extensions, and the nine-choice Basilisk V3 Pro model remain separate acceptance work.

## Linux desktop acceptance

Six isolated Rust desktop trials imported a reference Spectrum profile, saved a custom Static colour `#2468AC` with 25% brightness, and verified the complete workspace after restart. Each trial checked the measured effect choices, including the Cobra without Tidal.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 103 | `94c181af5e6f3cf67ea13feb6eb8807d115d198bc3002627032c5b761cbd787b` |
| 122 | `16e23c8569cde3d41a1aaf449c8e3bcd7ddd9aa4f967f30189b116f8699e5674` |
| 124 | `38d65ba4090f9ad7c161bdc0a04277035b44c8b63a69445e241633cf8ccab8fa` |
| 145 | `2451f6e21ad97decd848fb317d152c66871717b7a9a5df2b69d9ac8e64cb29b5` |
| 163 | `ca230441671c95c9a5fbb5d86af12a545dc7eb85cb90dcb7944dff90e5c17b03` |
| 185 | `3fccebed3f728adc0eb5b5ae2c336332b3f31bccad6ae301d9910e56b8f78b97` |
