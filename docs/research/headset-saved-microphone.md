# Saved headset microphone controls

BlackShark V2 HyperSpeed (1390), Kraken V4 (1387) and Kraken V3 Pro (1325) expose sidetone, microphone volume normalisation, voice clarity and ambient noise reduction in their current standard microphone renderers. The pinned source constructors, control callbacks and rendered bounds were exercised twice per product. Sidetone uses 0–100 with a separate switch. Changing its level to zero disables it, and changing to a positive level enables it. The three microphone enhancements are independent and use 10–100 integer levels. Disabling an enhancement preserves its level.

The original custom profile storage handlers received the 17 measured sidetone and enhancement actions for each product before the original exporter wrote and checksum-verified the profile. The sidetone handler used its recovered default profile storage branch. No physical USB or audio endpoint operations took place. REA 6.7.0 recorded the renderer and writer source projections in `ev_be4c34aa50854359d780adf4626e296318349ade20c1f279e127e5c1e823eb28`. The pinned artifact builds and acquisition are documented in the [headset family investigation](headset-family-equalizer.md).

| Product | Renderer SHA-256 | Sidetone and enhancement class ranges |
| --- | --- | --- |
| 1325 | `92aef475cbf3a7062121fb2843f729aae7c4f7cb273a31aaf2b8d728c8b06006` | `[5766160,5768425)`, `[5768903,5771659)` |
| 1387 | `7d0d473c99b83fb2562a89fa35010f7fdf5f57858733dbe91d8596409f98bb67` | `[5478559,5480826)`, `[5481304,5484072)` |
| 1390 | `0b1ddef0b07ca1c3338067243d6875f53f6bbe00fa09048d9aa2920ceca17227` | `[5521039,5523304)`, `[5523782,5526511)` |

| Product | Middleware writer SHA-256 | Sidetone method ranges | Enhancement storage event ranges |
| --- | --- | --- | --- |
| 1325 | `fbd19c9724864192921b19fceff5f2ea96e926b339ca34676b0500460b923347` | `[1298075,1298324)`, `[1300791,1301086)` | `[1201652,1202362)`, `[1202365,1203033)`, `[1203036,1203743)` |
| 1387 | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | `[367790,368037)`, `[370490,370781)` | `[790320,791022)`, `[791025,791685)`, `[791688,792387)` |
| 1390 | `2e863f5ff2195f8ba22469cfb31729f8f51c6169e828cede83ad9319af16a2f3` | `[1298263,1298512)`, `[1300979,1301274)` | `[1201861,1202571)`, `[1202574,1203242)`, `[1203245,1203952)` |

The stock original exports contain `micAmbientNoiseReduction`. Both the recovered storage callback and legacy writer use `ambientNoiseReduction` for edits. The measured edited exports contain both fields, with the original stock value preserved and the edited value stored in the latter. Razinux admits the edited value when present and falls back to the stock key. This reflects the measured exported profile shape. The physical restore sequence and possible conflicting third-party exports require further validation.

| Runtime evidence | SHA-256 |
| --- | --- |
| `mic-renderer-runtime.json` | `df165d32a35b8a1a14eb561eea37dd03232a427627bc8f5a3c240de8644c05e9` |
| `mic-audio-exports.json` | `0b739b33c339e7ac2dbd3ad1c83365291b835bbd603c93929ecd33f87578052b` |

The current generic microphone input-volume events declare `Storage_NoSave` and the separate legacy task writers retain `micVolume`. The current path and endpoint semantics must be resolved before exposing an editable saved microphone input-volume control. The original microphone sensitivity renderer also differs between these models. Mic EQ, input sensitivity, actual monitoring and Linux DSP equivalence remain pending.

## Linux desktop acceptance

Three isolated desktop trials imported a reference saved custom equaliser, edited all four microphone controls, verified Discard, saved and restarted the resident and GUI. The complete persisted workspace retained the original equaliser banks and playback settings.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1325 | `42ced5e3d356245f70ea1436c13b7d11fabe5e523f75cbdc725f5c0eece40c6f` |
| 1387 | `057b0718550a66500b243200da61abe2f0aaa35387cd118d5ae20b5f83e9a0aa` |
| 1390 | `abfd75e93fb208e8e91fda1e9366dcda330d9da4e44b92772519d4e7e6a549f7` |
