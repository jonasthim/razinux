# Saved playback enhancements for BlackShark V2 Pro 2020 and 2023

The two current BlackShark V2 Pro renderers expose separate bass boost, sound normalisation and voice clarity switches and sliders. Twice per model, executing the original renderer callbacks verified ranges 10–100 in integer steps, switching and retained levels. Each original middleware event definition and storage path ran twice and exported the edited profile using the original exporter and hash implementation. The recorded sequence enabled all three enhancements together at 10, 66 and 100 respectively while retaining the other stored profile data.

REA 6.7.0 recorded original renderer and middleware projections in `ev_d67b1d734427d4c01df5b2844bd75325f6e5e1820973415943dad9c24b3b7794`.

| Product | Renderer SHA-256 | Constructor and render ranges |
| --- | --- | --- |
| 1320 | `5df62ba7e071d6cf387515f4abb1c8e2999b9cfc60b643c3cad2e10abf24dade` | bassBoost `[5344062, 5344427]` / `[5344601, 5345086]`, soundNormalization `[5346984, 5347430]` / `[5347658, 5348400]`, voiceClarity `[5348748, 5349140]` / `[5349332, 5349891]` |
| 1365 | `278ee54484539309374000341d2edc2c9ee3ec4a00adc33925fcb7a174d8de56` | bassBoost `[5177077, 5177442]` / `[5177616, 5178101]`, voiceClarity `[5178334, 5178726]` / `[5178918, 5179477]`, soundNormalization `[5181353, 5181799]` / `[5182027, 5182769]` |

| Product | Middleware SHA-256 | Generic storage and event definitions |
| --- | --- | --- |
| 1320 | `a247cf59d64116fc7d068b4b514b0c27982cd144c3a7929dd9b65f0898d69848` | Storage `[1032439, 1032668]`, bassBoost `[675826, 676222]`, voiceClarity `[676225, 676634]`, soundNormalization `[676637, 677070]` |
| 1365 | `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` | Storage `[1321382, 1321611]`, bassBoost `[1229767, 1230163]`, voiceClarity `[1230166, 1230575]`, soundNormalization `[1230578, 1231011]` |

The saved editor reuses the measured independent playback controls. Both profile models retain the equaliser ranges from the [previous investigation](blackshark-v2-pro-saved-playback-eq.md). The reference execution replaced the hardware boundary and made no physical USB operations. Live DSP equivalence, microphone controls and endpoint application remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `playback-renderer-runtime.json` | `f94393de8e6b31149c6124d24b79a5e016c81555a8e5356010288098db7d58ca` |
| `playback-audio-exports.json` | `d59ad8328b03dc693405c3f11ed0744a36415c0685aa63724757a857b9c16928` |
| `rea-blackshark-playback-enhancements.json` | `d3af0271b21af10211bd480cf59c98a91ad30875637d37713427036402601f01` |

| Isolated Razinux desktop acceptance | SHA-256 |
| --- | --- |
| Product 1320, edit/discard/persist | `982a80add27631f23f3411b80a7e2c08af067a61c9f4fbde3f8c3d74f70bd673` |
| Product 1365, edit/discard/persist | `8b8bdc67122c594ba2889b7207cebe78a4c6777a2de244de5626673a6505df3a` |
