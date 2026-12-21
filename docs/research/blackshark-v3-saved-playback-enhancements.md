# BlackShark V3 saved playback enhancements

The current BlackShark V3 and V3 Pro renderer configurations for PC, Xbox and PlayStation expose exclusive sound normalisation, bass boost and voice clarity with integer levels from 10 to 100. Each product has a separate pinned manifest and renderer. Original constructors and callbacks were executed twice for each model, switching among effects and toggling the selected effect. The prior effect was disabled on selection and the selected level was preserved on disable. The original generic storage handler and original exporter recorded the ten measured actions twice per product. The stock and edited profile exports contain the three enhancement objects and no `audioEqualizer` object. Razinux supports these saved capabilities, preserving the existing saved equaliser editors for models with verified equaliser storage. Current EQ state uses a separate reference path for these products, and other audio controls and physical endpoint application remain pending.

REA 6.7.0 recorded the six renderer and middleware projections in `ev_703113087fb2e466e8fb1dbc773b022380ff19b6a9e3e5267ad32dfbe0295b0a`. No USB or audio endpoint commands were sent.

| Product | Build | Renderer SHA-256 | Constructor/render, options and caller ranges |
| --- | --- | --- | --- |
| 1398 | 2612090852 | `43de3b3f9b54c9426cb14c60d363f6101ce73821453fbaf2c17cef7f358cdaca` | `[5512857,5515947)`, `[5512549,5512856)`, `[5524754,5524771)` |
| 1401 | 2611060335 | `98d1bec2e256367ff6f8cbce568b309035e52fc8491d26c576eb6869c86a6dde` | `[5499129,5502219)`, `[5498821,5499128)`, `[5509175,5509192)` |
| 2638 | 2612090850 | `5bfc2e96e8157c672c442f59cdbed4d11b6f90f78b7922f4859d4e63e052cd59` | `[5500251,5503341)`, `[5499943,5500250)`, `[5511721,5511738)` |
| 2641 | 2611060335 | `c8d7066c73925036892543ef1ce5dfbc03a4d88ac4e0b757b05b9106bf6ad10e` | `[5497270,5500360)`, `[5496962,5497269)`, `[5507316,5507333)` |
| 4124 | 2612090851 | `73dac0c17cfdd4d24e3e469b022b6f33a8daa67144da971d4d6e0f3e7953d110` | `[5498119,5501209)`, `[5497811,5498118)`, `[5510016,5510033)` |
| 4126 | 2611060336 | `bf885615e555ecab0c3b5e750a5613a6409e93eec651e18dac63d84d1d64b03b` | `[5497196,5500286)`, `[5496888,5497195)`, `[5507242,5507259)` |

| Product | Middleware SHA-256 | Generic storage handler and export writer ranges |
| --- | --- | --- |
| 1398 | `2587ef17711b837c0a580206a823674146966dea53f1a2d56aa3abfa4cf8bcca` | `[1438727,1442265)`, `[1812767,1814014)` |
| 1401 | `d97469bed46d7c615def4c7dc56cbcbaa138ce50328bfef951ae852ea38c97af` | `[1438732,1442270)`, `[1812772,1814019)` |
| 2638 | `8a9a49d1e467ead54ae67bfd920d7090b768792a2ce946db223462ddfc2ee08a` | `[1438727,1442265)`, `[1812767,1814014)` |
| 2641 | `15d3c655f59012634cdda6215ef08ef341384e1b9a34370112566c423ce4246d` | `[1438732,1442270)`, `[1812772,1814019)` |
| 4124 | `acaf630b3f7bace04bad59c47d2a13b86bc5bd2744133dea5eea01230f5b681f` | `[1438727,1442265)`, `[1812767,1814014)` |
| 4126 | `9ec926582a58a8919306eca271a28c71051b4c4b42cad6af3892cfe4aa1de4ea` | `[1438732,1442270)`, `[1812772,1814019)` |

The three default-storage event definitions in the Pro artifacts occupy `[1348739,1349135)`, `[1349138,1349547)` and `[1349550,1349983)` for bass boost, voice clarity and sound normalisation respectively. The standard V3 artifacts use `[1348744,1349140)`, `[1349143,1349552)` and `[1349555,1349988)`.

| Evidence artifact | SHA-256 |
| --- | --- |
| `rea-v3-playback.json` | `008bf29e88788b2341dff342c7642c74d8b6e3b7a16acde8d03dd072ec7c8eb3` |
| `v3-playback-renderer-runtime.json` | `f5631088223e1f0ec3cde18f5853b5f95313a4f0517ef3364bc2156600de75a7` |
| `v3-playback-exports.json` | `3f4ee16667521fd797774091e3c980cae9f468870e383d14c08296d90edd308a` |
| `v3-stock-exports.json` | `33c310d492014be5c77d7eb85369a1ff8e336f4acf9ef2f7facb63608cc3fe7d` |

## Linux desktop acceptance

Six isolated native desktop trials imported the corresponding stock exports, edited all three exclusive enhancements, verified Discard, saved and restarted the resident and GUI. The saved profile remained unassigned and controls with no measured profile data remained absent.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1398 | `cfa3d851bac459a7d6c7255f375b65e7268a85139e7829dc6d91441addbaf410` |
| 1401 | `e5541317eafdbb4fe2da572820d196526fa17a43e58ac0b915d6251472c88794` |
| 2638 | `2cea542e0aa423badefe777b8dae0490b28e5f835ffaa4cce9e2fedf42894409` |
| 2641 | `86671caadf1dbeeaacfe8dd652c6fcaf917d3c9e9b857dee0bec9cb5f0c11ee7` |
| 4124 | `4d0705c90ea8e53bbcaf38f8cbbc1520f0043f6bdf26622ef3d247ba6643b5cc` |
| 4126 | `961e986ba840a53b9c49c47bcda26fc1045d89538b821a9a30cc740119c5f43d` |
