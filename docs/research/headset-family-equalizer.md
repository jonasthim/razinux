# Headset family saved playback equaliser and native DSP investigation

## Pinned application and saved profile behavior

On 20 December 2026 the official Razer product middleware manifests matched the previously pinned catalogue bytes. The exact startup indexes, main bundles and referenced chunks were retained. All use middleware revision `5ec8539c848cb40e1fa52bf1d43aba39201dc421`. REA 6.7.0 analysed the product factory projections under evidence `ev_f5181066a89ae453d1d57f722404e3119bf7c18ffa70de7b29fc8f58a38f5aa6`.

| Product | Build | Manifest SHA-256 | Main SHA-256 | Factory ID and source range |
| --- | --- | --- | --- | --- |
| BlackShark V2 HyperSpeed (1390) | 2611120910 | `7282b39b3c236f2eea8a3eb12d2e36368297dbb465f64a112771ab94d67ff60a` | `c1e7a7011e964e382549f88487d8733ca2be78b89d0a8d8cc9f9a9c917659827` | 26061 · `[147740,153099)` |
| Kraken V4 (1387) | 2611120910 | `1d4601c7a9784092de65aeb57104a6a879a3ff0ef96abc4e8eb78c7cbfe46a78` | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | 26061 · `[748630,752686)` |
| Kraken V3 Pro (1325) | 2611120907 | `f7d76ff632193a6d8e18efd14cde09fcfde3758f98d9d388ea21a2e5fc2e83de` | `3c5f3a8d970f2ff3b15f3703fd783a02b44d6b59ea7e32889bbfec3c9b648a05` | 26061 · `[145615,151531)` |

The product configuration factories ran twice each in isolated offline Chromium contexts. The saved playback equaliser is a ten-band profile with frequencies 31, 63, 125, 250, 500, 1000, 2000, 4000, 8000 and 16000 Hz. All three profiles retain Game, Movie, Music and Custom in the standard bank with their own model-specific default and current curves. Only 1390 and 1325 supply the additional five esports presets in their measured middleware profile. The original 1325 configuration spells the Fortnite identifier `fornite`. The stock selection is Game for 1390 and 1325 and Music for 1387.

The original storage method `updateAudioEqualizerStorage` ran twice per product using the original generator runner, with the selected profile and persistence at the inert boundary. It selected Standard/Custom and stored `[3,-2,1,-1,0,2,-3,4,-4,5]` in the Custom current curve and independently in `currentFrequencyData`. The actual original profile export function and checksum module 4849 emitted both stock and edited `.synapse4` documents. REA analysed these projections under `ev_fca2a99603256f227db2bc55d55717e9fe05d91c3e12fc2a9ba593b9622ead9b`. No physical USB operation occurred.

| Product | Source SHA-256 | Original export writer range | Original EQ storage range |
| --- | --- | --- | --- |
| 1390 | `2e863f5ff2195f8ba22469cfb31729f8f51c6169e828cede83ad9319af16a2f3` | `[1693804,1695051)` | `[1279080,1279779)` |
| 1387 | `bc3cfa2686e25186804e0d1206a3fdd0ce9fff7c3506cbf172d2a75585da1a3c` | `[1411981,1413214)` | `[1773600,1774295)` |
| 1325 | `fbd19c9724864192921b19fceff5f2ea96e926b339ca34676b0500460b923347` | `[1693756,1695003)` | `[1278871,1279570)` |

The corresponding UI configuration declarations specify −12 to +12 dB in 25 integer positions. REA `ev_a4aca6d106890b59a59657048ef99bf46f553085be072cff7d1f37a3751f5170` analysed the exact declarations. Each was also evaluated twice in isolated Chromium. These are measurements of pinned renderer code, and loading the same assets in the installed reference app still needs confirmation. Razinux uses that range as saved-profile input validation.

| Product | UI main SHA-256 | Factory ID | Band configuration range |
| --- | --- | --- | --- |
| 1390 | `0b1ddef0b07ca1c3338067243d6875f53f6bbe00fa09048d9aa2920ceca17227` | 2292 | `[70937,70977)` |
| 1387 | `7d0d473c99b83fb2562a89fa35010f7fdf5f57858733dbe91d8596409f98bb67` | 52292 | `[4461654,4461694)` |
| 1325 | `92aef475cbf3a7062121fb2843f729aae7c4f7cb273a31aaf2b8d728c8b06006` | 52292 | `[4636383,4636423)` |

Razinux imports the observed playback equaliser banks, both default and current gains, mode, selection and optional independent current frequency data. The profile remains unassigned. The import preview and Profiles card report the selected preset. Additional user-created banks, other audio fields, microphone, spatial effects, haptics, and editing or applying these ten-band values to hardware remain pending. The separate 31-band BlackShark host route is not used to apply the imported ten-band values.

## Native APO comparison

