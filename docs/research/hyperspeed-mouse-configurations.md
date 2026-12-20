# HyperSpeed and Orochi mouse configuration references

Four pinned Synapse 4 product configurations were acquired on 20 December 2026. All four middleware manifests matched the retained catalogue. REA 6.7.0 analysed the exact projected factories in `ev_c01b7670254152e7a30175ad17c0d31ff777cee76e4de85840d946af9335f4bd`. Two isolated Chromium 159.0.8154.112 executions per factory returned identical configuration values with zero physical USB operations. The factories and startup dependencies were executed with an inert Electron bridge. Installed Synapse loading remains unmeasured.

| Model · product | Middleware manifest SHA-256 | Factory entry SHA-256 · module · UTF-16 range |
| --- | --- | --- |
| Razer Naga V2 Hyperspeed · 180 | `c940ca2a46b939be4025ece622fc883e645550ac6338baa43abd48af9f93f642` | `7f81fe43911e558e725a4cb5c21bf5bcef8f7bf21ac521a3797d99e57f86bd54` · `20783` · `[156550,174605)` |
| Razer DeathAdder V3 HyperSpeed · 196 | `9bb2d765ca01004f88b29882e367ee65e1585a14ca37f44f1e99bd0907b622ec` | `e422d8d926f54ca6b6f08da1f46396089442ba048e9308eb45eac77a316a36f8` · `4638` · `[146704,152469)` |
| Razer Orochi V2 · 148 | `bd55065eff7725b5a7fe0d51a33f43a517dacd30a1ce8b63b18d4531d22c3a41` | `a2eba0fd030a05ab31f9306f2eb7214d63612189a195e61ab26f6db064b24caf` · `23842` · `[143437,152596)` |
| Razer Orochi V2 · 224 | `63793ffc7420188193a8030327069eb7feb8670a654ee5dd132ac9bc79f8031b` | `2bddd465c7950ea8689f84678cb03a28009c958e6d4d35c4e0e73d35bb7b0011` · `23842` · `[143437,152660)` |

## Replayed factory options

| Product | Selected interface | Default DPI range and step | Separate axes | Onboard slots | Declared onboard brightness / DPI / polling |
| --- | --- | --- | --- | --- | --- |
| 180 | 00 | 100–30000, 50 | Yes | 1 | No / Yes / Yes |
| 196 | 00 | 100–20000, 50 | Yes | 1 | No / Yes / Yes |
| 148 | 00 | 100–18000, 50 | No | 1 | Yes / Yes / No |
| 224 | 00 | 100–18000, 50 | No | 1 | Yes / Yes / No |

All four factories declare base polling options 125, 500 and 1,000 Hz. The two Orochi factories declare the same DPI options but are separate Synapse product identities. Product 196 has a previously measured saved-profile renderer range of 100–26,000 DPI, despite the 20,000 middleware default. [DeathAdder V3 HyperSpeed saved performance](deathadder-v3-hyperspeed-performance.md). The factory brightness flag describes onboard support; it does not establish a physical Chroma zone.

## Renderer declarations

REA recorded the exact product-option objects in `ev_4bba9531d783ec43d4306a7076a565cd43ceda70d8932234b361f1232c0016f0`. The three UI entries declared the same DPI range, step and axis mode as their respective middleware factories. The stock and edited profile exports below verify saved performance serialisation.

| Product | UI entry SHA-256 | UTF-16 range |
| --- | --- | --- |
| 180 | `79e43833a1522625997887f7c9f8492453af47c6fdd340432229831ee6c91b17` | `[4324134,4325199)` |
| 148 | `0292bdf9b807d82750a84126d723e27593253948cc255fa4e44ce641bcc7e62c` | `[155938,156811)` |
| 224 | `ec06f1d9cf4315b52f20524ce59a0c0c2ed851d63ba05a91f75f15c982225f9e` | `[234828,235703)` |

## Windows device bindings

