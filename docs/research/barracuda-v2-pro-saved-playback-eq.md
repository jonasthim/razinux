# Saved playback equaliser for Barracuda V2 Pro

The product 1427 current middleware manifest build 2611060335 has SHA-256 `5f21a1712a0341e2870cd625daf869d76735628d2235e337bc3a9ec1a656247a`. Its factory, original page callbacks, range declaration, THX V4 renderer storage action and actual profile exporter ran twice in independent offline Chromium contexts. The standard bank contains Default, Game, Movie and Music. The Game default curve is −3, −2, 1, 1, 1, 2, 2, 3, 3, 3 dB. The renderer declares −6 to +6 dB with `totalSteps:12`, and the callbacks apply the endpoint values.

The current storage event `ON_SET_AUDIO_EQUALIZER` in module 18955 uses the profile's `audioEqualizer` bank and updates the selected preset curve and runtime cache. The stock and edited original exports both omit `currentFrequencyData`. Razinux preserves the separate field when editing this model. Model selection and gain edits pass through the same validated saved-profile editor as the other Barracuda headsets.

REA 6.7.0 recorded the original factory, renderer, storage and firmware-hook projections in `ev_c11a41963bf336a1c8520046d4a3dc951ecd34c680616116f3443024aa2dda6e`.

| Artifact | SHA-256 | Function or range |
| --- | --- | --- |
| Middleware main | `0c7c7b416895f640ee40e54f786fb813385959f8e708fc5594dcc2de2be3e0a3` | Export `[1154401, 1155722]` and storage `[750709, 751128]` |
| Renderer main | `420962e97b800f3ef9afbda29f25ee23fd2f3428cc8cda258ce7f1e7775b9fa7` | Lazy route `[634513, 634606]` and bounds `[550971, 551009]` |
| `3132.f3d91dde.chunk.js` | `fec044ffcbfb71f2afd1fd9101d74687c749931818938bf0d329f79f00307a66` | Nine original equaliser callbacks |

The static middleware firmware-sync hook in module 71306 maps the preset index and band values and calls the device interfaces. The runtime replay exercised saved profile storage with explicit isolated boundaries. Physical firmware transactions, endpoint routing and DSP equivalence remain pending. The additional saved controls require their own evidence.

| Evidence artifact | SHA-256 |
| --- | --- |
| `updated-ui-route-chunks.json` | `5dd6112503c707ff2e74b1088640bb543aaded27c8aa1447bcdcf3244b545671` |
| `updated-ui-chunks-acquisition.json` | `39a91377c2efad6b1524389161361e62e059a08a2969021ac7851fb60a9f3952` |
| `ui-eq-bounds.json` | `2221fc9f5b72b09d9eeb6ee3569f6aa9fd8be7f67ef2d58dd698559fb784c0d0` |
| `stock-audio-exports.json` | `47282319b2e0b31654344619c2b3122e8d30231c3556fe41696cc7706c327aaa` |
| `default-audio-exports.json` | `f6d3bdfb7f6de9cb5bb33a7a6d3948153c966d53f9728f578a6a8936107edacc` |
| `eq-editor-runtime.json` | `7265ac6766f278ee99ff2c34db0ca45579948c8a887ef4033247f9169df7abaf` |
| `edited-audio-exports.json` | `342e199317dc2c9098614f8092abc4d4c72a347ff8e37b04459e6da0d7b18ba0` |
| `rea-playback-eq.json` | `e4f620a410d88728987fee0012e6fd901eff248cbd22a2888fd1032de7ebbf39` |

The isolated native desktop imported the Default profile, selected Movie, flattened and restored it, and verified the edited standard bank persisted after a restart. The desktop acceptance receipt SHA-256 is `748c5bf16644f9ec97cc790a8b6f78ffaa03b954c627fccae11785f145e7ae3c`.
