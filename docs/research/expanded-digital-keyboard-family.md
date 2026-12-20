# Additional digital keyboard saved profiles

Current product manifests and startup assets were reacquired from the official Synapse distribution on 20 December 2026. All six middleware manifest hashes matched the retained catalogue. Manifest-declared driver installers are retained for separate device research.

REA 6.7.0 recorded the original configuration factories in `ev_cd8088c3fa955a201b260bbe9bd8f5af9a51754d7c2fe86062bf3f2eb8446608` and the export, keyboard assignment and Game mode handlers in `ev_591eade8ff78d8d61c63e78d9697bf2f7b695a631eae0748f341f0bef6e56d7e`. The original middleware module registry and UI geometry functions were executed twice in isolated Chromium contexts. The original US layout reports 85 admitted ordinary keys for Huntsman V2 Tenkeyless, 102 for each full-size model, and 82 for DeathStalker V2 Pro Tenkeyless and Ornata V3 Tenkeyless. The latter two have no dedicated Print Screen, Scroll Lock or Pause positions in the measured renderer layout.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Configuration factory range |
| --- | --- | --- | --- | --- |
| 619 | 2609301541 | `421025a7aa25e74058be92d15b6b48a822e99ddcba7c6ecdd35d54efa534937d` | `bb26d1118c7f5c1f069043fad81adc14ec1b41039176b727cf402b400409a94d` | 21503 · `[130173,168737)` |
| 620 | 2609301512 | `d047b41dacc72723fa10fa2ad96f1bcbab12afc03eced72931c8dd8c9154d401` | `badb2c38d67e6e96ffc4f96a8c4d22ddf988ba2d50447fca05394109d915e505` | 21503 · `[130173,175734)` |
| 655 | 2609301517 | `7f305a641188762e2ff99050195d66f5fb3382839001b5bbc8d22002c3d2ef9c` | `00e009c4bf1c167898555b171a51cc63eebc41e82e7e3142ba31699b2fe2a18f` | 21503 · `[130169,174932)` |
| 658 | 2609301516 | `01d773c7a6db3957743c53d5b28e8b401b7749ef6a3cbe03bf8e22783cf75e18` | `85644b322adf9c0c94cd6dd7ec6676417d25baac79f0af7a219c3c44b497de27` | 21503 · `[146069,192380)` |
| 664 | 2609301519 | `895846753b3ac310f0d28a108ae25c46530e78546f806cdc20227098da606d48` | `b5ff4ff1ab12fa57214329a686871e291e5cc62b8686016f91be05fadd28ec78` | 26061 · `[24157,70472)` |
| 675 | 2609301519 | `3d8ce798abe8a0220e20821398eb6cdc754327fd9883619fcf2e2677369b2dc9` | `81e4e36ecf6b4b0d2e792724abb2c409e95fa7f8617184be374b12f1043ef26c` | 26061 · `[29109,73772)` |

| Product | Original renderer SHA-256 | Layout factory range | Editable ordinary keys |
| --- | --- | --- | --- |
| 619 | `227817f77043637bf1de9ac81d5e7c364c3a6c2b1642126cae558486bdbca17c` | 21368 · `[91143,142253)` | 85 |
| 620 | `cc8916de95761ef60e0c756bd5258990e5f200328ff30e9e448f33998285eb05` | 21368 · `[94060,157966)` | 102 |
| 655 | `932025e5dd35080272d6bf5df666e13957f69b325c01fa4d252362ebcee3c277` | 1368 · `[102548,165538)` | 102 |
| 658 | `8b59153412bcdead707d746c780ab110430e49ed121cb87e4229f058fc8ced89` | 21368 · `[100842,164356)` | 102 |
| 664 | `9d8484a1be8e080f0c14771a3863b3e1d6185529f299d9c592f5d23044707204` | 21368 · `[100754,152776)` | 82 |
| 675 | `c8a473e7b7cdb89ab9ce58943c2e7704dc6d393e76f22b143f8485fff0179f3b` | 1368 · `[102747,155296)` | 82 |

The original key assignment handler stored A → B on the base layer, A → C on the second layer, B disabled and D linked to the recorded-key macro. The original Game mode writer saved state 2 and the disabled Alt+Tab and Alt+F4 flags. The original export handler generated checksum-verified stock and edited profiles including the selected macro, with identical results in both runs. Local storage and bridge callbacks were isolated from hardware.

