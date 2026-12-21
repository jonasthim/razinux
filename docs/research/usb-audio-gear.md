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
