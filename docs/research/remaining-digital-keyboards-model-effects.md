# Model-specific saved keyboard quick effects

The [saved keyboard lighting investigation](remaining-digital-keyboards-ii-lighting.md) records the current original manifests, middleware and renderer entry scripts and their original configuration factory choices. REA 6.7.0 recorded the original basic effect paths in `ev_95816cde06ff9c7286e6065eced4e71c0099386467f289fe0c0f09756ae3a7a4` and Cynosa Lite controls in `ev_5878f8746980565e4d378d5b0f88209c994e31e9db472b4f72938d3e508934de`.

| Product | Renderer SHA-256 | Basic effect class | Parent wrapper | Loaded tab route | Middleware SHA-256 and writer range |
| --- | --- | --- | --- | --- | --- |
| 567 | `f005152c6024b1c8fe4aea432527a7f24956e0189471efcd3a438028e8326cf6` | `[5770051, 5771121]` | `[5771121, 5771462]` | `[6044275, 6044302]` | `69fba1fd9a98902310ed700f36214ef4ecc5cdb4f327327bfe06c629f602d14f` · `[1648745, 1651652]` |
| 591 | `9c2ddec9a4c57c83e7b78806d0f9769ec565b5aac4d1f3005893702e8940c557` | `[4933354, 4934424]` | `[4934424, 4934765]` | `[5210624, 5210651]` | `b58b33f11507f03c2234b67801c70e793f95efb7b724966a473398d3da5d45d6` · `[1621670, 1624536]` |
| 592 | `1a14252165453c2ed41fe979b70f9b1285e5b53c871507cb4eef7c59064f7a9c` | `[5186562, 5187626]` | `[5187626, 5187960]` | `[5312467, 5312493]` | `f212f260aa750103dc3773245df3743b96d5450c68caa7d975a18dc96032b92a` · `[1622413, 1625279]` |
| 593 | `590f2e9ed1e1bf289dc19c3414538a0eb59322bc04d35bea32ba414d913bb498` | `[5678820, 5679890]` | `[5679890, 5680231]` | `[5955542, 5955569]` | `878557bc8428b21bddf7a3f896be4a9c9b2a6dd9115ff75923e80d08b320d339` · `[1648753, 1651660]` |

Product 575's original renderer `c1b4fb3a4ae7934096b25dd49aebb6268166370781e4ad382d83d7c54a35816a` contains the effect selector at `[5681506, 5681697]`. Original middleware writer `Wc` occupies `[1652186, 1655093]` in artifact `6993e3b151e99cd21c1a9ecc04a7c8cbcafa723163b0db00048cee2d7ea66280`.

The four basic-lighting pages mount the original basic effect component without its optional colour-picker prop. The original callback and reducer were replayed twice, producing Static, Breathing and Static using the fixed green defaults. The original middleware writer and exporter reproduced all three settings with valid checksums. The recovered page route takes precedence over unused generic selector lists. In particular BlackWidow X Tenkeyless lists eleven generic choices in its configuration, while the actual Lighting tab renders the basic two-choice component. The Rust editor offers only those two effects and their fixed measured parameters. It preserves absent or unmapped imported effect values until an explicit selection is saved.

Cynosa Lite has five measured quick effects, including Static, Breathing, Spectrum, Audio Meter and Tidal. The original selector and controls emitted sixteen selections and parameter updates. The original middleware writer and exporter produced matching checksum-verified profiles twice. Saved imports and explicit edits retain the measured parameters.

Physical application, per-key layers and real audio or screen sampling remain pending. The runtime captures were isolated from hardware.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `second-tranche/basic-effect-route-evidence.json` | `8e93d21441dec6b477a7ee103cec299b938b0eee6bbb293b67f67adbffd4e01d` |
| `second-tranche/basic-effects-runtime.json` | `773f63fb276c89d7bae32e9b41bb2346b161fd0eb8e897093ca972cd419dc1b5` |
| `second-tranche/keyboard-basic-effect-exports.json` | `f98d69457e1cd03dad186787b900b8d2093582820b737a9974892a4190312f52` |
| `second-tranche/rea-basic-effects.json` | `4198bfcb4269fe6b443b3d172007f2e7e28c6ed27039ac952e49b2277c08cae5` |
| `second-tranche/cynosa-lite/legacy-quick-effect-controls-runtime.json` | `cca6176a32de1076e034eeec4d8c42e024879c94f54a4358767be292846d0a42` |
| `second-tranche/cynosa-lite/keyboard-quick-effect-exports.json` | `4296f5cacee6ed10d0b7cc9343882e9671ddf6defae9b0664b196fda2b497983` |
| `second-tranche/cynosa-lite/rea-effects.json` | `cdace2303b45630985af51d23920f1b7f732594c844479cb9603ad8cc860e3f7` |
| Isolated Linux desktop receipt, product 567 | `00dc46db2a4b088d96e22a342cf0c02799e825ea7b90ebe12f9581f74ad47372` |
| Isolated Linux desktop receipt, product 575 | `e4d34b776ae6ac07a7dc372846521978f3e6e3e80443f431f4d9ec391e9c2750` |
| Isolated Linux desktop receipt, product 591 | `e60a2f999542d5a17e3f0ee814d5cb0931d87e43c73bee18ee9adacf6cb307d9` |
| Isolated Linux desktop receipt, product 592 | `b1c38c1aa3237f5e6d178b1291e54cdb6e23050cf44c9a42735933a45080e70d` |
| Isolated Linux desktop receipt, product 593 | `ff9c1b615a0fe4bd9241b989e5668652da81d5e141ac891efb06832f26c716c5` |

Five isolated Linux desktop trials verified import, explicit effect saves, preservation of other settings and resident restart. The four basic models saved Breathing then Static, including explicit selection when the stored effect was absent. Cynosa Lite saved Tidal then Spectrum. Device access was disabled.