Five matching product APO installers were acquired from their pinned manifest resources and extracted offline through the outer installer, attached cabinet, MSI and nested driver archive. The selected playback and microphone DLLs are recorded below. All five spatial configurations are byte-identical to the previously pinned BlackShark config SHA-256 `dca31bfc186acef508fd1776eafb596dcbed8c33ea80f76f8711ec6fa69730e6`. The three 3.2.3.0 binary pairs have identical PE sections and bytes after signature and PE checksum normalisation to the [2020 BlackShark path](blackshark-v2-pro-audio.md). The two Kraken V4 3.2.5.0 pairs differ from the 2020 images.

| Product/PID and package version | Installer SHA-256 | Playback DLL SHA-256 | Microphone DLL SHA-256 |
| --- | --- | --- | --- |
| THX-052C-KrakenV3Pro-v3.2.3.0 | `eaf2ea64b21f9d5bbe8097952024a8f0be84e7d7b088b40352de95f17b09e103` | `2cec0b6d7627e21f28709fc67b459d715c0c83723c9647beb05c083058f52798` | `68ffb02e3bafbfbd8de245a91fdc31c85703d2ab7494c698ae761eed02f97b89` |
| THX-056B-KrakenV4-v3.2.5.0 | `f55bf3c7855242eab25719cb8e16f3c59d73442833f2a9ca6da0b9699c51df5e` | `3a0bc1bb336946086262a58c1f5cf9eba532dc0b850bf831552179f63b6c56a0` | `73e63832b97223ad619d05ba8f96651699206de3002956a8d134929d19301605` |
| THX-056C-KrakenV4-v3.2.5.0 | `8527e98d7942bf77b8b75069ddac0ed5ae49b43b29dc02f996b6a8f69c1c6127` | `57cefc5684c07026b650dcaa4b259d6ea1be5813dab4572dff709d186441615d` | `7f1368b7d26be0646e6a313f5137052c46bfe1badd1190f6a69f3771614da251` |
| THX-0565-BlackSharkV2HyperSpeed-v3.2.3.0 | `85f93fce29f48697af65d8bb964c4009a9520ed2f593c2300ad435ba3f78e690` | `b7b2e1fc510f762d7b40c99f588f062272ed4eee8f9c9c5d0042387878c4b995` | `60eb1c529e229d1a66a00c613f75b34cde0678bf2eed036091feb1218b572679` |
| THX-056E-BlackSharkV2HyperSpeed-v3.2.3.0 | `d502bcc71029b1ecb508395330c3051a64230ae1aa9773c7fc3671b2f256c4f2` | `33f93c4b00cd7516bf7729697309a28de6d29b57b83c05b5926b2db70c26c087` | `899c33babc5543bef645c798ebc9b86a5d0402edcf6c157d88a09a92562f9102` |

REA with the configured Ghidra 12.1.4 provider decompiled the actual pinned playback stream and mode methods at `0x1805059f0` and `0x180503950`. The Kraken V4 PDB matched the PE CodeView GUID `B3B6DD23-EA0A-432C-A617-18180F8CC36F` and age 1, and its symbol offsets identify the same methods.

| Package PID | Stream REA evidence | Mode REA evidence |
| --- | --- | --- |
| 052C | `ev_37d0ab6cbad8c54fb08ad7835aa728e3d8548147f613349dbdf425ef38195972` | `ev_8a188726713003456f301d1e8cd5a8a403dc18474346e7d7d85cb3cc8e601e95` |
| 056B | `ev_6671356ac706381547d9250d4b9804c31bf5e7a4ea8932ee9291a6e9be7adfb7` | `ev_60091e5294ebcff8fd2087a3bedf34dca28a207135bc67f673d2b7e29f80681c` |
| 056C | `ev_1d9da61091ea7ef794534faf37a43ef1f26c1e2d44df87caeccca6b279c7b476` | `ev_a7511dd151ab8ee6185e09ca76ec3b4c77702a17cde51c1d47ffd93b67d9d953` |
| 0565 | `ev_e80d28122c8d7afc2b49237b2edc4e349d45d6292da984427eb9eb0b66be3f3b` | `ev_579179fc19672dee59fb2682de18040daccf6b56d8254d63bf8b9509aefe4e81` |
| 056E | `ev_c6697f89637ad0b798a8ced5bd0492e60d425334e5059dabfca2c2db392be8d6` | `ev_c2f1e519604f5fea37e783cf1e6e90610631c9b5dbb37b439922ea6977446c91` |

## Measured output and timing

All five packages ran in the owned USB-free Windows lab, 10.0.26300.0, using the existing identical virtual endpoint fixture and fixed stimulus. The host retained its physical mouse throughout. No native driver was installed or registered. The pinned playback mode and stream classes each returned complete flat, mixed and high EQ outputs for 4,096 stereo frames at 48 kHz, in 16 × 256-frame blocks. All samples in all five trials matched the corresponding 2020 reference bytes exactly. The reported APO latency was 106666 units of 100 ns (10.6666 ms).

