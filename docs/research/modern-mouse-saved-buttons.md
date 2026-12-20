# Modern mouse saved assignments

## Pinned reference

The six pinned December 20 Razer middleware and renderer applications, their native drivers and exact identities are documented in [Modern mouse saved performance](modern-mouse-saved-performance.md). REA 6.7.0 analysed the original renderer layouts, lazy assignment authors, profile navigation and middleware mapping writers in evidence `ev_65e8ac011ed56db12a60434ed8768600e2a567df0d362b81d8df97b28657390a`. The renderer lazy chunks were acquired through their original pinned main resolvers.

| Product | Renderer layout SHA-256 | Module and source range | Middleware mapping chunk SHA-256 | Writer |
| --- | --- | --- | --- | --- |
| 145 | `7e4f81617c78022412a31e7838ef32c9482a5b04f69998be1a82238b13804d6d` | 1368 · `[115318,119719)` | `d80f6f5040ba47ba1b275ed5bb9f6f4aaa1294307c8bbbc0fa5023a8389894e0` | `Ht` · `[1557256,1561614)` |
| 163 | `031c1d772a4b3b13dd7667f4675a12c7a5ead622b66c9a76cafff8d4ea053c9a` | 1368 · `[107799,111270)` | `28c295a2f7e0ce33692c89877ac8bf5d39f10983a712ee541e3f5266fc927a22` | `Ht` · `[1596611,1600969)` |
| 178 | `116a1dbffb58118506f0072703338bc76742df53bbef6b3ff1732755274368ef` | 1368 · `[115210,118672)` | `09ddd732600772ab2adec7d9bece6e222667ba61ca81a47efa69e6da80a6b906` | `Ht` · `[1557262,1561620)` |
| 184 | `9431a494283d3082af028b46e3dd30732ce4bd900724276ec048dc122067d0af` | 1368 · `[105150,108612)` | `1adca4742024fd4d31b2df9b18dc6fe12d42addca263b779ea8fd5bfb22f0120` | `xt` · `[1554695,1559026)` |
| 190 | `7e6d570d74640d616f25e096bedb40b3eb726ee227d90d5fde15e829f0e7f5d8` | 1368 · `[106592,110035)` | `192f3e8ecd83b52d2d7a50c7c2a5c8e1fa8714cc307b7e761571ff402c704d36` | `Ht` · `[1559120,1563478)` |
| 229 | `fd77d2c097d64e3dea846bbca9868903f472930c454070564bbd658f2b771bb0` | 1368 · `[108978,112486)` | `eb3f6464e65694e43bfdc5f48a8e2666ff587ce57e7fc566e75f42a7ca8aca80` | `Lt` · `[1545702,1550007)` |

## Measured behaviour

The original renderer factories were executed twice in independent offline Chromium contexts, with their own pinned lazy chunks and one captured standard macro record. The original author methods created assignments for both layers, and the original middleware mapping writer retained them with device application disabled. The original exporter generated profile documents and their original checksums. These executions performed zero physical USB operations.

| Product | Saved input slots per layer | Repeat eligibility for mouse clicks | While-held macro on sensitivity cycle |
| --- | --- | --- | --- |
| Viper 8Khz (145) | 10 | Primary, secondary, wheel click, left and right side buttons | Yes |
| Cobra (163) | 8 | Primary, secondary, wheel click, side buttons | Yes |
| DeathAdder V3 (178) | 8 | Primary, secondary, wheel click, side buttons | Yes |
| Viper V3 HyperSpeed (184) | 8 | Primary, secondary, wheel click, side buttons | Yes |
| DeathAdder V4 Pro (190) | 8 | Primary, secondary, wheel click, side buttons | No |
| Viper V4 Pro (229) | 8 | Primary, secondary, wheel click, side buttons | No |

All six layouts contain primary, secondary, wheel-click and wheel-direction actions, side front/back and sensitivity cycle. The Viper 8Khz additionally contains DKM_M_03 and DKM_M_04 with default Back and Forward. Wheel rotation accepts once, repeat and queue macro playback. Other buttons offer toggle and while-held playback subject to the model restriction above. The sensitivity cycle supports its paired layer hold but does not support repeated mouse click on these models. The four relative profile navigation choices were authored and the original writer retained CycleDown. Specific-profile references and other unverified action categories remain pending.

The generated profiles exercise Secondary click Forward with repeat at 10/s on the second layer, a Ctrl+C chord, a paired hold, disabled sensitivity cycle on Base and cycle down on Second, media volume up, linked repeat macro and relative profile navigation. The Viper 8Khz includes an independent right-side Key A assignment. The stock defaults and edited profile fields remain separate and unassigned.

## Receipts

- `mapping-factory-replay.json` · `c3b863ef78a067666a32c275fcc17df775353cd7a33cc1cd086bd4081dedd555`
- `button-layouts.json` · `934fdb55baf7ac7bc7f27dd2d615aac76aa7703dee8b0e79c5d4b69bcf5a6cca`
- `lazy-button-acquisition.json` · `4c5720558e7303a6ad672dec30726002b4a61bcb83fc5b3153d8b38ddb0292a6`
- `modern-profile-switch-acquisition.json` · `035c197b4e6c0542f093292253d918f8f8328e155517169ace9c2b71743f0b53`
- `modern-button-options.json` · `fe10e9eb8670205895756e52e67cf2b2718a86d558b27843faebe08b026d060b`
- `modern-button-profile-exports.json` · `0d64450ea6ab0dd4cdfa931fb3d9dc76ea11a2f062775d65573087215857dc5b`

The Rust fixture tests retain all measured assignment slots and macro links, test the paired-layer restore and independent Second-layer rebind, and reopen the saved profiles. The original Buttons editor uses its existing line drawings. The sensitivity-cycle marker is separately labelled while exact physical positioning remains unverified. Device binding, firmware assignment write and readback are still pending for these six models.
