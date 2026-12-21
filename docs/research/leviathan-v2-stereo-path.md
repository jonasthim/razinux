# Leviathan V2 stereo path

The [centre focus investigation](leviathan-v2-center-focus.md) records the current 1330 and 1443 native driver hashes and the generated product configurations. The [dialogue filter investigation](leviathan-v2-dialogue-filter.md) verifies the independent Rust variable dialogue filter.

## Recovered processing path

REA decompilation of 1330 `SpeakerProcessor::process` at `0x1803f0870` (`ev_acd1ec65d027e3e6d1b54d4413725036b86493b3c4268b2ed3ef07057940135a`) and `THXSignalFlow::process` at `0x1803cfe50` (`ev_299284fcd1c595f80b8305394b30ef092dd6d493c7e2a69ba67729508b75bc68`) establishes the stage order. The matching PDB labels the processor members `m_DCRemoval`, `m_GainSPK_01`, `m_SpkPrePro`, `m_Equalizer`, `m_BassBoostEnabled`, `m_DialogEnhanceEnabled`, `m_VariableDialogEnhance`, `m_SpatialEnabled`, `m_YdB`, `m_SpkCorrection` and `m_pLastResortDRC`. Stereo dialogue processing executes when its enabled member is true and the input channel count is two, before the stereo or spatial output stage.

The original generated product configurations agree on the following facts for the flat-EQ stereo Custom preset. The 48 kHz DC-removal section has numerator `[0.999074827623903, -1.998149655247807, 0.999074827623903]` and normalized denominator `[1.0, -1.998148799303698, 0.998150511191915]`. Input gain (`GainSPK01`) is 0 dB. The stereo output gain (`YdB`) is −0.5 dB. The generated `SpkPrePro` section is identity, the EQ is flat, spatial audio and other enhancements are disabled. The Rust implementation processes each channel independently and preserves the native floating-point stage boundaries. A 512-frame delay reproduced the measured 10.6666 ms latency at 48 kHz.

## Verification

Both exact native render drivers ran in the isolated Windows reference VM with the product-specific generated configuration and stereo Custom preset. The stimulus comprised 3,072 stereo float frames per case, including separated impulses, centred and opposite-phase multitones, a left-only stimulus, asymmetric multitones and trailing silence. The case values were disabled, enabled at native level 0, enabled at 50 and enabled at 100. The native processing path read the synthetic endpoint State, returned finite output buffers of the requested lengths, and the VM restored its original state and audio configuration after both trials. The 1330 and 1443 output arrays matched bit for bit in every case.

| Native level | Complete output SHA-256 |
| --- | --- |
| Disabled | `c091cdc215311655bfe608a965a78770d10179552144c23b3595f7b9ceba08f7` |
| Enabled, 0 | `bbc4edb7e4fc37e1e0282f131b9ea3aaa506f91f6ad6f7b0a693755c1ccee555` |
| Enabled, 50 | `ffbbac25626dba50848e82f7c751421912f9eff6a77f9c8ac8184bc71ca6ef63` |
| Enabled, 100 | `cafb41826d39ebe9648ac7441095793ee6a2369788b691eb29316cb485e272ba` |

Retained Windows receipts are `a2ea48887fac4f990e8840aa82403cb8fe0a17247e9a27b80bbf4f2ecfc4fe23` (1330) and `65f30853cb119cea88dfaaa59031738b9fc15509886f0ea62e5662892f53f4ef` (1443). The probe-generated input fixture has SHA-256 `c9756142c2877b762a1becd6befa9a7d550a657f86eb0b4847303d594c018070`. Rust tests on Linux reproduce all 24,576 output samples across the four distinct capture arrays exactly, including silent startup, the two independent channel histories and the measured delayed frames. The test also verifies resetting the channel histories and delay.

The Rust processor exposes the measured fixed 48 kHz two-channel route and native integer dialogue level. The remaining rendering modes, non-flat EQ, additional enhancements, transition behavior, full native UI level mapping, PipeWire routing and physical speaker application need independent validation.

## PipeWire execution

The second descriptor in the packaged Rust LADSPA library exposes `razinux_leviathan_stereo` at 48 kHz. Each instance prepares a fixed centre-focus selection from `RAZINUX_LEVIATHAN_DIALOGUE_LEVEL` (`off` or an integer between 0 and 100). Both stereo channels share an independent processor instance with two channel histories. The audio callback allocates no memory and performs no configuration I/O. The original BlackShark descriptor retains its index and label.

