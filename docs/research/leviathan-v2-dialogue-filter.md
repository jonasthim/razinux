# Leviathan V2 variable dialogue-enhancement filter

The [centre focus investigation](leviathan-v2-center-focus.md) pins the two native render modules (3.2.7.0 and 3.3.1.0), matching PDBs, and generated product configurations. The Windows reference lab established that the complete render pipeline produces different audio at enabled native State levels 0, 50 and 100. In the 1330 trial, the absolute sample difference from disabled reached 0.0596791143 at level 100. The pipeline reported 106,666 in 100 ns units. This pipeline includes additional processing beyond the dialogue filter.

## Recovered component

| Function | 1330 reference address | REA evidence |
| --- | --- | --- |
| `VariableDialogEnhance` constructor | `0x1803f95c0` | `ev_ed686999b7dfa8459f019e54d366a707630877b6f3e30d90ffbc12db7b5c6a3c` |
| Filter prototype | `0x1803fa9d0` | `ev_86220ccc85d9de03dd0f054622a02dff979a47beea382446a953e5cf749fdfed` |
| Processing operator | `0x1803fa0c0` | `ev_f5602485a4a286760874979d8f9f060f863ae40045ef984025e3e4d6f4b1421c` |
| Cascading biquad operator | `0x18023f5d0` | `ev_71bf1abd73edf7426eb31d6d556120db256c8f9d33abb741bac1b2ada0d226a7` |
| `compute_biquad` | `0x1803ba8e0` | `ev_e027c2c4d2c6dbb156b1f156c47e101fca8fd34fc8a6dfd0c9c651eef0662c93` |
| Biquad prototype constructor | `0x1803f9340` | `ev_5effe49994e8d63406ccb346e8840b24569b984effb34a690dd7cd37fe46c1b4` |

The 1443 constructor address is `0x180402120` (REA `ev_88292dceb5df133af0cf2b749c778fe29a8b21e8aefb259d3ff0fea9cb5b2934`) and the operator address is `0x180402c20` (REA `ev_d354adfd34833f87961d287c3b8f439ad4114020beb7bcac91240a83b1d4e052`). The native `db2mag` and `tan` symbols were corroborated by the matching PDB. The 1330 filter prototype instruction sites `0x1803fd6ec–0x1803fd702` read the peaking-gain constants at `0x180547a08` and `0x180547a10`, respectively 0.0906 and 0.567 as little-endian doubles. The separate Q formula is 0.89 + 0.0052 times the native level. The high-pass cutoff is 100 plus twice the level in Hz, the presence filter centre is 2500 Hz, and the gain above level 80 is 0.0675 dB per additional level. Both filters use double-precision direct-form II intermediates and one persistent filter history per channel.

## Independent verification

A standalone Rust reference probe ran both exact native DLLs in the isolated Windows reference VM. The probe invoked the matching PDB-identified constructor, processing operator and destructors in private memory, without registering or installing the native drivers. Both products ran at 44.1 and 48 kHz and levels 0, 50, 80, 81, 90 and 100. Each case processed two channels over two successive 1,024-frame blocks. The first block contained separated impulses. The second used independent multitones. All output samples were finite and the input arrays remained unchanged. The two products returned bit-identical samples for every corresponding condition. The VM returned to its original powered-off state and its audio configuration was restored.

The native capture receipt SHA-256 is `ba1e55bbeb827ec28ab4f8e152b33ca92f5a3ee6a30c1e468d23d502d140a4b4`. The small public test fixtures contain the probe-generated input arrays only, in little-endian float format. Their hashes are `bbfdd140c531ca96fc988bc584ab7fca1924ddf6d7b7737e342f17993cd4f2a2` (44.1 kHz) and `a489af4e59c6fe27fda22a9c87edbaaa5a45b75cf6075b5fdc90994a02877093` (48 kHz). The Rust integration test retains the native output digests and verifies the 49,152 output samples in all 12 distinct conditions, including continuous state across the two input blocks. The test on the current Linux host matched each complete output digest exactly.

The Rust component admits the two measured sample rates and integer levels from 0 to 100. Rejecting other rates and levels, treating nonfinite input as silence, and exposing reset are deliberate implementation policies. Complete signal-flow routing, audio session integration, physical hardware application and acoustic equivalence remain pending. No proprietary executable or product configuration is included.