An independent comparison used the existing recorded Linux PipeWire captured output from the accepted BlackShark 2023 graph, with channel routing verified by its retained graph receipts. For each newly measured Windows mixed-EQ run, the 3,584 aligned samples per channel matched bit for bit with peak absolute error 0.0. Both Windows and Linux aligned sample digests were `a6105f2de1320f21249e15d03ca2c30502a541dcc7011e81a8815274889f59c1`. The previously accepted numerical tolerance was one float unit at magnitude 1 (`1.1920928955078125e-7`). The Windows driver-reported latency and reference frame alignment are measured, and physical end-to-end latency still requires hardware measurements.

| Measured package PID | Native Windows receipt SHA-256 | Windows comparison SHA-256 | Retained Linux comparison SHA-256 |
| --- | --- | --- | --- |
| 056E | `7d30b4b662c6c6c807228feece54863d5d04568480dd428caf76111babd448cf` | `65a968b6c355b719502899e015c89208b2fdc60332b4c175743d053e0231e21a` | `6d052db8a6120caf58f714f323d5f1df05379efe42a9217e2c2013a78781ae4e` |
| 052C | `bf737a903f64e8eb35c296074454cd6dff76f485cf9a2ed79f93f9a6e51675f3` | `960e4f3d0f23cc5b737e9586346df6ac0afcf8d156af7f8cc5e416eea866600e` | `3975bf49cfef978052a5bc779648b0479f251f2dc4d7614c0024f4679aa970fd` |
| 056B | `c10abfe8ee1e25b42758cf64489f49c997af60d1430d5d823920fe974ac02721` | `1e89ed7adadbf9583b28f954da41fa28fd724acfba1abd8f993e3871e929a25f` | `1437660ee459e8d69f8dcd526a963f23a5243e96ac76cf624beedf99d48364a2` |
| 0565 | `261a70a5aca669f089157c38abb2581c389fd1c3a8e90b0f670ff01151b34c0d` | `f20352c818dd63cbaeabeb58bc497e185d1dd77141070a3606645e9d74eddc9b` | `772755ef96fc45947f6174e17823fafb6a54b172f3f734627684657b64d94198` |
| 056C | `054d51929ac935f2ee92dd76ecfcc4b65a7083306ecb13514d8519a4e4437ae6` | `8095b8ba148c417ffab83463961d4c96bb96a4a67c314d1ea70f8ff865c9be25` | `5b09901854d8d08267c882e16c5133461dd5bdb5f406511958850545585d45a7` |

This is measured equivalence of the selected 31-band playback algorithm in the isolated virtual test route. The model-specific physical Linux endpoints, ten-band-to-31-band transformation, microphone processing, preset application and remaining enabled effects are unresolved. New USB product admissions remain pending. The owned lab returned to powered-off state with its original audio configuration and unchanged host USB list after each trial.

## Retained analysis receipts

- `runtime-configs.json` · `97fbf0a0459fc3b72bd14c9f396a89305638ddfe2870f1738e49bc23ee741206`
- `stock-audio-exports.json` · `da8f4151a62e156f29b17ec0b07987fb7c2d583a64520a6aac3ba7013f6a8b45`
- `changed-audio-exports.json` · `4ab0139fc517caeeef99a2e87c7e342eaa48b2c487e9b22ce0b347e400ff4003`
- `ui-eq-bounds.json` · `6358b8083ab4aceeff4014422baead7317315c7f1467ca94a0cc20d2bb2f45cc`
- `apo-extraction-receipts.json` · `530f0b850e404da9dbc267ec6a2e7560826ccf610a02aa8e7f5ae968effaa240`
- `pe-images-comparison.json` · `a2f035c3fdef180942b823a230c43b35effda1d491570cbe588caa10ba867bc9`
- `rea-native/summary.json` · `3abdc58c6ee577053a74e74828102fadac73d94383737575d6956ce4fc18d696`

[Razer BlackShark V2 HyperSpeed manifest](https://apps.razer.com/synapse/products/1390/mw/manifest.json) · [Razer Kraken V4 manifest](https://apps.razer.com/synapse/products/1387/mw/manifest.json) · [Razer Kraken V3 Pro manifest](https://apps.razer.com/synapse/products/1325/mw/manifest.json)

## Packaged Linux desktop acceptance

The private 0.1.9 build from the headset implementation (`3218e8826412994360f3aed54cf9440857f26063`, CI run `50633617480`) was extracted from the validated Arch package and opened in an isolated X11 desktop with device operations disabled. Each original edited headset export showed the Custom playback preset in the import preview and profile card. The workspace retained every measured equaliser bank and reopened the same profile after restarting the resident and desktop. The three acceptance receipts have these SHA-256 values.

| Product | Acceptance receipt |
| --- | --- |
| Kraken V4 (1387) | `17eda86fa02b7be35448fd87cc22fe665d34e9500c47e984ca1111bcaffc5d66` |
| BlackShark V2 HyperSpeed (1390) | `0e8e36cfcdd7ebb43c05566d2e6d29b9001bdbfbe67dcab9489947c6f76d68d7` |
| Kraken V3 Pro (1325) | `88ee70a7a2ec7da5185f8b2fdd44f61ffd8a47b97a847a2211594ce5905d95ea` |
