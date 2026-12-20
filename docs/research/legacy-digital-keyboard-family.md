# Saved profiles for eight legacy digital keyboards

Current middleware and renderer manifests were reacquired from the official Synapse distribution on 20 December 2026. All eight middleware manifest hashes matched the retained catalogue. Manifest-declared driver installers are retained for separate device research.

REA 6.7.0 recorded the original configuration factories in `ev_065e7fbefe88aeb511e52a57c7e32499765c6253b4312653e4c4bfc93869e3f4` and the export, keyboard assignment and Game mode handlers in `ev_b5a92f27d194afe7a7b58ab3c15d2afb3856bab16cc2642d3f1ea2d92c9bb5d0`. The original middleware module registry and UI geometry functions were executed twice in isolated Chromium contexts. The US renderer layouts supply 85 admitted ordinary keys for BlackWidow TE Chroma and Huntsman Tournament Edition, and 102 for each full-size model. Dedicated macro keys, Fn and other special and media controls remain outside the ordinary-key editor.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Configuration factory range |
| --- | --- | --- | --- | --- |
| 515 | 2609301508 | `dc027245ab7cd03e12e00866ac8259b305ed1c934736861ceef15b1bff26aae6` | `febd2ffc09822953db3e300a469cc63f8bcc97d384843c97c87efeb451826101` | 21503 · `[130028,134242)` |
| 521 | 2609301504 | `2fb467aa7bbd244569dc1f08fe95e99151d045b8baa370c38eb19cab8e8bd10b` | `051bb086289490de3575b91133dae32e7cf24e486b39863437e313df555f8ce0` | 21503 · `[130173,134554)` |
| 550 | 2609301505 | `e32222a6de604cb7d92f287a2ac7c30ffff36186c4271b171fbe9c3a8f26e90f` | `f25aa10b6c7a6e885831088ce6f781a874171bf520712338d5b24fc49e69cb11` | 26061 · `[28499,73666)` |
| 551 | 2609301508 | `19f8e0284117ae0de20d613a885f67dff661b9b37558a38758211fc99b648731` | `f0c13eaec0a2abf237bb12f239d4462d46c7b2bbddc140b6735aefacacca4124` | 26061 · `[141518,185617)` |
| 552 | 2609301536 | `5b2af49ef1753c8d59d4b4f0cffddf69308957723f223b6dc36bc5b670287c36` | `1e3d2ac9a9c8191e18fa7b13370f8715854420281dab4f29fe643adbddda2cd2` | 21503 · `[130173,175863)` |
| 579 | 2609301505 | `cf674ca1b92db90c1520b902c26963451968f403322b7ee4d1fd7194bc0637a3` | `f4b3c326e41b83ff505cbf926c0a4513ea1b04bdc32d53966c9a7f6d733781a6` | 26061 · `[141518,179124)` |
| 605 | 2609301505 | `1a855bf5df9c9ba0d46de0eeaeb1cbece45fbf1da0ebad50a6311927d6e7941d` | `22324543340cb85579c413a7c2f7d7a26922b0e68b7e4b3cbb5db301d5563c36` | 21503 · `[130173,174181)` |
| 606 | 2609301507 | `13cbbe4dac8b5b610739e6d4e4fe87d7455208414b25a08a4c6955e4470f6d72` | `0bb70b5faa78314705ff436b0acde5ac91fb84065657db5abf6e07ad25d80565` | 26061 · `[141522,204758)` |

| Product | Original renderer SHA-256 | Layout factory range | Editable ordinary keys |
| --- | --- | --- | --- |
| 515 | `dc194179f064b0f2d8c0ca7c0a53252da90630c6b3829b1ea146818e22f1ec86` | 21368 · `[854622,917399)` | 102 |
| 521 | `350134b52c5f723652e924f024b1a2574819196b34694de8d2f7058f182c8f82` | 1368 · `[104218,154363)` | 85 |
| 550 | `f11b589eebe4bd2443899f342539934b09a59854dec74968920e4db6ded22eda` | 21368 · `[76813,139836)` | 102 |
| 551 | `e5d1429989482a8eeb8ba98e1c6f14888364dee5fa7ce9aec7a0e3d8d494e32b` | 21368 · `[91247,152576)` | 102 |
| 552 | `547067302ff0d95970e491bed22e15f31d09f5a5e609d150a789155b4f35af4c` | 1368 · `[676318,739155)` | 102 |
| 579 | `6b4ed1817750d3100f321f394a44cf2997c2c6ead8096bf5fad0a8f89fe9387b` | 1368 · `[102995,154091)` | 85 |
| 605 | `b51b487f9330097412dd6c3866074144e2b07b54cb3b94ce5d18d62bbe301d62` | 1368 · `[104675,169161)` | 102 |
| 606 | `18251e8eeda90e468aa084424fe578755db9c6a189d061a49def50cc09e1881a` | 1368 · `[102259,165423)` | 102 |

