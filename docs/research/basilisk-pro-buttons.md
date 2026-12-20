# Basilisk V3 Pro saved button assignments

## Pinned reference

Product 170 uses middleware build `2611250617`. The pinned middleware and native driver identities are recorded in [Legacy and Pro mouse saved configurations](legacy-pro-mouse-configurations.md). REA 6.7.0 analysed the original mapping factory, renderer authors and relative profile navigation in evidence `ev_986b45d73f8e8cc61e5c3ae8edc11eec422899f9f5714283f332f4161946fa06`. The middleware mapping writer is `Kt`, `[1547230,1551561)` in chunk SHA-256 `fc0ef85ef10309546cf455d8d12a9d8c66d312dec25289a4d21d85159e28bc8e`. The pinned renderer layout module 1368 has the range `[125333,131165)` in SHA-256 `087cd268ec3ef6aa35b38ab140bea8767e5b46b752c5ca4d8d74bdb4e6383f57`.

| Renderer module | Chunk SHA-256 | `saveMapping` range |
| --- | --- | --- |
| `MapHyper.92266992.chunk.js` (4918) | `5b1ae5fff34b922eb3fabcd458e3ae7ac24bb41a4b12ac21ddcc150c4da5ec9c` | `[682,946)` |
| `MapKeyboard.f882967a.chunk.js` (6223) | `ee707f735fd1952f7662e7a451bdf1b2a0db0b21cbdafaa396f1ebcc46b9b324` | `[6256,6949)` |
| `MapSensitivity.30ee3b05.chunk.js` (6903) | `f993a7010344a2dac9df6d1fd80e1c4a919fa5d103cdb14f29aef01139424bab` | `[3877,4055)` |
| `MapMedia.ec36beef.chunk.js` (7068) | `731146d3e1251568650fc5fd49870a39ae8c64700a9f373215c655582376c630` | `[2047,2258)` |
| `MapMouse.57d06bc8.chunk.js` (9119) | `5d6fa6e063c633bad5243f8e330f053975bc65a477215746a91e5286818ba1f8` | `[4890,5189)` |
| `MapDisable.91665664.chunk.js` (6764) | `b1751d4d965ab0f9d032318b3bd194e88f0c8753e679305b7167302c82441c7d` | `[663,836)` |
| `MapMacro.14b6056c.chunk.js` (2508) | `6d989ea8cf1d10afe3b1189aa20f07d11434e2a9bf92616b0a0a710673ec0965` | `[4456,4662)` |
| `MapSwitchProfile.aa2e8f2c.chunk.js` (8361) | `22e36c33a7c80375157af851b77d3e8e6e1efcf35a37d4428433535c4e7a5f9a` | `[3745,3934)` |

## Measured behaviour

The two isolated Chromium runs of the original authoring modules and original middleware writer and export returned identical output. The renderer runtime had SHA-256 `73245ddfde22dd8a728abad9bc6dae46851b8dada19abe9d8655089f8fef5026`. Zero physical device operations were performed. The original process has yet to confirm loading these exact assets during a connected session.

The layout declares 13 inputs per layer, including the side sensitivity clutch (`DKM_SB_02`), wheel mode toggle (`DKM_M_106`), sensitivity cycle (`DKM_SB_03`), profile cycle (`DKM_SB_01`) and wheel tilt (`RepeatScrollLeft` and `RepeatScrollRight`). The stock export also uses `ScrollLeft` and `ScrollRight` for the second-layer tilt with a repeat rate of 7. The actual original profile fixture preserves those values. The repeat menu permits primary, secondary, wheel click, tilt, clutch, side buttons, wheel mode and profile cycle. It disables repeat on the sensitivity cycle and scroll rotation. Wheel rotation allows once, repeat and queue macro playback. Other inputs offer those choices plus toggle and while-held playback.

The original authoring replay generated 11 stored rows, including a paired hold, keyboard chord, key assignment on the clutch, disabled wheel mode, media, sensitivity cycle, relative profile navigation and a linked repeating macro. The original writer stored the same 11 mappings and its export generated the correct checksum. The Linux importer and shared Buttons editor preserve both layers, stock second-layer tilt rates, measured button positions and supported choices. The saved profile remains unassigned. Physical wheel behaviour, hardware assignment application and other vendor functions require additional evidence.

