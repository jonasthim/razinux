# Saved Lighting for nine older wired mice

The [older wired mouse performance investigation](older-wired-mouse-performance.md) records the current original manifests, build identifiers and middleware hash. REA 6.7.0 recorded the original brightness component and middleware writer in `ev_852bf54978837b907c893fe01fecb0b47c5156796024874b4f3444b7b7b69906`. It analysed the original effect options, reducers, author controls and middleware writer in `ev_68e5a2ad649819fe61dc8e46a0094a3db8bbc974ec95a2a910ac1ac7e47f16ce`.

| Product | Renderer SHA-256 | Brightness component constructor range | Middleware writer SHA-256 | Brightness writer and quick-effect writer ranges |
| --- | --- | --- | --- | --- |
| 80 | `c76ff74c3eb1e069c5ab06a898a3b8adcab2a08a68d4df02c51a81cdb4fa5900` | `[4929547,4930522)` | `75f0e4d348904a7aae69fa578e2375d897af8fb75e20136fda5a82ef730e91e0` | at · `[1559086,1561886)`, xt · `[1600967,1604555)` |
| 83 | `6162b65a66cf319af68a3680c0d3cd26ecd407b3baeb7f498aab88d55c7c9017` | `[4942701,4943676)` | `6ded8e6726a521cb9dbbd562c1825f5b9a75d209fbd73d673f70bcde43ac2c47` | at · `[1529436,1532236)`, xt · `[1571317,1574905)` |
| 96 | `3d8e258b6541b595d35fd57e599642bb00c99d72261887bba4df70de4a926663` | `[4830344,4831319)` | `e9dde7fbecc4550b04bbb1de9d304350f3164144b5506b0fcf8e1d05abe6fe7c` | nt · `[1504817,1507613)`, Pt · `[1546531,1550111)` |
| 99 | `2c04a5521bf29526129ff83ec732dadc1cc069eaf5515ed029a0ff67eeab6741` | `[5083788,5084763)` | `29f65dc99d065bae3b4b36eb5510c4ebac63f8ff2725ba2b5c67ead354cc2ef7` | at · `[1555498,1558298)`, xt · `[1597379,1600967)` |
| 100 | `12a67f2656617a87da052df9c1610f82a98ed243dc9a0954e99375b43ea7b83b` | `[4946156,4947131)` | `cc05523c328b410c79e1a373cfb310d3165194a42e282996d19e9f69def4f56f` | at · `[1522555,1525355)`, xt · `[1564436,1568024)` |
| 101 | `c690ebef5b6e68384e123c5182420a28722f48690e371bb3c72d44b1938386fc` | `[4947879,4948854)` | `566dc7294ef709e48dea2c9c93aabb6987e08431b12ccad8624514d0c5bd7727` | at · `[1519597,1522415)`, Wt · `[1561799,1565414)` |
| 140 | `1e3236c279b39962b13b0bca77cba41fc0b897722db494bc66cd68609d15d31a` | `[4803644,4804619)` | `a9ea55a3dd1fd66969376ebe360407a40799920c363bdf4844f9e2109d2a62a4` | at · `[1519599,1522417)`, Wt · `[1561801,1565416)` |
| 141 | `7a99be77e8c2f86d44a292888dbb4ca9fb9db7c1ab3aae8f99d22c6c27f2b74d` | `[4834780,4835755)` | `213c864d0626a34315ecc6104e415bcaa2f50c89eeee8ef3d194e6402b4935b0` | at · `[1508056,1510856)`, xt · `[1549923,1553511)` |
| 147 | `5b7cd8d0c18c4b2de51490e611d34e293d54c289b3caf53d50d4c3b021101096` | `[4855306,4856281)` | `97f27dcf2864b7f2e0036094dffc819cd875bcc244b845e21160590ec4250fca` | at · `[1508224,1511024)`, xt · `[1550091,1553679)` |