The original key assignment handler stored A → B on the base layer, A → C on the second layer, B disabled and D linked to the recorded-key macro. The original Game mode writer saved state 2 and disabled Alt+Tab and Alt+F4. The original export handler generated checksum-verified stock and changed profiles with identical results in both runs. Local storage and bridge callbacks were isolated from hardware. BlackWidow Chroma and BlackWidow TE Chroma return empty middleware `BUTTON_LIST` arrays. Cynosa V2 returns renderer geometry rows without keyboard output groups. Those three author requests use the named keyboard-group fields recovered from the original renderer and its measured key identifiers. The other five use the original middleware assignment templates. The named keyboard-group object for B and C is present in the pinned renderer source at offsets 924278 and 923908 (515), 318938 and 318568 (521), and 1166498 and 1166128 (606). The named-key author request is constructed from the recovered reference shape and the original storage writer accepts it.

| Product | Common startup chunk SHA-256 | Export writer | Assignment writer | Game mode writer |
| --- | --- | --- | --- | --- |
| 515 | `4498c6235a9ab5f21425ee335cb3ef91ec0ea0d20efc981900855442b44bf5e8` | `Vu` · `[1674063,1675679)` | `lu` · `[1605522,1616405)` | `vA` · `[1722525,1726392)` |
| 521 | `5381d9f20b250365c23fc83d5e093f3de54ffc33e8a1fcf9d0c7e5c0a7d8d6a9` | `rA` · `[1683385,1685028)` | `yc` · `[1616238,1626931)` | `MA` · `[1731058,1734622)` |
| 550 | `e26b0865b4a1326521f0fcb121e2319ea5160aff55b7472b87623fbb8bb15667` | `Tu` · `[1326940,1328544)` | `QA` · `[1258779,1269591)` | `Xu` · `[1375100,1378963)` |
| 551 | `ec75b8398cf608d2b8617310017230fef2b0ba77812b29d49e4a6126f862e094` | `Qu` · `[1655719,1657335)` | `eu` · `[1589412,1600048)` | `yd` · `[1702509,1706049)` |
| 552 | `df64bbf34045b90d99eae2f6228d354523036743a7a07d75b54ba84f33560641` | `rA` · `[1683397,1685040)` | `yc` · `[1616250,1626943)` | `MA` · `[1731070,1734634)` |
| 579 | `0b084d9303333526e26ac4df0f61d7b4b5cfc163c8f0ec856d91543a7fc6b8bc` | `Qu` · `[1655727,1657343)` | `eu` · `[1589420,1600056)` | `yd` · `[1702517,1706057)` |
| 605 | `fe7865a6450fc189b85f11f662f9ed4af04957794c839ab207d2581799c71df0` | `rA` · `[1683381,1685024)` | `yc` · `[1616234,1626927)` | `MA` · `[1731054,1734618)` |
| 606 | `50012f61e5d1c8c501f2281d539ee469414fba404c53698e244b5c93e8c09df6` | `Qu` · `[1655913,1657529)` | `eu` · `[1589606,1600242)` | `yd` · `[1702703,1706243)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `acquisition.json` | `f09f04e5608048c6fdc017be35bf1628ab78e21e377766934faeaed3c6a35145` |
| `ui-acquisition.json` | `008d78dde32dd3d6074471d9b30c0cadd143b0b7f446a7fdcfb1f24c1e4ca46f` |
| `runtime-configs.json` | `ce1419560650f5f99f276bc9b4ab9f03e29b430179bb39df0447b3a35dde2693` |
| `runtime-layouts.json` | `343b822b3db7413062334460d6e2359f150ae773a2e55cae67de7d395e65d069` |
| `ui-layout-runtime.json` | `52bc6e8b7974b004686714643fe0d4eb16f4bc768e4a853c786973ccd7ed299a` |
| `stock-profile-exports.json` | `fd5e5b2756c214f0c59cb1921d0d750e93e8f1b928c7c546d9a106b5d2e71b60` |
| `changed-keyboard-exports.json` | `dfdd3e3012b718d8418c58fab37e761e81210fffbfe5850fc8b4badd7e35686a` |

The Rust saved profile editor admits the measured ordinary key positions and supported assignment actions. Unsupported rows are skipped during import. It preserves saved Game mode and linked macros and reopens the saved workspace. Native assignment application, additional media and special-key actions and lighting controls remain pending.

## Linux desktop acceptance

Eight isolated 1280 × 800 desktop trials imported the edited reference profile, opened the saved model-specific Overview and Keys pages, disabled Game mode and reset only the base-layer A assignment. Each trial compared the complete saved workspace and reopened it after restarting the resident.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 515 | `ea39b03e5da32e24e18c81f7a0d0d8d2aac2939c9be3dfbe51f46f284f6a8331` |
| 521 | `0b40fa8187c4c8cdc2ebf5e9ed8e2937c107e7a62cd66ffc9224bedbf6176d63` |
| 550 | `f9f3ba48bb7c91c9f7016e73126eaa0462984ab5ad78accb277e2d71faf2ef66` |
| 551 | `2e098006919d456ad811e5f38b60cb548b7bd285e43eb29899d294308214db2d` |
| 552 | `18c89249319032730cfd73f6c4549c9385da658e797b8465f27f8b3f641eb4ba` |
| 579 | `15d6f242a905628a7b366a7fef5b6f540bd3eda700dcf5aae5d9299469092958` |
| 605 | `fb65ff52c777857dac66d621aa26fda81f2886ee5b395d8625714360facca97a` |
| 606 | `25e112e532c67c3dcaa60f715103bfca43f999b564537c737accf3d9f550e15e` |
