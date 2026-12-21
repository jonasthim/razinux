# BlackShark V2 Pro saved microphone controls

The current retained 2020 and 2023 reference microphone renderers expose sidetone, microphone volume normalisation, voice clarity and ambient noise reduction. Each was exercised twice with the original constructors, callbacks and slider configurations. Sidetone uses integer values from 0 to 100. Changing its level to zero disables it and moving to a positive level enables it. The independent enhancements use integer values from 10 to 100. Their switches preserve the selected levels.

The original profile storage handlers received the 17 sidetone and enhancement actions before the original exporter wrote and checksum-verified the profile. The sidetone handler used its default profile storage branch. No physical USB or audio endpoint operations took place. REA 6.7.0 recorded the renderer and writer source projections in `ev_e1240294d6bd627b35de048a71bb2eb36bf87060477a267892cff3e643b60f47`. The current pinned builds and acquisition appear in the [playback equaliser investigation](blackshark-v2-pro-saved-playback-eq.md).

| Product | Renderer SHA-256 | Volume, sidetone and enhancement class ranges |
| --- | --- | --- |
| 1320 | `5df62ba7e071d6cf387515f4abb1c8e2999b9cfc60b643c3cad2e10abf24dade` | `MH [5358392,5362360)`, `iB [5374846,5377111)`, `HH [5362974,5365703)` |
| 1365 | `278ee54484539309374000341d2edc2c9ee3ec4a00adc33925fcb7a174d8de56` | `th [5201436,5205404)`, `oh [5205921,5208186)`, `Ah [5208664,5211393)` |

| Product | Middleware SHA-256 | Storage handler ranges |
| --- | --- | --- |
| 1320 | `a247cf59d64116fc7d068b4b514b0c27982cd144c3a7929dd9b65f0898d69848` | Sidetone event `[355565,356275)`, storage `[358758,359007)`, `[361299,361769)`, enhancements `[995735,996445)`, `[996448,997116)`, `[997119,997826)` |
| 1365 | `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` | Sidetone event `[1295054,1295764)`, storage `[1298247,1298496)`, `[1300788,1301258)`, enhancements `[1201845,1202555)`, `[1202558,1203226)`, `[1203229,1203936)` |

The factory exports contain `micAmbientNoiseReduction`. The edited original exports keep that stock value and add `ambientNoiseReduction` with the updated setting. The existing Razinux import follows this measured precedence. The generic microphone volume and sensitivity events declare `Storage_NoSave`; separate model-specific paths and physical behaviour require further investigation. Microphone EQ, input sensitivity, actual monitoring and Linux DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `mic-renderer-runtime.json` | `15a485a24d87558ac3ce79be60491760b7aa5db5742a955fcafd5b8a6b4cccb7` |
| `mic-audio-exports.json` | `5cb186babbbade6919b173296907aaff94291f390aac5a4913b197ea0096cf0b` |
| `rea-blackshark-mic.json` | `229d815a1c91c18cb60b0d44d85a251bc20bd2fb00ae519aac8bbed8804626e6` |

## Linux desktop acceptance

Both isolated desktop trials imported a reference saved custom playback equaliser, edited all four microphone controls, verified Discard, saved and restarted the resident and GUI. The complete persisted workspace retained playback settings.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1320 | `a99a8a0c4c3d195da553772d052030e0ecd73d556852e017c5ec6f742079d62e` |
| 1365 | `fe2fbc52a3089d6bab63132b7d721fdc2832a75ff97dcbf8ebb61cdf9ae5cddf` |
