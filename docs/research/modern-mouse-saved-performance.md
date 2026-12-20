# Modern mouse saved performance

## Pinned reference

Razer’s catalogue middleware and UI manifests were acquired on 20 December 2026. All six middleware manifests matched the pinned catalogue. REA 6.7.0 analysed the original configuration factories in evidence `ev_b6fe242be3d793771067988363e560801505b2e96ea7c9c8372793be24d10ebb` and the export, stage, polling and advanced writers in `ev_b895277189ea2713a6aa59a7cf5c0a495a8444534d7bbaa7d8230712a7d49f95`.

| Product | Build | Manifest SHA-256 | Middleware main SHA-256 | Factory module and source range |
| --- | --- | --- | --- | --- |
| Razer Viper 8Khz (145) | 2610141007 | `3ced4a361d5dd9c5600d1eed19dae38fb28fbc5e72a71db5224a69912441a87b` | `7e90b2f0e024da9e695525b224fd008a347e296b3b21ef776b12e27e940bf67b` | 20783 · `[143456,153824)` |
| Razer Cobra (163) | 2610140925 | `3083dbc795704b418f88dcd5c5bf4dcda6874d7b03d5a34be58b6cbf3adc87ef` | `d3a6c7df72a9e82c86dac4d083e5712078c77ad4cdb0243fc78ac6a04b60a78f` | 93868 · `[136713,164920)` |
| Razer DeathAdder V3 (178) | 2610140923 | `dae00510d5b18554dbd4be03d9aa72cdbc53736afea27b7b17384d6c1a51b134` | `3731842dafea7b4fb02cf93abcc1f44e74cf6907acc9980632048a45421f066c` | 20783 · `[143437,151709)` |
| Razer Viper V3 HyperSpeed (184) | 2611250618 | `a739d966ba091ea9bf72ebb26d1e7bbeb39cd7e44d0640d94c77700b02c9faef` | `6506a35ffb0160a7cd4d8688a5064b5474c74289cc2cc113a5143b9ea1024979` | 69427 · `[146675,151790)` |
| Razer DeathAdder V4 Pro (190) | 2611250613 | `3f754e2fbc8512b3a2d8f816c3fd57175fd099c795096bc502b6d3f091ec79f4` | `3dd52cd4348293d717bbfefdf489869d812c116ffa4c803d7a17d99e64b851f3` | 4638 · `[143818,149828)` |
| Razer Viper V4 Pro (229) | 2611250224 | `80f6b65e36a763baf995469f950fdacd91fe261d3476765ba17f94c8e8ed6c2a` | `88ef8bd90997d4aaa18508074f2e95ba99fb49dd7309d370a5a095e0b4b4969e` | 69427 · `[146213,152498)` |

## Measured saved behaviour

Each product’s original pinned configuration factories and startup dependencies, plus its renderer polling configuration, ran twice in independent offline Chromium contexts. The bridge was inert and physical USB operations were zero. Original middleware stage and polling setters were then executed with device application disabled. The original exporter generated profile documents with the original checksum.

| Product | DPI range | Step | Separate axes | Normal saved wired rates | Saved wireless rates |
| --- | --- | --- | --- | --- | --- |
| Viper 8Khz | 100–20000 | 50 | Yes | High | High |
| Cobra | 200–8500 | 100 | No | Standard | Absent |
| DeathAdder V3 | 100–30000 | 50 | Yes | High | Absent |
| Viper V3 HyperSpeed | 100–30000 | 50 | Yes | Standard | High |
| DeathAdder V4 Pro | 100–45000 | 1 | Yes | High | High |
| Viper V4 Pro | 100–50000 | 1 | Yes | High | High |

Standard rates are 125, 500 and 1000 Hz. High adds 2000, 4000 and 8000 Hz. The Viper 8Khz middleware factory additionally declares 5000 Hz, which the renderer excludes. Its stock export contains both polling fields set to 8000, although its factory declares no wireless receiver. Both stored values are preserved. The DeathAdder V3 renderer exposes the high rates and its original writer exported 8000 Hz. The Viper V3 HyperSpeed renderer exposes the additional wireless options for HyperPolling, with 8000 Hz gated by firmware 2.0.1.0; original saved exports at 4000 and 8000 both succeeded. Actual receiver compatibility and firmware behaviour remain unverified.