The installer and extracted INF evidence identifies USB and Bluetooth role declarations. These are Windows bindings; Linux device descriptors and a runtime observation are required for admission.

| Product | Windows USB HID IDs | Windows Bluetooth HID PID and vendor token |
| --- | --- | --- |
| 180 | `1532:00b4` MI00 and MI01 collection 02 | `00b5` · `02068e` |
| 196 | `1532:00c4` MI00, `1532:00c5` MI00 and MI01 collection 02 | — |
| 148 | `1532:0094` MI00 and MI01 collection 02 | `0095` · `021532` |
| 224 | `1532:00e0` MI00 | `00e1` · `01068e` |

REA with the pinned Ghidra 12.1.4 provider and JDK 27 decompiled the x64 driver entry procedures. The older `0094`, `0095`, `00b4` and `00b5` entries call `FxDriverEntryWorker`. The later entries call unresolved startup routines. Entry paths establish native artifact provenance. They do not establish device dispatch behaviour.

| Driver | SHA-256 | PE entry · REA evidence |
| --- | --- | --- |
| `RzDev_0094.sys` | `6320c75b23b031245d19401871be610703690e5ad6085928806cf5e3fe0250e2` | `0x140001184` · `ev_c3eca97669ba204b39c8ff9b1986676523589f88a38bffbd6c37091a8e0d0fb0` |
| `RzDev_0095.sys` | `2d081edefeff6ccdf0344a058a4bf8a771000c7828709c7bcaa6f0e7e32eedd4` | `0x140001184` · `ev_2212ee61ea9f61ae743dd690b8dc9d148ea03b057f98924bacb8764a0c3cb105` |
| `RzDev_00b4.sys` | `8ba6d1a4d577e1187d9567586be2a015b17b6f936475f353b9b257c125980a22` | `0x140007ae0` · `ev_c061e7e80eca731f978d055eba7122d993c1a8af5f6634922ae9bd699a367f29` |
| `RzDev_00b5.sys` | `742427a1d836824fc35c85346a0d766ea21f869b2d96ef81a572dd358b48f8a1` | `0x140008470` · `ev_536549a54cf17b5a8d8f662b8e0533f38df9c6434c5ec6ca8a6ab690e0c349e1` |
| `RzDev_00c4.sys` | `3270ccf8d5b00fb5ae5fee355f9b40ba5561cba9bc890c85aff9e0135c05573e` | `0x140007de0` · `ev_9658c462cc8fd40c4aadf09d529ee455155b8776989e81a96e6fa94828363218` |
| `RzDev_00c5.sys` | `19d5e71c663ae2e01511ec6c3a14a938bad331ec41638bdea9bcb2346d8ad50a` | `0x140007de0` · `ev_98ea3fcc1eaa4c3a24e618a1aa8a2a9f3299f282d6cf0becd03f7b0b4eb9d115` |
| `RzDev_00e0.sys` | `c055626b7583c7c9a26a433e2c4efd6dd2c64b1dd2b3b85b2882970db957c77f` | `0x140007a40` · `ev_988d38a4dbc51534449a9c393728bba0ec6162da4521b53b6174886efcc3d818` |
| `RzDev_00e1.sys` | `e4b7341bfea26682c9142338767b2cbdef8d8769bd98c76ff8c4a67ba1b50518` | `0x1400083d0` · `ev_cb1224978d37e15331ff5fb939dae1ae1fc83bb8898e0db8bfd7c336555fd3a0` |

Private receipt manifest SHA-256 `2ce2e2cf8d5b50f15006677a568b02659ac4b200f50c18fda8559a7600987afc`. Hardware operations remain pending Linux observations.

## Stock profile exports

