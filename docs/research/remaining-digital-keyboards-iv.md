# Saved keys for BlackWidow Lite, Pro Type and Turret keyboards

Current official middleware and renderer manifests were reacquired on 21 December 2026. All four middleware manifest hashes matched the retained catalogue. The currently declared driver packages and their digests are recorded in the acquisition evidence. The driver binaries and firmware remain a separate investigation.

REA 6.7.0 recorded the original configuration factories in `ev_73b4b73afe4289f1e00ab2794aa15a3263fb2f87ae36645eefaaef0a84114c20` and the assignment, Game mode and profile export writers in `ev_b1e68ff18d573d9823dbe7423a3fb90dbce5944ff7ee9a1403b5275875e4ab5f` and `ev_52148bc939933ef5cbfb2c8f2352ca8d2e2149f57a930a7be48aa5c5f1af036a`. The current manifest-declared entry pages identify the original scripts. The original factory and renderer geometry functions each ran twice in isolated Chromium. The BlackWidow Lite US layout exposes 85 ordinary editable usages and Pro Type exposes 102. Both Turret products expose 84 ordinary usages and two display-only controls.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Configuration factory range |
| --- | --- | --- | --- | --- |
| 565 | 2609301510 | `c017495280ee2056a696ed2c76c8115307f40665d18acf471718020a37f4c21f` | `1e27e8f9c8d1db21988ac34978cb5e6101cae0621859a73585b97db8ef00a0da` | 26061 · `[143372, 146922]` |
| 585 | 2609301510 | `9a42fdc84d8425b2f217d44aa79b09d8a620048579662bb4ea5a47be00f25f41` | `31cf415406c1073a83bccd25080caf0577ee028778859b973af7023f99179df0` | 21503 · `[130018, 133473]` |
| 574 | 2609301511 | `f07d15c40e2fb55401dbe30559e7d334314ea020281f6c1ef0c78af69d697778` | `a462351ffde0b4e52fb4d6de73b9d376c33c100b268a201f75a80ed6cf18bae3` | 26061 · `[141518, 145862]` |
| 2595 | 2609301511 | `03fcdfed153383b6deb44ecdd3de7d3b8b9ca3a88dabfec6811091b04177f8bc` | `7c345e5a05709942a8fa784ca9453a2c212df67bdca36f9d44b67373a04b53aa` | 21503 · `[130173, 134775]` |

| Product | Renderer SHA-256 | Renderer layout factory range | Assignment writer range | Game mode writer range | Profile exporter range | Core middleware SHA-256 |
| --- | --- | --- | --- | --- | --- | --- |
| 565 | `816c132e6fd5ae58f597106450cbc43dba64ba993b8d09a7b263d32a3f3cf047` | 1368 · `[103897, 153864]` | `[1590139, 1600775]` | `[1703236, 1706776]` | `[1656446, 1658062]` | `9cac82e5b1cebe7719e06e947cdc6fbd04237c7bc89646aa8ccd2ec6601cfe2f` |
| 585 | `f448eff229c5b20f41401ea1a94da8305a4dbcdfa5184941b85af70bb30bd9e0` | 1368 · `[101773, 163838]` | `[1615021, 1625660]` | `[1728144, 1731684]` | `[1681346, 1682962]` | `effee28120f2af292f02524aeda38e264a01e9274da9addcfb8dec3b2d30f1e4` |
| 574 | `97baf052d5fa8743a26dd3e41b0b839410bf22916344b1e83438df7aecd6c6ce` | 1368 · `[218338, 267911]` | `[1589454, 1600090]` | `[1702551, 1706091]` | `[1655761, 1657377]` | `c60ef69c4e4cbdcf349714df07139250ef75f243ea360067bd48e7419ce6a185` |
| 2595 | `701ddd212ec7fcfb400c8f644a221c0cd6e0bf746dab79d8d65f585e3a71c220` | 1368 · `[219342, 268915]` | `[1616252, 1626945]` | `[1731072, 1734636]` | `[1683399, 1685042]` | `4a4e1b3a87ce3bf53f8ac0da9c93133eae3a2701fb3b9e0721b70d6cc3e2b0e1` |

