# Saved lighting for older analogue keyboards

The current Synapse product renderers and middleware were pinned on 21 December 2026. Running the original brightness callbacks twice per product emitted the same independent switch and brightness updates over 0–100 in integer steps. Running the original quick-effect selectors, controls and reducer produced twelve selectable effects and 40 exports for Huntsman V2 Analog (614) and thirteen effects and 44 exports for Huntsman V3 Pro Tenkeyless (679). The latter adds Radiate with its measured gradient toggle. Both expose horizontal Wave. The original middleware brightness and quick-effect writers and profile exporter were independently run twice, preserving the saved profile and hash.

REA 6.7.0 recorded the original code projections in `ev_3629032f095d41fc5be9ffebc36d4dac1706bb9bbcdf07fcddf17df31dcc6ca6`. The offline executions used the original pinned modules and replaced the hardware boundary. No physical USB operations were performed.

| Product | Artifact (original current bundle) | SHA-256 | Function or source ranges |
| --- | --- | --- | --- |
| 614 | Renderer `main.f9e9cbaa.js` | `90c264859c815662c1ee030570d387d522fc537988933e5d21d1025c9b25cdbf` | Brightness constructor `[5608670, 5609645]`, render `[5609935, 5611671]`; effect selector `[5700617, 5700808]`, reducer `[5192155, 5193297]` |
| 614 | Middleware `main.180e30e760ce92425c64.js` | `daf30396a45dfe4c2d73b62e9217852daa396d3e7655a3d782b25ee4208ce385` | Product module 26061 `[28384, 74151]` |
| 614 | Middleware `6737.1f8b8cbe4be4681e29f7.js` | `569e08d31a65252f715b8aa46bf2ef7cf5ff99fb5646d40149adc9f93b31edc6` | UA `[1236486, 1240363]`, Bu `[1295706, 1298566]`, ju `[1329593, 1331197]` |
| 679 | Renderer `main.f93e572e.js` | `da8adf5d7f79145c033a5c74ea93bf7fdfeaf886998822f66e407aa36b5f66df` | Brightness constructor `[5506289, 5507264]`, render `[5507554, 5509290]`; effect selector `[5598236, 5598427]`, reducer `[5089166, 5090308]` |
| 679 | Middleware `main.d29ee6ab36f8f235b50f.js` | `a289d5c20bc529ee478592da0bca8bbc73bf9ec48bc0422f611aff7f3cc03263` | Product module 26061 `[24212, 105406]` |
| 679 | Middleware `6737.de5eb899c3b2000bcf48.js` | `89fbde19b63e811a3a23310b236fd075244c95591f6bb5ee76ecfcde9eeff567` | NA `[1241259, 1245140]`, Ou `[1300759, 1303625]`, Qu `[1334812, 1336428]` |

The reused saved profile editor admits the measured effect list per model, including the independent brightness switch. Editing and profile import use the same Rust limits. Live application, per-key Chroma layers, and host-dependent lighting samples remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `fa6598932c087885ca67fe995048a632c0e437008a2ddd1befea3e0fb24aff42` |
| `legacy-quick-effect-controls-runtime.json` | `3252c3398ac133b731e94fe3d7aee4f1d1f5c217824e3e461d4ca37c6c4a5005` |
| `keyboard-brightness-exports.json` | `ff3713630fd7b49217cdd67b231d3d199bced29065ddd0a59e3afc84ffc1b091` |
| `keyboard-quick-effect-exports.json` | `51ee3e09f0017ec4aaa78fafcccee69cd518fd70f5dfe5c2ced2e4b4dbcd6060` |
| `rea-legacy-analogue-lighting.json` | `0876afec4ac67493e2876a65f8473b2f56e70df444a0c0cdc2eceb1bfc5ee6dc` |

The isolated native desktop trials imported both original brightness profiles, saved 25% brightness and a horizontal Wave, then selected Wheel on 614 or Radiate gradient on 679. They checked the saved settings and other profile data after restarting the resident.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 614 | `41ba04c9c5a6cf312670a34d6e938d4141558aca26d90dc83ff5c90a2be5dd01` |
| 679 | `3f04c0aebdbdf28b8f72c9c1eec1cf7bd6280ba4ea8813685fed46c28bea6dc7` |
