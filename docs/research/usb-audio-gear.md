# USB audio Gear discovery

## Driver identity evidence

The existing REA and runtime investigations established which saved model uses each pinned vendor product factory and native render driver. This step uses the actual hardware IDs in the retained USB extension INFs and the explicit `-usb` configuration arguments in the Kraken V4 software component INFs. The application catalogue's numeric product IDs alone do not identify a USB connection. The BlackShark V2 HyperSpeed and Kraken V4 pairs demonstrate why the explicit physical mapping matters.

| USB PID (VID 1532) | Saved model | Exact INF SHA-256 | Recovered declaration and pinned reference |
| --- | --- | --- | --- |
| 0528 | BlackShark V2 Pro (2020) | `f3520aa30fbbc8ab462ec8cfffa82af1dff703a66c14fb9b09d3b8f5d901e39c` | USB extension hardware ID, [2020 driver](blackshark-v2-pro-audio.md) |
| 0555 | BlackShark V2 Pro (2023) | `de67ec3c86ddfa23fb1735cafec3a8f1c2bd739abb212c0f3194f4b5fb27270a` | USB extension hardware ID, [2023 driver](blackshark-v2-pro-audio.md) |
| 052C | Kraken V3 Pro | `9908209ad9f13b80889ec0a7da3d0525617aa73763fd217a26355b0d08cc191f` | USB extension hardware ID, [3.2.3.0 driver](headset-family-equalizer.md) |
| 0565 | BlackShark V2 HyperSpeed | `dad87c83fa6c882c052c0bf47e22b87d68028dd34b3bd481bf5236264d54fcf4` | USB extension hardware ID, [3.2.3.0 driver](headset-family-equalizer.md) |
| 056E | BlackShark V2 HyperSpeed | `ff8a4d02e8ab275177722c67af46942864b856b5a047c66e57cdb41972a3076d` | USB extension hardware ID, [3.2.3.0 driver](headset-family-equalizer.md) |
| 056B | Kraken V4 | `b683d3fa83233fa1e38be5b09021556a65fd8a45129b00c42aa13d33258a9d74` | Software component USB configuration argument, [3.2.5.0 driver](headset-family-equalizer.md) |
| 056C | Kraken V4 | `60e421e66c647746e33d8bd09983931c5978be1c9ac53f679d24027c14dae259` | Software component USB configuration argument, [3.2.5.0 driver](headset-family-equalizer.md) |
| 0532 | Leviathan V2 | `368d33ce1604c3c153641b2314438130047d096ac638084450be4ce37b28a65c` | USB extension hardware ID, [3.2.7.0 driver](leviathan-v2-stereo-path.md) |
| 05A3 | Leviathan V2 variant | `d800bdf7cb3c0f0699b3e83fbb4f7225e721743ece0b0365630d1c335a546e6d` | USB extension hardware ID, [3.3.1.0 driver](leviathan-v2-stereo-path.md) |

These IDs authorise selection of the corresponding saved model only. The physical playback route still uses its own measured processor admission and current graph checks. Other observed Razer USB audio products are recognised using their kernel-reported product text. The model-specific work to associate additional stock profiles and live controls remains open.

## Linux observation and desktop behavior

A read-only Linux PipeWire and sysfs observation on 21 December 2026 returned four playback sinks and two USB audio device objects. Both USB audio devices belonged to other vendors; no Razer USB speaker or headset was enrolled. Each ALSA card's observed device path led to the matching USB parent. The metadata receipt SHA-256 is `c6adb5a0395344700f73182bd78752f4c9cabfc959ca209c63846a78dfa7ed00`. The packaged 0.1.141 Linux playback inventory independently returned four USB playback sinks for the two non-Razer parents, with zero Razer USB playback sinks. Its redacted observation receipt SHA-256 is `dde9e18cba2ee6b2bd008780087175461477712f1c65d5530b45384b81af291d`. The positive software fixtures use the measured OS relationship and the separately pinned driver IDs. They do not model vendor transport behavior.

Gear groups the Razer playback sink observations by USB vendor, product and kernel generation. Any matching HID grouping joins the same card. Audio-only USB parents appear independently. A USB label is display text and does not determine the group. The UI can render confirmed audio metadata while another inventory or route read fails.

Configure audio opens the active profile's unique matching model or another uniquely matching saved profile. When no unique profile is available, the existing explicit New profile dialog starts from the measured model's stock settings. The created profile is unassigned and uses the existing workspace save path. Opening a Leviathan profile from Gear binds the playback choices to the chosen USB generation; another identical model and later generations cannot be silently selected. Returning to Gear allows the current device to be selected again. No physical setting is applied by opening or creating a profile.

