# Additional modern Huntsman analogue saved profiles

Current official Synapse manifests, renderer entry scripts and middleware scripts were retained with their digests on 21 December 2026. The original factory and renderer callbacks were invoked in two isolated Chromium runs per product. REA 6.7.0 recorded the original stage and Rapid Trigger functions in `ev_0d2d14a652ba3431b48d69f9de4983a98b89250356e5456cdcaa9b91ffd862f1`, the shared assignment-save function in `ev_c746d0adb013704c6ca625f8a230edc3a97381b22ccd8805f9b5a5ee7340fd19` and the middleware profile writers in `ev_890b6b0e82add8f07643b321159ddf5dd67552d9bc39fa625d4ea4327d0bab7d`. The selected layout geometry uses the already measured SVG loader `ev_13f0c41e1b141f089aed489ce2b6a66fe07ac5dad3465a04ee932bc969c82358`.

| Product | Build | Middleware manifest SHA-256 | Renderer main SHA-256 | Measured physical keys |
| --- | --- | --- | --- | --- |
| 720 | 2611130746 | `01a47da6f017a0543cfb8051626ea28700a7a47f69ad8c6326ebdc36cde0b420` | `cfec63c63b79807955f8ccfaf042df68e62b980780b90239e50172c4eb9dbbbc` | 82 |
| 721 | 2608020931 | `91509adf8d2cbfd00dc53cfb6c6c17a9afc1e3d86111697151ef0a1a2b3040ae` | `74bf698a68c31baed490a6192fa15d269429d3f4a2b1507a94dbbff49e3f542d` | 59 |
| 740 | 2612090831 | `045256771f5873b8671a01cfc3385a0db76c2c2954e2bd711530b0f4510eb3e4` | `8cd524a013f087aa9fb87ec570eb676645528e26b4eab6d6714888873902dedd` | 66 |
| 741 | 2609301525 | `c9beafff5bd57b6e410632059b1c74e827e9e6d836b8222df4bbf9f10ef07352` | `0ab45d4d41f822f7eabf0fe6f5f4ba8a8eff1908eb2beca8d03fdf29324b730d` | 85 |
| 746 | 2612090831 | `040340a69cc9282b8f99fc18c23330ca9ec57787c632c52426aeeb6ff9b68548` | `74e1f6f97e34625d71cd96761fa47d9856ef9e6f849ee528746705ef07aeee9d` | 85 |

| Product | Middleware core SHA-256 | Assignment writer | Profile exporter | Snap Tap writer | Continuous writer |
| --- | --- | --- | --- | --- | --- |
| 720 | `81a244ec82cbd58f0ccd9ca2f6e20a6a287839160db4911462036f4fe3349618` | `eu` · `[1268489, 1279358]` | `Qu` · `[1335029, 1336645]` | `$A` · `[1265951, 1266597]` | `mp` · `[1446863, 1447588]` |
| 721 | `f88c11af6194858ef5efe7d12675d76fc88874dd4e69361d62883c7a22071229` | `Hc` · `[1617337, 1628056]` | `Iu` · `[1685215, 1686813]` | `Uc` · `[1615011, 1615614]` | `$d` · `[1797532, 1798253]` |
| 740 | `d202ea98a9c5c8dc1b5ccf34cfea7846aa78b821314221ad06f064b3e748ce8c` | `jA` · `[1258424, 1269236]` | `ku` · `[1326585, 1328189]` | `GA` · `[1256155, 1256732]` | `ep` · `[1440270, 1440991]` |
| 741 | `b36a482b3081027f5913bdf4e6929cb817cb5dcf3d70a4162df4619ba47805e2` | `QA` · `[1257789, 1268601]` | `bu` · `[1325950, 1327554]` | `KA` · `[1255472, 1256075]` | `Zd` · `[1439635, 1440356]` |
| 746 | `8ac4fc43fb5561836fcacd5281062353c0d55030a39d9250dd4736f3f4e76ea4` | `jA` · `[1258424, 1269236]` | `ku` · `[1326585, 1328189]` | `GA` · `[1256155, 1256732]` | `ep` · `[1440270, 1440991]` |

| Product | Stage chunk SHA-256 and callback range | Shared-save chunk SHA-256 and callback range | Rapid Trigger chunk SHA-256 and `setValues` range |
| --- | --- | --- | --- |
| 720 | `eec1236a07ad6afe44bc3deedd09ceb709baf0ef85db58444f13e27847f38b09` · `[5144, 6705]` | `30093abc92136ed28effbc35a2bf23b448824c5f5fb46e8350c686c4f251a367` · `[43090, 46964]` | `dd2dcb91cc204570d907fd3e50398081632fae55601245e8c4f6bcd9f4b6eb7c` · `[218146, 219134]` |
| 721 | `f08400d3f211ec2f302afd18529ff78037ca9733fd219cf5c87b0ac764c4c579` · `[5221, 6782]` | `3b8b0a2e4dc93dae8dbfa61d4b30a5b6508506561e9b9ea44dc1670fd944355c` · `[43167, 47041]` | `1468a44f5833815159c722c868d6765554d400879157cd35870d42b03915cedb` · `[212775, 213763]` |
| 740 | `847f8125dcefb9eb02233e086bf53c11e5f15b0b548ed3848f5c3d28fc367e9f` · `[5136, 6697]` | `08c2eda87d2a1166b80a6bb9d30e13a2bea96f0e37a387a906ae2b09cb631024` · `[43082, 46956]` | `4e7825f2bf61e68daf201d4ce72724f8a957beed566febd981d405d258c6be30` · `[218423, 219411]` |
| 741 | `44d63b4a06fb72f7e6ca55eea20b6044364437fd0b357c8ff090a442028f2622` · `[5213, 6774]` | `5faa6c6fea5d319864571527e77fe3ab34b41f73792b3cba4db3b531574b9f72` · `[43159, 47033]` | `08ea69c842f0320795e515b8ff525ed4654c035ef0a3fc8e172f78821df2f387` · `[212743, 213731]` |
| 746 | `26d7c12e87e172df2a395270a597dd80a244055f059afd67dcfa90c2c897e695` · `[5136, 6697]` | `2e61e974ce29a8a8471d56d3d4efaf2b16b99a3762fb2a7ff058d293f58696d2` · `[43082, 46956]` | `350ecc1b026828cf088d9d227634b4f20a4f2fe6edeac427f4ae82b4afd4c9ad` · `[218162, 219150]` |