REA evidence `ev_b1f1c6a13564d2c7387bde37b15d8c90ef4e3c412fb0d1958d839eacac17e935` records the exact product export writers. Two identical offline Chromium executions exported each product factory’s original default profile with the original profile writer and checksum implementation. Razinux 0.1.6 inspected all three files and identified their product IDs and decoded payloads. The Naga V2 HyperSpeed export includes side-panel mapping data. Orochi V2 exports include the status LED and low-battery fields. Both Orochi default profiles contain a direct DPI of 1800 and a selected stage of 1600; both values must be considered when importing saved performance.

| Product | Export writer UTF-16 range | Stock export SHA-256 |
| --- | --- | --- |
| 180 | `[1616847,1618528)` | `7563170149e717dd5195ff80be18b8f5f10fd564b2bb729e215b936bdfbcf776` |
| 148 | `[1586548,1588229)` | `9f3d169428940b7567794ce3c329ce47d4bf68e63d6968ce63a3f2de114d2a8c` |
| 224 | `[1586552,1588233)` | `47e291d31652b7b20a4576210aa61c655953e454327d8c323c57a46b6eeb010b` |

These observations cover the stock export path. Changed saved settings, assignments, macros and physical application require further replay and validation.


## Edited saved performance

REA evidence `ev_ac6f50986b3db398da06c55e2f74314b834e46f32ea7a8fe18d21e46b44d3483` identifies the pinned DPI stage saver (`mt`) and polling rate saver (`Nt`). Two independent offline Chromium executions per product invoked the original saved-configuration routines, then the original export writer and checksum. The instrumented state store was local and the routines ran with hardware application disabled. The resulting settings retain stage 2 as hidden, select stage 5, use 500 Hz for wired polling and 125 Hz for wireless polling. The Naga V2 HyperSpeed stage is 30000 × 29950, with independent axes. Both Orochi variants retain equal axes at 18000. The standalone DPI remains 1600 for Naga and 1800 for Orochi.

| Product | Middleware chunk SHA-256 | DPI writer range | Polling writer range | Edited export SHA-256 |
| --- | --- | --- | --- | --- |
| 180 | `f5bc8de0a6366b1df048bcc5de1bed8958004724d9787e3eddb62edd95b5c254` | `[1566690,1568617)` | `[1579598,1581692)` | `ce10fd1dc23c78ccc7a3052f1d98eea24559f7066cace304574a25d039dd192d` |
| 148 | `311ab8f453cfefe569615b579761dcf05b2b9833ab764ec681f1e52a7d3520df` | `[1536391,1538318)` | `[1549299,1551393)` | `63b5c63ab1a6416dd3647bd9328bd432e81ba6e12ea33f21d43b027aafcccb64` |
| 224 | `73b6fd1c61c07696207976fe5c623c78ac4cb93dbe97614fecd200381787ba3a` | `[1536395,1538322)` | `[1549303,1551397)` | `bf91c70382234662a0df7d646eadc84de65100ab242d8279a7dc3ea61431ef36` |

Razinux's saved-profile importer retains the measured fields and imports the profile as an unassigned mouse. It accepts both Orochi product IDs, enforces their coupled axes and 18,000 DPI range, and supports per-stage axis preferences for Naga V2 HyperSpeed up to 30,000 DPI. It uses the existing profile editor and command `razinux prepare-synapse4-hyperspeed-mouse SOURCE PROFILE_NUMBER`. It reports skipped button assignments. Power preferences, status LED settings, assignment editing and firmware application for these products still require their own mapping and validation.


## Device-level power preference

REA evidence `ev_6f0936543bbdad04ec6558158a2097216aed5b53b816bdf840dd92ccfdec0396` identifies the `lowPowerMode` saver and the profile collection reader. Two offline executions per product changed the device-store value from 5 to 25 and then executed the profile export. Each exported profile retained its original value of 5. The renderer declares a 5–100% slider in increments of five. Device-level power settings therefore need a separate control route and physical readback before admission. Power fields in the default exported profile are insufficient evidence of a current device setting.

## Button layouts and saved assignments

