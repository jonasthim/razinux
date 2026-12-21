# BlackShark V3 saved microphone enhancements

All six measured V3 and V3 Pro PC, Xbox and PlayStation product renderers expose a mutually exclusive group of four microphone settings. Volume normalisation, voice clarity and ambient noise reduction use integer levels from 10 to 100. Microphone sensitivity uses levels 1 to 5. Selecting an enhancement disables the previous one, and its level is retained when disabled. The factory default sensitivity setting is disabled at level 2. Original renderer callbacks, custom storage events, the generic dispatcher, and the original profile exporter were executed twice per product. The edited reference exports include the four measured settings and preserve the original playback settings. The Pro stock export contains `micAmbientNoiseReduction`; the edited export also contains `ambientNoiseReduction`, which holds the edited value. Razinux supports the measured field precedence. The stock and edited profile shapes contain no `micSideTone` or saved `micEqualizer` fields. Separate live or device-level routes require additional evidence.

REA 6.7.0 recorded the six renderer and middleware projections in `ev_681c3e2569403456c626c8cedb58ce1866ccdf1101b38bb75dfb4d3ae9bc3c6f`. The pinned builds and SHA-256 values are in the [BlackShark V3 playback enhancement investigation](blackshark-v3-saved-playback-enhancements.md). These observations cover saved-profile behaviour. They involved no physical USB commands or audio processing.

| Product | Renderer constructor/render, options and caller ranges |
| --- | --- |
| 1398 | `[5551856,5555767)`, `[5551388,5551855)`, `[5558108,5558194)` |
| 1401 | `[5536277,5540188)`, `[5535809,5536276)`, `[5542529,5542615)` |
| 2638 | `[5538823,5542734)`, `[5538355,5538822)`, `[5545075,5545161)` |
| 2641 | `[5534417,5538328)`, `[5533949,5534416)`, `[5540669,5540755)` |
| 4124 | `[5537117,5541028)`, `[5536649,5537116)`, `[5543369,5543455)` |
| 4126 | `[5534343,5538254)`, `[5533875,5534342)`, `[5540595,5540681)` |

The four custom storage event definitions in the Pro artifacts occupy `[1320815,1321525)`, `[1321528,1322196)`, `[1322199,1322906)` and `[1322909,1323548)` respectively. The standard V3 artifacts use `[1320820,1321530)`, `[1321533,1322201)`, `[1322204,1322911)` and `[1322914,1323553)`. The generic dispatcher and exporter are the same pinned ranges as the playback investigation.

| Evidence artifact | SHA-256 |
| --- | --- |
| `rea-v3-mic.json` | `ce4fa688b33bf7fe3b899234a9315eee6b55f4082a463e01627f637fcdd4a186` |
| `v3-mic-renderer-runtime.json` | `23630d1804e120ab39e944cec04d3641dcbc952a127d5c263855b04e01d1abb3` |
| `v3-mic-exports.json` | `7718d3405e7d4d0b8bb3b99fb692109a83a0f363b0ce6aaa2b5fe3e109c5777b` |

The active product configuration selects the `micFeatures_fw` route for global sidetone and microphone EQ storage and disables the THX capture microphone equaliser handler. It also declares microphone noise cancellation scaling from UI 10–100 to THX 10–60. These recovered settings resolve the profile omissions and inform further device-level and DSP work.

| Product | Middleware configuration source offsets (noise scaling, global microphone EQ, THX EQ disable) |
| --- | --- |
| 1398 | `2494022`, `2494361`, `2496143` |
| 1401 | `2493897`, `2494236`, `2495888` |
| 2638 | `2494139`, `2494478`, `2496264` |
| 2641 | `2493745`, `2494084`, `2495740` |
| 4124 | `2493811`, `2494150`, `2495932` |
| 4126 | `2493694`, `2494033`, `2495685` |

## Linux desktop acceptance

Six isolated native desktop trials imported the corresponding stock profiles, edited all four mutually exclusive microphone enhancements, verified Discard, saved and restarted the resident and GUI. The existing playback settings were retained.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1398 | `d6ade6240512f27b9290d3b4b8d18192f08ba711040e4d5f562450e4a38fa85d` |
| 1401 | `10c0f9e00bce5f675b27f31e0a463b511e64f85c39b575cf4fc6076fef551d7c` |
| 2638 | `ef34ca631a3263205f630691ac94e3db1ed7f861d3755781e48e76c156d088d8` |
| 2641 | `16bc140f4b9250fc6ef3a6b41747a732846f538b186447d31649a40e1459ff58` |
| 4124 | `a247d7db7b5f4ec353cdbb5517ab6fdb6375635ab060f0d59808814647aaab5f` |
| 4126 | `354c2605e2e2117e2b67b17a603f8eb052928699c2b260d4ddc3274e748aa1e0` |
