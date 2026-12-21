# Saved microphone equaliser for the original and updated Barracuda family

The four independently pinned current Barracuda Pro and 2.4 product definitions expose Default, Mic boost, Broadcast, Conference and Custom microphone equaliser modes. The renderer uses its actual ten audio band frequencies from 31 to 16,000 Hz for the microphone preset editor. The original Barracuda Pro (1337) and updated Barracuda Pro (1411) declare −10 to +10 dB, whereas both Barracuda 2.4 variants (1339 and 1412) declare −12 to +12 dB. All four have the same default and Mic boost curves; the Pro Broadcast and Conference curves differ from the 2.4 curves. The isolated renderer replay exercised eleven original callback and reducer states per product, including both gain boundaries and reset. The original legacy THX V3 saved microphone equaliser storage function and profile exporter ran twice per product and eleven edits were exported in order. The original storage preserves `currentBands` while changing the selected mode and Custom bands.

REA 6.7.0 recorded the original projections in `ev_2010b0d7c6e41b8075775ffaa65092aec87f54c1ec363819c28b76b51053f51d`.

| Product | Main renderer SHA-256 | Active renderer SHA-256 | Renderer range declaration | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- | --- |
| 1337 | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `[7366405, 7366463]` | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35` | `[1588043, 1589591]` |
| 1339 | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `[5457353, 5457425]` | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b` | `[1588052, 1589600]` |
| 1411 | `7dd1b9ae80b0a2eeaa88aa37e48be866781e5cf9f5f9cabc9fa20330dce58b20` | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` | `[409780, 409838]` | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5` | `[1580853, 1582397]` |
| 1412 | `d41ea47a7002ef03c3060b42faa9b1632737e711d9ddfef0f706542a65627639` | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` | `[407767, 407839]` | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671` | `[1445015, 1446559]` |

| Product | Original renderer class | Page call | Renderer reducer | Gain range |
| --- | --- | --- | --- | --- |
| 1337 | `[7360763, 7363809]` | `[7366688, 7366838]` | `[6690417, 6690748]` | -10 to +10 dB |
| 1339 | `[5453421, 5456467]` | `[5457650, 5457800]` | `[4799852, 4800183]` | -12 to +12 dB |
| 1411 | `[404154, 407193]` | `[410056, 410203]` | `[1153355, 1153686]` | -10 to +10 dB |
| 1412 | `[403828, 406867]` | `[408057, 408204]` | `[108765, 109113]` | -12 to +12 dB |

The independently recovered middleware factory microphone frequency list spans 250 to 7,000 Hz, which differs from the renderer editor frequencies. The original saved imports and edits use the measured renderer representation. Device routing, physical microphone EQ application and DSP equivalence still require validation.

| Evidence artifact | SHA-256 |
| --- | --- |
| `mic-eq-renderer-runtime.json` | `9cf1125e7d758a1b2bd689baa1c10de4a072db8f09c4212f0d28f0a3e37511ae` |
| `mic-eq-exports.json` | `1a793ddb309579a5b713b5035b3e4b1d83908c04a1091c23ae6598c3e4f0dcbb` |
| `rea-mic-eq.json` | `5296a6ff6503185a40104b220b7fb0a7aa49cd1de06f49436ebc9d2976805e66` |

The isolated native desktop imported an edited playback EQ bank for each variant, selected the microphone Conference preset, edited a custom band at the model-specific maximum gain, saved the settings and confirmed both microphone and playback EQ persisted after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `363a56f77319f350d130fb41c504f2f6ffba49b9ebcbe7cf37ace2137d3cb85a` |
| 1339 | `0d1b3e610bef8a96f938dced0ac42180e68eec387377c1d589405feb1b2e3ffe` |
| 1411 | `6201f95a314124f17229a781486183c8225010d32d575185ef0d6dd936b7b0c9` |
| 1412 | `426fe03f9f888bc9859d911669251c19013fd78c13a47bc55f407f21f4d51260` |