A separate 1280 × 800 native X11 desktop trial used an isolated synthetic service with no physical HID or USB devices. The actual desktop opened Gear, created the Leviathan V2 (1443) profile from its stock defaults, persisted the exact reference payload as an unassigned profile and opened Playback device with the Gear-origin selection. The workspace generation and contents remained unchanged after navigation and no route started. The desktop acceptance receipt SHA-256 is `f34d7e39fa388c5f5d7d8422504a8cd5a7d6ec23cc3fd1cebf8d6b6a8287f0a9`. The Gear and Playback device screenshot SHA-256 values are `f09e712f0c9174275df79251c9e3bf571a10105a09cb39bc4c147697eb17c207` and `c92c2ea20eb3612dd1fb265a92bf48421145a464d7334d4db419cd456d365178`. Physical Razer audio device validation remains pending.

## Expanded driver-identified models

On 21 December 2026 the eleven product manifests were fetched again and matched their pinned catalogue bytes. The exact declared driver installers were acquired by length and SHA-256. Offline extraction followed the respective NSIS or embedded ZIP wrapper, the Burn payload cabinet, and the MSI embedded cabinet or package ZIP. No Windows installer ran. All eleven packages provided explicit USB VID/PID bindings. The original factory and profile exports for every selected saved model were measured in the [stock profile investigation](measured-audio-default-profiles.md).

| USB PID (VID 1532) | Saved model | Driver package version | Exact installer SHA-256 | Recovered INF SHA-256 and declaration |
| --- | --- | --- | --- | --- |
| 0533 | Kraken V3 HyperSense (1331) | 3.2.3.0 | `1c85da921eeb05d73322d2c6b0bad7249f20773a7919642f6568574acc01672a` | `95d0d3b4b93b933aa867aa4fc7d7fc520406d3b76e36795b7646c5f4e3ee5851` · line 19, interface 00 |
| 053A | Barracuda Pro (1337) | 3.0.30.0 | `f4bd5393bed38a590ccc25723298a9bae2145f8bf7033e29855a94024cf9e88a` | `5bb8d43a921f9b8cd2c55e685c9cf591db1e75a56166dddbdba7955661bd4b05` · line 20, interface 00 |
| 053C | Barracuda 2.4 (1339) | 1.0.0.1 | `de4fcf2abd6063cec1fcb79e2497a6504de9a468c2921e0ec7393e4632422471` | `cadae0b55ace2421c4cc115f2d5495bc5611b8f9a0674c92108c24e4330745ca` · line 20, interface 00 |
| 0549 | Kraken V3 (1353) | 3.2.3.0 | `77bef2ec19bdc26d651fd08f8e32412ff7004e18297470436f39eac6a94380d8` | `e51eff48b3a277c8c63a54b8cb905ca3df6748ec7640a4f484f48fcc88c396aa` · line 19, interface 00 |
| 0554 | Kraken Kitty V2 Pro (1364) | 3.2.3.0 | `81765fe3a549c68f9197e48ff1247f0fa676ea002c727f9373c2788e6d8c303b` | `5deb5461616aaa8708ed9d8dc09674ff48930998982d66f8f5d187c09ec3f688` · line 19, interface 00 |
| 055A | Nommo V2 Pro (1370) | 3.2.3.0 | `2397fa2f7c637a6c8015eb9c45129e0b62f936b1429bc89e396e8bf52e9b09bb` | `ea1b5177ac7ed6dcb7a3b4fdfb8bbd28013da71c573be77e91eb78e968a47e6a` · line 19, interface 01 |
| 055C | Nommo V2 (1372) | 3.2.3.0 | `02c733ca2f3301c1098e9523b9b5862638015bce5805025c0028fb765b2a9a71` | `48ae709f53c6901a58c9caa822d57db2fe9f8f2bdffd2fb56f4c76d86451d815` · line 19, interface 01 |
| 055E | Nommo V2 X (1374) | 3.2.3.0 | `c5417ed9c8b56bc6b797b99334fbdf85af8fb826e24a8e5682e5b4d7eae51941` | `dad0189a51bde42ae4eb652fe859e239b6519ca82a7618c45eca19eeeab4fd30` · line 19, interface 01 |
| 0583 | Barracuda Pro (1411) (1411) | 3.2.10.0 | `70db104e3779fa653841f9d460d2a4e9a61d26ff6845cb1a7f30fc24a9008c04` | `8044d26875ffc7c0cc5a37a22df8ab74fa6f847b2e7b469654631e1a912fdf05` · line 19, interface 00 |
| 0584 | Barracuda 2.4 (1412) (1412) | 3.2.10.0 | `0b4d8f831f0227c13d75d7650e96f0e8d4711c884f5527344a85c2173a7991e8` | `ec3d81b5df61d0e8acfc62c88b51c4d95fea23af437ae86573a5da58985537c9` · line 19, interface 00 |
| 0592 | Barracuda V2 Pro (1427) | 4.2.41.2572 | `4be69e9764a4b44ca809fda01387d2b5d8e40944f8a5f78f804fcb0580e8c264` | `6e3deb5262111921626d5a7a10a72cab5ae368e90a088edf99e92df311204404` · line 19, interface 00 |
| 0593 | Barracuda V2 Pro (1427) | 4.2.41.2572 | `4be69e9764a4b44ca809fda01387d2b5d8e40944f8a5f78f804fcb0580e8c264` | `6e0f0f06678ba2d211cfc42225f6e28b7a5afcbee7c2e60ce0553a73dd74eda4` · line 19, interface 00 |