Cobra and Viper 8Khz stock profiles retain saved brightness. The four others omit it. The V4 models have a one-DPI renderer increment and original saved exports with stage five set to 44999/44998 and 49999/49998 respectively. Their original advanced setters also exported enabled rotation of −17 degrees and enabled in-game polling of wired 4000 and wireless 2000 Hz. The stock advanced fields were disabled, with rotation zero and both game rates 1000 Hz.

| Product | Renderer main SHA-256 | Polling module and range |
| --- | --- | --- |
| 145 | `7e4f81617c78022412a31e7838ef32c9482a5b04f69998be1a82238b13804d6d` | 1057 · `[94401,104160)` |
| 163 | `031c1d772a4b3b13dd7667f4675a12c7a5ead622b66c9a76cafff8d4ea053c9a` | 6625 · `[4287697,4314190)` |
| 178 | `116a1dbffb58118506f0072703338bc76742df53bbef6b3ff1732755274368ef` | 1057 · `[94890,104052)` |
| 184 | `9431a494283d3082af028b46e3dd30732ce4bd900724276ec048dc122067d0af` | 8193 · `[4370949,4375583)` |
| 190 | `7e6d570d74640d616f25e096bedb40b3eb726ee227d90d5fde15e829f0e7f5d8` | 8193 · `[4383393,4388914)` |
| 229 | `fd77d2c097d64e3dea846bbca9868903f472930c454070564bbd658f2b771bb0` | 8193 · `[4400256,4405735)` |

| Product | Middleware writer chunk SHA-256 | Export writer | DPI writer | Polling writer |
| --- | --- | --- | --- | --- |
| 145 | `d80f6f5040ba47ba1b275ed5bb9f6f4aaa1294307c8bbbc0fa5023a8389894e0` | `nn` · `[1584911,1586592)` | `mt` · `[1534754,1536681)` | `Nt` · `[1547662,1549756)` |
| 163 | `28c295a2f7e0ce33692c89877ac8bf5d39f10983a712ee541e3f5266fc927a22` | `nn` · `[1624266,1625947)` | `mt` · `[1574109,1576036)` | `Nt` · `[1587017,1589111)` |
| 178 | `09ddd732600772ab2adec7d9bece6e222667ba61ca81a47efa69e6da80a6b906` | `nn` · `[1584917,1586598)` | `mt` · `[1534760,1536687)` | `Nt` · `[1547668,1549762)` |
| 184 | `1adca4742024fd4d31b2df9b18dc6fe12d42addca263b779ea8fd5bfb22f0120` | `nn` · `[1582144,1583816)` | `mt` · `[1532395,1534303)` | `bt` · `[1545214,1547289)` |
| 190 | `192f3e8ecd83b52d2d7a50c7c2a5c8e1fa8714cc307b7e761571ff402c704d36` | `nn` · `[1586775,1588456)` | `mt` · `[1536618,1538545)` | `Nt` · `[1549526,1551620)` |
| 229 | `eb3f6464e65694e43bfdc5f48a8e2666ff587ce57e7fc566e75f42a7ca8aca80` | `Qt` · `[1573727,1575387)` | `vt` · `[1523489,1525391)` | `Dt` · `[1536241,1538314)` |

| Product | Rotation writer | Game polling writer |
| --- | --- | --- |
| 190 | `jo` · `[1673419,1673784)` | `Rt` · `[1551620,1552449)` |
| 229 | `Vo` · `[1660072,1660435)` | `Ot` · `[1538314,1539132)` |

## Native driver observations

The catalogue-listed native Windows installers were hash-verified and their x64 drivers extracted. The official Ghidra 12.1.4 provider passed readiness under REA using JDK 27. REA decompiled each PE entrypoint. This is static evidence of the investigated entry functions. Physical USB transport and firmware setting application remain pending.

