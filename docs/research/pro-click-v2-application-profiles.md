# Pro Click V2 application-profile Buttons

The current official product renderer and middleware distribution was reacquired on 20 December 2026. The original factory creates eleven nested application profiles alongside the separate device-level sensitivity bank and polling preferences. Original renderer layout and lazy mapping editors ran in the isolated browser, including the keyboard-and-mouse editor with combination disabled. The original active-profile getter, profile accessor and mapping writer ran against the original factory state. They updated only the selected nested application record. The original exporter generated checksum-bearing application profiles which omit the device-level settings.

REA 6.7.0 evidence `ev_dbee99995b351faad4f0e404554049ebb9da25da904b8de504cf95fd4aebf2b7` identifies the retained exact renderer, mapping and profile-accessor projections.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Factory range |
| --- | --- | --- | --- | --- |
| 199 | 2611250617 | `0258f8b24fe87eeb04c3e6f5bce73d4d0402bbb07b599ae3a1ed96acb04b652d` | `77b81cb14714492efa583f3b5102bf3fa48ea29332bb1167ea8617b03f03c42a` | 41554 · `[2673475,2691706)` |
| 208 | 2611250617 | `b68f20311870bff8e15255291fa6b3ce70b7c8113f82e2ac5935faffb1a11724` | `3011518b8b88596f535d68b736e14495ee82aa75a05269a4fa430206451002ec` | 56925 · `[1223118,1241429)` |

| Product | Renderer main SHA-256 | Layout factory range | Middleware writer SHA-256 | Mapping writer range |
| --- | --- | --- | --- | --- |
| 199 | `ab978c8939bbbb97ad59db461ad6289a0af616cb4020682d7e52c442febb1326` | 21368 · `[68579,72480)` | `77b81cb14714492efa583f3b5102bf3fa48ea29332bb1167ea8617b03f03c42a` | `[1824376,1828707)` |
| 208 | `3d3d1e74896aed1e2224fd2d4ce3aae6f59c4f45563f9226aca5de3c37f47bc1` | 1368 · `[25051,29742)` | `3011518b8b88596f535d68b736e14495ee82aa75a05269a4fa430206451002ec` | `[768304,772635)` |

| Product | Original accessor module | Source range | SHA-256 |
| --- | --- | --- | --- |
| 199 | 52448 | `[1447920,1450739)` | `1ff9856dd808fe2b0af8e723dae17ee058872096ba592fc54960b44f21d6f06e` |
| 199 | 19893 | `[1472439,1472651)` | `ad46cc4c138143ffaf61624131c8521d99083dadef54dfc0e6f206ae1da70340` |
| 199 | 77846 | `[2493376,2501345)` | `48f3ca77d7793c168aa86b1f0571d3f5805eaa77e23eae23b48833483e5b2da3` |
| 208 | 19893 | `[626666,626878)` | `ad46cc4c138143ffaf61624131c8521d99083dadef54dfc0e6f206ae1da70340` |
| 208 | 52448 | `[1177736,1180555)` | `1ff9856dd808fe2b0af8e723dae17ee058872096ba592fc54960b44f21d6f06e` |
| 208 | 77846 | `[1639503,1647472)` | `cdee53a6636365572a113ca4092805bc40888071116a71c51040fb7356fb930b` |

The Pro Click V2 Vertical Edition exposes nine inputs per layer, and the Pro Click V2 exposes eleven, including horizontal tilt and wheel mode. The tested mapping writer discarded the Pro Click V2 wheel-mode Disabled row even though its renderer presented a Disable option; Razinux therefore retains its displayed default and omits that edit. The Vertical Edition sensitivity-cycle input excludes paired second-layer hold, turbo, held macro and toggled macro playback. The V2 wheel-click input excludes paired holds and turbo. Both AI prompt buttons exclude sensitivity and paired holds. Neither app profile editor offers relative profile navigation.

The original combined keyboard/mouse editor with combination disabled produces the same standard keyboardGroup chord record used by the other mouse editors. The original writers exported that record on the dedicated AI button of Cobra HyperSpeed and Naga V3 Pro, and on the Cobra HyperSpeed sensitivity-cycle input. Razinux supports these standard chords while preserving the original restrictions. Combined keyboard and mouse actions and application-specific presets remain pending.

Razinux represents the application-profile record with its short name, optional explicitly stored wired and wireless polling rates, and independent button and macro assignments. A missing device-level sensitivity bank remains absent. These profiles expose the saved Buttons editor and do not claim a saved Performance editor or a device-level DPI setting. The previous original polling replay showed nested wired and wireless polling rates when explicitly edited, and these fields are retained with the application profile. Companion device-level settings, live application switching to the Razer input path, AI launching, and physical application remain pending.

| Retained evidence | SHA-256 |
| --- | --- |
| `remaining-mouse-button-layouts-runtime.json` | `ef5ee529bc0ac714bff27c63c5a8cdc05061d00b77823fef250e393a54666245` |
| `remaining-mouse-button-options-runtime.json` | `7c1e4a858d9fe1bacb3e12119972a119b4a60b67affc5cb289849b6fce4aefe4` |
| `pro-click-app-profile-editor-acquisition.json` | `e1b715561affc8bc38e364fb47bfcaf30b08f0d72cd471cca981a5f4647cf30b` |
| `pro-click-combined-keyboard-runtime.json` | `146598928adbaa9ac9f0927da8f607836d6467ec882aedfca71d7f2363355dd7` |
| `pro-click-default-ai-runtime.json` | `43c3a12c4086824e7f55d9e4e7ada3ae857d1c94551d94047a396708ea891f48` |
| `pro-click-app-profile-button-exports.json` | `e6501ad56bbcf0df810b8f8d0b6f673eaa42d9dfd97a33bc1f71efacb19ae85a` |
| `pro-click-v2-wheel-mode-disable-rejected-by-writer.log` | `87d34a9a875a0b42c9f1fe5306a1e0cb6c816693372f9dc0775e83c8aca478e9` |
| `single-profile-device-settings-runtime.json` | `febed1af24e771ddfefcbe50dc4c2eb2c8ec7521b7ec6807efe2cc5e27a24f5f` |
| `cobra-hyperspeed-combined-keyboard-exports.json` | `e8ff658f7501c310bd75850fc3e76743a15d702aa5d3a62636fd41b4b35e6a75` |
| `naga-v3-combined-keyboard-exports.json` | `787a98adf2974aa0463f8ac9ae023ad145e0293f6b58f1ce789c4fc89e2e13be` |
| `rea-pro-click-app-profiles.json` | `3d34c636b5a49541115d92b6a6ab2c6b6f4f0ebaa313c476e43f7e56847e3ecf` |

Original checksum-bearing software profile exports are retained as Rust test fixtures.

Two isolated desktop trials passed. Each edited a second-layer assignment, restored a paired hold, saved to the unassigned application profile and confirmed persistence after restart. The app profile remained without device-level sensitivity or polling settings in both trials. The aggregate receipt SHA-256 is `d059600477fad3734c5ba957a9790b4743c311011118348a8ab74c837b8bf347`. The desktop executable SHA-256 is `88e21f96914255e08988dabaed50953fd0a6bd75199100b4f19d7c795a584e50` and the resident executable SHA-256 is `1ae73291d83f9691b303230e5816101bf91774730d01f232a5285e408f1f62ab`. The workspace also compiled with all features enabled.
