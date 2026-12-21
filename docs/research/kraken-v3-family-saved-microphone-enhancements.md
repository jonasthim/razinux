# Saved microphone enhancements for the Kraken V3 family

The [saved playback equaliser investigation](kraken-v3-family-saved-playback-eq.md) records the current product pins for Kraken V3 HyperSense (1331), Kraken V3 (1353) and Kraken Kitty V2 Pro (1364). The original microphone renderer classes expose a sidetone range of 0–100, and volume normalisation, voice clarity and ambient noise reduction ranges of 10–100. The original renderer turns sidetone off at zero and enables it when subsequently adjusted above zero. The three other enhancements have independent switches.

REA 6.7.0 recorded the original renderer and profile writer projections in `ev_b16201cb832334b6462443feeb87a9a91f8a0e391e2878a28a5840074b7c838d`. The original control callbacks ran twice for each product with isolated state. The original profile sidetone storage handler, three custom enhancement storage handlers and profile exporter then ran twice per product. The edited sidetone finishes disabled with value 100. The three enabled enhancement values are 10, 66 and 100. The original writer adds `ambientNoiseReduction` alongside the factory's `micAmbientNoiseReduction`; the former takes precedence when importing saved profiles.

The original microphone volume callback was also exercised, with range 0–100 and independent mute state. The measured profile writer sequence here covers the four saved controls; live microphone volume, sensitivity, EQ and physical endpoint behavior require independent mapping.

| Product | Middleware writer SHA-256 | Sidetone and enhancement renderer class ranges | Three enhancement storage event ranges |
| --- | --- | --- | --- |
| 1331 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[5496652, 5498917]`, `[5499395, 5502151]` | `[1200894, 1201604]`, `[1201607, 1202275]`, `[1202278, 1202985]` |
| 1353 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[5536532, 5538797]`, `[5539275, 5542031]` | `[1200894, 1201604]`, `[1201607, 1202275]`, `[1202278, 1202985]` |
| 1364 | `09eab8915e11c7b761f926c24818f5587671a36ac2b12293f410e3a308e5e731` | `[5535751, 5538016]`, `[5538494, 5541250]` | `[1200900, 1201610]`, `[1201613, 1202281]`, `[1202284, 1202991]` |


Razinux imports and edits the four measured controls through the shared saved Audio profile editor. The original export fixtures verify that playback EQ and enhancement settings are preserved. Physical microphone monitoring, endpoint routing and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `mic-renderer-runtime.json` | `66451d9331673d0aeddf3bf1170435a60efd9118d301fc3459e8b82310e95df9` |
| `mic-audio-exports.json` | `8568dd69700db498cde5805960cd98c6d76859a6749f42128dfa635d16ec1a74` |
| `rea-mic-enhancements.json` | `ffd0b6c4275bec11ff6379f70181c305bdb68a9c6c99623a94602b7fd750728a` |

The isolated native desktop imported the Custom profile, discarded a sidetone draft, then edited all four controls and confirmed the saved values and all playback banks after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1331 | `8316b61a0c962edb5e0808729ecf7ea867dee46cac57f76e8152526d81e7958d` |
| 1353 | `e4e02960dd41c2c554734135701f8dfa4c9c36453badf428548d80c3ddea703d` |
| 1364 | `2a3005563a560303e0ca9bd5909e3e2f0478eb53b9badc1bf7e7e7a58c8da9ee` |