| Product | Common startup chunk SHA-256 | Export writer | Assignment writer | Game mode writer |
| --- | --- | --- | --- | --- |
| 619 | `87e6dc0c0a276d857724d618a96ab5c0e0ac1f95928cdadc02bd690353477911` | `rA` · `[1683395,1685038)` | `yc` · `[1616248,1626941)` | `MA` · `[1731068,1734632)` |
| 620 | `3565fe1761277ee0dae04d50e1126dede81d75c6089e3bf04e14389fa338f4ce` | `rA` · `[1683387,1685030)` | `yc` · `[1616240,1626933)` | `MA` · `[1731060,1734624)` |
| 655 | `cee802488d931f18614861356bef42b52ae44fe1ffcb314396ccde80c7302c73` | `rA` · `[1684637,1686280)` | `yc` · `[1617490,1628183)` | `MA` · `[1732310,1735874)` |
| 658 | `b933e77420d2ddbd417ddd8124de8ba514c6ed583fce95156a0a9c7b991d4d88` | `dA` · `[1669694,1671310)` | `Du` · `[1603369,1614008)` | `KA` · `[1716492,1720032)` |
| 664 | `c787fcbce104edea7c0aee169aa9a22e0e2cf8a41a2203bcdb78924452e24797` | `Qu` · `[1334796,1336412)` | `eu` · `[1268489,1279125)` | `yd` · `[1381586,1385126)` |
| 675 | `19da58007f7bd7f9c31c098f9bdc8959f26d85267e31d19c280c16b25ca7fcc6` | `ju` · `[1329546,1331150)` | `tu` · `[1263599,1274169)` | `vd` · `[1376044,1379580)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `acquisition.json` | `dfdfe954bfc62f4fac8ee230cefa087a88ed671592b4eaa98c95d071ca002455` |
| `ui-acquisition.json` | `ee4a61e23b66cd3d66a2c1d5e036645e25d65511202af345008aeb2ca4de3d22` |
| `runtime-configs.json` | `04743fbfcdf37212b6f97c651ea839a5eb56ff6350c7a4cfb799014b481c029e` |
| `runtime-layouts.json` | `c2d957fe0c9f3f8ebed30afc4fb0afc4e1bbedb6564d05d612c05cb52ec13e49` |
| `ui-layout-runtime.json` | `208ec96fc5974c3b4f986064b8369f06d7991fabe0298820a23336f68e2739ff` |
| `stock-profile-exports.json` | `fe8238fc4970ce5e306bb423de8f449a1e7c0662237cd2011440c7ea98fe5a9e` |
| `changed-keyboard-exports.json` | `c97054c7d730c0b3069a5ee345dc08718351601f1c0d8d6740af097125cbdee4` |

The Rust saved profile editor admits the measured ordinary key positions and supported assignment actions. Unsupported rows are skipped during import. It preserves saved Game mode and linked macros and reopens the saved workspace. Native assignment application, additional media and special-key actions, lighting controls for these six families and wireless integration remain pending.

## Linux desktop acceptance

Six isolated 1280 × 800 desktop trials imported the edited reference profile, opened the saved model-specific Overview and Keys pages, disabled Game mode and reset only the base-layer A assignment. Each trial compared the complete saved workspace and reopened it after restarting the resident.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 619 | `28fe8e4694dce7bfd65d7d0e3afbe874a0b78172e2daa9d463a00a37c5f5f037` |
| 620 | `255d92d1b8f4ff6089fdd213afb09af36838e1ef44e029e95532d90b9f28f557` |
| 655 | `81e257749e9c04621c4c74436897c262fbcd85982f4ed400d881ddf852feef40` |
| 658 | `e10cb12d0b41955a2d47b54a014b4f1b98e248362ff1932d6d87eadb0b55e0c4` |
| 664 | `3cdb0238dfccf0d6d3642ed26a08dcfd0249543344f926c4f30f1c05d0b2320e` |
| 675 | `13b9054b8c3fb6e3f88b6cbe67f9d69cd5a6936f2236e71389bf79b12bd53d96` |
