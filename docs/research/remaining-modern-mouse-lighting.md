# Saved Lighting for seven additional modern mice

The current reference middleware and renderer were reacquired on 20 December 2026 as documented in [newer mouse Performance](newer-mouse-performance-expansion.md) and [remaining modern mouse Performance](remaining-modern-mouse-performance.md). REA 6.7.0 analysed the original brightness components and middleware writers in `ev_78f2625ae22572dcabfed44d3ae8697b1dd3fe1c34715e6a2fb09471e189d5a0` and the quick-effect choices, controls and writers in `ev_8917a541bf484a7023cf9279e33dfbfb99578a875a94e3cab81c8eb29283d43c`. The product 203 driver download failed the manifest checksum and remains excluded from the driver evidence.

| Product | Renderer SHA-256 | Brightness component constructor range | Middleware writer SHA-256 | Brightness and quick-effect writer names and ranges |
| --- | --- | --- | --- | --- |
| 203 | `5289a3346f359babdee58de053286fdab561b793733adfd3fe85fd0589fb146f` | `[4953405,4954380)` | `3122d9ac4bc55ac6b29e4082edc03e9e04a8ae41fbb63e1558c61f8c64f796b8` | at · `[743590,746390)`, Ht · `[785457,789045)` |
| 204 | `9c6f524ede73154f35bf5c5d00c562a15558965a5538dabef59a0f2731c27ed6` | `[5032501,5033476)` | `4dc8053038395b82b0ceea3ce919a70d4fd64e177701ac2a464e6d5869ef389b` | at · `[556542,559342)`, xt · `[598409,601997)` |
| 211 | `b34f57c0830b47a8ed90c4abb3da2e6f8b3e5890771f1bc80a22a30f546c446d` | `[4929871,4930846)` | `db017b485e7e85c44f65c3a4aacd6a8d124693eb2a5aa298d0fa2d81edb392f9` | at · `[1500039,1502839)`, xt · `[1541906,1545494)` |
| 214 | `59c49e1b1e0c6bbf339119e20165568a8c33ccba66c8c4eea1eeb47ed8343e31` | `[5036432,5037407)` | `099ffda1185051dfbbe90fd57a574cfcc3630372ead7c1d650b28e719bb869c3` | at · `[1540103,1542903)`, xt · `[1581984,1585572)` |
| 218 | `7f004107c5e49b8b33fe9b93dd95e427115705d8cd558e986077c89b19f6655a` | `[5131207,5132182)` | `f775abc7f0b3f3767652cda94eac5ac301bbecab84c72283eb064504d7f9c915` | at · `[557393,560193)`, Kt · `[599260,602848)` |
| 231 | `f8fc900abae3a8a274b9635fb1fc0d9269adb82bd20ebb6d745ec73264995736` | `[5094455,5095430)` | `fa7ca84b1f6632a8b1fb319629b0dc659ff5653cb9a6a01d7256c2e13a7b6165` | st · `[1554238,1557056)`, Vt · `[1598947,1602562)` |
| 45066 | `3f309053fbec27a4876ae8930a90488a050501db86f9451aff3ed6def0671569` | `[770980,771955)` | `e992cf9856b067f9f1d6fb869fa4cba3a01001e189659b1a389f3d46fa044bbf` | at · `[557919,560719)`, xt · `[599786,603374)` |

The original renderer tab registration includes Lighting for all seven products. Its brightness and quick-effect callbacks ran twice in isolated Chromium, using the original configuration and effect constants. Each original brightness writer saved a disabled 100% setting, retaining the source profile checksum. All original effect selections and custom parameter callbacks were reduced and replayed twice through the original software profile writer.

All seven expose Static, Breathing, Spectrum cycling, Reactive and Audio Meter. Products 203, 204, 214, 218 and 45066 add Starlight, Tidal and clockwise/anticlockwise Wave. Products 203, 204, 214 and 45066 also expose Fire. Product 45066 has a distinct initial Static colour in the original exported profile. The saved editor preserves the imported selection and supports the measured effect controls and brightness behavior.

The evidence establishes software profile storage and editor behavior. Direct firmware application, receiver behavior, active Audio Meter processing and equivalence remain pending. No physical USB operations occurred.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `remaining-mouse-lighting-tab-projections.json` | `650a636f405ee23d1dffce0255e396e64f94da94da2990ed98624770ac0f11f1` |
| `remaining-mouse-lighting-config-runtime.json` | `f418a9a0cf29e66c238863a92d009979e76c4fc3b83ab91a4bfc212c62872522` |
| `remaining-modern-brightness-runtime.json` | `3546302e1614823b3cbe353dcf893f57da2aa33a3288125be8484a950e868952` |
| `remaining-modern-brightness-exports.json` | `f988ddbaa9008f15152ac99a342cc4a0d9d1092f5cf996a0901f1583b58e9deb` |
| `remaining-modern-quick-effect-options-runtime.json` | `050714d829b7808d4346bbc68ffe6014e9eb7199f20cf77f3aa89889a7d5a183` |
| `remaining-modern-quick-effect-controls-runtime.json` | `18152c65362be4b46c8b17cb1de9560dfb9a117c4fb26ba2a92d2b2062f91b9f` |
| `remaining-modern-quick-effect-reducer-runtime.json` | `616d9adc1c664377211bc459116c9736215dba40b306c18888bef8ebf6fc0875` |
| `remaining-modern-quick-effect-exports.json` | `5d790bd29c09ebba70ebf60394832c72815eb5956abe3b5a6ca2f51d12783639` |
| `remaining-modern-quick-effect-custom-exports.json` | `001819217c8006a194c5895fb27e68f21ecc503703a2b243a057310259cbf603` |
| `rea-remaining-modern-brightness.json` | `b8baa630b6f6ecde96bc3178a257ef664a5f6dca7f7f0ce767ceda831aebe689` |
| `rea-remaining-modern-quick-effects.json` | `474bcecd4da92cc54c52c13e1080ed5144702f7a309a16a0330fc23fb129a35f` |

## Linux desktop acceptance

Seven isolated desktop trials imported the actual disabled-100% export, enabled brightness, changed it to 25% and saved a custom Static colour. Five also saved clockwise Wave. Each compared the complete profile database before Apply, after saving and after restarting the resident. No devices were exposed in the test environment.

| Product | Desktop verification SHA-256 |
| --- | --- |
| 203 | `a9d63f3f04f307600c8c11b3de52eb947456c9e4203ddad44444f543a2685e4a` |
| 204 | `43bb16c1cf1d83cc8d7eb7eb04093170678adff1b1ffac7c7933025f757f9938` |
| 211 | `55f2c35bdc20374d100ed98afdd980498297bc9180d31cf87580ba71d1dc18dd` |
| 214 | `6caa22e2912c9c01e11e9150e12edccb74edfc3da8280af31319bc27b0b40ee5` |
| 218 | `c9a557b0b08d41dc9ba4bfa38bd2f7300cb769730d9c2d30979bd99d16db3d0f` |
| 231 | `1dc3e576ecbfa2f80f24b056c08a149f8c9b6067b2d2370610f661e0c076bb6a` |
| 45066 | `771dc9f4850376be76d37b0af59fa2a828ef915fb24764a456bd7c0d86a431cb` |
