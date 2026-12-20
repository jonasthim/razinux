# Legacy and Pro mouse saved configurations

## Pinned reference

The six product middleware applications were acquired from the Razer catalogue on 20 December 2026. Each manifest matched the pinned catalogue byte for byte. Main scripts came from each manifest-associated index and the middleware startup chunks were resolved from the recovered webpack resolver. REA 6.7.0 analysed the exact configuration factory projections in evidence `ev_e48e457bde4869ee131bc6c4f5eb11fab306078a69c5777e3753fb19eb80ce4d`. The two middleware revision families were `1464a85119198ae06532cdc6ea662387e79cb99c` (Trinity) and `6292bb88f463040eb7707145d7a8da38b6badf92` (the other five).

| Product | Build | Manifest SHA-256 | Main SHA-256 | Factory module and source range |
| --- | --- | --- | --- | --- |
| Naga Trinity (103) | 2610140919 | `6904321660f13ca954fabb1736e1338c588d6880b632df8147ea202c32eab994` | `d668bcb497560ad7e7123fd711e30181f1aff106fcfd8260eea11783ec9b3e7e` | 9620 · `[226372,264035)` |
| Viper Ultimate (122) | 2611250618 | `5f877025c0bb1f2ba9658340cbba9de5840b609d7486102f96d24b854b0e601a` | `0c2231f4fbbcfdfc66dfd45545a375a4778cc77279962ab5e2478d977d2659e7` | 20783 · `[136486,147199)` |
| DeathAdder V2 Pro (124) | 2611250617 | `0160f15e31f847e9049bba0c24b8af85b8dd14c7e8f59d698905e944d3d48364` | `5c70b208c06f91053cd3e6246c139bb2a3d05cfbf27b8b7bbe5f94a90f1dd9ba` | 3298 · `[146142,156207)` |
| Viper V2 Pro (165) | 2611250731 | `1126d7e373227b856d1823dccaf43cc856d1e76df2ff5b58c7f5f58aacccc419` | `e0b94ed557423516182f52ee8ca26b5c09397643c5535678e2bb8c1e910e4984` | 4638 · `[137017,142906)` |
| Basilisk V3 Pro (170) | 2611250617 | `635deed378d1bede631925353db2caddbb56c74e6b72b36918e10cd543b0a5e8` | `653cb05e9c6d5f25a2afccc711958f192820e91f39445a8ba86afd20d3eac8a9` | 3298 · `[226348,239261)` |
| Basilisk V3 X HyperSpeed (185) | 2611250617 | `c80cb34f932cb03068146f7eb894a1073b81e1562b8bbb3ac1007de2f369878f` | `5ece97b943237a78b80b57af8d4187d2f0f986e8b3546b959033d5b811b6aa3f` | 23842 · `[146874,157036)` |

## Measured saved behaviour

Two independent offline Chromium executions per product loaded the original selected middleware module factories and their startup dependencies. The Electron bridge was inert and each browser context had network requests blocked. Each returned the same configuration. These are measurements of executed reference JavaScript under the instrumented environment, with zero physical device operations.

| Product | DPI range | Step | Separate axes | Polling fields in the default export |
| --- | --- | --- | --- | --- |
| Naga Trinity | 100–16000 | 50 | Yes | Wired only |
| Viper Ultimate | 100–20000 | 50 | Yes | Wired and wireless |
| DeathAdder V2 Pro | 100–20000 | 50 | Yes | Wired and wireless |
| Viper V2 Pro | 100–30000 | 50 | Yes | Wired and wireless |
| Basilisk V3 Pro | 100–30000 | 50 | Yes | Wired and wireless |
| Basilisk V3 X HyperSpeed | 100–18000 | 50 | No | Wired and wireless |

