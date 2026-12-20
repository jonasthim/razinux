# Digital keyboard family saved settings

## Pinned application and drivers

On 20 December 2026 the six product middleware manifests were fetched from the official Razer catalogue and checked against the pinned catalogue digests. The main and startup chunks were resolved from the manifest-associated index and the exact webpack resolver. REA 6.7.0 analysed the selected configuration module factories in evidence `ev_1721058cb4612b684c92dd498e4d8322e24fb270b762edab5e7e688db10be48c`.

| Product | Build | Keyboard middleware revision | Manifest SHA-256 | Main SHA-256 | Factory ID and source range |
| --- | --- | --- | --- | --- | --- |
| BlackWidow V3 (590) | 2609301507 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `c1a01b2407788f12a91133a0dec2bfc8cf310f547e15d7aee24da0691f0bbfa3` | `4f606395798b9c3de115870c12ae08ce87729cc507c81fc8551e6184c5606856` | 21503 · `[130169,175268)` |
| BlackWidow V3 Mini HyperSpeed (600) | 2609301509 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `98324f30a3842a8ccd45efb5af75a2b66c5738048e299811abeba09b197efd6d` | `3a0ec1c71484c34a345acd3dda6bcd517038c078e4f0919133b4ebfdb1b702f3` | 26061 · `[143402,151351)` |
| BlackWidow V3 Pro (602) | 2609301538 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `57073c1807e65a5cfd291914a9803126fe6d22be7e28cae0d7dfd3f0aab5e0e7` | `935de52a248ba74b863a0be77ed348b3db5e86ec8bbf42d929dbb39cfb6780cc` | 26061 · `[143402,189395)` |
| BlackWidow V4 X (659) | 2609301521 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `4a8591c821397b979b146fa441ea9a596ca565e77e130d3f92add1a2c8a623e1` | `95f0c33d13176b5f58ea88b6fd81acf10c0d0d46867fdc40a4fc1dcb166cde98` | 26061 · `[28185,73429)` |
| DeathStalker V2 (661) | 2609301519 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `65b58c33968551e244207e8f8f05de60d9902101bbfcc04afa2a0448e4f94caf` | `1ba27750fabb3c1a52cfdd9bc3eefae647492e51342a86043518f46f63f39c61` | 26061 · `[141518,166580)` |
| BlackWidow V4 75% (677) | 2609301521 | `a2735f8d442ed49677d566cab1a519b665887aa1` | `8bac58e0bc81abe5c77f6a73c7d92147aabca53faa3bda8d09dba5b601dce333` | `4829dde1dd6c734ab3f6e2ef1a7355de065bd9a27d76d6bd06d1406ebac0d65e` | 21503 · `[130173,175748)` |

The original product configuration factories ran twice in isolated Chromium contexts with network blocked and the Electron bridge replaced by an inert boundary. They produced identical stock profile fields in both runs. Product 590 reports the middleware name Razer BlackWidow Chroma V3, while the catalogue display name is Razer BlackWidow V3. The latter is used for the Razinux saved device label.

## Saved assignment and Game mode replay

The original product profile, Game mode and key assignment handlers were invoked without physical application. The original factory provided the A, B, C and D key templates. Both replays per product saved A → B on the base layer, A → Ctrl+C with repeat 7/s on the second layer, B disabled and D linked to the prior recorded-key macro fixture. The Game mode writer saved state 2 (focused-game mode), the two disabled shortcut flags and the original state 1. The original export handler with its original checksum implementation emitted the edited profiles and selected linked macro. The local storage, bridge updates and hardware application callbacks were intercepted.

REA `ev_267463462f4751aec9f5056bf9693d5ffd5a19c1408ca13567fd5690bec12a7d` covers the source projections of these handlers. The source ranges below identify the exact functions in the pinned common startup chunks.

