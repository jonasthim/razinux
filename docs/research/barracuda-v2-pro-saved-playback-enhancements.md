# Saved playback enhancements for Barracuda V2 Pro

The independently pinned current Barracuda V2 Pro product 1427 (middleware build 2611060335) exposes bass boost, sound normalisation and voice clarity in a combined playback enhancement selector. The rendered page calls that component with the default configuration, exposing all three effects with integer levels 10–100. The original component, action authors, THX V4 event declarations, generic middleware profile-storage branch and exporter ran twice in independent offline Chromium contexts. The original sequence enables sound normalisation at 66, changes to bass boost at 10 and then voice clarity at 100. Only voice clarity remains enabled; the other two levels remain stored. The independent switches in Razinux enforce the same model-specific exclusivity.

REA 6.7.0 recorded the original projections in `ev_dc0dd6019c86979f65c05b115309a3da0cc52e46d7c8ab99a3e25a84339f5c81`.

| Artifact | SHA-256 | Function or range |
| --- | --- | --- |
| Lazy renderer 3132.f3d91dde.chunk.js | `fec044ffcbfb71f2afd1fd9101d74687c749931818938bf0d329f79f00307a66` | Combined component `[456285, 459413]`, options `[455984, 456284]`, page call `[464472, 464488]` |
| Middleware main.5f22cc5eaa771f49a1c2.js | `0c7c7b416895f640ee40e54f786fb813385959f8e708fc5594dcc2de2be3e0a3` | Default profile-storage branch `[810868, 811097]` |

| Effect | Renderer action author range | Middleware event range |
| --- | --- | --- |
| `bassBoost` | `[455786, 455832]` | `[752022, 752418]` |
| `soundNormalization` | `[455836, 455882]` | `[752833, 753266]` |
| `voiceClarity` | `[455886, 455946]` | `[752421, 752830]` |

The saved profile fixture preserves the original equaliser bank. The reference replay exercised ten captured renderer actions, storage updates and exports. Physical endpoint routing and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `1427/playback-projection.json` | `e069f6f3d3fd2f12e4a9ea15425b58f82a0c954a46427f6f18e89207eebbc922` |
| `playback-renderer-runtime.json` | `1d1c7d27bdd50550c58255d5bc43429620698ccf37b4f7db00638a4b76309d3f` |
| `playback-audio-exports.json` | `80dd7c97e9a017697ea7996cdb68a90050903db71eef60c66786b86632def55a` |
| `rea-playback-enhancements.json` | `6a19b935de8f13da0f49e8407caf45d56a3fe923685ca81f0bca029b73695236` |

The isolated native desktop imported an edited Default EQ bank, exercised Discard, saved three enhancement levels while enforcing exclusive selection, and verified the profile and entire equaliser bank persisted after restart. The desktop acceptance receipt SHA-256 is `c6d6759931d3e180f62cf49b636d40093d0155282879a0d327458d028f9412eb`.