| Product | Installer version and SHA-256 | Native driver SHA-256 | Entry | REA evidence |
| --- | --- | --- | --- | --- |
| 145 | 0.1.4.0 · `a511e0677763080ab9c03e0fb910191f9c41b9c201184f408f806dd53d11028e` | `268eab156e121dcc121038f49677c3367fe2395a49e71f5c9acdd1e96d486216` | `0x140001184` | `ev_e482082730afc7061c9991dedd00ec85494d2d6c508a384a91451f1555d53830` |
| 163 | 0.1.1.0 · `45b6891160eb7f63b95f0b533512a0f72ca4e20db4013bf832c4ee142c7c8fa8` | `856e41c476e295559f3612348839c9aa2f4fec9ce2355f2d4363e47a65493ebf` | `0x140007ae0` | `ev_0a74a7805430409653a3026e2ac5e74d0765a128e5eabfb9c1684b2e4a06a381` |
| 178 | 0.1.1.0 · `832d6ec41d90791b517c867e0fbb2838e26c16bf41711956694d8199ddffe70b` | `b35d9f6e63f835df9ac748b140b7780cb1a7a8ec9b5a4c4e92744d592b8118d2` | `0x140007ae0` | `ev_09a023fdc529cd8d1e7c214165aff5768ec973bd4cc4218fff28f391d3ce4aaf` |
| 184 | 23.0.1.0 · `87fb717bd5b1092c8a67446d30bb32a6693475b90782eb8e00509d6327773e51` | `c56ea96b2bca830f813ee234e5683c910719647f4efae97d03c67b7bfedfc398` | `0x140007ad0` | `ev_7f364bee96b09fa9595ce8df3044be49bb3004b6dd0a2407204924fb7854e502` |
| 190 | 24.0.0.0 · `385fe8f960dacb9031af1c707a27f95871a51c72f29740b3730d10edc54aa1d2` | `95d92dd4eb4949e42c23d9fe49a46b5db40be9fbe7646d4feaa6be0cf5bd5565` | `0x140007b40` | `ev_0c7d94577f1b8213f3cd46339e52867b1b0b1bb4cdb8f6647bb7647de0f411f3` |
| 229 | 25.0.0.0 · `2a9779bda9d1939ebfe80d9c388c2bdeaa4bb42679938b19ff230671e1e43e68` | `6382d79df8936d29e88819bc269550f1895fcf6c7ee59c06f3cbae167d773462` | `0x140007a40` | `ev_780a05842bf59222dc2bb1175df5bbbbdbf31bb2b2553fece0969d696228e4e1` |

## Retained runtime receipts

- `runtime-configs.json` · `fc66179d8a1ceade0e9001bc65dc8c6262458b3f0401c7c5eb2290d7d4dfa6dd`
- `runtime-polling-configs.json` · `82251645693d7049ba1bf4e2ce9f82b2a40ba7c05eb78b84e36826c479f1fd1e`
- `ui-polling-runtime.json` · `67606819040319dd1429364f5fecfa67ac692e0092db5735de7ffffd4a22cdca`
- `stock-profile-exports.json` · `3970979a9ce084330dd6169a8c1072e4f8addd1d4c9ed27a5e134dd144ea1a19`
- `changed-profile-exports.json` · `2503fa02aff1c7eafc6d84e7933a2a1c775c1e6f1c9da701b281ffb1316d827d`
- `high-rate-profile-exports.json` · `eb44e170c7447279d6b80ab5d9eab499045b669c7d111da96b9c7a978f49e740`
- `receiver-8k-profile-exports.json` · `2c81003ab49efca8b489deb12aa1093b9ae0adca30899411ecb24ea1f41edc7b`
- `advanced-profile-exports.json` · `8e198ed453d3c0a2b3f08d92897eb4a820d10cd8c2130556ca107a2cb9b1e076`

Razinux imports these measured fields into unassigned profiles, with model-specific DPI and rate limits and existing saved performance controls. The original generated profile documents form the Rust fixtures. DPI stage visibility, axes, standalone DPI, polling values, brightness, and applicable rotation and game polling survive the profile round trip. Device identity binding, lighting effects, firmware-specific transport, button assignments and other advanced device functions require further investigation. The runtime evidence used here is an isolated execution of the pinned factories and writers, and full Synapse process loading and physical-device equivalence remain pending.