| Product | Chunk SHA-256 | Export writer | Key saver | Game mode saver |
| --- | --- | --- | --- | --- |
| 590 | `076e46342f3fc75fb6f80a4cc256447bbc72667c33092ee5aced6d38687000c5` | `rA` · `[1683391,1685034)` | `yc` · `[1616244,1626937)` | `MA` · `[1731064,1734628)` |
| 600 | `ec7b24a57b8d1bd2674d4aced43d9974c86634f538d9a6fa61ffe05133d30cbb` | `Qu` · `[1656462,1658078)` | `eu` · `[1590155,1600791)` | `yd` · `[1703252,1706792)` |
| 602 | `39bd22af5ea86f4f780f1753ac2ef10d2bdf771d986c938594918aaa9aeba78f` | `Qu` · `[1656480,1658096)` | `eu` · `[1590173,1600809)` | `yd` · `[1703270,1706810)` |
| 659 | `59af6e6cb481499b14739ac4e3ae1ae228bb7087500edcb2cbe8542dfe9cac68` | `ju` · `[1329562,1331166)` | `tu` · `[1263615,1274185)` | `vd` · `[1376060,1379596)` |
| 661 | `a95b29b2ab4eb2449719bd822cc7219a3444627e1ca57c30939b229e96555046` | `Qu` · `[1655735,1657351)` | `eu` · `[1589428,1600064)` | `yd` · `[1702525,1706065)` |
| 677 | `44c160bf83e9eabe917a35603be66359603f45baa37fc131b734dd1443792a7d` | `rA` · `[1683397,1685040)` | `yc` · `[1616250,1626943)` | `MA` · `[1731070,1734634)` |

The Rust fixtures retain the original stock and edited export documents. The saved-profile implementation links the macro, keeps both assignment layers, supports the measured shortcut state and refuses admission of keys absent from the model’s measured US layout. The workspace editor checks stale edits and retains the device as unassigned.

## Physical layout measurements

The pinned product UI main bundles were fetched from their own startup indexes. REA evidence `ev_50c3cb2aaf285fc8081e2fe4ef045bedb21f2a8ebac75fb4fefad45a1626bdbb` covers the selected default groupList factories. Each original module ran twice in an isolated offline renderer. All ordinary keyboard-page key inputs and supported assignment menus were enumerated. The recorded default QWERTY layout has matching A and Q key legends and page-7 identities. The installed reference app has yet to confirm loading these exact assets.

| Product | Main UI SHA-256 | Layout factory range | Mapped ordinary page-7 positions |
| --- | --- | --- | --- |
| 590 | `d38d7651f93407b5004612c1c36f7c39e72636d3960d682f23ad6b1b4b0cd448` | 21368 · `[1059386,1122763)` | 102 |
| 600 | `ed094048c41d25a196f7f370d72a1f75536e9c80b4e4112a0238516b8e6f689b` | 1368 · `[521613,562176)` | 66 |
| 602 | `280418c8eed81f07d01266c0222ed3e3a16db0705b77c17ca3a4d7633a93c690` | 1368 · `[108012,170790)` | 102 |
| 659 | `966159e156ba5f16279056c42cde9626867a4fea4cf39c355b8e9d029fb6567f` | 21368 · `[88305,154552)` | 102 |
| 661 | `2e4f2486c1bbb5f0f3e87e0f57af5af3d6319723a1076066a08e6428929d19f7` | 21368 · `[91058,154715)` | 102 |
| 677 | `54b958c34190d3b9f05e64373d49ea427e2737086778bf5f5a6a00f890230268` | 1368 · `[100030,153187)` | 79 |

The ordinary 102-key input set is identical for the four full-size models. The Mini and 75% layouts contain 66 and 79 mapped positions respectively. The compact physical key locations are normalised to quarter-key units from the measured key pitch and bounding rectangles, using the existing Razinux keycap art and labels. The original vendor SVG paths are retained only in private reference evidence. Super, Fn and non-keyboard-page special controls do not yet have mapped input assignment routes in this implementation. Output selections outside the measured layout and regional layouts need further validation.

Private runtime receipt hashes:

- `runtime-configs.json` · `b13df3751913af6ba7bfebee5098b52112fbcca26131150e9fd7ea122527033c`
- `runtime-layouts.json` · `b6162ad0299221a056f80f84da93d511ba2c00adbe6d337d3f1f7aea70b42781`
- `stock-profile-exports.json` · `ddd8518b0909b38742a33c87cb0a584673cf5cb161620f676b30ffd0057cf3c0`
- `changed-game-mode-exports.json` · `e8296b0829b97f8a62c25128a1b07f2a0bef607c0cbe64743059408a2c36c86a`
- `changed-keyboard-exports.json` · `b9619d20354b8520c9e4770f218943ac0468c4808ff34d47655e128d95d7fb43`
- `ui-layout-runtime.json` · `1dfd6260f63ecaec405b6973d9285a9b06661428fc0677d6ebcc51a77b0a71af`

## Native driver entrypoint investigation

Catalogue driver installer hashes were verified before extracting the x64 drivers. The configured REA Ghidra 12.1.4 provider decompiled the selected PE entrypoints. This records the actual pinned driver source identity and native entry function. Physical Linux and firmware behaviour need separate captures.

