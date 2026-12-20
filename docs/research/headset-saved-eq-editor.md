# Saved headset equaliser editor

## Pinned reference and measured author behaviour

The three pinned Razer product versions, middleware and renderer hashes, native APO analysis and measured playback comparison are recorded in [the headset family study](headset-family-equalizer.md). REA 6.7.0 analysed the original renderer selector, band-edit, reset and mode-switch methods under evidence `ev_d9bf3d6d46e600dd11d46cb655a0331f7e71744ce6c3b8183c0f4c9bd8344af1`. The previously recovered middleware `updateAudioEqualizerStorage` was used for every authored change.

| Product | Renderer SHA-256 | Select preset | Reset | Flatten | Mouse-up author | Mode toggle |
| --- | --- | --- | --- | --- | --- | --- |
| 1390 | `0b1ddef0b07ca1c3338067243d6875f53f6bbe00fa09048d9aa2920ceca17227` | `[5363461,5364253)` | `[5364809,5365875)` | `[5365876,5366834)` | `[5370337,5371158)` | `[5371159,5371910)` |
| 1325 | `92aef475cbf3a7062121fb2843f729aae7c4f7cb273a31aaf2b8d728c8b06006` | `[5564652,5565444)` | `[5566000,5567066)` | `[5567067,5568025)` | `[5571580,5572401)` | `[5572402,5573153)` |
| 1387 | `7d0d473c99b83fb2562a89fa35010f7fdf5f57858733dbe91d8596409f98bb67` | `[5284697,5285489)` | `[5286045,5287111)` | `[5287112,5288070)` | `[5291573,5292394)` | `[5292395,5293146)` |

The original renderer author methods ran twice per product in independent offline Chromium contexts with explicit state and inert captured boundaries. The default renderer configuration allows editing presets. Selecting Movie returns its current curve, editing two bands produces +12 dB and −12 dB in that same preset, reset restores the factory curve, and flatten replaces the current curve with ten zeroes. Selecting Custom preserves the separate Movie data. The two models with esports additionally switch to Apex Legends, select CS:GO, edit its 1000 Hz band to +12 dB, then return to the previously selected Custom bank.

Each authored message carries the selected mode and the selected preset’s current curve. The pinned original middleware storage method updates the selected mode, the selected preset in that bank, its stored current curve and the separate current-frequency field. These changes were executed twice per product with the original profile exporter and original checksum. The final profiles preserve both banks and their default curves. The isolated executions made zero physical USB operations.

| Product | Middleware storage chunk SHA-256 | Storage source range |
| --- | --- | --- |
| 1390 | `2e863f5ff2195f8ba22469cfb31729f8f51c6169e828cede83ad9319af16a2f3` | `[1279080,1279779)` |
| 1325 | `fbd19c9724864192921b19fceff5f2ea96e926b339ca34676b0500460b923347` | `[1278871,1279570)` |
| 1387 | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | `[1773600,1774295)` |

## Rust/Linux implementation

The Profiles card opens a dedicated saved Audio page using the existing Razinux sidebar, controls and saved-settings dock. Standard and available esports presets, ten gains from −12 to +12 dB, restore defaults and flatten are editable. Saving updates the unassigned profile through workspace persistence with stale-baseline and immutable-default validation. The physical Audio page retains its capability-dependent status. The native DSP equivalence evidence remains the isolated route described in the linked study; physical endpoint application and ten-band-to-31-band transformation require further validation.

## Retained receipts

- `eq-editor-runtime.json` · `ad26bef72596d0d4d94d855d01f89517984e6822388ae1b67c363e4b96d947ab`
- `edited-audio-exports.json` · `d48aae3907aea8183be8cf1e24a3cf199a2fdd7d32c4cc75ccb02d83675c0719`
- `rea-eq-editors.json` · `9c3715dbbdaaab36387645959d988cc3fb090228fddbb28e0148806b65b0e947`

The Rust fixture test replays the original measured selection, editing, reset, flatten and mode sequence for all three models, compares to the original signed export, rejects out-of-range values and unavailable banks, and verifies stale or altered-default edits are refused.
