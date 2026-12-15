# Wired Naga Pro Tidal preview

The Linux USB lab can play fixed-colour Tidal in either direction and
verify that the mouse's original brightness, effects and mode are
restored. The preview uses the wired Naga Pro's three render pixels.

## Recovered reference

Synapse 4 Lighting Engine 0.0.353, build 2610290805, creates native effect
19 with angle 160°, width 100%, speed 10 and zero pause. The pinned
renderer queries the engine dimensions and uses the layout centre. The
wired manifest places USB columns 0, 1 and 2 at matrix coordinates
(row 0, column 2), (row 6, column 2) and (row 3, column 0).
[Quick Effects trace](naga-quick-effects.md#offline-runtime-findings)

REA 6.7.0 used Ghidra 12.1.4 on `RzLightingEngineApi_v4.0.55.0.dll`,
SHA-256 `cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.
The constructor at `0x1800671b0` binds the Tidal methods. At
`0x1800675c0` the configured speed and frame rate determine the wave
length. The setup at `0x180067e50` scales the angular projection by the
matrix dimensions. The frame update at `0x1800680f0` advances the waves,
and `0x180068300` samples the gradient for each projected pixel position.

| Native boundary | REA evidence |
| --- | --- |
| Constructor | `ev_9cc617f1567bd297a040c9e53718922014f6f64ec4d0ce4db2a718e2c967e667` |
| Wave initialisation and palette length | `ev_0c735fa03ce8be1e1755634e18218d9585cf4723155e95d1bc53651e48419e52` |
| Layout scaling and direction | `ev_a68547b8aaa0de12c8b80ba8ca143ef7ccca78be2e88fde1ac2dd47d4fb99f46` |
| Wave progression | `ev_d716ec027600eec2f28273473bfda53a7efcc61fd8af33b69700aea180faeb47` |
| Per-pixel gradient lookup | `ev_e9410f66343ee4806ccbe52500ba9f49d34a87a4809af14dbee93f413bc8ae9f` |

The fixed-colour path uses the same palette interpolation routine as
Breathing. [Gradient evidence](naga-breathing-lighting.md)

## Measured output and Linux replay

Five USB-free Wine captures exercised the original DLL at 25 frames per
second. Two runs each used the same inward and outward colours. A fifth
used a second outward colour pair. The layout was 7 × 5 and the native
frame was one row of three RGB pixels. Each run matched the recovered
formula for the first 251 frames, spanning the startup black frame and
two 125-tick cycles. For the measured inward colours all three pixels
stayed black for the first 93 frames while the wave approached the first
visible palette entry.
[Native frame fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-tidal.json)

The pinned JavaScript sender matched all 753 fixture frames in batched
and unbatched output. Three isolated Linux USB guest runs streamed
126 frames each through the Rust HID session and matched the row bytes
and consecutive transaction counters. The guest verified restoration.
The receiver and wrong-parent cases each sent zero feature requests.

Private capture receipt SHA-256
`b61e2129d5e1045490da8691f4d9694aa6c825f0dddb06bca5bda225828ae491`.
JavaScript replay SHA-256
`ecd1bf33bb863093ea8577bb94a32fce9071d4a978d346e082cb32e34d4a9c83`.
USB acceptance SHA-256
`92bebc5686ce2a6ff3f61656c77b28031de8bab7ac54b7c020d3b42aac16b46a`.
Random-colour Tidal, physical light output and device timing still need
validation.
