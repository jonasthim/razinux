# Saved playback enhancements for the original and updated Barracuda 2.4

The independently pinned Barracuda 2.4 products 1339 (build 2611120907) and 1412 (build 2611120910) expose three standalone saved playback controls with level range 10–100. Both current stock profile exports omit `voiceClarity`, even though the current page calls the voice clarity control and the renderer initialises it disabled at level 10. The original renderer callback sequence and legacy THX V3 profile storage writer ran twice in independent offline Chromium contexts. The first voice clarity change creates the field in the profile. The original edited profile exporters include it. Razinux keeps the omitted field absent in imported stock profiles until a voice clarity change, and uses the measured renderer initial level for the editor. Edits to the other two controls preserve its absence. All three enhancements remained independently enabled at levels 10, 66 and 100.

REA 6.7.0 recorded the original projections in `ev_49271b2c26570cbd4f0a11b6387c7896fb8b4be4c416b3189d3f3c33890cd5d6`.

| Product | Main renderer SHA-256 | Active renderer SHA-256 | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- |
| 1339 | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b` | `[1550785, 1552776]` |
| 1412 | `d41ea47a7002ef03c3060b42faa9b1632737e711d9ddfef0f706542a65627639` | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671` | `[1407959, 1409948]` |

| Product / control | Original renderer class | Page call | Legacy storage call |
| --- | --- | --- | --- |
| 1339 / `bassBoost` | `[5436177, 5437245]` | `[5442284, 5442301]` | `[1659824, 1659883]` |
| 1339 / `soundNormalization` | `[5440453, 5441913]` | `[5442365, 5442382]` | `[1660066, 1660143]` |
| 1339 / `voiceClarity` | `[5437434, 5438621]` | `[5442302, 5442319]` | `[1660314, 1660379]` |
| 1412 / `bassBoost` | `[387676, 388739]` | `[393758, 393774]` | `[1516469, 1516528]` |
| 1412 / `soundNormalization` | `[391937, 393389]` | `[393836, 393852]` | `[1516707, 1516784]` |
| 1412 / `voiceClarity` | `[388946, 390123]` | `[393775, 393791]` | `[1516951, 1517016]` |

| Product | Renderer voice clarity initial-state range |
| --- | --- |
| 1339 | `[4809608, 4809644]` |
| 1412 | `[120456, 120492]` |

The original storage branch was exercised with isolated profile lookup and inert device dispatch, and the exported equaliser bank remained unchanged. Physical device routing, endpoint application and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `1339/playback-projection.json` | `76988ac48a23151ffc850d42b40969339c6da662a76615937eb7ea17fb1a6221` |
| `1412/playback-projection.json` | `89114cce5e402f2aece0a36c2d0108ea49fefb368f1d4d3ca4a2b2e659ba7ec3` |
| `playback-renderer-runtime.json` | `82df2b7684994a61020a67d76dad4ec60ae38a6fbc63e59738d014528261e661` |
| `playback-audio-exports.json` | `1acff23f33307d4c288b1505b9fefad1d4241ad03c94af6ea3bd61baeb82200b` |
| `rea-playback-enhancements.json` | `44a197a874d0fd817b0d29757844e5013f94a12d489cf381faffbd0b6b252ca0` |

The isolated native desktop imported each edited Custom EQ profile with voice clarity still absent, exercised Discard, saved three independent enhancement levels and confirmed the saved profile and complete equaliser bank persisted after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1339 | `747b6bc4533890274a84967de21a47f2e476c6f436befaa4a5a853372dfe07ee` |
| 1412 | `7585c44af306556edc1fc1d395474ea255e6560dbc759a3e1b044b3a99eaa1ab` |
