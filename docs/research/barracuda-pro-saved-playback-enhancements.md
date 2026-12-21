# Saved playback enhancements for the original and updated Barracuda Pro

The independently pinned Barracuda Pro product definitions 1337 (build 2611120907) and 1411 (build 2611120910) expose the separate bass boost, sound normalisation and voice clarity controls. The exact current page calls use the original default props and standalone switches and level sliders from 10 to 100. The stock renderer output-source reducer defaults to its `SOUNDBAR` enum value, while the shared sound normalisation widget disables the controls when its output-source prop is `Headset`. The original callbacks ran twice with their pinned defaults and captured state boundaries. All three enhancements remained enabled with independent levels 10, 66 and 100.

The product middleware selects the THX V3 path. Its actual legacy speaker action handlers call `taskMakerUpdateBasicFeatureData` (`Mr` in 1337 and `Dr` in 1411). The original storage branches, selected-profile lookup boundary and profile exporters were replayed twice using inert device dispatch; the stored equaliser remained intact.

REA 6.7.0 recorded the original projections in `ev_bd75ee73c159cd45df52a910627600103cf3002ce6008f24038c85dc8c3efb5f`.

| Product | Main renderer SHA-256 | Active renderer SHA-256 | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- |
| 1337 | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35` | `[1550776, 1552767]` |
| 1411 | `7dd1b9ae80b0a2eeaa88aa37e48be866781e5cf9f5f9cabc9fa20330dce58b20` | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5` | `[1543797, 1545786]` |

| Product / control | Original renderer class | Page call | Legacy storage call |
| --- | --- | --- | --- |
| 1337 / `bassBoost` | `[7341860, 7342928]` | `[7351365, 7351382]` | `[1659815, 1659874]` |
| 1337 / `soundNormalization` | `[7346136, 7347596]` | `[7351430, 7351447]` | `[1660057, 1660134]` |
| 1337 / `voiceClarity` | `[7343117, 7344304]` | `[7351448, 7351465]` | `[1660305, 1660370]` |
| 1411 / `bassBoost` | `[385279, 386342]` | `[394764, 394780]` | `[1652307, 1652366]` |
| 1411 / `soundNormalization` | `[389540, 390992]` | `[394827, 394843]` | `[1652545, 1652622]` |
| 1411 / `voiceClarity` | `[386549, 387726]` | `[394844, 394860]` | `[1652789, 1652854]` |

The other Barracuda 2.4 variants have separately pinned profiles and require additional feature evidence. Physical routing, endpoint application and DSP equivalence also remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `1337/playback-projection.json` | `6d1b1d4a05496e53cc113fcc8b98c3bcd30aaf24aba762ba3dfa498db86fc41c` |
| `1411/playback-projection.json` | `534524c63ccdf0613912c9aea8b384993d946c3d13c80b453d00bea9bc9694e4` |
| `playback-renderer-runtime.json` | `7dc7175b9aeee2947dea60e9f4bd91485cf5f90c6fcce33aa69136e6129537d1` |
| `playback-audio-exports.json` | `c0186376c974f0303d8fb2396143d7019434b0945d44c8d8a1df95898ad1f3d5` |
| `rea-playback-enhancements.json` | `cf141ddb0259ed7db92ad65d57e5dd185234874bf40d1b42216505b65998fd2c` |

The isolated native desktop imported each edited Custom EQ profile, exercised Discard, saved three independent enhancement levels, then verified the profile and complete equaliser bank persisted after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `46b3091cac504b3a3d54e0c8c57820c840c6a1516bb28e3e4715f7577052e190` |
| 1411 | `d3f31fe2943025a4ffe7a574ceb04a75eb7ff8bcc50809c9ab5b2ca262a0b0ea` |
