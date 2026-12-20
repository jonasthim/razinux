# Viper and DeathAdder saved button assignments

## Pinned reference

The three products use the pinned December 20 middleware builds identified in [Legacy and Pro mouse saved configurations](legacy-pro-mouse-configurations.md). The same document records the manifest, main file, native driver hashes and REA driver entrypoints. This investigation also acquired the UI lazy chunks through each original main resolver. REA 6.7.0 analysed the original mapping factory, renderer authors and profile navigation projections in evidence `ev_6d90a06d0141b17f0d7908f26cefec4210d280e321b550ca3d550c227ecb19bd`.

| Product | UI layout module 1368 range | UI main SHA-256 | Executed runtime SHA-256 |
| --- | --- | --- | --- |
| 122 | `[116679,121044)` | `7e7981b896cbd63b7ad3e742066695372b2efdeace905f14c672587b36afaa52` | `9a17c2ec74b94fd5ae77272274e0fdda44d9350241c7fda034533618120e1a23` |
| 124 | `[114259,118673)` | `694a757d4630e7b8d9cac538640ed8801d91b4b2d889f7facdf37eb2f0dba420` | `292be7c3b3c3e70304c51b76bac09e23fd904d83913b4f47f355de0088dbbe2b` |
| 165 | `[106490,109953)` | `05363a0864c005afe4c56fb7babe5e353558cbf7e8e6f58e64a574571e0c2f35` | `12966dd9335bb4e67f4a736a6125911ce764361700c3d40720ce5055110b7720` |

The original renderer function and module ranges below are half-open offsets in the acquired scripts. Each function was invoked from the original module in an isolated Chromium replay with the Electron bridge inert and network blocked. The middleware mapping writer was recovered statically.

| Product | Function | Middleware chunk SHA-256 | Range |
| --- | --- | --- | --- |
| 122 | `Ht` | `9427304230cbe941604fb5606daa63e668b681f3e90ca5597349cfe22b6727b9` | `[1598187,1602518)` |
| 124 | `xt` | `114230c15c2df484af2ae244d8652b07031eecbe2793250489e2fe6ed78b65fc` | `[1554720,1559051)` |
| 165 | `Ht` | `3aac28d890151472392576e2638153189c3245997f6d6e3c21510c5d94ccb79a` | `[1597630,1601988)` |

| Product | Renderer module | Chunk SHA-256 | `saveMapping` range |
| --- | --- | --- | --- |
| 122 | `MapHyper.2de576b5.chunk.js` (4918) | `2f754bb31825b0d991c02e5a4af08ec8e57f7e747d007ab969d111134e3e2153` | `[747,1011)` |
| 122 | `MapKeyboard.f8abdc1a.chunk.js` (6223) | `d2a84bbb1425b43e9985cf59616a75d46e013858597eb2ed196748aa1d50d7d0` | `[6321,7014)` |
| 122 | `MapSensitivity.101ba719.chunk.js` (6903) | `08e584f5dab6cfadc9d82ceb35c4c34f07144e8b74a0331b453a6f617691dad1` | `[3942,4120)` |
| 122 | `MapMedia.21338ec2.chunk.js` (7068) | `3c0b2e7f0821c621eaa991663bf4e609ccc6cbfcc23e6f86df08c8d61e7ac08a` | `[2112,2323)` |
| 122 | `MapMouse.6166a118.chunk.js` (9119) | `6adc0baecc825b7993179fd1e1014cbcdc45d7c2e3783f422423068f51ae32c9` | `[4955,5254)` |
| 122 | `MapDisable.9375c111.chunk.js` (6764) | `503101f378829767c05c2f77b34c31428208d57922303b38459456cae25a8d89` | `[728,901)` |
| 122 | `MapMacro.2b97ca30.chunk.js` (2508) | `f6682aabfde2837de1e88cf765fc8c0327e05369acc6b2ddd29913aa45b67004` | `[4521,4727)` |
| 122 | `MapSwitchProfile.703e9210.chunk.js` (8361) | `47a2cf5230833c9ebfb3ac7e1947e58cd573596e8cf04b2cc600950bf461f9c0` | `[3810,3999)` |
| 124 | `MapHyper.760391cc.chunk.js` (4918) | `a5e0f3d668f4079f12fe53dce922ae0aee03eddfcce211565d19c08ffe52977e` | `[745,1009)` |
| 124 | `MapKeyboard.4510aa8b.chunk.js` (6223) | `a7fe3283647479a5046802274bd06e71b6f8d25e1336e11d28be195b92ba0a49` | `[6319,7012)` |
| 124 | `MapSensitivity.85aa05e7.chunk.js` (6903) | `5c660ac8210a645e4837c12a8e9cda321dd525af896907107552af1cb3c00514` | `[3940,4118)` |
| 124 | `MapMedia.9b47c383.chunk.js` (7068) | `4fb2716ea9fdfabb5012ea1e74a5d07ff3b42c7272371dc0fabdcd58a2a59fc5` | `[2110,2321)` |
| 124 | `MapMouse.b07b6e49.chunk.js` (9119) | `fcaaf6cb32963ddce77fd20e36b9bd7bde7030263383625d488d571243de6353` | `[4953,5252)` |
| 124 | `MapDisable.5d884584.chunk.js` (6764) | `9c431ba2e0fb35c70d2aef6719355445b3abe2c232f0f6ed9a719529898ebbab` | `[726,899)` |
| 124 | `MapMacro.b353553a.chunk.js` (2508) | `54a4e3377a53e39c4497dfbeac03dbc8b18f210746535938a0f0424de18971d2` | `[4519,4725)` |
| 124 | `MapSwitchProfile.7fcdcc9e.chunk.js` (8361) | `be0a30ca2277715962ee902c8c8310c62c919b6269cc08b9a69012f95e29e9d5` | `[3808,3997)` |
| 165 | `MapMedia.128eba89.chunk.js` (7068) | `0591c1433f2a0be4a8f968c0ddda1ee42fcd46f36273c2c516ec186b477ff2ce` | `[2109,2320)` |
| 165 | `MapHyper.66434a99.chunk.js` (4918) | `512e80230879900cc440a59cb71d2f127402414368ac537268b41e55f4138621` | `[744,1008)` |
| 165 | `MapKeyboard.2740e06c.chunk.js` (6223) | `0a3aebda3dec76fd6a3f04a9e63e2b25908b236c77446ce15e7d19c135770c38` | `[6317,7010)` |
| 165 | `MapSensitivity.c080599e.chunk.js` (6903) | `8e54fbe83b19c061c3919d60bc04f59ca3e6cf959bbbed2d60948b93509cfb0e` | `[3939,4117)` |
| 165 | `MapDisable.7e708444.chunk.js` (6764) | `9b3d6fbc6b8a3db4b61ca61ae4cd57261b079251e62bce183a9e9d7979e23951` | `[725,898)` |
| 165 | `MapMouse.a3f55ae0.chunk.js` (9119) | `228b3f2d2d94b763dbd038dffc2d5114baba04c245486bdb6c7956a24035437d` | `[4952,5251)` |
| 165 | `MapMacro.7f2bd650.chunk.js` (2508) | `3d53e7da789f7bf7bf9cc22e0d3a1097948da5bb6580c87221c6e3f5d465e3ea` | `[4518,4724)` |
| 165 | `MapSwitchProfile.42619b84.chunk.js` (8361) | `7dec2ab74c975143735a34cfcf96ba3ac2187db76d3fdae32c30d3bd2913bc3d` | `[3807,3996)` |