An isolated PipeWire 1.6.12 graph instantiated the compiled Rust LADSPA module through `libpipewire-module-filter-chain` with a 256-frame quantum. The source and recording streams were explicitly linked to the stereo filter. The graph contained four active links and zero physical devices. All four settings reproduced the reference output digests above over the full 3,072-frame alignment window, including the 512-frame native processing delay. The maximum absolute difference in either channel was exactly zero for every case.

The local PipeWire verification receipt SHA-256 is `ad2aa50bc1254d116d3ab90118e60a47739faf4e41e2462d193d4c64cc937a30`. The verification library SHA-256 is `c5c49ad6450d037a3b6fc843fcefcc2201c84e30c7b92285d327e8ab5160f1f1`. Physical USB sink admission and user-session control integration remain pending.

## Selected-sink playback route

The foreground `razinux leviathan-stereo` command accepts a graph cookie, sink serial, native dialogue setting and explicit consent. The optional absolute USB device path checks that the current stereo endpoint belongs to a valid Razer Leviathan V2 USB parent (product 0532 or 05A3). The route is reserved for the selected sink, uses the verified Rust LADSPA processor, and restores normal routing when it stops. It shares the existing pinned PipeWire socket and smart-filter lifecycle with the BlackShark playback route.

An isolated Linux PipeWire 1.6.12 and WirePlumber 0.5.21 graph exposed two dummy stereo sinks and two playback clients. A valid command inserted the filter between the selected client and selected sink, while the other client and default sink remained unchanged. The monitor of the selected sink recorded all 3,072 reference frames at native level 100 with exact output SHA-256 `cafb41826d39ebe9648ac7441095793ee6a2369788b691eb29316cb485e272ba` and zero absolute sample error. Absent explicit consent, stale cookie, missing selected USB parent and duplicate starts were rejected. Stopping and restarting the filter restored and re-applied the route. Removing the selected sink removed the filter while preserving the other sink. WirePlumber then handled the client whose target had disappeared according to its default policy.

The selected-sink route verification receipt SHA-256 is `0a472f9d495a07e4473a8eef05237304038ad462909d819e7c29d58a55ac684d`. The isolated graph had no physical audio devices. The positive USB-device admission path and physical speaker application still require a physical Leviathan V2 trial. Resident and desktop control integration remain pending.

The existing resident BlackShark equaliser route was also exercised against the shared route preparation. Its separate isolated WirePlumber test verified startup, selected-sink sample accuracy, explicit stop, resident shutdown, resident death and target removal. The regression receipt SHA-256 is `b417d41cc5bb84f81d84c1f034d3349454aa674d592af351ba3b52ab272a50af`.

## Resident playback route

The resident service now admits the same verified stereo processor through `razinux leviathan-stereo resident start`, `status` and `stop JOB`. Start requires the selected sink serial, current graph cookie, explicit consent and the native dialogue level (`off` or 0–100). When a USB parent is supplied, the resident and the worker independently require the exact current product and USB generation. The BlackShark and Leviathan processors share one resident route slot and cancellation lifecycle. The returned status identifies the active processor. Protocol version 184 carries the new typed request and status.

The isolated PipeWire and WirePlumber graph again reproduced all 3,072 native stereo frames at level 100, with zero absolute sample error in both channels and the same output digest as the two pinned Windows drivers. The trial rejected a stale cookie, absent consent, missing USB generation, a duplicate start and an incorrect job ID. Explicit stop, resident shutdown and resident death restored the bypass route. Removing the target retired the filter and preserved the other sink. These observations used a dummy graph with no physical audio devices. The resident receipt SHA-256 is `d5f8ccfa39f8e4803a830cb8fcf65b4cb4dbaa5eb3b6b9abe8343f5f2098cbc6`.

The existing BlackShark resident route passed a separate regression trial, including sample capture, start, stop, shutdown, death and target removal. Its receipt SHA-256 is `99565c5087432255e25deec58e0dfc2adae8afdcb42b603c1895fe549543f57a`. Physical USB speaker admission and application, non-flat EQ, other enhancements, spatial audio and desktop route control remain pending.

## Non-flat playback equaliser

