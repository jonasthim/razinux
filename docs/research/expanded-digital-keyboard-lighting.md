# Saved lighting for six additional digital keyboards

The current original Synapse assets and configuration factories are pinned in the [expanded digital keyboard investigation](expanded-digital-keyboard-family.md). All six middleware registrations declare `deviceUI.config.brightness.hasTwoMode` false. The original 0–100 brightness slider and independent switch were executed twice per product. The original storage writers retained the measured events, including the disabled 100% setting, and generated checksum-verified profile exports. The brightness predicate was recovered through the original forwarding modules.

The original effect selectors, parameter callbacks and reducer replay produce twelve standard effects on products 619, 620, 655, 658 and 664. Product 675 offers eleven effects, with Wheel absent from its original selector. Each selected effect and every emitted parameter change was stored by the original middleware handler and exported with a verified checksum: 40 states for each of the five twelve-effect models and 37 for product 675. The measured Wave orientations are Left and Right, with Right as the default.

REA 6.7.0 recorded the original brightness functions in `ev_7ad4443d209dcfffbeaf9108d762eade2642dc9eaf2aec1056fa7d328a5c2bc6` and effect selectors, callbacks, reducers and writers in `ev_690d93702b04c66092d8db5f1094b8df0ce84d956e2e44fd4d5d07a87172f7d5`.

| Product | Renderer SHA-256 | Brightness constructor range | Effect selector range | Middleware SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- | --- |
| 619 | `227817f77043637bf1de9ac81d5e7c364c3a6c2b1642126cae558486bdbca17c` | `[5415006,5415981)` | `[5506172,5506363)` | `87e6dc0c0a276d857724d618a96ab5c0e0ac1f95928cdadc02bd690353477911` | `Zu` · `[1588668,1592587)` | `Wc` · `[1648757,1651664)` |
| 620 | `cc8916de95761ef60e0c756bd5258990e5f200328ff30e9e448f33998285eb05` | `[5658624,5659599)` | `[5750595,5750786)` | `3565fe1761277ee0dae04d50e1126dede81d75c6089e3bf04e14389fa338f4ce` | `Zu` · `[1588660,1592579)` | `Wc` · `[1648749,1651656)` |
| 655 | `932025e5dd35080272d6bf5df666e13957f69b325c01fa4d252362ebcee3c277` | `[5949255,5950230)` | `[6040166,6040357)` | `cee802488d931f18614861356bef42b52ae44fe1ffcb314396ccde80c7302c73` | `Zu` · `[1589910,1593829)` | `Wc` · `[1649999,1652906)` |
| 658 | `8b59153412bcdead707d746c780ab110430e49ed121cb87e4229f058fc8ced89` | `[6155505,6156480)` | `[6247431,6247622)` | `b933e77420d2ddbd417ddd8124de8ba514c6ed583fce95156a0a9c7b991d4d88` | `ru` · `[1576125,1580005)` | `qu` · `[1635623,1638491)` |
| 664 | `9d8484a1be8e080f0c14771a3863b3e1d6185529f299d9c592f5d23044707204` | `[6003569,6004544)` | `[6095495,6095686)` | `c787fcbce104edea7c0aee169aa9a22e0e2cf8a41a2203bcdb78924452e24797` | `NA` · `[1241243,1245124)` | `Ou` · `[1300743,1303609)` |
| 675 | `c8a473e7b7cdb89ab9ce58943c2e7704dc6d393e76f22b143f8485fff0179f3b` | `[5652475,5653450)` | `[5743386,5743577)` | `19da58007f7bd7f9c31c098f9bdc8959f26d85267e31d19c280c16b25ca7fcc6` | `UA` · `[1236439,1240316)` | `Bu` · `[1295659,1298519)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `135f0f04217a1d9eeda510e2d552bc63c8438344b4dfa03384adc17a7b477065` |
| `keyboard-brightness-exports.json` | `1b03485e5da53a1b36bf63c933dbd4b10b35f850b508c8fa17d186050e559d84` |
| `legacy-quick-effect-controls-runtime.json` | `c47e8e6b211b72883d1b2f54a144e55bf58b178c7666224f2cf5d4f6f231c770` |
| `keyboard-quick-effect-exports.json` | `b295c14147fc97874fed6b00565fbdbdade5db8d90def0a23ce66fde0951e545` |

Razinux exposes the saved brightness switch and integer slider, and restricts the saved effect choices to those measured for the selected model. The same saved profile can retain assignment rows, Game mode and lighting. Per-key effect execution, screen sampling, physical application and wireless integration remain pending.

## Linux desktop acceptance

Six isolated 1280 × 800 desktop trials imported a disabled-100% original profile, enabled brightness, changed the level to 25% and saved Wave Left and Screen Bottom. The five models offering Wheel also saved anticlockwise rotation. Each trial compared the complete workspace and reopened it after restarting the resident.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 619 | `6641c90ed7e91a9f5fe541f810345233d10a8da3bd1629e745691848db511a3a` |
| 620 | `ae039f145dcf40511384e28362fb77959d12fd424fe55db9c74c4a32c9b8cde8` |
| 655 | `f25161e607061011ff9c4739046cdd7e09dd80d031ee1e74d089a94dd704076b` |
| 658 | `24ab7a266ba83ab4a958295dcb42a99dd8ad38688eb480ae0473ea4a1bd8fd0f` |
| 664 | `1d321acf6143add9799437a9d48b2e9bb0c45019e360612b45ebf9b4f223a6bf` |
| 675 | `0c5da049b1a4b0a13b571c78d9db7743d98021a01ef3885dc57c7cac3958ec3f` |
