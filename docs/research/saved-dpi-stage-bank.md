# Saved DPI with stage switching off

Viper V3 Pro and DeathAdder V3 HyperSpeed saved profiles can turn sensitivity stage switching on or off in **Profiles → Edit saved settings → Performance**. When switching is off, the editor shows the active stage and edits its DPI. The remaining stages and the active stage number stay in the profile. The same value appears in the import preview.

## Reference recovery

The replay used the pinned Synapse 4 renderer and middleware for each product with in-memory storage and hardware application disabled. REA 6.7.0 recorded the renderer and writer projection as `ev_a10127278b2d365fba9749b46549cd11b2bed561a421ece697daca200bede4ef`. Ranges are half-open UTF-16 offsets.

| Model | Renderer stage switch | Renderer axis handlers | Middleware write |
| --- | --- | --- | --- |
| DeathAdder V3 HyperSpeed, product 196 | `[4914584,4914958)` | `[4916206,4916794)` | `mt [1536609,1538536)` |
| Viper V3 Pro, product 192 | `[5095046,5095420)` | `[5096668,5097256)` | `mt [1536609,1538536)` |

The per-model evidence records the pinned renderer and middleware hashes, versions and REA references. The Performance panels mount at renderer offsets 4932414 and 5130167 respectively, without the alternate two-tab sensitivity control. [DeathAdder V3 HyperSpeed artifacts](deathadder-v3-hyperspeed-performance.md#reference-artifacts) · [Viper V3 Pro artifacts](viper-v3-pro-performance.md#pinned-reference)

Both renderers supplied only the active stage to the editor when stage switching was off. The replay disabled switching, edited X and Y independently on stage 3 and enabled switching again. Both original writers saved stage 3 at 1,650 × 1,850 DPI. The hidden stage, the other stages and the separate `dpi` field stayed intact. The original axis handlers use each stage's own separate-axis flag. Replay SHA-256 `1f5870baabee9747ff9091e1f9330d5f0b5c5fca90cb2bf043bf67667b979421`.

## Razinux validation

The workspace round-trip tests cover both model families, disabled-profile previews, mixed axis modes and preservation of dormant stage settings. They also verify that a save cannot alter another hidden stage or replace the separate stored DPI field. Enabling the bank requires a visible active stage, as required by the current workspace validation. Device application and firmware behaviour still need physical testing.

The Linux desktop imported the DeathAdder mixed-axis stage bank at 1280 × 800. Switching the bank off left stage 5 as the sole visible stage. Editing its Y value from 25,950 to 25,900 DPI left X at 26,000 DPI. Saving and restarting the private resident retained the disabled bank and the edited value. Re-enabling the bank restored the other visible stages and preserved the hidden stage. The resident ran with devices disabled. Desktop receipt SHA-256 `b9bd1f12502caffc4929bab70a78079abca5a04e59b15b3e8d8406feb1657c18`.
