# Original and updated Barracuda Pro saved spatial audio

The original and updated Barracuda Pro (products 1337 and 1411, middleware 1.0.0, builds 2611120907 and 2611120910) expose the stereo/spatial switch on their playback page. Their stock exports contain `thxSpatialAudio.isEnabled` initially false and true respectively. The original renderer callbacks, mode action and legacy THX V3 profile writer were executed twice in isolated Chromium contexts. The switch dispatched the opposite Boolean through `ON_SET_SPATIAL_ENABLE`, and the profile writer updated only `thxSpatialAudio.isEnabled`. The original exporters produced a final true value on 1337 and false on 1411.

The original equaliser component also responds to enabling spatial audio. Its `componentDidUpdate` changes the current renderer mode to Standard and disables the Esports switch. The `setEQMode` action reducer updates renderer state without sending a storage event. In the repeated interaction replay, the Esports switch emitted no equaliser change while spatial audio was enabled, then worked again after spatial audio was disabled. The legacy spatial profile writer retains the saved equaliser bank and selected mode. Razinux exposes the saved spatial choice through the existing independent profile editor and preserves the saved equaliser fields on toggle. Reproducing live playback mode switching and physical rendering remains pending.

REA 6.7.0 recorded the renderer, mode lifecycle and writer projections in `ev_68f52651548d15486e3402c4155eb3a72bee51abb3bf8ab8ef5b243e946cb398`.

| Product | Renderer SHA-256 | Switch / action source ranges | EQ lifecycle / mode reducer ranges | Middleware writer SHA-256 and range |
| --- | --- | --- | --- | --- |
| 1337 | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | [7230501, 7230996], [7230083, 7230113] | [7249308, 7252036], [6933352, 6933396] | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35`, [1542777, 1544573] |
| 1411 | `d8c2ee645522e6a87d8f581c3d7d16828c7810d14a5e9bf96fc15751a0607d51` | [274099, 274585], [273497, 273556] | [292864, 295592], [1329919, 1329978] | `837943f4d25cf3bf20dd29c93ab81d067465a464d52cab57cee4c337f7ca71b5`, [1535826, 1537616] |

For 1411 the mode reducer is in its active `ui-main.js` (SHA-256 `7dd1b9ae80b0a2eeaa88aa37e48be866781e5cf9f5f9cabc9fa20330dce58b20`); the switch and lifecycle are in the lazy renderer. For 1337 they are all in `ui-main.js`. There were no physical USB operations during these reference replays.

| Evidence artifact | SHA-256 |
| --- | --- |
| `spatial-renderer-runtime.json` | `63d073b00153f41cea7f36bd8d7fdd3a03a0b97378a78fb3fa41377f4d08244c` |
| `spatial-audio-exports.json` | `c5e173f92e89724e69440b5c14ebf19401df9049dfde2e582d966b28d7b3b7c1` |
| `spatial-eq-interaction-runtime.json` | `55f543f42266aa94b9e5cbcf03f5eb7730b7f6759fb6b5820e7dcdc256319e74` |
| `rea-spatial-eq-interaction.json` | `b878cc1d0acfe2411dce4f0f413719e5f876c91cc7a34c4de9429733eeb170d0` |

Native desktop acceptance imported each independently edited equaliser profile, toggled the spatial choice, discarded it, toggled and saved again, then restarted the isolated resident and desktop. The stored profile matched the original except for the explicitly edited spatial choice. Device operations were disabled.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `f178c598e77b1372929d1aeef34c2d1559056e357626a14d4655514a0140641e` |
| 1411 | `35d60713540e04b55682c0e921c4d8fcbebc3afd0e2c6c3861be6d8a20d84d16` |
