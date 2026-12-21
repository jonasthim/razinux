# Nommo V2 X saved spatial audio and equaliser interaction

The product 1374 renderer (middleware version 0.0.1, build 2611120909) uses the same stereo/spatial page switch and legacy spatial profile writer as its sibling speakers. Its EQ component lifecycle additionally emits an equaliser selection event on enabling spatial output. The original source replays measured this interaction for the stock standard profile and an isolated synthetic imported Esports-mode profile. Both use the standard bank's selected preset when spatial output is enabled. Disabling spatial output may restore Esports in renderer state but does not emit a saved equaliser update.

The original shared spatial and equaliser storage writers were then executed in the measured event order. Enabling spatial sets `thxSpatialAudio.isEnabled`, `audioEqualizer.selectedMode` to Standard, and `currentFrequencyData` to the selected standard preset's curve. Named presets use their default curve on selection, as measured in the prior EQ investigation. Disabling spatial preserves the saved EQ choice and curve. The original exporter produced verified before and after profiles for both scenarios. The synthetic imported Esports profile is a controlled fixture and was not observed on connected hardware.

Razinux implements the combined draft change and validates the final profile against the reachable saved states. A draft can enable and disable spatial output before saving while retaining the standard EQ reapplication. All hidden esports bank data is preserved. Physical endpoint application and DSP equivalence remain pending.

REA 6.7.0 recorded the original switch and writer in `ev_5805e953037aa9455246b656eb56a929feda9bf330f7801897dcbc03cf6e757e` and the EQ lifecycle in `ev_76c3805f59928151d85b59d8584c3e7a391558f121c2aa22fc42a4c54bb0f682`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| 1374 renderer | `daf9e7cb03c2e3b09be1549fccd068ef9b3747a70934c381fd94ebfb0d1642fa` | Page [5064987, 5065875], switch [4985784, 4986774], spatial reducer [4660351, 4660870], EQ lifecycle [5174010, 5176915], mode reducer [4668944, 4668998] |
| 1374 shared middleware | `df004f6db1967ee1cdbb9c1ea5618289bed9b46c48962a0c22fcf9ce9c50c3b4` | Spatial writer `Ir` [1470106, 1471902], EQ writer `Sr` [1472739, 1475209], exporter [1608484, 1609723] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `nommo-spatial-eq-stock-runtime.json` | `43a52bb15feb51c78c96702f0a9fc89e7f279ebc44656ec51739e3048599fe78` |
| `nommo-v2x-spatial-coupled-runtime.json` | `211b3b5a51a1c9b5c2e56ed12103aa25fa97476d9782fafe0534d6cc5adeb835` |
| `coupled-standard-before-exports.json` | `1e20160dcfbb77acc95c2b33f900988abce80ae64a30c0c62c758b6c107b84a0` |
| `coupled-standard-after-exports.json` | `58ca5c153caef8f2b419fcadb761cea31febb921ec4ed4e483c34c272dc28e33` |
| `coupled-esports-before-exports.json` | `5198b17fc8cd6b48afb8b0620d23deb75632cca9ca30f05090ebf94591a20d43` |
| `coupled-esports-after-exports.json` | `58ca5c153caef8f2b419fcadb761cea31febb921ec4ed4e483c34c272dc28e33` |

Native desktop acceptance imported both fixtures, toggled spatial audio, discarded the draft, applied the choice again, saved it and restarted the isolated resident. The final profiles match the recovered coupled state, including Standard mode, current frequency data, and the original hidden esports bank.

| Initial saved mode | Native desktop acceptance SHA-256 |
| --- | --- |
| Standard | `b5e69cb480d3b8a401a592fdd47c4af8f671a6e413353eef631210345c9dd83f` |
| Esports | `b254bbfe1aab992d146d4f84bcf7e8775da8138b96c434331a5ae6a4028cfce3` |
