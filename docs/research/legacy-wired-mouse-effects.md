# Legacy wired mouse saved effects

The seven standard Chroma variants use Audio, Breathing, Reactive, Spectrum, Static and Tidal. Mamba Elite catalogue products 70 and 108 additionally expose Wave. The original effect component and reducer were executed twice for every product. The selector emitted the original defaults, the reducer emitted `ON_SET_EFFECTS` with region 0, and the original storage writer saved each selection without invoking the hardware path. Wave direction is 3 for Up and 4 for Down, verified by toggling the original control twice.

The original static, breathing, reactive, audio gain and Tidal control callbacks were also invoked in isolated Chromium. They emitted custom colours, random-state transitions, reactive duration 3, audio gain 1.75 with the colour omitted, and inward Tidal direction 0. The inspected model flags show the standard Audio control, standard Wave component and no extra Spectrum parameters. The original writer persisted each action and the exported profile checksums were independently verified. These measurements establish saved-profile behavior. Physical effect execution, Chroma Studio, Chroma synchronisation, the special edition selection for catalogue product 92 and edition identity require separate work.

REA 6.7.0 recorded the original author, reducer, control and middleware writer source projections in `ev_4b5f9ad140b1c9e9479862d327f42d7afb2a90e284cbb01d971d6e92c75b4f57` and `ev_18d8fb445346ceb176d61e0874b56c25bd8a5c4139d482c01dc64279ae84e706`. Artifact version and acquisition scope are recorded in the [legacy wired performance investigation](legacy-wired-mouse-performance.md).

| Product | Renderer SHA-256 | Reducer range | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- |
| 70 | `59a4b60e377bc25eb95727e6b86883f4e90718dadb464b23a6e7319b41f70384` | `[4533351,4534493)` | `0988a42b5e21c4fee936c8e29535b53d4277680caa646fde6b5989bbaa50b233` | `xt` · `[1598386,1601974)` |
| 92 | `6cce76e22146a92c87cfddc86ce9a9dae691d0d00555b119c7055a1123325618` | `[4524730,4525872)` | `fce6f199f9e1897227be5a47f7326eef86fd23d5a5720f6d340aa16e3fa68d1f` | `xt` · `[1597265,1600853)` |
| 108 | `2cbdf99cd8a643227322bb50121e5a1feabfcdfafd727bb9d46157865e39a88f` | `[4544852,4545994)` | `65cc1fb4171008a45b1a3c091f18282d5faf595de7e86d072336ea13c66dcdd0` | `xt` · `[1550458,1554046)` |
| 120 | `60445c14aee900599b441de402ffb61946ffa5090085470ff160bb2206a922c8` | `[4580280,4581422)` | `3a794ea66f39cbe89894c8d3d2f774356b85b4a874b288bbf344e4c776733fc2` | `xt` · `[1600890,1604478)` |
| 132 | `6125a150375050423cd8247df19a120cbd411f6d8adc692f98c657fc9b3e6ba2` | `[4549430,4550572)` | `565f716ecd2bcbe66cbf043cb150ea6f429a852b7c47d09bd3bf24e4f50cabb5` | `xt` · `[1597636,1601251)` |
| 133 | `8c08072af6ab68efde74c506e76868beadb27dcecf801b865847dc0eeeec47df` | `[4531040,4532182)` | `77fbc9f55d941b6e2fa012511833b7d083da68bf20ce9026a9a1d3f8386933f7` | `xt` · `[1581432,1585020)` |
| 150 | `6bcf1f2563b504678f6a7b2b3189ce557c38047a2fb92f4e18adff2c43f0fe22` | `[4560532,4561674)` | `de002b854e59e551a968d1f56d7ded4526770baa5938515b7f8d24985fd03bca` | `xt` · `[1556803,1560391)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-quick-effect-options-runtime.json` | `0ced5c99d14009fa98ef4cad87e802c6d788f70feced759b91a22420464c5846` |
| `legacy-quick-effect-reducer-runtime.json` | `6ae0af2cd1898c6cf94a2ed72c9ed901d04abf9e2b5b2ae75da056f457a0f3fe` |
| `legacy-quick-effect-exports.json` | `39c0cf68f0b6689f8f49a376de900a513dd3ac9d77528c08dd6edb2070e3ef44` |
| `legacy-quick-effect-controls-runtime.json` | `27892f37d4ab458f40708c2b799815bc601be48cfa5b4dfeb3bc2e000f193e8f` |
| `legacy-quick-effect-custom-exports.json` | `813006ca1ba627a04f7484b44068c847db2a83fb25e0b6f92fd2a0c4905e371f` |

Rust imports validate the extent of the original selection, preserve independent brightness and performance, and limit Wave to products 70 and 108. The saved editor uses existing shared fields and effect tiles. The original checksum-valid exports form the import and workspace persistence fixtures. The 3 Essential variants retain brightness-only controls.

## Linux desktop acceptance

The isolated Rust desktop trials imported a reference Spectrum selection, edited Static colour to `#2468AC`, saved, and verified the complete workspace snapshot after restart. The two Mamba variants also saved Wave in the Up direction. The other five trials verified that Wave was absent.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 70 | `a9ea32366b5dba6e978a95fe4cf12bbc456536332216c7bca60360bf6048395f` |
| 92 | `292adc7a74c99e61cb82de91f494611622eba43be276894680f0bbb0cf405fdc` |
| 108 | `82f8779caa48e508d6becda38e859330f3b2377da2cdbfc6b4e8b15b111b14cb` |
| 120 | `11eabbe7bf4b3db8ebaac226050b1518aee86d9e35db91b06fa63ad40757fdd4` |
| 132 | `40ecf8ba1b6aa158f23f89275ad27c13cb38c72bd90f583317e9133cddb32eeb` |
| 133 | `3c927f7823de959601456897c31c9dcc233fda57fad41291a7e45214683ae1ad` |
| 150 | `4ec76fa9b7f887e12e502b3489e46255ee711becc71c3b2ea655b2ed9dd2cc64` |