All six factories declare 125, 500 and 1000 Hz. Higher rates presented via optional receivers need a distinct reference capture. The default profile and original export handler were executed twice for each product, using its own original checksum function. For each changed export, the original DPI stage writer hid stage 2, selected stage 5 and retained the independent axes where supported. The original polling writer saved wired 500 Hz and, where present, wireless 125 Hz. The standalone DPI remained the original value. The original writer then exported the resulting profile. The setter replay disabled the device application path.

REA evidence `ev_4176db4ff534568e1593870ced37b1a557289fe2a74b1b09612de173650dd835` covers the profile export, stage and polling writers. The source ranges in the pinned middleware chunks are half-open offsets.

| Product | Chunk SHA-256 | Export writer | DPI writer | Polling writer |
| --- | --- | --- | --- | --- | --- |
| 103 | `055a41847e8e47d68aed1f3e50bdd8d7258be8e5df8cf29e331c1689b90710bc` | `nn` · `[1573951,1575623)` | `gt` · `[1524202,1526110)` | `Nt` · `[1537021,1539096)` |
| 122 | `9427304230cbe941604fb5606daa63e668b681f3e90ca5597349cfe22b6727b9` | `nn` · `[1625659,1627334)` | `mt` · `[1575880,1577789)` | `Nt` · `[1588701,1590777)` |
| 124 | `114230c15c2df484af2ae244d8652b07031eecbe2793250489e2fe6ed78b65fc` | `nn` · `[1582169,1583841)` | `mt` · `[1532420,1534328)` | `bt` · `[1545239,1547314)` |
| 165 | `3aac28d890151472392576e2638153189c3245997f6d6e3c21510c5d94ccb79a` | `nn` · `[1625285,1626966)` | `mt` · `[1575128,1577055)` | `Nt` · `[1588036,1590130)` |
| 170 | `fc0ef85ef10309546cf455d8d12a9d8c66d312dec25289a4d21d85159e28bc8e` | `nn` · `[1574679,1576351)` | `gt` · `[1524930,1526838)` | `Nt` · `[1537749,1539824)` |
| 185 | `ff8948de4757cb07b47747f49c7504d5807e24a83bab75d950a852074b552fe4` | `nn` · `[1586576,1588257)` | `mt` · `[1536419,1538346)` | `Nt` · `[1549327,1551421)` |

The complete local receipts are identified by their SHA-256 hashes. The Rust fixtures are generated profile documents from the original middleware, containing the default or edited settings.

- `runtime-configs.json` · `f13a6f9c744fd17db38f0d0ed9c14eb2dddf1fee84e33ee0b97c139f996aae11`
- `runtime-polling-configs.json` · `3c666f03b4ff435b2d33dbc39c6c6abc6de1aa8432f1576bb368a78b74446c26`
- `stock-profile-exports.json` · `38db2555698d8ecdee030d20489fe3c042819bb996ae8bd741006966a35c6a11`
- `changed-profile-exports.json` · `56187ba3f200587f3c3e5e9ebd3d88358a6c74dac03316c735c346c64b26a960`

The profile export does not contain a wireless polling field for Naga Trinity. Razinux represents that as absence and hides the wireless rate control. It preserves the two independently exported polling values for the other five products. The model-specific DPI limits, visible stage bank, independent axis preferences, separate direct DPI and standard rates drive the existing saved settings editor. Brightness from the stock/export payload is retained for products that expose it. The Viper V2 Pro stock profile omits brightness.

The pinned UI main files were also acquired through their indexes. Static inspection finds per-stage X/Y toggles in the renderer source and product-specific `supportXYDPI` declarations. The current reference process has yet to confirm loading and exercising these exact renderer assets, so the profile support above uses the measured middleware exports as its evidence.

## Windows driver investigation

The catalogue-listed driver installers were verified against manifest SHA-256 values before extracting their x64 drivers. REA with the configured official Ghidra 12.1.4 provider decompiled the native PE entrypoints. These static driver observations establish the investigated binary identity and entry function only. Transport, device settings commands and physical firmware behaviour require additional evidence.

