# Saved playback equaliser for BlackShark V2 Pro 2020 and 2023

The current Synapse middleware factories for the two BlackShark V2 Pro generations expose the standard and esports ten-band playback banks and preserve model-specific default and current curves. These two product manifests matched the retained catalogue. The original factory, renderer clamp and preset authoring methods, middleware EQ storage and profile exporter were executed twice in isolated offline Chromium. The 2020 renderer configuration and drag callback allow −12 to +12 dB. The 2023 playback component uses its measured default range of −5 to +5 dB, confirmed by its actual drag callback and the audio page invocation without a range override. Both original writers retain selection and current frequency data.

REA 6.7.0 recorded the original renderer and writer projections in `ev_8b3002035c33dfb2a8768f7cedf76bae30a8f513d76a061a899de22366094ed7`.

| Product | Current manifest SHA-256 | Renderer SHA-256 | Bounds and drag source ranges |
| --- | --- | --- | --- |
| 1320 · build 2611120906 | `25b02e2f51c1f772ea0564a800938b494fdb15026823ecb101d3a5a58a5c31a8` | `5df62ba7e071d6cf387515f4abb1c8e2999b9cfc60b643c3cad2e10abf24dade` | `[4360544, 4360584]`, `[5241747, 5242161]` |
| 1365 · build 2611120908 | `f455f12cdfa31df7f0a70af9fad812b1466ecf8337f72b1922ced311f3f2f5e1` | `278ee54484539309374000341d2edc2c9ee3ec4a00adc33925fcb7a174d8de56` | `[5107002, 5107040]`, `[5092392, 5092806]` |

| Product | Middleware writer SHA-256 | Export writer | EQ storage function |
| --- | --- | --- | --- |
| 1320 | `a247cf59d64116fc7d068b4b514b0c27982cd144c3a7929dd9b65f0898d69848` | `[1608646, 1609885]` | `[1968071, 1968770]` |
| 1365 | `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` | `[1693793, 1695040]` | `[1279064, 1279763]` |

Razinux imports and edits the measured playback banks with the model-specific ranges. Saved playback enhancements and microphone controls for these models require their own original UI/storage investigation. No physical endpoint operations were performed in the original runtime or native editor acceptance. Existing isolated DSP equivalence evidence is recorded in the [BlackShark V2 Pro investigation](blackshark-v2-pro-audio.md).

| Evidence artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `f0d03620a6c717032e117a6b92c2742f75fbf00b76de4c490fbd343d26da4e37` |
| `blackshark-eq-bounds.json` | `c50977e1ab21cdd989562853bbf38d5b8911b2ec3f3b00722c63d99ec8d34ca9` |
| `stock-audio-exports.json` | `df7a75e78955af1fda109b5232cc9c88cb1d58789430ba1e25afba1282731e99` |
| `changed-audio-exports.json` | `55bd371f787422a08bccdc5d3aaa7e028580c94187906facdc4f61f0b7717c89` |
| `eq-editor-runtime.json` | `334eab90b78e8cda1bd1c2c70dcb85c1f1135008caa5f25e9e4015acd2e61a39` |
| `edited-audio-exports.json` | `8f1fac1d91c0efe07d9c96e2e593e252b8c23ab698d88c6c597d6eec82925c92` |
| `rea-blackshark-eq.json` | `7f9c9e030dc603e5591d31f778fdecf3e2d9b1404f5ae5b4902bc1b7166268e9` |

The isolated native desktop imported the original Custom profiles, selected Movie, flattened and restored it, edited the Esports CS:GO band to each model’s measured maximum, saved the full banks and verified persistence after restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1320 | `db65a0c672bb746f1835819bfd147f34bf0317a5b778238086e094bef2987952` |
| 1365 | `16ffdb4ac57da8f0d732e4d0d69f22a284fea49ce58353fdf367f21addbe697f` |
