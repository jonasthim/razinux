# Leviathan V2 saved centre focus

The pinned [Leviathan V2 reference artifacts](leviathan-v2-saved-playback-eq.md) expose a centre focus switch on the original Sound page. Its callback dispatches the stored `voiceClarity` field with `isEnabled` and `value:100`. The current stock profile omits the field. The initial renderer state is disabled with value 10. The switch toggles both directions using value 100. The original task dispatch routes the event through `speakerVoiceClarity` and the generic writer `Dr`, which persists the field in the active profile.

REA evidence `ev_23d04b4014ece7f709f83d00de29df540903b7f5fa25af037884b58c43bcaa34` binds the original renderer callback, initial state, reducer, active page, task dispatch and storage writer. The product-specific renderer and middleware artifact versions and SHA-256 digests are retained in the playback investigation.

| Product | Component / default state / reducer ranges | Task dispatch / writer ranges |
| --- | --- | --- |
| 1330 | `[5567878, 5568389]` / `[5166793, 5166891]` / `[5166901, 5167598]` | `[1585720, 1585956]` / `[1476350, 1478341]` |
| 1443 | `[5747941, 5748285]` / `[5346494, 5346592]` / `[5346602, 5347299]` | `[1579142, 1579374]` / `[1470307, 1472296]` |

The active page invocation, original switch, reducer and storage writer ran twice per product for both an initially absent field and a seeded imported enabled level of 30. The sequences enabled, disabled and enabled the absent setting, and disabled, enabled and disabled the seeded one. All events carried value 100. The writer preserved saved spatial audio and EQ. Original profile exports verify the before and after documents.

| Receipt | SHA-256 |
| --- | --- |
| `leviathan-center-focus-runtime.json` | `6c893f64b215d054556904b0af193e111d103a1b8d56e873a4e51dcb08bff78d` |
| `center-focus-absent-before-exports.json` | `600ac9c0502a490d048b2613f24e494782d012873af067551749e86c81c12332` |
| `center-focus-absent-0-exports.json` | `ffbbd383a617fefc5125d57f1b28b05a8361d752426003487bec3dc3a3b9a9ef` |
| `center-focus-absent-1-exports.json` | `e0d1f4079baa3b9598a1fd11aad5c9b9250e20ca59579882a5c6e305750233bb` |
| `center-focus-enabled-before-exports.json` | `28c8fe1f7634ff1b10183f4e935550b63334e7d4509fa1505c102acda6e0440b` |
| `center-focus-enabled-0-exports.json` | `e0d1f4079baa3b9598a1fd11aad5c9b9250e20ca59579882a5c6e305750233bb` |
| `center-focus-enabled-1-exports.json` | `ffbbd383a617fefc5125d57f1b28b05a8361d752426003487bec3dc3a3b9a9ef` |

The Rust saved profile stores the optional value without materialising it on import, and the spatial editor uses the measured default disabled state. Physical audio routing and effect equivalence remain unverified.

Native desktop acceptance exercised the initially absent setting on product 1330 and the imported enabled level of 30 on product 1443. The operator path included opening the Spatial page, editing, discarding, reapplying, saving and restarting the isolated service. Both persisted the complete expected centre focus, equaliser and spatial settings.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1330 | `bf298cdc680580e4580c99182fb04c8be7fc15a07a65d8bff158996eb03ed496` |
| 1443 | `af37b230cee36697cf01d22cc29c133a1cfb0f2a5c23926ac7909c6072049990` |

## Native processing investigation

The product manifests pin the Leviathan V2 1330 driver bundle at version 3.2.7.0 (SHA-256 `3a40398c6e6960d8af5ace4f44d356e3fd7b5350367a991dd52a3354b727e63d`) and 1443 at version 3.3.1.0 (SHA-256 `89c8990c8ffd10b0202f25be472284b6041a0572195266b37e10d7117181398e`). The decompilation uses REA with the Ghidra 12.1.4 provider and the matching driver PDBs.