Both generated product configurations provide a `SpeakerPath.FastEqualizer` table with 31 third-octave bands, a 31 × 61 weight matrix and default plus seven band-specific quadratic Q coefficient sets. The band edges, matrix and Q tables match across both configurations. The complete configuration hashes are `fdd7279b9cbf82855f6a8ba8e148a7f4c0082151731aa66fa23f5093220812eb` (product 1330, 161,980 bytes) and `143e0043e93d27c8ee94206cadbd5bb8f1eb393583a740a61e8ef57f06d2e536` (product 1443, 161,879 bytes). Both were generated by the exact pinned product configuration utilities described in the [centre-focus investigation](leviathan-v2-center-focus.md).

REA/Ghidra 12.1.4 independently inspected the current 1330 render DLL SHA-256 `a62c814c260a94bc192c131f0d018ab75836a1dc01f4620c68eef03cae4eefda` (driver 3.2.7.0) and 1443 DLL SHA-256 `cf68efbd4d5ceb735585bbacc9d1f635d7d2e9f312fc387502ea0cc8d40e6470` (driver 3.3.1.0). Their matching PDB names identify the same steady-state section construction and Q selection algorithm as the independently verified BlackShark implementation.

| Method | 1330 REA address and evidence | 1443 REA address and evidence |
| --- | --- | --- |
| `FastEqualizer::getFilterForEQTargets` | `0x1803bf2a0`, `ev_1c284a07591ab8599594b42c4c947a84e6a906bb02e51d79022e1190b95852e7` | `0x1803c6fa0`, `ev_d19396d5bb44fac6b76e44f80b2500b009428096bdb1cab5a0ab755192fba2d9` |
| `FastEqualizer::getSectionQ` | `0x1803c0cd0`, `ev_d9dbc926be5a721900b74b469fcdc63569b27947fc524b6eb768030166c850db` | `0x1803c8b10`, `ev_6664575daba7b707ab65bc87ad19f1768e36cf68238eb7ff35f3257db929a16c` |

The filter maps the 31 native dB targets and their adjacent means through the configured matrix. It evaluates a quadratic Q in the section-gain magnitude and constructs the gain-sign-dependent second-order coefficients. The full stereo signal path applies the equaliser after DC removal and before variable dialogue enhancement. The Rust implementation shares the independently recovered steady-state cascaded section builder and prepares separate channel histories from the admitted `SpeakerPath` table. Locally supplied configuration hashes are checked before parsing. The proprietary tables and drivers are not bundled.

Four fresh native mode probes for each driver used the same deterministic 3,072-frame stereo input, with spatial audio and other enhancements disabled. The staged endpoint State used 31 native EQ values. The cases used +6 and −6 dB at 1 kHz, a mixed eight-band curve, and that mixed curve with dialogue level 100. The two driver versions produced identical output bits for all four cases, and reported the same 512-frame latency.

| Native case | Output SHA-256 | Maximum absolute error in Rust |
| --- | --- | ---: |
| +6 dB at 1 kHz | `abdcacee95868042008918354efe76047322df09be14bef2bcaba8b26fd7af21` | `0` |
| −6 dB at 1 kHz | `210d3464c48354172c3a1f19c99ed7b71e5069ea1f480075dfc4d81955640abc` | `1.46e-11` |
| Mixed | `f01a0ed8c96517a007ac380adcffdf7c796eea6cc65175df2da93d322ffa543f` | `5.83e-11` |
| Mixed with dialogue 100 | `1a279ff47cc47d7fc98bd8338b72c7c44402c568023741ade9b0e3cf9635d2e9` | `7.28e-11` |

The measured peak sample differences are below the declared `1e-8` full-scale absolute comparison bound for this stimulus and fixed 48 kHz route. The independent Rust trial used both pinned configurations and all 49,152 observed samples across both drivers. It checked the native capture digests, exact reset repeatability, flat-config equivalence and rejection of invalid gains. Windows receipts are `d994da79d9470729643a8b4c9b531d1feb94cd69794b2a5bd6d6d75ca4da92ef` (1330) and `6729617164521b1ee1085246dc3de0b6dcf6ad755af1074c84d7748bd153ad6a` (1443). The capture verification receipt is `9b82de45a47a11876f08e43c79a7f7ee033b107e13ab4aba028122cac420d02c`, and the Rust comparison log SHA-256 is `13e4e5cd418c8e2fd988128b3c4f78742ed426a8c230aea6ee50cd6a77da8854`.