The exact renderer layout modules and lazy-editor routines were projected with REA (`ev_da04c5769f61ffa0588b64d2896fab44a5444d56620060de2d38627b72bdc78f`, `ev_42f10c44e4b890817010152ba56fc854c2d02bf2b081f34dd175c1299a47d335`). Two isolated Chromium runs per product executed the original layout factories, authoring functions, availability checks, middleware mapping saver and export writer. Lazy paths came from the pinned renderer's own webpack URL resolver. There were zero physical USB operations.

The Naga V2 HyperSpeed renderer exposes nine top inputs and twelve fixed side inputs. The middleware saves the side rows under `12ButtonSide` using view index 1. Its stock factory's larger generic `BUTTON_LIST` is distinct from the actual presented layout. Both Orochi V2 renderers declare eight inputs, with the two motion-wheel directions separate from the wheel click. Both allow paired layer holds on the DPI cycle button and the five click inputs. Mouse click repeat is available on the five click inputs. The wheel directions omit sensitivity and hold actions. The standard macro playback menu offers Once, Repeat, Toggle, While held and Queue on the six press inputs. Wheel directions omit Toggle and While held.

| Product | Layout module and range | Middleware mapping saver range | Edited profile with linked macro SHA-256 |
| --- | --- | --- | --- |
| 180 | `1368` · `[109282,119966)` | `[1589192,1593550)` | `58296f685a124da5efdc445fe431bf468cdf42181adb7ac87cbcbaf142d93e65` |
| 148 | `21368` · `[74985,78448)` | `[1558893,1563251)` | `cbcceadb58559881cb6857cd33b00b5e73405b3c41e79264eb9a46b797430dcc` |
| 224 | `1368` · `[108620,111891)` | `[1558897,1563255)` | `1769be1738508e6df4477c83823403105c25b0bcccb5cc28b9a7120f6eed4624` |

| Product · editor | Artifact SHA-256 | Function ranges |
| --- | --- | --- |
| 148 · mouse | `55094f78e1168651339092b77bb0e28f2a5afb0365747a62a353cb30f46c928e` | `[4685,4958)`, `[4959,5258)` |
| 148 · keyboard | `de8b89e81420cf56b0851350bc418e78fd20e0b4b5c68091c8758f44b4de2676` | `[13625,14525)`, `[14709,15402)` |
| 148 · disable | `30da0b64a75ccd71b744467296f7bec8384eea590791fe2995814ce4f71a52a7` | `[719,892)` |
| 148 · hyper | `309ad9e50a327bf299eb90e1bd5a7ff6d3db8c7cd021c1b61a941960b682a4a4` | `[741,1005)` |
| 148 · sensitivity | `e33c840dca5a3b754cc77d63b811cfa8d44e9bd24cf2c100ba1dfc156919ab0e` | `[2340,2538)`, `[2539,2717)` |
| 148 · MapMacro | `d4f3533b989f417dc91d49aa132877ecf2b703c8f8daf81164f141453eaca373` | `[1550,2441)`, `[4276,4524)`, `[4525,4731)` |
| 148 · MapMedia | `e91bb202a07e650d7df9a0a07d187e14c9e2e9f17a48b6ecafa2cfdea6e735a2` | `[1888,2104)`, `[2105,2316)` |
| 224 · mouse | `74ac262ad70f61806a3f5ccd5429881ac48b68a9e1230c851fc85971b94affb3` | `[4665,4938)`, `[4939,5238)` |
| 224 · keyboard | `71c5885fcef74fe515772c023240d72561669df6692bc11231eb775ac89a2a10` | `[5221,6121)`, `[6305,6998)` |
| 224 · disable | `2e6dcbf70dc98e4275cb2921a80537e5895c36198ba9f691db372f500cec6ef1` | `[712,885)` |
| 224 · hyper | `83634cc42b5cb9c5b2cc07ac360e6311f3fa320b58739e2d12f810798cdef5bf` | `[731,995)` |
| 224 · sensitivity | `9083d19c4d131ff550ea56f4a5be1893869e60e526c466f37af8d1c94f1b3b06` | `[3727,3925)`, `[3926,4104)` |
| 224 · MapMacro | `1f865a7a4ad7121797ba40fed462077206f2a509ac0707d011d3bb7cba830cc8` | `[1530,2421)`, `[4256,4504)`, `[4505,4711)` |
| 224 · MapMedia | `c0fa18b0e554e9b7200bb36b0033a752dc08b652fad893d2faa4abe911dc42ce` | `[1879,2095)`, `[2096,2307)` |