The Turret renderer exposes two layout factories for each product. Both ran twice and returned identical input identifiers, usages, supported function choices and key bounds. Their measured compact tenkeyless layout has an Fn key in place of right Ctrl. Razinux draws those physical positions using its existing rounded keycap geometry.

| Product | Additional layout factory |
| --- | --- |
| 574 | 373 · `[13874, 63447]` |
| 2595 | 373 · `[13874, 63447]` |

The original renderer layout lists the Keyboard Function, Macro and Disable choices for the admitted keys. The author requests used the named-key group shape recovered from original renderer definitions, with no modifiers. This was a constructed input to the original writer, and did not originate from a running Synapse UI interaction. The following original renderer offsets locate named B and C shortcut definitions.

| Product | B offset | C offset |
| --- | --- | --- |
| 565 | 306913 | 304568 |
| 585 | 441751 | 439406 |
| 574 | 433645 | 431300 |
| 2595 | 435653 | 433308 |

The original assignment writer persisted A → B on the base layer, A → C on the second layer, B disabled and D linked to the recorded macro on all four products. BlackWidow Lite and Pro Type lack a Game mode field in their original profile. Both Turret products persisted Game mode state 2 and disabled Alt+Tab and Alt+F4. The original profile exporter produced checksum-verified stock and changed files twice with identical results. Local storage and bridge callbacks were isolated from hardware. Razinux exposes only the measured ordinary key set, supports the saved profile and macro links, and keeps imported settings unassigned. Lighting and physical device application remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `e52ab8a3668cda6496f58e6a6ed85e330c3a93e5aa88e9847881a02f579651e1` |
| `ui-layout-runtime.json` | `c234c08497c0613f2a37eca56bb7a811573dde4bdbd0e153c100e8cda67bc7ad` |
| `compact-and-basic-keys/stock-profile-exports.json` | `aaea18bc0b03188dbd4a1708a1f79353fd8fa10cd26bfb86d63df7e015eac67c` |
| `compact-and-basic-keys/changed-keyboard-exports.json` | `a1595cf5e7853ee23d05797a209c6b39d0b390a2b60f385263b78f75740953af` |
| `compact-and-basic-keys/rea-configs-ordinary.json` | `ad2f4554985db9febb3ab3842d63f014c74f5b3f92fba3fc6b684fbb9b95f1c2` |
| `compact-and-basic-keys/rea-writers.json` | `2906b639db28a5c3995b451ca69c23ad94058fbe04e2677c8af72c61399a60f1` |
| `turret-layouts/ui-layout-runtime.json` | `36841f51ff5cb15162ea19cb74c1f7afcab944962441deb0d77b21d53b80108f` |
| `turret-layouts/stock-profile-exports.json` | `ce8abdb7289385625d5ba075d5c8208ea98f74344dd932d2298fad424750a1ee` |
| `turret-layouts/changed-keyboard-exports.json` | `4b7dc481ff4a4849001b8cf6923477e51d225e1eff0d0945ad68ff863f2e234e` |
| `turret-layouts/rea-writers.json` | `c775edd42fbc30c1d17881e1d7fd2fc09c0c3a52130a5dd155c86a45b5f0ffbe` |
| Isolated Linux desktop receipt, product 565 | `23021608848ac4a7519a49bc8ebabd64c16f1f733c396de3e92ed921b29c22c1` |
| Isolated Linux desktop receipt, product 585 | `76d7881a47305efc0e4aca5024177f5786a07ece587cc787785a1ed7114da8a9` |
| Isolated Linux desktop receipt, product 574 | `afa9a23453acf6df64e5fd9da92ad7463150cca77cc86effc0c9da2a6fad382f` |
| Isolated Linux desktop receipt, product 2595 | `ec7f9424417240941db695a27ca05e1ac7e865dab36dde1afd5c9692a38bea00` |

Four isolated Linux desktop trials verified import, base-layer assignment reset, preservation of second-layer mappings and macro links, and resident restart. Both Turret products also verified explicit Game mode save from Keys. Device access was disabled.
