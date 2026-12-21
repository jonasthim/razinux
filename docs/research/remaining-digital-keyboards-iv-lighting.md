# Saved lighting for BlackWidow Lite, Pro Type and Turret keyboards

The [saved key investigation](remaining-digital-keyboards-iv.md) records the current original manifests, middleware and renderer entry scripts. The original lighting constructor, callbacks, reducers and writers were recovered from those same pinned artifacts. REA 6.7.0 recorded the brightness paths in `ev_d920515b93f68523c0caf2eb2bd474049177316ebb52fb8c04a1345e750bbe70`, advanced effect paths in `ev_6d41ab4af918b864cfc54fded18212fc9d353e300e540a9b58ebb13e6ff0d240` and basic effect paths in `ev_efaf7ca3a9462d4c69e56d03fb62e392cb25b8dbc495f1a2822dae99ad4a0ef6`.

| Product | Renderer SHA-256 | Brightness constructor | Effect selector or basic callback | Middleware SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- | --- |
| 565 | `816c132e6fd5ae58f597106450cbc43dba64ba993b8d09a7b263d32a3f3cf047` | `[5038235, 5039210]` | `[5045562, 5045918]` | `9cac82e5b1cebe7719e06e947cdc6fbd04237c7bc89646aa8ccd2ec6601cfe2f` | `NA` · `[1562893, 1566774]` | `Ou` · `[1622393, 1625259]` |
| 585 | `f448eff229c5b20f41401ea1a94da8305a4dbcdfa5184941b85af70bb30bd9e0` | `[4968550, 4969525]` | `[4975877, 4976233]` | `effee28120f2af292f02524aeda38e264a01e9274da9addcfb8dec3b2d30f1e4` | `uu` · `[1587777, 1591657]` | `oA` · `[1647275, 1650143]` |
| 574 | `97baf052d5fa8743a26dd3e41b0b839410bf22916344b1e83438df7aecd6c6ce` | `[5217644, 5218619]` | `[5309566, 5309757]` | `c60ef69c4e4cbdcf349714df07139250ef75f243ea360067bd48e7419ce6a185` | `NA` · `[1562208, 1566089]` | `Ou` · `[1621708, 1624574]` |
| 2595 | `701ddd212ec7fcfb400c8f644a221c0cd6e0bf746dab79d8d65f585e3a71c220` | `[5219727, 5220702]` | `[5311649, 5311840]` | `4a4e1b3a87ce3bf53f8ac0da9c93133eae3a2701fb3b9e0721b70d6cc3e2b0e1` | `Zu` · `[1588672, 1592591]` | `Wc` · `[1648761, 1651668]` |

The original brightness callbacks ran twice, producing integer slider and switch events for 25%, 0% and 100%. The original middleware writer reproduced enabled and disabled states independently of the stored level. The original export handler generated checksum-verified disabled-100% profiles for all four models. The brightness writer imports pure predicates through the original re-export modules. Products 565 and 574 use module 66059 through 1267, while products 585 and 2595 use module 11772 through 90809.

The BlackWidow Lite and Pro Type routes mount the basic two-effect component without the optional colour-picker prop. Original callbacks and reducers generated Static and Breathing using generic green defaults. BlackWidow Lite persisted those values. Pro Type’s original middleware writer overrides them with the model-specific white values, including white for both Breathing colours. Both original writers and exporters generated checksum-verified profiles for Static → Breathing → Static twice. Razinux supports the two effects with their respective measured fixed parameters.

The two Turret products expose twelve quick effects. The original renderer callbacks and reducers emitted forty effect selections and parameter updates for each product. The middleware writers and exporters reproduced them twice with valid checksums. Razinux exposes each model’s measured saved Lighting controls, preserving ordinary-key assignments and macro links. The Turret profiles also preserve Game mode. Physical application, per-key layers and real audio or screen sampling remain pending. The runtime captures were isolated from hardware.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `fourth-lighting/legacy-brightness-runtime.json` | `7d8b24a0d9a61be07ebc666b20d3b5c8779133cb34bd96a1889d0147cfe84dbc` |
| `fourth-lighting/keyboard-brightness-exports.json` | `3db6e7c3f21062b8b2b4e4afb98504a317bf539bfb2738e280f4e3efa09ed7ba` |
| `fourth-lighting/legacy-quick-effect-controls-runtime.json` | `88c1feb737d79d3ad94adb485f860b9faa0b67443888ff2137c36ff3e4d94643` |
| `fourth-lighting/keyboard-quick-effect-exports.json` | `63126001b900d196d9cc13871c6f849baddae3b7f78086bd37a3d361e97adfef` |
| `fourth-lighting/basic-effect-route-evidence.json` | `c95d9eb1b48dcea21fa5d88b8eeec7c2eccf6f62e99030f10bf9acee992a03d3` |
| `fourth-lighting/basic-effects-runtime.json` | `bd380432e8266e7ca00edbe6b07e4101aaa1e25805071dce4dba7a6e9c429af7` |
| `fourth-lighting/keyboard-basic-effect-exports.json` | `c443cdea1de718521eb6554867bae8fe218f80aa6dad60c930c46303146841d4` |
| `fourth-lighting/rea-brightness.json` | `a76fd35c93cfc1fe65297f522f19e811e44a514376baf4bd79ccc06e61876506` |
| `fourth-lighting/rea-effects.json` | `8fbdeb174c9e96fd18181ceefa1b1ff3a7ef48791ddcb62e4cc4122afe8f48a9` |
| `fourth-lighting/rea-basic-effects.json` | `ad9c2fc330ba81fbed7616c94ea364b5194d568edeabc9c992c43cdbc12aa5e4` |
| Isolated Linux desktop receipt, product 565 | `eef2b9cd4ca8b4ffeeb81a60914f5f42b78927c3b06423016480a5e5292116b2` |
| Isolated Linux desktop receipt, product 585 | `7137c0ef27b317791581aa012499c0c0c1d950dcf6bd0df34482c8dee9bf0d80` |
| Isolated Linux desktop receipt, product 574 | `3be9e1140acc3cdaf06bdb279a204d069ffe86dc679e735633c16ae3167d3a27` |
| Isolated Linux desktop receipt, product 2595 | `2aa328e3afdfa3386a99e1c388c25f52555cf94e718f016606b08aff2384a082` |

Four isolated Linux desktop trials verified explicit brightness and effect saves, the measured fixed colours on the basic devices, Wave, Wheel and screen-area selections on both Turret products, preservation of other settings and resident restart. The 565 stock export's white Static value falls outside the measured authoring contract, so its effect remains unmapped until explicitly chosen. The 2595 trial was retried after adapting the test to the additional colour controls in the initial Static effect. Device access was disabled.
