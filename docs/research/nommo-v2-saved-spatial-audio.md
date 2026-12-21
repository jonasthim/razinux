# Saved spatial audio for Nommo V2 Pro and Nommo V2

The pinned product 1370 and 1372 renderers (middleware build 2611120909) use an active playback page with a stereo/spatial switch. The renderer page, switch, action author, reducer and original legacy middleware writer ran twice in independent offline Chromium contexts. The switch dispatched the Boolean through `ON_SET_SPATIAL_ENABLE`, and the writer updated `thxSpatialAudio.isEnabled`. Their new-profile exports initially store false. The repeated reference sequence enabled, disabled and enabled spatial output, resulting in a saved true value and retaining the existing equaliser profile.

The original EQ component lifecycle selects Standard in renderer state when spatial output is enabled, including a replay starting from the hidden esports mode on Nommo V2. The corresponding mode reducer had no middleware dispatch. The saved equaliser fields remain unchanged on these two products. Nommo V2 X has a different lifecycle that emits a separate equaliser update when enabling spatial output. The [Nommo V2 X investigation](nommo-v2-x-coupled-spatial-audio.md) covers that separate interaction.

REA 6.7.0 recorded the original switch, author, reducer and writer in `ev_5805e953037aa9455246b656eb56a929feda9bf330f7801897dcbc03cf6e757e` and the EQ lifecycle in `ev_76c3805f59928151d85b59d8584c3e7a391558f121c2aa22fc42a4c54bb0f682`.

| Product | Renderer SHA-256 | Page / switch / reducer source ranges | EQ lifecycle / mode reducer ranges | Middleware writer SHA-256 and range |
| --- | --- | --- | --- | --- |
| 1370 | `ca8651d5af50cd526b718aba368e33b8f0186ae9d4893f0d0c21fb763738cff5` | [5307546, 5308381], [5224892, 5225882], [4896753, 4897272] | [5416809, 5419435], [4905459, 4905513] | `f8f344606fd44ba21d98cae73c5fd1a85e9b3ece44c08d29197e1b238fcc27ac` [1555181, 1556977] |
| 1372 | `c462aeed024aafd4dff019073d26d01a19b5bc9c24db203cb1b1d110d1efe67c` | [5359975, 5360872], [5232397, 5233387], [4904087, 4904606] | [5468174, 5470902], [4912793, 4912847] | `70956aaa87070b3f3ce7a31442ebadbbbf7dc460ab0deffba4eca7b496e2cbe9` [1551112, 1552902] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `nommo-spatial-runtime.json` | `26c6808d009037b59533d27c5b36c8e2c1cae27642aa15b326cced40d8cb5eaf` |
| `nommo-spatial-eq-runtime.json` | `2b557e64e6577d88d03817b539f590d6d4bef9e93e122ea134119f29747dbeb4` |
| `spatial-audio-exports.json` | `0b90169fe8acff4bc58941f5f8018157741ae957a1d0c4d210e04cd105b66c96` |
| `rea-nommo-spatial.json` | `3d787810965684aadad9c45fb64b6eb864e1945833613c6726c12488255d53af` |
| `rea-nommo-spatial-eq.json` | `e262bf97be87801605fd2a9a00e4dca622453378393d4beebb5601dd714c9e22` |

Razinux implements the recovered saved spatial choice through the existing audio profile editor. Physical endpoint routing and spatial rendering equivalence remain pending.

Native desktop acceptance imported the independently edited EQ profiles, toggled the spatial choice, discarded the draft, toggled and saved again, then restarted the isolated resident and desktop. The saved equaliser and all other profile fields matched their imported values.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1370 | `5cbb5bb843250970826f72d147d5c29e7a7203bc5103b56b59fcd2eb1d16cf8c` |
| 1372 | `2eb99b2a6cebfd540dd14456a5da85eef0db96ea45869e4f071e2c1cfbaf338a` |