| Product and driver | Version | Driver SHA-256 | Entrypoint | REA evidence |
| --- | --- | --- | --- | --- |
| 590 · RzDev_024e.sys | 0.1.2.0 | `0be9df664900e84e1901dcf30084fa3cfcec0f5bda9973bea1533340497b6be7` | `0x140001184` | `ev_d5bea7df4fb0dc9d76f477e42cceff7aac9633673d677e0f3f3bd9b2e0019027` |
| 600 · RzDev_0258.sys | 0.1.1.0 | `b0b38d164f1e442885886eef5dfbd10d2beae6b762d8ffe008319b9db7153dcb` | `0x140001184` | `ev_4c999b2f1b8b4aec40f61bcfe359868f7cd10a255d1930f31f8f4a24560fa1aa` |
| 600 · RzDev_0271.sys | 26.0.1.0 | `2fbdcaefa3148abf88db9393c48a891e5be424d630e6a117d0482c07ca27e279` | `0x140007b60` | `ev_b7a5e96fb046b63788dabb037c50df5cbdea30f1fc170fa5ea076487c624a564` |
| 600 · RzDev_0272.sys | 0.1.1.0 | `2b06f4c93b638edbb0260ac2e456ffb533513076e6d2add9f85d815ebd7266be` | `0x140001184` | `ev_235000dd9758ff048e09e01e0261b40d9c08f1c477a687110d57df6019c5363c` |
| 602 · RzDev_025a.sys | 0.1.2.0 | `3ee346ca71a14615d026305d42d9197c530b7ac963ea02090a090cf055854f5d` | `0x140001184` | `ev_1c7d286c7a2d75dddc376ff65e190cbf2efb61c0cfd93ed6ad222409c398d519` |
| 602 · RzDev_025b.sys | 0.1.2.0 | `1d257fa4410130842e0a24df3d3a14115144d913d03ed2da7d44d0c4b6f6b698` | `0x140001184` | `ev_f5022ee63a600929b0155d4c4aa43aaed0af3d3096e374464d728fd2bde6869a` |
| 602 · RzDev_025c.sys | 0.1.5.0 | `842f66578b59c0e64bb40c51016a559680e201fd8b63f3c4525892661fb63081` | `0x140001184` | `ev_39dc3a2126e2762557b74d78727ba2147238c530d0fe9894eef09727af0838ec` |
| 659 · RzDev_0293.sys | 23.0.0.0 | `7b4e5f493c98c2dcb653c2682b3c547b8893468f242d0b45fa007490a021ffba` | `0x140007ad0` | `ev_3b968704e5aca56d175fde3288b4d43fb085bcbc2628fee9c4e105be3874aaab` |
| 661 · RzDev_0295.sys | 0.1.4.0 | `71aef553db23856135cff9a9f58de98cc89a519a3c0ae60a8da1e399490cc8a6` | `0x140007ae0` | `ev_a211310a033f8a6e676b0dac602ff30da65aa85c9a16d83ebadb71a80dd610fc` |
| 677 · RzDev_02a5.sys | 23.0.1.0 | `78428c22125d0b2839d943f7f474053f155da10b83d302590f5017b253b9cbd9` | `0x140007ad0` | `ev_e86fa16d1d34651073a3637dd30f90f1c242efe366c28eb03f9434fa5c38bf2a` |

## Razinux implementation

Import saved profile data through Profiles or `razinux prepare-synapse4-digital-keyboard SOURCE PROFILE_NUMBER`. The unassigned saved profile exposes Keys and Game mode in the existing desktop editor. The saved ordinary key actions, disabled assignments, supported modifiers, repeat and linked standard macros survive workspace reopen. The new family uses its measured ordinary input set and the model-specific compact dimensions. Lighting, Snap Tap, special keys, power, polling settings, regional layouts and physical application remain pending.

## Packaged desktop acceptance

The exact validated pull-request package revision `daea5b33a12af580e0822747037a9e2cf749980b` ran against a private X11 desktop and resident with device access disabled. The original edited profile for each compact model imported, opened its Keys and Overview pages, disabled Game mode and saved from Keys, then reset only the Base-layer A assignment. Both retained the other assignments and linked macro and reopened the same saved workspace after restarting the resident. The recorded layout screenshots are 1280 × 800.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 600 | `d4b95f0b5678130d60c734f7122abc303b8ba2d9f679146fc284365ef8c0d2ef` |
| 677 | `670dcecb01cdcf3d937283520d7075f5ef28c79ae41ff77041a19f782ad9736c` |

[Candidate CI](https://github.com/jonasthim/razinux/actions/runs/50630679881)
