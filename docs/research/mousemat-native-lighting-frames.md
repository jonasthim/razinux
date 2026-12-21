# Mouse mat host lighting and native frame investigation

The current official Lighting Engine asset manifest and main JavaScript
bundle were retrieved and matched the previously pinned bytes for engine
0.0.353, build 2610290805. Main SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`.
REA 6.7.0 recorded that original engine analysis as
`ev_16734fc6174372d9c2d3a8f667387ab2b083b82c940b4bb4e6b0ced5ebeef332`.
The original per-product manifests declare layout 0. The official Lighting
Engine layout manifests for those identities were retrieved separately on
21 December 2026.

| Product | Engine manifest SHA-256 | Protocol class | Logical renderer matrix | Device output matrix |
| --- | --- | --- | --- | --- |
| 3072 | `52ad9acfdbdbe48609f4d4156048c01743613a61f2cf5babe836488ea5082c17` | `rzDevice25Legacy` | 9 × 7 | 1 × 15 |
| 3073 | `eeb9a34f51f4468da3f86fb5f8901aba6d37915a52322ffb7f8483b1b00cd654` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3074 | `91ad7c459490d7b5c647bd9e3eee2837e95d6d854b0452d115c59f89b2a2749a` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3076 | `2c1bfe0b2b01a1e1e5d1ca9c19097e0e08bdc071409c42263527c71c3a94b9cd` | `rzDevice25` | 9 × 7 | 1 × 19 |
| 3077 | `afdeac76231af38e8a295350ecb59d212789e5638eaeea3e15662e52faf8fe7c` | `rzDevice25` | 5 × 9 | 1 × 19 |
| 3078 | `d382563ad4c0b826bf03a6d1c0ded2417d85bf9598aff4b97c8c36e1306b35e5` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3080 | `a698604816a3e5e86dce76a4b6a82252a65185df57303954bc3fef7437bde233` | `rzDevice25` | 1 × 15 | 1 × 17 |

All seven manifests declare interface 0, with 15 LEDs on the Firefly Hard
Edition, one each on the three Goliathus mats, 19 each on Firefly V2 and
Strider, and 17 on Firefly V2 Pro. The Firefly V2 Pro's 15 logical matrix
positions include two duplicated endpoint positions in its device mapping.
Its 17 device positions are distinct. These are original reference manifest
declarations. They do not establish which physical Linux output, descriptor
or firmware region implements them.

## Host quick effects

The original Lighting Engine `applyRegionQuickEffect`,
`applyCustomQuickEffect`, effect parameter converter and native API request
code already have retained [original source ranges](naga-quick-effects.md#recovered-path).
They were replayed twice per model in isolated Chromium, taking the exact
quick-effect settings from the original per-product profile exports. The
device setter, native API action returns and handles were inert. The
synthetic dimension replies used the model's declared logical matrix.

The 43 original default selections all requested device mode 3/0 and
custom-frame effect 8 at profile 0, region 0, then requested native host
effect creation through action 33. The engine's four recovered device flags
were false for all seven manifests: hardware-only, skip driver mode,
synchronise firmware effect, and synchronise firmware effect on exit.

| Saved quick-effect ID | Host effect ID |
| --- | --- |
| 1 Static | 6 |
| 2 Breathing | 5 |
| 3 Spectrum cycling | 4 |
| 4 Wave | 2 |
| 5 Reactive | 3 |
| 12 Audio meter | 12 |
| 19 Tidal | 19 |

The model-specific selections remain the ones established in the
[saved-lighting reference](mousemat-saved-lighting.md). Native renderer output measurements follow below.

The Firefly Hard Edition's declared legacy class resolves to current
Lighting Engine lazy module 1262. The asset manifest names
`static/js/1262.70e9dd2c.chunk.js`; the original retrieved file SHA-256 is
`f0de47ce27cfb5f35e953dea0a54017c67d8e182f6733738e4272c8d87d117cb`.
Its recovered `generateChromaFrameData` builds a start and end column
followed by RGB triples. The legacy `setChromaFrameLightingEngine` path
also reasserts the custom-frame effect after each row. This is static code
evidence. The actual original frame and activation report sequence is recovered in
the following replay. Separate Linux hardware validation remains required.

- Official device manifest acquisition receipt SHA-256 `1c53a4f59e4a07517377e875aac1886397a573a578e0c60ee264653d1be37f95`.
- Engine pin revalidation receipt SHA-256 `3888646f37c761ffbccbcaf929a68a7161b4665581624ecd8855a65b5d4ef60e`.
- Corrected original host effect dispatch replay SHA-256 `20f1870ac94ef48746976a042f04e8f0eab83efa3da89651335abc32878eb112`. The earlier replay (`3cf47626d905c244f9ff8ef8a258afa9a6c3bdb1a0f3d4f9a0596fd0dda926cb`) omitted the default Wave speed from its inert constants object. Module 5596 of the pinned main exports `ol` as 25 and `setEffectParams` uses it when no speed is supplied.

No physical mouse mat was exercised. The saved UI and existing brightness codec do not yet enable physical lighting effects for these models.


## Original legacy and Chroma frame reports

REA 6.7.0 recorded the original current legacy and Chroma frame method
projections in `ev_402002320d4a1f215c4334b1a925aaffd3533b38463f589266a724285423f373`.
The frame replay reused the exact current engine main pin and separately
loaded the original lazy legacy class and its original helper factories.
The pinned source ranges are end-exclusive.

| Original artifact | Function | Range |
| --- | --- | --- |
| Legacy class chunk `1262.70e9dd2c.chunk.js` | `generateChromaFrameData` assignment | `[1114, 1474]` |
| Legacy class chunk | `setChromaEffectCommon` | `[1543, 2550]` |
| Legacy class chunk | `setChromaFrame` | `[2550, 2683]` |
| Legacy class chunk | `setChromaFrameLightingEngine` | `[2683, 4192]` |
| Lighting Engine main | Legacy `xO` effect helper | `[700139, 702574]` |
| Lighting Engine main | Legacy `u_` frame helper | `[703301, 703984]` |
| Lighting Engine main | Chroma frame row wrapper | `[540587, 540792]` |
| Lighting Engine main | Chroma `setChromaFrameLightingEngine` | `[541107, 542364]` |
| Lighting Engine main | Chroma row parameters | `[1087949, 1088549]` |
| Lighting Engine main | Common `sendCommand` | `[513228, 517823]` |

The isolated Chromium replays exercised each model's declared output
dimensions and supplied distinct synthetic RGB triples in device order.
All seven produced the original reports through both normal and
batch-available configurations. The legacy class directly issued two
separate reports in either configuration, while the modern Chroma class
used the original batch wrapper when available. Every report is a 90-byte
protocol 2.5 body. Each product also replayed 33 frames consecutively
without resetting its original transaction counter, including wrap
from 30 to 0. No reports were captured when the device handle was missing,
lighting was off, or custom frame mode was disabled.

| Product | Native frame command class/ID | Body payload size | Additional activation |
| --- | --- | --- | --- |
| 3072 | `03 0C` | 47 | `03 0A`, payload `05 00` |
| 3073, 3074, 3078 | `0F 03` | 8 | — |
| 3076, 3077 | `0F 03` | 62 | — |
| 3080 | `0F 03` | 56 | — |

The legacy payload starts with first column 0 and inclusive last column 14,
followed by 15 RGB triples. The legacy custom frame activation follows the
row with LED effect ID 5 and zero flag. The Chroma row payload begins with
profile 0, region 0, row 0, first column 0 and the inclusive last column,
followed by RGB triples.

The Rust implementation reuses the established protocol 2.5 framing and
Chroma matrix row codec, adds the original legacy frame and activation
sequence, and retains each model's declared output-to-logical mapping. The
output length is validated before consuming a transaction ID. The codec
accepts complete device-ordered RGB frames; it does not yet create a
physical device route or implement a host renderer. The original batch
wrapper and primary engine flag are distinct from the report body encoding.

- Original legacy method projection SHA-256 `3cdd939e2917e7ec4f819977e3be9a4e9666814aca75e11784861047fbff9cbe`.
- Original frame route runtime receipt SHA-256 `4a658f4abfe3b20ef3c8ccb7dd9ff4768442702ca8ca9a1eae07333e28042fee`.
- REA frame analysis receipt SHA-256 `ff608596d0bfc2a50641e6230ac5e15a460f409ead44c7f77c981c5877ad7068`.
- Rust reference fixture SHA-256 `0cafdf6b72869735c9d31e6396f07f0c4c1065112f94e05b58aaa9da2d269475`.


These packet replays supplied synthetic colours and no USB access.
Physical Linux delivery still requires independent validation.


## Native renderer output and original report delivery replay

The original Windows `RzLightingEngineApi_v4.0.55.0.dll` (SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`)
was invoked at 25 frames per second in a network- and device-isolated Wine
runtime with the seven pinned manifest layouts. The probe polls at 40 ms,
so its event sequence is a sampling of the renderer and can miss ticks.
REA 6.7.0 with Ghidra
12.1.4 recovered its effect creation handler `FUN_180021ac0` at
`0x180021ac0`, including the action 33 `EffectParam` dispatch
(`ev_8de32b791fdf93637d41d842702ceb0f7b70810797921307fd7471ebf8f34805`).
The native API parameters were taken from the original host effect replay.
The probe binary SHA-256 is
`2bda3837dd3f1b4dfdfdffaddbb1052c39339a8a124193be50e4434eef80cbd5`.

