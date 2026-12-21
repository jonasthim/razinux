# Saved Lighting for ten additional older mice

The current reference middleware and renderer were reacquired on 20 December 2026 as documented in [older mouse Performance](older-mouse-performance-expansion.md) and [Lancehead and Turret Performance](lancehead-turret-saved-performance.md). REA 6.7.0 analysed the original brightness components and middleware writers in `ev_e87c83b062a0937c733bfa1244116f030ee3c0a7a6a52db85d77310a0ccb7c29` and the effect choices, controls and writers in `ev_f7a85c088470e0faac5505854e58bdfafebcf3f6f89e74828d2466fc3e7c927b`.

| Product | Renderer SHA-256 | Brightness component constructor range | Middleware writer SHA-256 | Brightness and quick-effect writer names and ranges |
| --- | --- | --- | --- | --- |
| 89 | `89dfdca4ad8683a307e80c5ab5fb44b12ed97217f65a55201ec5665764ffb018` | `[4934729,4935704)` | `b2d04e01cbdd825bb1d025eacb571e1dc5e35ae9961818194ed156099af44373` | at · `[1521077,1523895)`, Wt · `[1563279,1566894)` |
| 106 | `3851f86af09fe2e2adcbe11c35e69ff2d919dcb34147d7c4e0c1fed1c295c9b8` | `[5134487,5135462)` | `02db0fa5adc7c16b659fc60a411268f65376e45a6016c71fa9d3075ec0bf128f` | at · `[1555358,1558158)`, xt · `[1597239,1600827)` |
| 107 | `6d524e70a2568bf83a4732f21b7ef618cd945483eb1f57aa4c5ee5479c370686` | `[5086614,5087589)` | `3e30b6355b9a7c6cc8367772e6645494cfd68a66aa4ce03d4f1a4443cec35749` | at · `[1555520,1558320)`, xt · `[1597401,1600989)` |
| 112 | `f4918c691e816d52c94f53540f1eea6007eb3147a856a3748e96eee57cb2363a` | `[4956306,4957281)` | `d86c21bc5d6ea63aa4efe6d1ccfde6ee6454c84341fe7a10ea0d004d1421d764` | nt · `[553716,556512)`, Pt · `[595430,599010)` |
| 115 | `9976c7c7a60dea9bd4cf94b3b4f7a24e42383471c97515ad836b15b7ec0c1d66` | `[4910972,4911947)` | `39cb44222ccead5528546ef961f1d55f322c5e9dbe47d7d9d43f12a981ec23b9` | at · `[1521069,1523887)`, Wt · `[1563271,1566886)` |
| 116 | `a27455c85f04f3975cd05cb4fcda8eeb2e40691236c4eb5ba3417e1eb40e4d44` | `[5110617,5111592)` | `9a867c4fff594e274e4276293e33578fa13766aa1e431439509b22ae6b5dd04e` | at · `[1555508,1558308)`, xt · `[1597389,1600977)` |
| 117 | `8013c8cd807577596b553bfe3d78f15a3b0fe3f0f38df53940e08790dc576eee` | `[4916692,4917667)` | `fc125bf9ad25c9d41cd037a428a93a771a286d8702d6e684b7bee3a0d90a8e89` | at · `[1516485,1519285)`, Kt · `[1558352,1561940)` |
| 134 | `380530ec7fcecd7ceaa56021e3397373834165c46695c396b6ad11b5bc30f15e` | `[4942735,4943710)` | `4f0871022e565acc1a700cbbc2393e5ea4094609e108d9feced9130984538b72` | at · `[1551355,1554155)`, xt · `[1593236,1596824)` |
| 161 | `d17e0608396f4fb1a40d4fb2427d281fb995cb3370ad5a3569cf76494e81fee4` | `[4803550,4804525)` | `a9ea55a3dd1fd66969376ebe360407a40799920c363bdf4844f9e2109d2a62a4` | at · `[1519599,1522417)`, Wt · `[1561801,1565416)` |
| 2594 | `0badb41d461411c61421c10ea148f4ace36278f48e2ea4fe425db92e69a7abdd` | `[4917526,4918501)` | `fc125bf9ad25c9d41cd037a428a93a771a286d8702d6e684b7bee3a0d90a8e89` | at · `[1516485,1519285)`, Kt · `[1558352,1561940)` |

