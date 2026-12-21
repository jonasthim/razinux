# Saved microphone volume and sidetone for the original and updated Barracuda family

Original and updated Barracuda Pro and Barracuda 2.4 product definitions expose separate microphone volume and sidetone controls, both with range 0–100 and step 1. Their pinned stock profiles store microphone volume enabled at 50 and sidetone disabled at 50. The original renderer's microphone mute disables the sidetone controls, and a sidetone slider value of zero disables sidetone. In the isolated renderer replay the actual page calls, default props, functional volume component and sidetone class were exercised twice. The original mute action disabled the sidetone controls; after re-enabling the microphone, the sequence set microphone volume to 75 and sidetone to 25, both enabled. The original legacy THX V3 storage writer and profile exporter ran twice per product with an inert hardware boundary. Razinux admits only the measured microphone controls for these models and retains the other saved audio settings.

REA 6.7.0 recorded the original projections in `ev_eb9926a929e6af9661769f32534771d8ea6277bb8f0291885e2efdf361794c3b`.

| Product | Active renderer SHA-256 | Volume source range | Sidetone source range | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- | --- |
| 1337 | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `[7352150, 7353211]` | `[7353695, 7355960]` | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35` | `[1550776, 1552767]` |
| 1339 | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `[5443066, 5444127]` | `[5446321, 5448586]` | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b` | `[1550785, 1552776]` |
| 1411 | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` | `[395545, 396593]` | `[397077, 399323]` | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5` | `[1543797, 1545786]` |
| 1412 | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` | `[394536, 395584]` | `[396755, 399001]` | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671` | `[1407959, 1409948]` |

The microphone ambient noise reduction control has two differently named profile aliases in the reference. Its saved-field creation and restore order require separate validation. Physical endpoint routing and application of the microphone volume and sidetone controls remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `microphone-renderer-runtime.json` | `ddeeaeb57d3e361ecc0f8792b31d3a0edec8adeb60bb9c1eab0808e435971cf6` |
| `microphone-audio-exports.json` | `07cebfe17703941f6e21fda3a3ff132d80e10a7871885a235d5e0c3fc098ff98` |
| `rea-microphone.json` | `b098e825c5696746ac5cc95973cdf42a5eb3c1c96f80329d8f137635d5d3ceaa` |

The isolated native desktop imported each edited playback equaliser profile, exercised microphone mute with the sidetone control disabled, discarded the draft, saved microphone volume at 75 and sidetone at 25, and verified the profile and equaliser banks persisted after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `57c83cfddfdfc9661e407b7b19435987ed483c6ed0b653e87f7f129b304544e8` |
| 1339 | `cb618c80d70dbc1122175d61121bff6d8523218257464f4578cb88c53da93442` |
| 1411 | `421eb8c291b6e0afcc487618d6b8ae988dc04df87c4a9b02313012bafe50df7b` |
| 1412 | `ae82dcc8b9bbf18abdb1659f1ff8a9f475892ee8849a8d2e53e7ca14260f9ed7` |