The extraction verification receipt SHA-256 is `71f8d08ef5adbf5dd3a13dfd95006606046cbab7b0f20a6d43bbbfc11ac0599b`. These twelve additional USB identities select eleven previously measured saved headset and speaker models, bringing Gear to twenty-one driver-identified USB product IDs for eighteen saved models. The 1427 package explicitly contains separate dongle and direct USB extensions. The older 1337 and 1339 packages contain their hardware declarations inside the MSI embedded package cabinet. Their variant distinctions follow their driver bindings.

This expands saved profile selection only. Linux metadata was inspected previously, and the current host still exposes the two Naga USB identities without a Razer audio USB interface. The expanded fixtures exercise the model associations using the measured Linux parent structure. Positive physical audio observations, control-interface admission, firmware application and any additional connection identities remain pending. Barracuda X Chroma and Barracuda V2 X have no analogous driver resource in their current manifests; their explicit physical USB identity evidence needs further investigation.

## Recovered USB catalogue aliases

The current official `AvailableDevices.json` was acquired again on 21 December 2026 and remained byte-identical to SHA-256 `5b905dc2f3de21d56ad9bdebb7a6c8fd98ecd17c198ab5e7bb71f5ae5e920fe4`. The pinned background manager `index-42d42381.js`, SHA-256 `6bdad24882200cc2e778c8136681579737d1c6a5dbcd62615949a02b0f7a286b`, was already analysed by REA evidence `ev_44e25ae99603279a52d3e32e67097c576c8191e20f4c49d4c4dddd95af0e5816`. Its `getRazerDevices` method `[269696,271129]` obtains USB device descriptors and passes their product IDs to the supported-device classifier. `_checkUSBDetail` `[407860,411595]` resolves explicit catalogue product and dongle IDs while retaining the original USB product ID. Helper functions `jD` `[415883,415955]` and `WD` `[415955,416033]` perform the catalogue checks.

The exact classifier and helper functions executed twice for each raw USB product ID declared by the twenty saved stock models using the full pinned catalogue, with synthetic USB descriptors and manifest-name lookup. Every result repeated identically. The runtime receipt SHA-256 is `abfa68c8dbbec4880f6d1596a4c1c871ccd64ef4a9fa713ad9722bee6132036d`. In addition to the driver associations above, five IDs had a unique available classification matching the saved model:

| USB PID (VID 1532) | Classified canonical product | Connection declared by classifier |
| --- | --- | --- |
| 0539 | 1337 · Barracuda Pro | Main product |
| 053B | 1339 · Barracuda 2.4 | Main product |
| 0574 | 1396 · Barracuda X Chroma | Dongle |
| 05B2 | 1459 · Barracuda V2 X | Dongle |
| 05B3 | 1459 · Barracuda V2 X | Main product |

The main product ID 052D and alternate Barracuda ID 0573 were not classified as available in this USB replay. They remain outside the saved model association. The exact 052C driver and catalogue dongle declaration continue to identify Kraken V3 Pro. This avoids inferring USB IDs from application product numbers alone. Twenty-six USB product identities now select all twenty measured stock models. The associations select saved configurations and do not establish device I/O authority, receiver link identity or physical setting application.
