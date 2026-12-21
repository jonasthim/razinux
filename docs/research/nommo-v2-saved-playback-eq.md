# Saved playback equaliser for the Nommo V2 family

The separately pinned Nommo V2 Pro (1370), Nommo V2 (1372) and Nommo V2 X (1374) middleware manifests all match the product catalogue version 0.0.1, build 2611120909. The recovered configurations declare the SPEAKER subcategory, which the saved audio side pane identifies with its existing generic device stage. All three expose five standard playback presets (Default, Game, Movie, Music and Custom) with ten bands from 31 to 16,000 Hz. Nommo V2 and V2 X additionally retain an esports bank in their new-profile exports. The product entry renderer's compact equaliser invocation hides the mode toggle.

The original renderer invocation and drag callbacks ran twice in independent offline Chromium contexts. The actual compact caller for V2 Pro and V2 sets `allowPresetCustomization` to false and configures a −12 to +12 dB range. V2 X implements the same range directly in its drag handler. Editing a named standard preset or flattening the curve selects Custom and leaves the named preset's curve intact. V2 X selects named non-Custom presets using their default curve. The original middleware startup registers THX v3 and routes saved EQ through the shared legacy profile writer, which updates the selected preset and `currentFrequencyData`. The original exporter verifies the resulting profile hashes.

The Rust editor reuses the saved audio profile workflow, preserves the hidden esports bank and disables editing when an imported profile is already in hidden Esports mode. Physical routing, firmware application and DSP equivalence remain pending. Spatial audio and subwoofer settings are covered by subsequent investigations. Output routing, power saving and lighting still require further evidence and implementation.

REA 6.7.0 recorded the original code projections in `ev_0fb6567739839aec945a724397b0edd934a2c2b6c4709ddb2e0b3b03c31ba61a`.

| Product / artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| 1370 renderer | `ca8651d5af50cd526b718aba368e33b8f0186ae9d4893f0d0c21fb763738cff5` | Compact invocation [5423573, 5423869], drag [5408568, 5409013], mouse release [5412161, 5413191] |
| 1370 main | `777f6c1383ead3fd494d054bb0eff39b18246880102d2a703b4c2d62b462e5a7` | Configuration [145609, 149080], startup registrations |
| 1370 shared middleware | `f8f344606fd44ba21d98cae73c5fd1a85e9b3ece44c08d29197e1b238fcc27ac` | `Tr` [1557814, 1560284], exporter [1693559, 1694798] |
| 1372 renderer | `c462aeed024aafd4dff019073d26d01a19b5bc9c24db203cb1b1d110d1efe67c` | Compact invocation [5475448, 5475594], drag [5459810, 5460224], mouse release [5463312, 5464133] |
| 1372 main | `0894ee08ef61a7a0d857ee2433d4c94171ea56c51a2ea4a92ce9a7f69cc2957c` | Configuration [146726, 152006], startup registrations |
| 1372 shared middleware | `70956aaa87070b3f3ce7a31442ebadbbbf7dc460ab0deffba4eca7b496e2cbe9` | `Sr` [1553737, 1556201], exporter [1688765, 1689998] |
| 1374 renderer | `daf9e7cb03c2e3b09be1549fccd068ef9b3747a70934c381fd94ebfb0d1642fa` | Compact invocation [5180189, 5180318], drag [5167041, 5167257], mouse release [5170006, 5170742] |
| 1374 main | `84429931f791e8325dd74c9d334cb41ed5c362d224016d042a88be4dda604f81` | Configuration [15965, 20904], startup registrations |
| 1374 shared middleware | `df004f6db1967ee1cdbb9c1ea5618289bed9b46c48962a0c22fcf9ce9c50c3b4` | `Sr` [1472739, 1475209], exporter [1608484, 1609723] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `bf3d4f38460322eff75e2d4042355334a1239fc144630b6c903102b9f3800a5b` |
| `stock-audio-exports.json` | `567b5930bdcc88b75620562b90679995d93e8e7b5aef95a7b4ff6fe2a76bd21e` |
| `nommo-eq-runtime.json` | `2f65a77c0fe8874c454408b912638402747d170c927228b1cfbafb7dfcedbb83` |
| `edited-audio-exports.json` | `35084ecc4042fafe86def75960c579631bb649fb42940689e9e41f0fec8b2c39` |
| `rea-nommo-equalizer.json` | `3fe7cd6b09f6e58628221e736a6bb6575fe0e6a766d3067962e03f1dc1bd26c6` |

All three isolated native desktop trials imported the stock profile, selected Movie, flattened into Custom, verified the unchanged Movie curve and hidden bank, and reopened the saved workspace after restarting the resident.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1370 | `5f5f2e79a54a723a78be90a771a534a86b30e36696f7dd4faa647b00b92f73b0` |
| 1372 | `5bcd3aee0e0528d32143eb15f3d38c385ff9d71e48aca034e3c43ab68561f468` |
| 1374 | `b53f5a9da19ee227b9be5a4547a1ba6a8f13e040ab7d7610762f3de1e3a01947` |