The original renderer tab registration includes Lighting for all ten products. The original components were invoked twice in isolated Chromium, including brightness, the independent switch, the effect choices and their parameter callbacks. All ten original writers saved disabled 100% brightness with a valid original profile checksum. All effect selection and custom parameter callbacks were reduced and replayed twice through the original software profile writer, producing checksum-verified exports.

All ten offer Static, Breathing, Spectrum cycling, Reactive, Audio Meter and Tidal. Products 89, 112 and 134 also offer Wave with Up and Down directions. Products 117 and 2594 declare vertical wave capability in their configuration but the original effect selector lacks the choice. The saved editor follows the measured choices. The brightness switch retains its stored level, and the slider changes the switch based on whether the level exceeds zero. The same saved profile schema preserves the performance and button assignments.

The evidence establishes software profile storage and editor behavior. Hardware application, live receiver behavior, active Audio Meter processing and firmware support remain pending. No physical USB operations occurred.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `remaining-mouse-lighting-tab-projections.json` | `650a636f405ee23d1dffce0255e396e64f94da94da2990ed98624770ac0f11f1` |
| `remaining-mouse-lighting-config-runtime.json` | `f418a9a0cf29e66c238863a92d009979e76c4fc3b83ab91a4bfc212c62872522` |
| `remaining-older-brightness-runtime.json` | `5e363d0f1409fa9d984f5559521d3f2ce345fd2b3d34445012c727f2d74ee451` |
| `remaining-older-brightness-exports.json` | `e1f4039194196138ca8daaa258280f142aace551279728a3b0ec963cf8d7183f` |
| `remaining-older-quick-effect-options-runtime.json` | `0a688ef76dd0536616f623d9a995fd3d7592efddccd733962313e315aeb2e034` |
| `remaining-older-quick-effect-controls-runtime.json` | `d22980c50e59f01bf251edabc332d20a7ca45a071b87ad6cd0aa9f1092eb5404` |
| `remaining-older-quick-effect-reducer-runtime.json` | `877636647975bda2f68fda4cfd8fda417c8739e086c0b4af2a74f861748b2fde` |
| `remaining-older-quick-effect-exports.json` | `2d2206e8408fdf3436a1e3c636cfe8deb15928e1f4aa2e061ca60126f9afbb38` |
| `remaining-older-quick-effect-custom-exports.json` | `796d1e0733067ceeea55ff69e7b1f2b3fa66e811b3d19b181d62e67285ddb47d` |
| `rea-remaining-older-brightness.json` | `80d3efc90df5ceb154f04d4acd3de26febd6fc1a676cd104ad21585232b9dcc1` |
| `rea-remaining-older-quick-effects.json` | `bccdad975b72e673d64a15c1b1adaad740b57b865c92e6eb54a5e25c9d605b5c` |

## Linux desktop acceptance

Ten isolated desktop trials imported the actual disabled-100% export, enabled brightness, changed it to 25% and saved a custom Static colour. Three also saved Up Wave. Each compared the complete profile database before Apply, after saving and after restarting the resident. No devices were exposed in the test environment.

| Product | Desktop verification SHA-256 |
| --- | --- |
| 89 | `9ae83b93436ddb3b14030dbd524d48eb0f498aeda8132314c449807dc3dc783f` |
| 106 | `18d9c28c3fa6ae57de28d98fad03c370e462a3053149e93d674128972cf19df7` |
| 107 | `16cd27341d4885993f1b9273bc7d32b29739898661a0ee558ad3acd147718ad2` |
| 112 | `b7e033530cf5a8ee7e7a68386e7586e53d2216e1a75b00125d638e49cc7e54d8` |
| 115 | `8a46f51a3d283fde076fa85a53f7d1382e0c257806cd1ec461544a6db8f53572` |
| 116 | `133544b92443525a10b39a4d79f39e93edbb2aa9f62386a2fd2c7f290cd52d02` |
| 117 | `73a9cecb2181be27ead932c6fe5a9f21f51a4dad82078cca0e69edbdad5819b1` |
| 134 | `8ce71954f7197e76ac79b3253af9a6a763a4378704ac9554a5de8f2e0e82486f` |
| 161 | `1039107ae8a8fa7ab202a0d86839229cf6b9a4c70ca68e2052a05662c5eb5afe` |
| 2594 | `1702385bece3a18ffb62f08480d8c8be11f1c1f9f8d0dbb38a555fb9c820d1ac` |
