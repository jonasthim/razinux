# Mouse mat host lighting and native frame investigation

The current official Lighting Engine asset manifest and main JavaScript
bundle were retrieved and matched the previously pinned bytes for engine
0.0.353, build 2610290805. Main SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`.
REA 6.7.0 recorded that original engine analysis as
`ev_16734fc6174372d9c2d3a8f667387ab2b083b82c940b4bb4e6b0ced5ebeef332`.
The original per-product manifests declare layout 0. The official Lighting
Engine layout manifests for those identities were retrieved separately on
21 December 2026.

| Product | Engine manifest SHA-256 | Protocol class | Logical renderer matrix | Device output matrix |
| --- | --- | --- | --- | --- |
| 3072 | `52ad9acfdbdbe48609f4d4156048c01743613a61f2cf5babe836488ea5082c17` | `rzDevice25Legacy` | 9 × 7 | 1 × 15 |
| 3073 | `eeb9a34f51f4468da3f86fb5f8901aba6d37915a52322ffb7f8483b1b00cd654` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3074 | `91ad7c459490d7b5c647bd9e3eee2837e95d6d854b0452d115c59f89b2a2749a` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3076 | `2c1bfe0b2b01a1e1e5d1ca9c19097e0e08bdc071409c42263527c71c3a94b9cd` | `rzDevice25` | 9 × 7 | 1 × 19 |
| 3077 | `afdeac76231af38e8a295350ecb59d212789e5638eaeea3e15662e52faf8fe7c` | `rzDevice25` | 5 × 9 | 1 × 19 |
| 3078 | `d382563ad4c0b826bf03a6d1c0ded2417d85bf9598aff4b97c8c36e1306b35e5` | `rzDevice25` | 1 × 1 | 1 × 1 |
| 3080 | `a698604816a3e5e86dce76a4b6a82252a65185df57303954bc3fef7437bde233` | `rzDevice25` | 1 × 15 | 1 × 17 |

All seven manifests declare interface 0, with 15 LEDs on the Firefly Hard
Edition, one each on the three Goliathus mats, 19 each on Firefly V2 and
Strider, and 17 on Firefly V2 Pro. The Firefly V2 Pro's 15 logical matrix
positions include two duplicated endpoint positions in its device mapping.
Its 17 device positions are distinct. These are original reference manifest
declarations. They do not establish which physical Linux output, descriptor
or firmware region implements them.

## Host quick effects

The original Lighting Engine `applyRegionQuickEffect`,
`applyCustomQuickEffect`, effect parameter converter and native API request
code already have retained [original source ranges](naga-quick-effects.md#recovered-path).
They were replayed twice per model in isolated Chromium, taking the exact
quick-effect settings from the original per-product profile exports. The
device setter, native API action returns and handles were inert. The
synthetic dimension replies used the model's declared logical matrix.

The 43 original default selections all requested device mode 3/0 and
custom-frame effect 8 at profile 0, region 0, then requested native host
effect creation through action 33. The engine's four recovered device flags
were false for all seven manifests: hardware-only, skip driver mode,
synchronise firmware effect, and synchronise firmware effect on exit.

| Saved quick-effect ID | Host effect ID |
| --- | --- |
| 1 Static | 6 |
| 2 Breathing | 5 |
| 3 Spectrum cycling | 4 |
| 4 Wave | 2 |
| 5 Reactive | 3 |
| 12 Audio meter | 12 |
| 19 Tidal | 19 |

The model-specific selections remain the ones established in the
[saved-lighting reference](mousemat-saved-lighting.md). Actual host rendering
and timing require separate native output measurements.

The Firefly Hard Edition's declared legacy class resolves to current
Lighting Engine lazy module 1262. The asset manifest names
`static/js/1262.70e9dd2c.chunk.js`; the original retrieved file SHA-256 is
`f0de47ce27cfb5f35e953dea0a54017c67d8e182f6733738e4272c8d87d117cb`.
Its recovered `generateChromaFrameData` builds a start and end column
followed by RGB triples. The legacy `setChromaFrameLightingEngine` path
also reasserts the custom-frame effect after each row. This is static code
evidence. The exact native frame packet and activation report sequence
still require original function replay and separate Linux validation.

- Official device manifest acquisition receipt SHA-256 `1c53a4f59e4a07517377e875aac1886397a573a578e0c60ee264653d1be37f95`.
- Engine pin revalidation receipt SHA-256 `3888646f37c761ffbccbcaf929a68a7161b4665581624ecd8855a65b5d4ef60e`.
- Original host effect dispatch replay SHA-256 `3cf47626d905c244f9ff8ef8a258afa9a6c3bdb1a0f3d4f9a0596fd0dda926cb`.

No physical mouse mat or native engine output was exercised in this
checkpoint. The saved UI and existing brightness codec do not yet enable
physical lighting effects for these models.
