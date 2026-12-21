# Saved playback enhancements for the Kraken V3 family

The [saved playback equaliser investigation](kraken-v3-family-saved-playback-eq.md) records the current product pins for Kraken V3 HyperSense (1331), Kraken V3 (1353) and Kraken Kitty V2 Pro (1364). The same pinned renderer classes and their actual page invocations expose independent bass boost, sound normalisation and voice clarity. Each switch has the measured level range 10–100 with a unit step. The actual calls supply no level override.

REA 6.7.0 recorded the original renderer and profile writer projections in `ev_195a81713953bbb06ca85a74ed521c72152d8c67e64b346e6a79bfd7f4f27390`. The original control callbacks ran twice for each product with isolated state, yielding twelve actions per product. The original generic storage dispatcher and profile exporter then ran twice per product. The stored values after the three independent enable, edit, disable and re-enable sequences were bass boost enabled at 10, sound normalisation enabled at 66, and voice clarity enabled at 100. All three default levels are 55 with the switches disabled. The original renderer retains a separate conditional Soundbar selector in its shared normalisation card; the measured Kraken page invokes the ordinary independent control.

| Product | Middleware writer SHA-256 | Generic storage range | Renderer caller ranges for bass, normalisation, clarity |
| --- | --- | --- | --- |
| 1331 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[1320431, 1320660]` | `[5484340, 5484357]`, `[5484405, 5484442]`, `[5484443, 5484460]` |
| 1353 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[1320431, 1320660]` | `[5524221, 5524238]`, `[5524285, 5524322]`, `[5524323, 5524340]` |
| 1364 | `09eab8915e11c7b761f926c24818f5587671a36ac2b12293f410e3a308e5e731` | `[1320437, 1320666]` | `[5522984, 5523001]`, `[5523065, 5523082]`, `[5523002, 5523019]` |


Razinux admits the new saved controls for these models through the existing profile editor and verifies the complete edited profiles against the original exported payloads, including independent equaliser curves. The microphone settings require their own investigation. Physical endpoint application and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `playback-renderer-runtime.json` | `d134417385d6102c7740cb096a6eaeb050609395427cc6addb463830e1839ad0` |
| `playback-audio-exports.json` | `b065d42ab115d8e33092c7ea57d8d9a90f29f5acff6e3aac5eb9ce0b21094138` |
| `rea-playback-enhancements.json` | `9d896c8e864733d8fa8e5759cb23d9c7384545cb1d2212ee93522bf20115195a` |

The isolated native desktop imported the Custom profile, edited all three independent enhancement controls, discarded a draft and confirmed that the final saved values and equaliser banks persisted after a restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1331 | `896aa9253ad228fe48226cb14eb633cc8faf8aeb1b8ad2c81a9e48e43ac5bec6` |
| 1353 | `7e1e75ccaa585c5cd870602a9dc868727250400f25e0d40270025a3a11c5f807` |
| 1364 | `d340fe0823f884c8773534ef7baff4381771574a3348fe27a0a6ee52c43f7e5b` |
