# Saved headset playback enhancements

The product 1325 (Kraken V3 Pro), 1387 (Kraken V4) and 1390 (BlackShark V2 HyperSpeed) UI manifests and index files were retrieved again on 20 December 2026. All six matched the pinned references used in the [saved EQ investigation](headset-saved-eq-editor.md). The three middleware manifests also matched their retained hashes. The playback investigation used REA JavaScript application analysis (provider readiness checked before the analysis), evidence ID `ev_f2c19e4fe4bfffd25d2781e8b165fac44ecd2d16d7d4c6e05cf355c3ec9b6c01`.

## Recovered controls

| Product | UI main SHA-256 | Bass boost constructor | Sound normalisation constructor | Voice clarity constructor |
| --- | --- | --- | --- | --- |
| 1325 | `92aef475cbf3a7062121fb2843f729aae7c4f7cb273a31aaf2b8d728c8b06006` | 5736997–5737376 | 5741273–5741733 | 5738254–5738660 |
| 1387 | `7d0d473c99b83fb2562a89fa35010f7fdf5f57858733dbe91d8596409f98bb67` | Combined editor, 5469862–5471235 | Combined editor | Combined editor |
| 1390 | `0b1ddef0b07ca1c3338067243d6875f53f6bbe00fa09048d9aa2920ceca17227` | 5492179–5492558 | 5496455–5496915 | 5493436–5493842 |

The separate control constructors and render methods expose toggle and level fields. Their product Audio pages instantiate the three independent controls. Kraken V4's active Audio page instead mounts the combined enhancement component. Its selector explicitly disables the previous effect and enables the next one. All three expose integral levels 10–100. The stock exports default to disabled at level 55.

## Isolated runtime measurements

The pinned renderer methods executed twice in isolated offline Chromium contexts, with a state-update and action boundary. On both independently controlled models, the final captured fields were enabled at levels 10, 66 and 100. Kraken V4's combined editor enabled sound normalisation, changed it to 66, selected bass boost and changed it to 10, then selected voice clarity at 100. Its renderer emitted disable events for the outgoing effects while preserving their levels. Toggling the selected effect off and on restored the same stored level. The renderer receipt SHA-256 is `d84b1a00e4a664e8aa379fd843e5e9f7d79fd928c8d0934f5eccf3109f0654a8`.

The middleware event descriptors use their default profile-storage flag and `bassBoost`, `soundNormalization` and `voiceClarity` parameter keys. The original generic storage assignment branch executed for every captured event on a selected profile supplied by the isolated harness. The pinned original configuration modules and export writers generated and hashed the resulting profiles twice. Their exact exports are retained as the Rust test fixtures. The storage and export receipt SHA-256 is `849a10316493fce8f6070f306964d269799c4a8c0d24fa563fc8220d1ea82a0d`.

The following middleware locations identify the generic assignment branches (UTF-16 offsets, exclusive ends). The source hashes match the artifact acquisition and original export replay in the [headset family investigation](headset-family-equalizer.md).

| Product | File | SHA-256 | Range |
| --- | --- | --- | --- |
| 1325 | `3487.37432d70dbea45a015e6.js` | `fbd19c9724864192921b19fceff5f2ea96e926b339ca34676b0500460b923347` | 1321210–1321439 |
| 1387 | `main.5a33858f03879608cf71.js` | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | 826810–827039 |
| 1390 | `3487.94b0e3c0b0448fcc80ac.js` | `2e863f5ff2195f8ba22469cfb31729f8f51c6169e828cede83ad9319af16a2f3` | 1321398–1321627 |

The runtime reproduced authoring and profile storage. Installed Synapse loading, hardware communication, APO execution, actual sound output and DSP equivalence were outside this experiment. Razinux validates the supported level domain and admits at most one enabled effect for Kraken V4's combined control. The original values remain available after disabling an effect, and a saved profile stays unassigned. Physical application and reference signal comparisons remain pending.