All 36 supported non-audio default selections produced 5,500 renderer
frames in total, each with its declared one-row output dimensions and exact
RGB byte count. Static reached green (0, 255, 0) on every output column in
all seven models. The four Wave cases initially failed effect creation
because the inert replay omitted the original default speed. With the
recovered speed of 25, all four produced 180 frames each. Reactive frames
were sampled without input events. The seven audio meter selections faulted
in the isolated Wine runtime, where no audio source was available. Their
rendering and the Reactive input response remain unverified.

For every successful selection, the first, middle and last actual renderer
events were sent through the pinned original JavaScript dispatch and report
builders. This replay used the original device handle of each event and
preserved the event RGB values. Both ordinary and batch-available paths
produced identical report bodies across 108 sampled frames in total, yielding
126 reports. The Rust fixture uses these measured output frames and
compares every encoded report to the original dispatch results. The
experiment establishes reference output and host report encoding under
controlled conditions. Live Linux delivery, timing equivalence and lighting
behaviour on physical mouse mats remain to be established.

- Native renderer initial batch receipt SHA-256 `0a59757a18a701b78079ab776210c7d6bd6f5169281f4676cf81d28069c9d35f`.
- Corrected Wave batch receipt SHA-256 `adee80eab094a92c41a807a63dc294fbf3211ac257f265650f729333d9d93d2b`.
- Native output dispatch receipt SHA-256 `38fd80bf51b8a2d5613ae76fca598edafe4157ee52ed01cd7fd3cdfd79de0890`.
- Rust measured-output fixture SHA-256 `28d7e1fd8cf5635734e30af02c52f43cb38b0c9ef2dd86e1fe0297ff70bc7b1a`.
