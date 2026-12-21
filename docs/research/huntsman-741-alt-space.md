# Saved Alt+Space for Huntsman V3 Tenkeyless 8KHz

Product 741 has a saved Alt+Space shortcut preference in its current Synapse 4 profile. The original renderer callback, action thunk and reducer were executed twice from the exact retained renderer and produced the same `ON_SET_GAME_MODE` payloads for both toggle directions. The original profile writer was executed twice with these settings, verified against the device cache and hardware-task payloads, and exported with Alt+Space disabled. Re-enabling the shortcut restored the original option. The independent game mode state and custom combinations were retained in the original runtime. The Rust editor exposes the measured Alt+Space field only when it is present in a product 741 profile. Its global enable state remains device-level.

REA 6.7.0 recorded the original code projections in `ev_1c87c245d5a737e9c50543d326db891a0718c68b9e2bc5a737c92e579e66f566`.

| Original artifact | SHA-256 | Function and source range |
| --- | --- | --- |
| Renderer component `4556.3016a389.chunk.js` | `92e627a7c93108bd79086b78d1275d9a642005800c02ee7e90684f94adbd1e7f` | `checkAltSpace` `[159066, 159152]`, action thunk `[17222, 17255]` |
| Current renderer main | `0ab45d4d41f822f7eabf0fe6f5f4ba8a8eff1908eb2beca8d03fdf29324b730d` | `gameMode` reducer `[958509, 960402]` |
| Middleware `6737.1105185963d8a285d1eb.js` | `b36a482b3081027f5913bdf4e6929cb817cb5dcf3d70a4162df4619ba47805e2` | `Xu` `[1374110, 1377973]`, profile writer `[1325950, 1327554]` |

The reference browser and middleware ran in an isolated offline session with the hardware boundary replaced. No USB operations were performed. The saved custom combinations editor, global enable state and live application remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `alt-space-ui-runtime.json` | `529b6e9b98978df5a6c077a72b499e60cecf1aba631d4d838ad991ee3b8448c9` |
| `alt-space-writer-runtime.json` | `f662ff3c213067fcf7042c9cf6207f7c1465fa590e45ed85580d90e29a304ddc` |
| `rea-alt-space.json` | `85c06fef008a2c32edbd603760e2dab821df636e530beca004590d54001a9e8d` |

The isolated native desktop imported the measured profile, saved both directions of the Alt+Space switch and verified every other saved setting after a resident restart. Acceptance SHA-256 `ad78bc87dc8e1b0ca381d0c94f03ff1f4c21053e30f0cf1cf78549bd799158a6`.
