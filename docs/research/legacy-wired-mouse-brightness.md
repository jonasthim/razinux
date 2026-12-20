# Legacy wired mouse saved brightness

The ten pinned original Razer catalogue products and matching artifact identities are documented in the [legacy wired mouse performance investigation](legacy-wired-mouse-performance.md). The current renderer exposes the integer 0–100 brightness slider and a separate switch. The original renderer callbacks were executed twice per product. They emitted enabled 25%, enabled then disabled for 0%, enabled 0% after toggling, enabled 100%, disabled 100% and enabled 100%. The switch preserves the stored brightness value. The final zero state disables brightness. The original renderer component and returned slider options were executed in isolated Chromium.

REA 6.7.0 recorded the original component constructor/render and middleware writer source projections as `ev_f3fc160bccc2451b6cab3a7db106afd69e5005a028cb45827ade534b5469adaf`. The original middleware brightness writer and exported profile checksum were exercised with each recorded value. Its original brightness predicate came from leaf module 11772 or 66059, as identified by forwarding exports 89128 and 78624. The saved export of the disabled 100% state was reproduced for all ten products. The original writer was called in its storage path with hardware operations disabled. No physical peripheral was accessed.

| Product | Renderer SHA-256 | Constructor range | Middleware writer SHA-256 | Writer source range |
| --- | --- | --- | --- | --- |
| 70 | `59a4b60e377bc25eb95727e6b86883f4e90718dadb464b23a6e7319b41f70384` | `[4899763,4900738)` | `0988a42b5e21c4fee936c8e29535b53d4277680caa646fde6b5989bbaa50b233` | `at` · `[1556505,1559305)` |
| 92 | `6cce76e22146a92c87cfddc86ce9a9dae691d0d00555b119c7055a1123325618` | `[5094103,5095078)` | `fce6f199f9e1897227be5a47f7326eef86fd23d5a5720f6d340aa16e3fa68d1f` | `at` · `[1555384,1558184)` |
| 108 | `2cbdf99cd8a643227322bb50121e5a1feabfcdfafd727bb9d46157865e39a88f` | `[4910968,4911943)` | `65cc1fb4171008a45b1a3c091f18282d5faf595de7e86d072336ea13c66dcdd0` | `at` · `[1508591,1511391)` |
| 110 | `852cbbda238530b5960f56fcd1f5db9421de1864b5b15470826ee817992be98c` | `[4970895,4971870)` | `8119510b373c18bd59945d504079a7b6888ba1aeaa9a5a34bd745a8de3c8803d` | `at` · `[1563389,1566207)` |
| 113 | `e5fce56e7314132c938502424eb625c111dfea9e722b5444954f8454aa94dddd` | `[4975376,4976351)` | `a57864559f3b0c8f456fbf7b51fdb2bcdea6f3935de04c37074fb048476433e5` | `at` · `[1556854,1559654)` |
| 120 | `60445c14aee900599b441de402ffb61946ffa5090085470ff160bb2206a922c8` | `[4947627,4948602)` | `3a794ea66f39cbe89894c8d3d2f774356b85b4a874b288bbf344e4c776733fc2` | `at` · `[1559009,1561809)` |
| 132 | `6125a150375050423cd8247df19a120cbd411f6d8adc692f98c657fc9b3e6ba2` | `[4811236,4812211)` | `565f716ecd2bcbe66cbf043cb150ea6f429a852b7c47d09bd3bf24e4f50cabb5` | `at` · `[1555434,1558252)` |
| 133 | `8c08072af6ab68efde74c506e76868beadb27dcecf801b865847dc0eeeec47df` | `[4898317,4899292)` | `77fbc9f55d941b6e2fa012511833b7d083da68bf20ce9026a9a1d3f8386933f7` | `at` · `[1539551,1542351)` |
| 150 | `6bcf1f2563b504678f6a7b2b3189ce557c38047a2fb92f4e18adff2c43f0fe22` | `[4832941,4833916)` | `de002b854e59e551a968d1f56d7ded4526770baa5938515b7f8d24985fd03bca` | `at` · `[1514936,1517736)` |
| 152 | `28d3d917563557ba81788233f8fa9faf70a980f211cce9ed81674d21791e3536` | `[4978654,4979629)` | `0a125d2091cb383c0ecb74e4a53961da1b14e4607e803eb32b43ac19a1c3977a` | `at` · `[557417,560217)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `0e18ab922011266c06c3a2a15ef82e9167830642380c406342a82c17ab240ee0` |
| `legacy-brightness-exports.json` | `278f5f60b4cf65366c2493f2e80d09cb4360b0321b1bcf6b3df1e6c8a9fdb256` |

The saved Lighting editor reuses the measured 0–100 range and independent toggle. The ten original disabled-100% export files are retained as Rust test fixtures. Saved effect editing and physical brightness application for these products require separate validation.

## Linux desktop acceptance

The saved-profile trials exercised both the switch and slider on the real Rust desktop with isolated profiles.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 70 | `8f9da472f62a73a2dfe7ba58bffd5cca31fd9b32c4506f9d4d3991f62d3e77c7` |
| 92 | `81abe07e8272695e7f08a13dfd64e588fc26de7291f4a0c12694902545000b47` |
| 108 | `0749cc464e3237a0a57f9b759d622689a2eb85b3c01354f7284f25a431237137` |
| 110 | `54c05c45b8300c65dc34a129128059452eed381c3701269ac27ee38c79c22dc4` |
| 113 | `bb3c94ebcfa6aaf3c2ad12b2ef618d1021fed899bfdd0ccca9e65668382d5684` |
| 120 | `14ef35323840d0343bd7b76bb2d21851396e9dab94c5d22e3e99fb5799e4d9b4` |
| 132 | `d5fb6fee4534eb669077b41b4975a795411d6a08a77bb55203e689a0abd76ccf` |
| 133 | `0cc6d9cfd471945cd1e73ab4207ed3ccaf1fe60db211b100466ae5b4af9f18df` |
| 150 | `d94edde6e39a1cd6cb0698dced8da767cab8277e7aa9c1f3bd33acbbb448240e` |
| 152 | `228227bb1730929cbda9c8585707f744456a2d0f1ac9bc0fed808d27245487c9` |