## Measured behaviour

The two runs per model returned identical original factories, button layouts, mapping output and profile exports. The Viper Ultimate declares distinct right-side inputs `DKM_M_03` and `DKM_M_04` in addition to the left-side buttons. DeathAdder V2 Pro declares two DPI buttons and an underside profile button. Viper V2 Pro declares the underside sensitivity selector. Each includes the ordinary click, wheel and side inputs.

| Model | Inputs per layer | Repeat eligibility for mouse functions |
| --- | --- | --- |
| Viper Ultimate | 10 | Primary, secondary, wheel click and both pairs of side buttons |
| DeathAdder V2 Pro | 10 | All except wheel rotation |
| Viper V2 Pro | 8 | Primary, secondary, wheel click and left-side buttons |

The reference supported once, repeat and queue macro playback for wheel rotation. Other buttons offered those three and toggle and while-held playback. The original author generated a repeated mouse action, keyboard chord, paired layer hold, disable, media, sensitivity cycle, linked repeat macro and profile navigation. The Viper Ultimate fixture additionally uses a right-side key assignment. The DeathAdder fixture additionally disables its underside profile button. Profile navigation exposed next, previous, cycle up, cycle down and specific profile. Razinux supports the four relative choices. Referenced profile and lighting identities still need mapping.

Each profile was saved twice using the original middleware export and checksum implementation. Ten authored mapping rows were retained for products 122 and 124 and nine for product 165. No physical device was connected to the replay. The actual Windows reference process has yet to confirm loading these exact renderer assets during connected operation.

## Retained receipts

- `mapping-factory-replay.json` · `062db0ca505f057dba09abfb77f5a2f1f5f45ae52226dfa3a30ec5911cec18fc`
- `button-layouts.json` · `4391f56d0b715b15207fcea864acaa1c717f2ea410e84f0879aa277eaf3b1860`
- `button-options.json` · `e38222f340cd6ab096a67b4d0b76e5cedee68f741a1d61501c20ee7be6eff07b`
- `button-authoring.json` · `84085525ac11f83b4b136f28c4b8cd7b55ccd345ee73ec825f892bc3c90be0bd`
- `button-profile-exports.json` · `e316886bb901c6f53a78bf2d4bfe19b18f956732153f426e8a5da5ef07b3d184`
- `lazy-button-acquisition.json` · `80234119ed12442afdeceffbd9719237092e0c4df9ab37b16b0bdc7303d0942e`
- `profile-switch-acquisition.json` · `e5d84778dc84ab11c4775dfd1b2a049b149c082c6184039635239a79e6935c5e`

## Linux implementation

The saved profile importer and Buttons editor use the measured model-specific input sets and original defaults on both layers, and retain supported mappings and macro links. The original line drawing is mirrored for the Viper Ultimate right-side markers. The independent Rust fixture tests exercise the original exported profile documents, reopening profiles, paired layer restoration and validation of unavailable input and repeat values. The physical button report and firmware application paths remain unverified for all three models. They remain unassigned to local hardware.