## Retained receipts

- `mapping-factory-replay.json` · `062db0ca505f057dba09abfb77f5a2f1f5f45ae52226dfa3a30ec5911cec18fc`
- `button-layouts.json` · `4391f56d0b715b15207fcea864acaa1c717f2ea410e84f0879aa277eaf3b1860`
- `basilisk-button-options.json` · `21111621ff6cc39a3311565d76e5a69cebc0eca8ad4ccccd9caeed17b90ed044`
- `basilisk-button-profile-exports.json` · `660932dd8f67f49a06ff46f82b33ae8dc7564400c843ba9677212fd588798401`
- `lazy-button-acquisition.json` · `80234119ed12442afdeceffbd9719237092e0c4df9ab37b16b0bdc7303d0942e`
- `basilisk-profile-switch-acquisition.json` · `ec05b3e17d52e737a4d71b478d5e7ef7371a521f4aeb8e0d298cebeea4975431`

## Basilisk V3 X HyperSpeed

Product 185 uses middleware build `2611250617` and main SHA-256 `5ece97b943237a78b80b57af8d4187d2f0f986e8b3546b959033d5b811b6aa3f`. Its pinned renderer layout module 21368 is at `[77494,81461)` in SHA-256 `ee56eab671285511b3826c737175290499301c0bb0a65c5d86632ae99b191859`. The middleware mapping writer `Ht` is at `[1558921,1563279)` in chunk SHA-256 `ff8948de4757cb07b47747f49c7504d5807e24a83bab75d950a852074b552fe4`. REA `ev_aa6a965dc0ec47c5218f43c0c74d7c048e4090d66330e9df424fc1d4e1554722` covers the original mapping projections and dedicated default author.

The original renderer author generated DKM_FN keyboard assignments for Base and Second independently. The original middleware admitted the Base key and discarded the Second key, and discarded a Second-layer `hyperShiftGroup` and a Second-layer `defaultGroup` row in separate trials. The Base `defaultGroup` row was admitted and retained by the original export. The reset method of `MapDefault.baca978e.chunk.js` (module 14311, range `[5297,5731)`, SHA-256 `a0f066337ded9245fa2b97554efd2c34fe1ffd592daf59f5289793f65d7c2560`) emitted both default rows when the subject was a Base-layer hold, or one row when resetting an ordinary assignment. These tests measured two isolated runs of each variant with device application blocked.

The saved editor therefore exposes eight ordinary inputs on both layers and the dedicated layer-default button only on Base. The dedicated button can retain its original hold or be assigned supported mouse, keyboard, macro and relative-profile actions. The original stock profile stores two BossKey side assignments in the Second layer. They are reported as skipped, with their slots reserved until the reference contract is mapped. All saved profiles remain unassigned to local hardware. Physical firmware behaviour and the actual Windows reference process loading these assets remain unverified.

Additional receipt SHA-256 values:

- `basilisk-fn-options.json` · `1af21cc6a2e8001fbd0fdae9df3fa9cbb9687f4ae6d537746d39607230d4f92f`
- `basilisk-fn-profile-exports-keys.json` · `9c589c1a3aeed1efd198b8c964d3d3c976cf6a78ee32b1aef4c99fbb846a3923`
- `basilisk-fn-profile-exports-base-key.json` · `69fb45f2ab1721bdbcbe4e6b05f6a9e4177708fe4a6a1e27091604f1ea2e48bd`
- `basilisk-fn-profile-exports-default-base.json` · `28c3360c94169ec749a6b3ef83971e18542cb6f10e7996d7a472ebef6cb75af8`
- `basilisk-fn-profile-exports-default-second.json` · `e9c2c05db8c7eae823dbae11ac5f9c5ac4cc1c25dbc64549a155778550ef0788`
- `basilisk-default-acquisition.json` · `b50be39924a3074debc39be24a7aa562ba421d9cb484375ffb435f8fa2378a12`