The initialised original standard converter uses 1638 raw units per step, 19656 as the default and 65520 as the measured maximum. The original two-stage callbacks move secondary actuation to step 40 when primary is moved to step 30, and move primary to step 5 when secondary is moved to step 15. The original save callback mirrors a changed primary threshold to both layers while retaining the distinct secondary assignments. The middleware writers normalise release to the actuation minus one step, subject to the minimum. Original Rapid Trigger callbacks convert the measured 0.8 and 0.7 slider values to stored press and release integers 3 and 4, respectively. All five original products dispatch the Snap Tap E/F pair and enabled state, and their middleware profile exports preserve the changed pair and Continuous Rapid Trigger state. The offline replay substitutes the app-engine compilation boundary and sends no USB operations.

The selected US SVG module returned geometry for every admitted physical input. Product 721 has 59 rendered ordinary keys and eight additional logical navigation inputs without physical SVG geometry. Those eight inputs remain outside the editable layout. The other four measured physical counts are 82, 66, 85 and 85. The Rust editor retains product-specific key positions using original Razinux artwork. The standard analogue saved settings are supported. Single-key Snap Tap, dynamic sensitivity modes, special controls, Lighting, Game mode and live hardware application remain pending. The 742 low-profile product has a distinct 28-step range and is tracked separately.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `analog-converter-runtime.json` | `ec4a6c6df4b591e8912299a06401399ee1dd0e46534df1f7cfe6372352d3121a` |
| `ui-route-chunks/svg-layout-runtime.json` | `8bd5a71871172e793cc429a615bdf65444db54e2418d5069db70dd93b2b999a9` |
| `additional-modern-analog-stage-runtime.json` | `c26b6214d1fab54c7c3d66b5d8a43d1340e6e556159447b989f56dcaff0a4724` |
| `additional-modern-analog-shared-save-runtime.json` | `afbcf538c61da3908646629418f79e6bbde8685849031a5d4ebd9a27927dd1a1` |
| `additional-modern-analog-mapper-runtime.json` | `c9096636c92840dcdfc525647305d76bf164ef5facb00d947b300b6ca0a87c29` |
| `additional-modern-analog-global-exports.json` | `5bf67e4dc93a30a791f6608e75e6e5fd1a913a9a17bce0841a4e6a9491c690ad` |
| `additional-modern-analog-snap-actions.json` | `4b308ca84ba21e46b7c0a382211106efe7af5348f60faebe32163224d7c843fc` |
| `additional-modern-rapid-ui-runtime.json` | `79e25ff110dbf536fac23e55380e7c83360ce9dadb289d208f9dca3ceaca87ca` |
| `rea-additional-analog-profile-writers.json` | `c21b980e8154c5a53ca4ac30b44b6383cae1e1038ecc4a39bac64699aa95f646` |
| `rea-additional-analog-shared-save.json` | `b3f3687f7cf3412571ac01d96c9c950c16c9ee744843be01c716bf1a153322c1` |
| `rea-additional-analog-stage-and-rapid.json` | `b8bbe9d98f0db3187b8d2781d2934021172ca5f3124a35e0b66e073527d6baca` |
| `changed-additional-analog-global-720.synapse4` | `0da8e0e024e0c79aff99ba5723974ffbda1755d4dc785bc10a7816f16a3b3866` |
| `changed-additional-analog-global-721.synapse4` | `3e2beb998dc897d591045573329b0388d867a9b0a9fe393bf32fde512a457c6f` |
| `changed-additional-analog-global-740.synapse4` | `40ac4b33eec424ade82c9f35c8f428cd91b56c1f170cc0b917bc0a0d7a89937d` |
| `changed-additional-analog-global-741.synapse4` | `94a8cec1ee695e9f96c5fbfe4acb7798be4c485860eb64349b2b9ade9dd25a31` |
| `changed-additional-analog-global-746.synapse4` | `0b301ac9e6c0190191b6e0ccb2884d3748782475fcdbb134989c386b6eba473c` |

Formatting, Clippy, workspace tests and build passed. The first workspace run preceded creation of the 0.1.74 release notes and the package artifact tests failed because their required notes file was missing. The completed rerun verified the packaging and workspace. Five isolated desktop trials imported the original changed exports, edited the shared first-stage actuation, disabled Continuous Rapid Trigger and Snap Tap, verified Discard and compared the full saved workspace after resident restart. They used devices-off sessions.

| Desktop trial | SHA-256 |
| --- | --- |
| 720 | `379b701772544f8cf559c37572d64f1ccce3c47e96dd2d7962984049fbc955a4` |
| 721 | `338cbcb897eed1d61a46c154fbbe60f68be9d4e6db21215e40708de824f27958` |
| 740 | `5ad4b5fff048a368c1907f55c7e5ea9a9da1290ceae615f92d4ea76526ac9148` |
| 741 | `1a2d3a444d1a8e7475e414310fddfa98998b34393a936706b5de1bb24582b686` |
| 746 | `0973722adca45a9d54e136cc169ead8ab8fdd88939fea3b553e4ecdce601b4f2` |