The native 31-band curve is a measured component boundary. Mapping the saved frontend EQ bands and presets to native targets, non-flat live PipeWire control, live parameter transitions, spatial rendering and physical speaker application remain pending. A reference comparison can be repeated with `RAZINUX_LEVIATHAN_REFERENCE_DIR` pointing to the locally generated product configurations and captured output arrays, running `cargo test -p razinux-audio --test leviathan_stereo -- --ignored --nocapture`. The ordinary test suite also checks the existing flat route and shared section builder.

## Non-flat EQ in PipeWire

The third Rust LADSPA descriptor, `razinux_leviathan_stereo_eq`, prepares the verified speaker EQ before playback. It requires `RAZINUX_LEVIATHAN_REFERENCE_FILE` (an exact locally generated configuration), `RAZINUX_LEVIATHAN_GAINS_FILE` (31 finite dB targets within ±12 dB) and `RAZINUX_LEVIATHAN_DIALOGUE_LEVEL` (`off` or 0–100). The existing flat stereo descriptor does not consume EQ environment files. The BlackShark descriptor retains its label and index. No configuration is loaded on the real-time audio callback.

An isolated PipeWire 1.6.12 graph instantiated this new descriptor through `libpipewire-module-filter-chain`. Each of the eight product/curve cases ran at 48 kHz with the 256-frame quantum and four active links. The graph contained zero physical devices. The recorded 3,072-frame alignment window for each case matched the corresponding native reference capture with maximum absolute error `7.28e-11` in either channel, below `1e-8`. The single-band positive case matched the native output bit for bit.

The local capture verification receipt SHA-256 is `0b8b2536de03c63eb4903cbb2136074596d26c2c58771574bc7a673950e92214`, with library SHA-256 `d6ce996245a8a6803cfae3937c6732d7987b92935a0475c1b0231b4329397bc9`. The independent descriptor admission assay (SHA-256 `b3de93f44409e45258e8bd6a915f903e63e56bc054974f87d8db1aaa5106c4f8`) confirmed both pinned configurations, rejected missing or unverified configuration, invalid gain data and unsupported 44.1 kHz, and confirmed the flat descriptor ignores the non-flat configuration environment. The package verifier now checks all three labels and stereo port counts. Integration with the selected-sink route and physical speaker verification remain pending.

## Non-flat selected-sink and resident route

The foreground and resident `razinux leviathan-stereo` commands accept optional `--reference PATH --gains PATH` together, admitting a pinned locally generated speaker configuration and 31 finite native dB targets. The other route inputs remain explicit: graph cookie, sink serial, native dialogue level, optional USB parent and consent. The resident protocol 185 carries the validated EQ settings and reports `leviathan_stereo_equalizer` for the non-flat job. Flat and non-flat variants use the common per-sink reservation and cancellation lifecycle. The worker validates the configuration before opening the graph and passes sealed copies of the admitted configuration and gains to the plug-in.

The 0.1.136 foreground and resident tests used isolated PipeWire 1.6.12 and WirePlumber 0.5.21 graphs, with two dummy sinks and two playback clients. The foreground used the 1330 generated configuration and the resident used the 1443 configuration. Each reproduced the 3,072-frame native mixed-EQ and dialogue-level-100 capture within `7.28e-11` in either channel. The second sink retained its routing. The worker rejected unverified configurations, malformed gain data, stale graph cookie, missing selected USB parent and duplicate starts. The resident also rejected an incorrect job ID. Replacing the original configuration and gain files after route activation left the running filter's output unchanged, demonstrating that the admitted snapshots remain valid for the active job.

Explicit stop restored bypass in both cases. Resident shutdown and forced resident termination also restored bypass. Removing the target retired the filter and preserved the other sink. Foreground receipt SHA-256 `07ffea350df5232bfcc6ddf8fefa500036ce5bf3305580695baecc302d9e9297` and resident receipt SHA-256 `ead90130233a072573e99ceda740f96d0cf55f22fbb650fb7b0fae9def6607c9` preserve the capture and lifecycle checks. Device-specific positive USB sink admission and physical speaker application remain pending. The 31 native dB targets are a measured DSP interface. Saved ten-band profile conversion, additional enhancements, spatial audio and desktop route control require further verification.

The same 0.1.136 executable passed the existing flat Leviathan and BlackShark resident lifecycle regressions, with their separate selected-sink sample captures and teardown checks. The receipts are `d007b6694c999a5fdefe605be0e54ddbd9299a832bc85fc8583d341d79803e19` (flat Leviathan) and `9144999f7270f125a1f4e139a20da6d70ff2083215edcf0a9f11c63a10da7ee6` (BlackShark).