Original renderer components and callback code were loaded and run twice in isolated Chromium. The brightness control exposes integer 0–100 and an independent switch retaining the stored level. The original writer’s save path was exercised with all seven emitted changes and checksum-verified exports captured the disabled 100% state. The original effect choices and parameter changes were replayed twice, reduced and sent to the original software profile writer. Each emitted setting was independently exported and verified by the original checksum. No physical USB operations were performed.

All nine models expose Static, Breathing, Spectrum cycling, Reactive, Audio Meter and Tidal. Lancehead TE (96) additionally exposes Wave with Up and Down directions. The original controls emitted custom RGB, optional secondary colour, random breathing, reactive duration, Audio Meter gain and Tidal direction/colours. Razinux uses the existing saved Lighting ranges and editor, preserving the model-specific effect set.

The reference exports cover saved software settings. Native lighting application, active Audio Meter processing, and hardware behaviour remain unverified for all nine products.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `b9fddfa5f9e47a63828d338082ff4bd06e0be423d507e1576ecd773cc3aab2ec` |
| `legacy-brightness-exports.json` | `3c994d930491ccfdafba0bddae59eca41b64056ecdb31cae90da542075c6bd42` |
| `legacy-quick-effect-options-runtime.json` | `2a2070a9e01645f08428b8748d5dd5f2f3f2dcfbca08024a55c443d0c1f6fb7b` |
| `legacy-quick-effect-controls-runtime.json` | `636cbf717b4b4a3c60558ccc818d7b9dc3562bb2b43cd3cb6ba23833c7d8d3e4` |
| `legacy-quick-effect-reducer-runtime.json` | `29f1bc6565dd9d2cbdd8706e11356c78957628463a4590a6fc4b50f6cb386f12` |
| `legacy-quick-effect-exports.json` | `5a498af80efb768d1e2352c3d5d0cec3b27929dc84b7d103fe2589efb9ca13c5` |
| `legacy-quick-effect-custom-exports.json` | `e4e59202b85cf9a33380bd96ccf9578027329eb38d45101da7c79d121ae42725` |
| `rea-legacy-brightness.json` | `bc508d5fdbec7ac9df1f97136c2dfdbeac0542e270b3fc30f0ea43a5021bf4c1` |
| `rea-legacy-quick-effects.json` | `c2b23866d13b4584fdf7196c36ea05168cc92f6900e37df54a83fc75b7ce2cac` |

The Rust fixture directory contains the original unsigned container exports with their original per-profile checksums. Every default effect and measured custom parameter is imported through the regular profile path.

## Linux desktop acceptance

Nine isolated 1280 × 800 desktop trials imported the actual disabled-100% export, enabled brightness, changed the level and saved the custom Static colour. The Lancehead TE trial also changed Wave direction. Each verified the complete saved workspace and reopened it after restarting the resident. No physical input endpoints were available in these tests.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 80 | `72838de14a74ea50a9311356b378558d9de81fca111276f71b8331126e3daa04` |
| 83 | `e3c1cd4c519f40abdb1687e06b9167adc9e384499730cb50a48a81bf2b1fcca0` |
| 96 | `98bcbea109c6d5d6e32afa5ea721109df2d30f857befb6cf7c0105560f4093ff` |
| 99 | `a504ee80bbf8e8be3a72b0d09d7e11d5607cd68f7ceaccbfa545fed034137f2b` |
| 100 | `384e18c5f49840c0f209efcb42ee5675620d7d0479f4d73497003183357d4a4a` |
| 101 | `6dc1f02dfa49282f33727146f747ab546b0aa11884cfb05072db189b46553fbb` |
| 140 | `90edd251336b175fab48976c5b750d94a1ed3eac199208d73ee1e2d528ac35a8` |
| 141 | `a613fe4af8bad626ca1bd5ccd41b9f8db5d06d7546b58fad4b8e5908b4704d22` |
| 147 | `2ae8d8ed25b78445775be26848232bd6006165a7b81b756bf377bfa087dbe30b` |
