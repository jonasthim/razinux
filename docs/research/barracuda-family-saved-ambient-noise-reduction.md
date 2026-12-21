# Saved microphone ambient noise reduction for the original and updated Barracuda family

The original and updated Barracuda Pro and original Barracuda 2.4 (1337, 1411, 1339) expose Low and High microphone ambient noise reduction choices with values 50 and 100. The updated Barracuda 2.4 (1412) instead exposes an integer slider from 10 to 100. The original page calls, renderer functions, legacy THX V3 saved profile writer and exporter were exercised twice in isolated Chromium contexts. The first three variants stored High at 100; 1412 stored 66. Both profile alias names are present in the reference implementation. The renderer restoration recognises `ambientNoiseReduction` and `micAmbientNoiseReduction`, but the edit writer updates `micAmbientNoiseReduction` and retains `ambientNoiseReduction`.

The original complete-profile restoration loop iterates the object keys in their original order. For the measured 1337 and 1411 exports, the fallback field was dispatched first and the edited field second. For the measured 1339 and 1412 exports, the edited field was dispatched before the retained fallback, so the subsequent full restore dispatched the old value last. A changed-field-only restore dispatched the edited value on all four. Razinux retains both fields independently and presents the explicitly authored saved value when present. This preserves the user's saved edits; recreating the vendor's complete-profile restore sequence in a physical driver remains pending.

REA 6.7.0 recorded the original projections in `ev_8b72cf0180fb7a708ab91b03f6de0acadc25a470d175d1275480ab525b22c5de`.

| Product | Active renderer SHA-256 | Renderer component | Middleware writer SHA-256 | Writer source range | Restore alias case |
| --- | --- | --- | --- | --- | --- |
| 1337 | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `[7365066, 7366350]` | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35` | `[1550776, 1552767]` | `[1871017, 1871771]` |
| 1339 | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `[5444922, 5446206]` | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b` | `[1550785, 1552776]` | `[1871081, 1871835]` |
| 1411 | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` | `[408464, 409725]` | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5` | `[1543797, 1545786]` | `[1861936, 1862690]` |
| 1412 | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` | `[396302, 396640]` | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671` | `[1407959, 1409948]` | `[1726753, 1727507]` |

The stored microphone volume, sidetone and equaliser bank remain independent of this control. Physical routing and DSP equivalence still require validation.

| Evidence artifact | SHA-256 |
| --- | --- |
| `ambient-renderer-runtime.json` | `0ca00361476cce1bea11992144ffc96c9102cf7755f7148e261c3e993af09879` |
| `ambient-audio-exports.json` | `bfa1e883a99897623fdba32f2ebb4dcc03c85bfa47120324903f2e9dc10e4ec3` |
| `rea-ambient.json` | `d323d2bc990c8cd66abe8de4bc91a8cc968049226b7cbc80bdefadba0eaa1031` |

The isolated native desktop imported each edited playback equaliser profile, enabled microphone ambient noise reduction, selected High or the measured continuous level, and confirmed the selected value, untouched fallback alias and both equaliser banks persisted after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `7c47c424c6c624b352cea036df19daa98a5f3dfaea902414eb615f6e5f4aa9f9` |
| 1339 | `71b4f517a842f35147955fc1ea6a5e58f6cd4c427507c28e6392cf733f617395` |
| 1411 | `e1d5c65533db544714a864365ba3b5d4d8ccc5a6c16f8cb102a1f6a8f6615b94` |
| 1412 | `192e9cf6fc642d4f54e22655619b4b7768c4f96d2ef67c51f7a453f50c33804b` |
