# Saved Performance for seven newer mouse products

The current official middleware and renderer distribution was reacquired on 20 December 2026. Seven newer mice using the pinned legacy renderer structure ran their original configuration factories, controls and saved-profile writers twice in isolated Chromium. REA 6.7.0 configuration evidence `ev_954880dc9aea82ca008bb62756d8f97e0e63fd62825a88327bc31ab5812394b3`, controls `ev_7da73dc539d37ce9f0e88f3e6f3d0a966adba7e90b0e9d2871c25112b870558d`, storage writers `ev_ffc91e0ad11579bbab6b8fc2c5eb6965a0e3dd6c0f9dbb9b98817f06814e6b0e`, measured stage visibility `ev_79a843b7dd9feedbaf51a84338b875abfc0aa3ede96b3153b71f491e9bd8e05c`.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Factory range |
| --- | --- | --- | --- | --- |
| 204 | 2611250617 | `e6b2f372ea5270bac4e39c66c7721a3e98fb015ba8a9b759569ddf14b480fa46` | `4c6beec03611dff292277094532544f66754b1e823976c637d16001ef8cb0d02` | 3298 · `[7585,20750)` |
| 211 | 2611250617 | `8d9925879a562aed6be972c958bb07752958366b36862124d2c2a8ac795e740e` | `f2ca77212c008ee0168822d6be7f9f6502016bd467beb59129015a48f3265ae0` | 1734 · `[242051,254123)` |
| 214 | 2611250637 | `5e5ecb42ad690aa0262f71aad58898853b93f5da54a974834d2fbbb557d022a4` | `2b1ce8138f52e6ecce7755d16ee48ba34d3051d3f4945d581ae9e90b25ac466a` | 20783 · `[237845,251443)` |
| 218 | 2611250731 | `b6dcaacb30b8b450105a61d6411cb220af293ceac5ae1080ac7727f58406b8f8` | `0150a8570faea66ad67f0e94562f04e308b21ec96b02963823c3d6bd08ee06cf` | 3298 · `[7171,18231)` |
| 222 | 2611250618 | `6ff81f538218613533974e83d85ff77000bd9a8693d24ee23edf6c754dee924b` | `451379bfd1a36d97504f6a00142b6678007e0e9bf2bbd480e55fb7ca26dffe48` | 4638 · `[143971,149749)` |
| 231 | 2611170440 | `da526f6f466f4bc086398b86af3fca1a839b4146e3853157fd968ae32d42c390` | `484e9f63633d5a27bbac74719146651fc34e8446bb98a2073d5cdab174f20371` | 20783 · `[235872,258592)` |
| 239 | 2611161215 | `24812f7600b0d67590afadd11877bcae0f73f4c95f736dccad174c8b1e692729` | `7d8cb22deb0a8fd0499882f9f6632f26dde0d32f5d262d43b290d5a9249a5449` | 4638 · `[146704,152689)` |

| Product | Renderer SHA-256 | Polling constructor range | DPI constructor range | Middleware writer chunk SHA-256 | Export / DPI / polling function range |
| --- | --- | --- | --- | --- | --- |
| 204 | `9c6f524ede73154f35bf5c5d00c562a15558965a5538dabef59a0f2731c27ed6` | `[5002920,5008063)` | `[4983886,4986250)` | `4dc8053038395b82b0ceea3ce919a70d4fd64e177701ac2a464e6d5869ef389b` | `[621527,623199)` / `[571778,573686)` / `[584597,586672)` |
| 211 | `b34f57c0830b47a8ed90c4abb3da2e6f8b3e5890771f1bc80a22a30f546c446d` | `[4895701,4900813)` | `[4911575,4913939)` | `db017b485e7e85c44f65c3a4aacd6a8d124693eb2a5aa298d0fa2d81edb392f9` | `[1565024,1566696)` / `[1515275,1517183)` / `[1528094,1530169)` |
| 214 | `59c49e1b1e0c6bbf339119e20165568a8c33ccba66c8c4eea1eeb47ed8343e31` | `[5006997,5012137)` | `[4988010,4990365)` | `099ffda1185051dfbbe90fd57a574cfcc3630372ead7c1d650b28e719bb869c3` | `[1605125,1606800)` / `[1555346,1557255)` / `[1568167,1570243)` |
| 218 | `7f004107c5e49b8b33fe9b93dd95e427115705d8cd558e986077c89b19f6655a` | `[5252382,5257525)` | `[5232288,5234652)` | `f775abc7f0b3f3767652cda94eac5ac301bbecab84c72283eb064504d7f9c915` | `[622378,624050)` / `[572629,574537)` / `[585448,587523)` |
| 222 | `b1c595b8a6579631cf852a0e900b0b9a8758c54339386f8e9027c757b90f536d` | `[5046207,5051319)` | `[5026892,5029256)` | `08f0a79bbb14d09a362c4a641a2d679e454375e245274ddbaabb15551e63bffd` | `[1586553,1588234)` / `[1536396,1538323)` / `[1549304,1551398)` |
| 231 | `f8fc900abae3a8a274b9635fb1fc0d9269adb82bd20ebb6d745ec73264995736` | `[5081977,5087171)` | `[5045638,5048002)` | `fa7ca84b1f6632a8b1fb319629b0dc659ff5653cb9a6a01d7256c2e13a7b6165` | `[1622244,1623925)` / `[1571864,1573792)` / `[1584774,1586868)` |
| 239 | `d57f49e3c5d98594427bfad8cf92cba8581c4985d0482f9000032e5d1f4ab36f` | `[4882297,4887409)` | `[4862982,4865346)` | `036fb24027149d52482befc637f87757140c6e9dbff625d9c374f9e0e620961a` | `[1586772,1588453)` / `[1536615,1538542)` / `[1549523,1551617)` |