| Product | Native render APO SHA-256 | Configuration utility SHA-256 | Generated endpoint configuration SHA-256 |
| --- | --- | --- | --- |
| 1330 | `a62c814c260a94bc192c131f0d018ab75836a1dc01f4620c68eef03cae4eefda` | `22e51530086b00521ade5474df0297808a07e798cb137d0c7d0e8ef4cf7616d4` | `fdd7279b9cbf82855f6a8ba8e148a7f4c0082151731aa66fa23f5093220812eb` |
| 1443 | `cf68efbd4d5ceb735585bbacc9d1f635d7d2e9f312fc387502ea0cc8d40e6470` | `ae70a5080a508b0784773b06018680abf30a065235c70ca040887de9cfdc62aa` | `143e0043e93d27c8ee94206cadbd5bb8f1eb393583a740a61e8ef57f06d2e536` |

The original configuration utility ran in the isolated Windows reference VM with the product-specific USB identifier and a private output directory. Both runs generated eleven files, including the endpoint configuration and the spatial and stereo preset banks. The spatial Custom presets specify `Speakers`, mode `Loudspeakers8`, and a flat 31-band EQ. The initial experiment with the generic fallback configuration yielded identical outputs for every focus setting. The subsequent experiment used the generated configurations and the original Custom preset values. Each run submitted 1,536 stereo float frames at 48 kHz, with centred, opposite-phase and left-only multitone inputs. The driver read and wrote the in-memory state, and all returned buffers and guard words were valid. Neither test had a physical Razer audio endpoint attached.

Both driver versions produced bit-identical samples for each corresponding test condition. The measured output hashes below cover the entire interleaved little-endian float array. Values 0, 0.5 and 1 are deliberately selected native State values. The native level mapping to the saved UI value 100 is a separate investigation.

| State | Output SHA-256 | Maximum sample difference from disabled |
| --- | --- | ---: |
| Disabled | `57b7ee206d2905e8ab57f153a6cc92573f9c21450f025dda465b9da793a481cb` | 0 |
| Enabled, value 0 | `470d1e2d67f472ab724008512e320eb786fd34377978897419eedea69b83de46` | 0.00945745036 |
| Enabled, value 0.5 | `823fda3b0882a4f80e9d54db322c0f52fd758b345fbf3b492105c0af87eac7ac` | 0.00969693810 |
| Enabled, value 1 | `c081d85f1b6388bc8733e55c05ea9f9b967ffdfa8885ca2134a6571ff695a543` | 0.00993646309 |

The native render pipeline reported latency of 106,666 in 100 ns units (approximately 10.67 ms). Retained Windows capture receipt SHA-256 values are `5429267283b5e06528181133c1a198b3ed3a6f6d7afec6bb5e5199b409d4e658` for 1330 and `5b6ea46b7c399ef8750ced99ee147a1c61b275ee1216f759b640445cd19776b8` for 1443. The VM returned to its original powered-off and audio-disabled configuration.

The 1330 native State parser maps protobuf fields 14 and 18 to the level and enabled members (REA `ev_2fb687ec2d4da133ebff392a89ecdcecd2df318af62c073ce2ebb419629e23d0`). `CVSOutAPOMFXBase::SetProperties` (`ev_e008d3be65bc3f7946bc068ec39c09faad8a10b8548ce4d0b0e63722e1e76cf7`) stores the parsed values and `UpdateFromProperties` (`ev_28f6d8938c9af3c62299048e4b3736d6748767255ab41dd845d2543e5241c1b5`) forwards them to `THXSignalFlow` setters. The `VariableDialogEnhance` processing function performs per-channel cascading biquad processing with double-precision intermediates and a separately stored scale (REA `ev_f5602485a4a286760874979d8f9f060f863ae40045ef984025e3e4d6f4b1421c`). The constructor computes an output-gain adjustment of 0 dB for its fourth parameter at or below 80, and `(parameter - 80) * 0.0675` dB above that threshold (`ev_ed686999b7dfa8459f019e54d366a707630877b6f3e30d90ffbc12db7b5c6a3c`). The isolated filter component was subsequently recovered and verified against both native binaries. See the [dialogue filter investigation](leviathan-v2-dialogue-filter.md). Full signal-flow routing, native level mapping to the saved UI and physical speaker behaviour remain pending.