The saved Orochi Buttons editor imports the measured default assignments, mouse actions and click repeat, keyboard chords, paired layer holds, sensitivity cycle actions, media actions and supported linked macros. The Rust fixture exercises a Second-layer edit and workspace reopen, preserving the Base layer, macro and hold. The original profiles remain unassigned to a physical mouse. Host actions and the physical device application routes remain pending.


## Naga V2 HyperSpeed fixed side layout

The product 180 saved editor uses the measured nine top inputs and twelve fixed side inputs. The original renderer's side view groups the twelve positions in a three-column, four-row arrangement. Razinux draws its own diagram and numbers the rows and markers consistently. The middleware maps view index 1 to `12ButtonSide`, and the authoring replay emitted `KEY_1` through `KEY_EQUAL` side input identifiers. The layout restores the observed default digits, hyphen and equals assignments. The two tilt inputs restore Repeat scroll left and Repeat scroll right.

The reference macro menu includes the five standard playback choices for the click, tilt, sensitivity and side inputs. Wheel-up and wheel-down exclude Toggle and While held. Both layers support paired holds on the top press inputs and twelve fixed side inputs. The edited reference export includes a Second-layer Ctrl+C chord on side button 6, paired holds on side button 5, a linked Repeat-three macro on side button 2, and a linked wheel-up macro. The two isolated vendor writer replays emitted identical checksummed profiles. The Rust fixture reopens the profile with all 21 inputs on each layer, restores the paired hold to the original digit on both layers, and verifies that a fixed-side primary-click assignment can preserve the layer's click when the original top primary click is changed.

Fixed-side fixture SHA-256 `a7199e4d266bfb14a678e940067f05e3a7e4849d65f225cf035962bc39c166dd`. The offline writer receipt SHA-256 is `1723f5a5681c386c05c959111d845ce1d2a58f74c16bdfd37ab2cbaca181b88b`.


| Editor | Artifact SHA-256 | Function ranges |
| --- | --- | --- |
| mouse | `00c3dde6268d6757ee20e5ea2b2fadd3ab5dbe64e21c2ff2e74a45b7b4759a7e` | `[4666,4939)`, `[4940,5239)` |
| keyboard | `8d7cd7461e897b3edaa52358e737047a37db6bfdbd9e3df0a3335b43133cd5ab` | `[5221,6121)`, `[6305,6998)` |
| disable | `17e48bb7eb45182c2dc774df1e95a477e599a87e8eeeef8405a5f3625d571513` | `[713,886)` |
| hyper | `052bb9c64b7bc99c300ce5ee96057899e00c5eadc21ada2f2fc3f1dafe8827f7` | `[732,996)` |
| sensitivity | `9189c61abcb2f3f88fd9824ee43a18db1f7546792cd47be37ad273e94518a37e` | `[3728,3926)`, `[3927,4105)` |
| MapMacro | `97ff5c999e4f8c01ea4dfb70ade435d36cfb5cda98fd7cdae6ac9a3fc821df28` | `[1531,2422)`, `[4257,4505)`, `[4506,4712)` |
| MapMedia | `e80858f558179c79595d48ef8994ec65c86749c717ec2aff77ffa40777cd5ad6` | `[1880,2096)`, `[2097,2308)` |

The imported configuration is unassigned. USB receiver and Bluetooth link routing, physical rebinds and other host actions still need validation.
