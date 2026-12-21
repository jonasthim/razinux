# Barracuda V2 Pro saved spatial audio

The current Barracuda V2 Pro (product 1427, middleware manifest version 1.0.0, build 2611060335) routes its Spatial page through renderer module 13450 and lazy chunk 3132. The page uses the shared stereo/spatial switch. The stock exported profile has `thxSpatialAudio: {isEnabled: false}`. The current page and switch action, renderer reducer and THX V4 middleware writer were executed twice in isolated Chromium contexts. Changing from stereo to spatial, back to stereo and then to spatial dispatched `ON_SET_SPATIAL_ENABLE` with `thxEnabled` values true, false and true. The original middleware writer stored the same values and the original profile exporter emitted the final true value.

REA 6.7.0 recorded the original code projections in `ev_80534386b649865985e914c940fdc05c2680546e1d49aab17be8c31eac4ff86e`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| `3132.f3d91dde.chunk.js` | `fec044ffcbfb71f2afd1fd9101d74687c749931818938bf0d329f79f00307a66` | Spatial page `F_` [694036, 694309], `Po` switch [269158, 270554], `Vo` author [271897, 271956], active tabs [719359, 719782] |
| `main.c0cc5078.js` | `420962e97b800f3ef9afbda29f25ee23fd2f3428cc8cda258ce7f1e7775b9fa7` | Renderer reducer case [51706, 52287] |
| `main.5f22cc5eaa771f49a1c2.js` | `0c7c7b416895f640ee40e54f786fb813385959f8e708fc5594dcc2de2be3e0a3` | THX V4 storage event `T` [749326, 750028], asynchronous runner [748848, 749139] |

Although the shared renderer includes a game/chat balance control and the stock export includes `gameChatBalance`, the active overview page calls its volume component without enabling that control. The current saved profile UI therefore exposes only the spatial audio choice covered by this measurement.

Razinux supports editing the saved spatial audio choice in the imported profile. The existing profile draft and Save to profile path persists it. The physical THX V4 spatial rendering, per-application output and speaker calibration need independent Linux implementation and measured DSP acceptance. The reference replay made zero physical USB operations.

| Evidence artifact | SHA-256 |
| --- | --- |
| `spatial-renderer-runtime.json` | `7397cd9390695b9aa1688917e595421b27de22685a4faacfec6300a402cef8e3` |
| `spatial-audio-exports.json` | `0916fb5b67e12e812c8acf8a399e3e1d10ed6a18ba7f82ffca8cea4163ad2d52` |
| `rea-spatial.json` | `e890e0bcde5085192b88e6cef9a21c92f277f875c9eff5b1d6d68fb5478ee321` |

Native desktop acceptance exercised import, the Spatial tab, Discard, Save to profile and restart in an isolated X11 session with device operations disabled. All equaliser banks and the other profile settings persisted unchanged. Receipt SHA-256 `ff403578fb65c9e4df55a9521cca60a507a131de6cf036eb2416152959423c2d`.