| Driver (installer version) | Driver SHA-256 | Entry address | REA evidence |
| --- | --- | --- | --- |
| RzDev_0067.sys (0.1.2.0) | `37c429735299f1d668c4dbd63060687baadeca03fdfaf18f71fa278dd67cc5c5` | `0x140001184` | `ev_c3c22fdbcca549da83182dc041fd5ab670a368ab7cc304716d75ea821616d51e` |
| RzDev_007a.sys (0.1.2.0) | `b291079cdfcf5bb47bc2190fb74b21dc6a895334726b7d6e743f325d9f2187b8` | `0x140001184` | `ev_0116dd7266dc747fbe83d9659980468f5e4567616700d49756917314977e30e3` |
| RzDev_007c.sys (0.1.5.0) | `3d128f541fbc56a840c7c9e92fcb3c73bec43ee6dcac88b469e4f99b2ce7c2fc` | `0x140001184` | `ev_22fe3e64beb7063f0b977a3fdadfc8039cf13d75893de0ce1d97f183c5e23e14` |
| RzDev_008e.sys (0.1.2.0) | `b8e34343b985f1cc17cc222ed840484682a7903c950e485cd0e98ba79d02fe35` | `0x140001184` | `ev_f1e456d547408f6d2780ef02698d374e5df6d3a1fcff021c576847e6866882b4` |
| RzDev_00a5.sys (0.1.2.0) | `f454a8f34e62d37b804743a4bcbf4a249a8b2b465792624093273e7135c38ad5` | `0x140007ae0` | `ev_b4b6d40aa88cfb9ecab5c9f348a3f294dd727a85b23c994085ceddbf948447f2` |
| RzDev_00aa.sys (0.1.1.0) | `6fe42b063dd6cee06aba68cf78ef775375cbfd9c17102babb0e0db4b9291ebd3` | `0x140007ae0` | `ev_ecbadea41dda68dcba724cb6410830e5c738eeb9ba793ada33ef785389f0d514` |
| RzDev_00ac.sys (0.1.1.0) | `2fab6d7d2ec5ee3859989bfda7a9d9cfbd582ca412aa2fac83faa16ff4c9fcf2` | `0x140008470` | `ev_7a972f65221140be410857e1c4121589e9881cdf7d79bced2efba819945d133c` |
| RzDev_00b9.sys (0.1.1.0) | `d107ed26dec391c0d26db6ae525ad15dd0fac20cfadeb25cf26f460d7dfebc0c` | `0x140007ae0` | `ev_fc71c383e2ac16a6fa0d132c6423c8932dd9d629a2cac143a8475105caf22231` |
| RzDev_00ba.sys (0.1.1.0) | `9e2385735bd7daae5e7e84964868555c06a56e7dd8194165742acda2c3781ef3` | `0x140008470` | `ev_a884c1107b5751d3a848d31173352ed16b8410a7e5b7ab1ee01b8a49c6a76e3a` |

## Implementation scope

Import from Profiles or use `razinux prepare-synapse4-legacy-pro-mouse SOURCE PROFILE_NUMBER`. The unassigned profiles expose saved performance editing using the existing Razinux controls. The workspace validates the model-specific fields and retains the exact stage and standalone DPI values. The saved assignment count reports rows skipped from the original file. Saved assignment editing for Viper Ultimate, DeathAdder V2 Pro and Viper V2 Pro is documented in [the button investigation](legacy-pro-mouse-buttons.md). Basilisk V3 Pro and V3 X HyperSpeed saved assignment editing is documented in [their button investigation](basilisk-pro-buttons.md). Naga Trinity saved sideplate assignments are documented in [its three-panel investigation](trinity-saved-sideplates.md). Physical sideplate detection, additional Basilisk V3 X BossKey behaviour, lighting effects, power, wheel preferences, additional polling modes and hardware read/write paths remain pending. The imported profile can be saved and reopened without a connected device, and there is no physical target assignment for these six models.