| Product | Model | DPI range / step | Separate axes | Wired and receiver polling choices |
| --- | --- | --- | --- | --- |
| 204 | Basilisk V3 Pro 35K | 100–35000 / 1 | Yes | 125/500/1000 |
| 211 | Basilisk Mobile | 100–18000 / 50 | No | 125/500/1000 |
| 214 | Basilisk V3 Pro 35K Phantom Green Edition | 100–35000 / 1 | Yes | 125/500/1000 |
| 218 | Cobra HyperSpeed | 100–26000 / 50 | Yes | 125/500/1000 |
| 222 | Viper V3 Pro SE | 100–35000 / 1 | Yes | 125/500/1000 |
| 231 | Naga V3 Pro | 100–50000 / 1 | Yes | 125/500/1000 |
| 239 | DeathAdder V4 Pro Carbon Fiber Edition | 100–50000 / 1 | Yes | 125/500/1000/2000/4000/8000 |

The original renderer callbacks and storage writers retained model-specific DPI values, including one-DPI increments, distinct wired and receiver polling, selected stage and stage visibility. The Carbon Fiber Edition writer additionally emitted separate 8000 Hz wired and 4000 Hz receiver values. Each stock and edited file passed the original per-profile checksum verification. The stage renderer enforced two visible stages and wrapped active selection. Basilisk Mobile's marketed name is supplied by the official catalogue, and the original software factory identifies that product as Mira. The other models use their measured catalogue names.

The importer gates saved Performance by exact catalogue product and leaves physical application pending. Advanced receiver modes, sensor rotation, game polling, power, button assignments and lighting for these products require their own measured editor and firmware evidence. The source contracts and trials used offline execution without physical device operations.

| Retained evidence | SHA-256 |
| --- | --- |
| `newer-old-renderer-performance-exports.json` | `54e2764da5cb32feeac4696e3162157aedfe43cf10877b77710a580e93bddcff` |
| `newer-old-renderer-visibility-runtime.json` | `e22569bb290bd8ca48776631589259e39a525bfcc7818f590fbaccfe8407f2f3` |
| `newer-old-renderer-visibility-exports.json` | `be58cf2487a72ff5f90d2aad567fe3d2eb2982e027ed7e94b2a00c00bf2ba9af` |
| `carbon-fiber-high-polling-exports.json` | `ebf1a7b728a2fbe010b62d5cff74623f91d97b28d623c39dbae5f5f364f94916` |
| `rea-newer-visibility.json` | `9789da844ce902a3f305e89a0bd82783ce05235b968f6659d844b9f479e2f39b` |

Original checksum-bearing software profile exports are retained as Rust test fixtures.

## Linux desktop acceptance

Fifteen isolated X11 desktop trials with physical devices disabled exercised saved polling, stage selection, stage visibility, draft isolation, persistence and resident restart. The Carbon Fiber Edition also saved independent wired 8000 Hz and receiver 4000 Hz choices. Resident SHA-256 `e769d594f07630344fdcb58ac0e03bd75357277220dabe4044f257691603ff38`, desktop SHA-256 `5b2acaa6481bb6133da0f8a1d6e446188d6ff1f0856e4cc1d3ac4a706e07c224`.

| Product | Performance receipt SHA-256 | Stage visibility receipt SHA-256 | High polling receipt SHA-256 |
| --- | --- | --- | --- |
| 204 | `bf5d071a8cf20287bbadeb8e5cb68fe3c2b274fcee0e1f2f17dd2f224ec95119` | `bbedc52cd05f9f248f58cf8769a91d2d917dcf8886e4384db957ff35afd10408` | — |
| 211 | `07357f97e01d1ce5b4c2b257efd4c5413f52aae247053e81172547bbc6f07e10` | `81ee7e716d5cb430316912b47eaaead8ebe3cd01b18987a196e1c29480c1e5c7` | — |
| 214 | `7c6d5e814d37384c94ab2316f1df74c2d490135a0f1b4a430ac95edf6f9b1f54` | `0d2a6b03b045e829186d32934e324eced78a7f7f265380a84d7256dbdb393ed5` | — |
| 218 | `83c406b18bb8bb2da8777af2fb7a4b13d10d2b50816f432acc94d1ec12dd7f86` | `21e04e437146857a85e5c652745ed385c4675d8642a32445d536d1b63937be01` | — |
| 222 | `156ce7ff7f4e53744f60e9db119208ab3a4c2bd79603a6ab0d8d44bc57024a19` | `6a48817f01c96cfce616b7a25eef30d1159366a415ae55589e57bfe4e82f5b92` | — |
| 231 | `ffa1fdfe2018a38abfb18bc37070e3775b7a6e30d476a4a91fc95ec36555f470` | `fbc30ec8b6443dd9aeafecb4ba9e8b99cd8239c007fa26bee7a08076760432fd` | — |
| 239 | `a0d7fa723e4ecb329d644305b0f467050bc31c41ab6832eb37fc7e7a2cc4b4c7` | `64f9a455891355435332bc99836e0050ba1ddfd4d43367a3099d76469eebed7f` | `4bb63f2f793c4e46f3146e5f41bca703bc5b22e1c2cf1fd35fc3f5d0ee0ca11e` |
