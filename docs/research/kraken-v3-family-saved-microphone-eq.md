# Saved microphone equaliser for the Kraken V3 family

The [saved playback equaliser investigation](kraken-v3-family-saved-playback-eq.md) records the current product pins for Kraken V3 HyperSense (1331), Kraken V3 (1353) and Kraken Kitty V2 Pro (1364). The original renderer classes, actual page invocations and product configuration modules supply five editable microphone modes: Default, Mic boost, Broadcast, Conference and Custom. The measured renderer uses frequencies 31, 63, 125, 250, 500, 1000, 2000, 4000, 8000 and 16000 Hz and gain limits −12 to +12 dB.

REA 6.7.0 recorded the original renderer and writer projections in `ev_7dc58d32b4b77fdc6fbc8d5b976fb7b8aac30aba79175ed319dee8f6cdc3c57e`. Original renderer callbacks and reducer broadcasts ran twice per product. The original legacy and current middleware profile storage writers and export function also ran twice per product, producing eleven exported states for each model. The two storage writers agreed on the saved mode and Custom bands through the complete sequence, including selecting each preset, editing the first and last band, switching presets and resetting Custom.

The observed renderer gain arrays differ between the Kraken V3 variants and Kitty V2 Pro.

| Product | Preset | Gains in renderer frequency order |
| --- | --- | --- |
| 1331 | micboost | `[0, 2, 3, 4, 5, 5, 5, 4, 3, 1]` |
| 1331 | broadcast | `[4, 4, 4, 3, -2, -7, -4, -2, -3, -5]` |
| 1331 | conference | `[-8, -7, -5, -3, -1, 1, 3, 2, 1, 0]` |
| 1353 | micboost | `[0, 2, 3, 4, 5, 5, 5, 4, 3, 1]` |
| 1353 | broadcast | `[4, 4, 4, 3, -2, -7, -4, -2, -3, -5]` |
| 1353 | conference | `[-8, -7, -5, -3, -1, 1, 3, 2, 1, 0]` |
| 1364 | micboost | `[0, 3, 5, 5, 5, 5, 5, 5, 4, 3]` |
| 1364 | broadcast | `[4, 4, 4, 0, 0, 0, 0, 2, 2, 2]` |
| 1364 | conference | `[-5, -2, 2, 2, 2, 2, 2, -3, -5, -5]` |


The separately executed middleware configuration exposes a different microphone band frequency list for all three products, 250, 750, 1000, 1200, 1500, 2300, 3000, 4000, 5000 and 7000 Hz, and different preset values. Razinux preserves the measured renderer and exported saved profile representation. The distinction remains relevant to future physical DSP integration.

| Product | Renderer class range | Renderer options range | Reducer range | Current storage events | Legacy storage writer |
| --- | --- | --- | --- | --- | --- |
| 1331 | `[5506990, 5510036]` | `[5510922, 5510994]` | `[4809805, 4810150]` | `[1203630, 1204352]`, `[1294816, 1296283]` | `[1599169, 1600717]` |
| 1353 | `[5546870, 5549916]` | `[5550802, 5550874]` | `[4811393, 4811738]` | `[1203630, 1204352]`, `[1294816, 1296283]` | `[1599169, 1600717]` |
| 1364 | `[5517437, 5520483]` | `[5541844, 5541916]` | `[4805014, 4805345]` | `[1203636, 1204358]`, `[1294822, 1296289]` | `[1599175, 1600723]` |


The exact renderer file digests are retained in the saved playback equaliser investigation and the middleware writer digests in the playback enhancement investigation. Razinux imports and edits the recovered saved profile data and verifies every original exported state in workspace tests. Physical endpoint application and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `bf11a2e8c35e7390d8692208f5e910c88cd086a06dba4f8e5884381c0e78145b` |
| `mic-eq-renderer-runtime.json` | `437c542e8660a472444cbafc0b65c8396b950dac53e8a618fba932cec6b6e432` |
| `mic-eq-exports.json` | `0eb9ab2d41c709810023dec148662d03927f51af8990b1e54339668efaf5f543` |
| `rea-mic-eq.json` | `7a32c316901a3ea21a4cc17c7a3c24563e5eae910060d87f6e5ad4d025713f75` |

The isolated native desktop imported the Custom playback profiles, selected a microphone preset, edited a custom band and verified persisted microphone settings and all playback banks after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1331 | `908db357a2dc0973140878d7584be57075b580dae8564ee3c438b7a0a70254b4` |
| 1353 | `f6891476961259581665eb94070811da4da70b450ee9bc3e27d04d0562af1d7c` |
| 1364 | `b2a2deac593a534b415ffa6eddcc7654e63027c7d69a6679e2cda77d6789ca08` |
