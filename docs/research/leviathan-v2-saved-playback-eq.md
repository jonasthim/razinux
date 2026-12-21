# Leviathan V2 saved playback equaliser

Two current products share the display name Razer Leviathan V2. Original configuration module 26061 returned `DeviceInfo.subCategory=SPEAKER` for both. Product 1330 claims interface 2 and declares `rzDevice25Noa`. Product 1443 claims interface 0 and declares `rzDevice25NoaT2ECR`. The original middleware default profile contains five ten-band standard presets and no Esports bank. Both startup paths register THX v3.

## Reference artifacts

| Product | Renderer version/build | Renderer SHA-256 | Middleware version/build | Main SHA-256 | Shared middleware SHA-256 |
| --- | --- | --- | --- | --- | --- |
| 1330 | 0.0.3 / 2610141049 | `4f1d6ea73d4b6dcbaee3f45b9b449a6fabbac0afc05eca5ade7d21ddfc110839` | 0.0.1 / 2609301433 | `80e4b8be194aca235f2c33625c320bc4fdedd6eed1c156a03b71e35bdcecff9e` | `4c9782221af06cde06a756932788c77261024ed4a525eae34be0a3db733c041f` |
| 1443 | 0.0.3 / 2610141109 | `63fa2ece8487139554689920044305123aa1ec80e0121d247323470a2a3ee82c` | 0.0.1 / 2609301434 | `275f854fd8990c1929ea3f384fdfb69c6de5ba1cd5fd8ba4ebff812f1f285675` | `a1177479eccd93fad75f8b79bf9544e6b1febac8c0e29ebeeb5e612ab0882813` |

REA JavaScript application evidence `ev_22ca41d243c0ccb38517d3924760762692895863d824fedb9994e779a10bef85` records the compact renderer call, EQ callbacks, startup feature registrations and legacy speaker EQ writer. Renderer caller offsets are [5640903,5641032) and [5820892,5821021). Shared module 3487 writer `Sr` offsets are [1470984,1473454) and [1464961,1467425), respectively. The legacy `speakerEqualizerAction` routes `ON_SET_AUDIO_EQUALIZER` to the speaker EQ task.

## Observed offline behavior

The original product configuration, renderer callbacks and storage task ran twice per product with the network and device bridge isolated. The active compact renderer suppresses the mode toggle. Named preset selection sends the default curve; selecting Custom retains its stored curve. Dragging points clamps to ±12 dB and makes the edited curve Custom. Flatten sends a zero Custom curve. A second replay seeded the Movie preset's first stored band at 9 dB and verified that selection restored the original 3 dB default. The original exporter generated stock and edited `.synapse4` fixtures with its own profile hashes.

| Receipt | SHA-256 |
| --- | --- |
| Configuration replay | `f2e9caa755549871f090217c4226bdc9b7656d6c97458538c044fa5e4f61aefe` |
| Original stock exports | `f9a765c3e094d65f96c8548ae606730ea63b4ca8b18a2b622e5e59ecb0c7b00c` |
| EQ callback and storage replay | `ff7e9a4e01a226bfe68372d4b609be8ea48463ec4e6ecff30c800b9929cb2a8f` |
| Seeded named-preset reset replay | `f058d741b316dc489c8cc435d457fbd6ac5a537c76615864025efdedfd7ff77d` |
| Original edited exports | `4399868c6680c5f5a4c12ed10bb07b552bfab82da15c10ef82a8e159a2bd9cc6` |

Razinux distinguishes both product identities in saved profiles and exposes their Standard playback EQ through the existing compact speaker editor. The original profile contains lighting, application presets, THX spatial audio, subwoofer and audio-output switching. Those settings remain outside this milestone. Live host DSP, audio routing, physical speaker controls and firmware behavior require independent validation.

Native desktop acceptance imported both original profiles, opened the saved speaker editor, selected Movie, flattened to Custom, saved and restarted the isolated resident. Both sessions displayed the Speaker footer and reported no Esports bank.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1330 | `cfac3876093da185e44f3549186c59d353bd9948c9f3174f44dbfbcf167d3fae` |
| 1443 | `9ac6dd09dcd9376948d5cc4ec74d08bf7c8a3a565f46ffefaad41c7fcaf9e4c1` |
