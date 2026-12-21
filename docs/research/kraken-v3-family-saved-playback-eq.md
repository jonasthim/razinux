# Saved playback equaliser for Kraken V3 HyperSense, Kraken V3 and Kraken Kitty V2 Pro

The pinned current Synapse middleware factories for the three headsets expose standard and esports banks, both with ten playback bands at 31 through 16,000 Hz. Each current manifest matches the retained product catalogue. The original factory, renderer range declaration and preset authoring callbacks, middleware EQ storage writer and profile exporter ran twice in independent offline Chromium contexts. The source renderer allocates 25 steps from −12 to +12 dB for all three products. The original profile records preserve default and current curves, separate selected presets and current frequency data. All three default to Game with Apex Legends selected in the esports bank. The Kraken V3 and V3 HyperSense use the opaque preset identifier `fornite`; Kraken Kitty V2 Pro uses `fortnite`.

REA 6.7.0 recorded the original factory, storage and renderer projections in `ev_31932b4a582ddb3ba15f2ba9321b5adb8314e41529556a2db8c2b587c06fd205`.

| Product | Build | Manifest SHA-256 | Renderer SHA-256 | Renderer bounds range |
| --- | --- | --- | --- | --- |
| 1331 | 2611120907 | `2424b96f2eea2377f63ac47a05e6ddfa2dc5cf7bccb4897f2f8d38197037014e` | `e15098309a3c38a5fa98129b782cf7d88c829add65972c7bd6fd2975404d0eea` | `[74415, 74455]` |
| 1353 | 2611120908 | `14d8030587c4f5011aab9fe11146e69d189a17d191d72196512e592b7469f05f` | `a39303f84c8fb0f21f9236cbfb53591fc7a98c311088297709aec53b278a591d` | `[74641, 74681]` |
| 1364 | 2611120908 | `9911a580694d312d7a4b7cadffb4c762dff2f459531b8e28cd23f50d71a3bac4` | `86208c0a6dfc081402cd31940f5eb2279aa7b9fe04b245e779706f3dc1452a56` | `[4595307, 4595347]` |


| Product | Middleware writer SHA-256 | Export writer range | EQ storage function range |
| --- | --- | --- | --- |
| 1331 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[1692281, 1693520]` | `[1278113, 1278812]` |
| 1353 | `7532b4cf302191ad47913c9ccd8d3320ccb74e51d8f672a92cce7c0df416afc3` | `[1692281, 1693520]` | `[1278113, 1278812]` |
| 1364 | `09eab8915e11c7b761f926c24818f5587671a36ac2b12293f410e3a308e5e731` | `[1692287, 1693526]` | `[1278119, 1278818]` |


Razinux admits the exact saved playback banks through the existing Audio profile editor, with the original model-specific names, editable ranges and preset identifiers. The Rust workspace keeps the other potential saved audio settings unavailable until their own renderer and writer behavior is recovered. The original profile factory also exposes audio-related data for other Kraken products, but their different UI and profile contracts require independent mapping. No physical endpoint operations were performed in the original runtime. Linux device routing, firmware and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `bf11a2e8c35e7390d8692208f5e910c88cd086a06dba4f8e5884381c0e78145b` |
| `ui-eq-bounds.json` | `69ba9cd511b9b9cac82b25e9b2e5a2af78202accff28145b15a619d528fbab18` |
| `stock-audio-exports.json` | `e6bc80f7f85267cc3494c90845a52d1ac5237fcb7a1b4aaa97742e8c052e5c0f` |
| `custom-audio-exports.json` | `a2a8d67555a97c29737320ae4238232a242ab3fb2cfd26ff1d4f3fe7bd07b805` |
| `eq-editor-runtime.json` | `840c4b8c48761dae9fa05ea99fba71d1374ff2a56bbf8388ebcda65cbcc9ee7d` |
| `edited-audio-exports.json` | `e952d5a2f96c660cf00fdba83034395a61057b947e703186ee87e7c6d9dce94f` |
| `rea-playback-eq.json` | `0f9c216de7c3644041ac962cee09ceca574896f010251291acc99fd4c50352b1` |

The isolated native desktop imported the original Custom profiles, selected Movie, flattened and restored it, edited the Esports CS:GO band to +12 dB, saved both banks and confirmed persistence after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1331 | `cbf233f6ddfa67a4cb2a1f804e9b29437058bb2bc4e5f39b3a9f0ffcaafba51f` |
| 1353 | `073b6e3bc288061d4d94f787c4ff4e38f92889ab799b277099a9b31cd8a77f62` |
| 1364 | `433ec3f3014a0d2e0e06920dcb56f2ff5ee340f8c62c4ed60e9784e11f8ff3ab` |
