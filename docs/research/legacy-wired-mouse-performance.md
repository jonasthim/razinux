# Legacy wired mouse saved performance

On 20 December 2026 the official Razer middleware and UI manifests and their startup scripts were acquired for ten catalogue products. Nine middleware manifests matched the previous pinned index. Product 152 (DeathAdder Essential) changed to build 2611260603 at SHA-256 `371542bb2990dfdd97633660a6e163644d788b4aad9da1e9748f169b5768300e`, replacing the earlier pinned build 2610140917. The latest artifact was used for this investigation. The manifest-declared normal driver installers were acquired and individually checked against the vendor-declared SHA-256 and size. Driver and firmware equivalence remain pending.

REA 6.7.0 analysed the original product configuration factories (`ev_2a61804d0724bdfc255c5cf2076d687a3de776cb3178c27baab655770327c166`), the selected renderer control classes (`ev_79c20db760cd9ee74be65913a592fb0223b1fdf52ea4bb4923fdcf1c18b916c4`) and the selected middleware storage and export writers (`ev_d38d9677e943b0d978c35b0fb173c7051fe5dfaf7ade54d4c1843e9d339a1042`). All source ranges below use UTF-16 code units with exclusive ends.

| Product | Middleware build | Main SHA-256 | Factory ID and source range |
| --- | --- | --- | --- |
| 70 · Razer Mamba Elite | 2610290552 | `97f37bcbc1e40a05989c9029d996131069baba4ecddc669e940c0663d93a1436` | 47277 · `[136538,146662)` |
| 92 · Razer Deathadder Elite | 2610160536 | `963583d84899559e6aba9da4e2f0fd13e7cf54bccb00e0f122ccf43576f4f4e6` | 46591 · `[137045,165129)` |
| 108 · Razer Mamba Elite | 2610140919 | `f7da5d0c8b0f42ff7048bc6a60c08017997ff7208381a96b0954490402393a81` | 63549 · `[226334,256455)` |
| 110 · Razer DeathAdder Essential | 2610140919 | `279beab0ed6d0c6b4f394d5853b3afe1938af6c77cd6b2b1c6f5da5bbfab3db0` | 21503 · `[137020,139457)` |
| 113 · Razer DeathAdder Essential | 2610140919 | `73b5b29a979000c25bbd1fbd33cf285d20718608e0e857ac7770a3a8395e7e76` | 21503 · `[136449,138934)` |
| 120 · Razer Viper | 2610140919 | `42f5bc87cd9d4d500887bda82cdb782dcfd8d2d008e386a9ff8ea9279893649f` | 86030 · `[136486,167012)` |
| 132 · RAZER DEATHADDER V2 | 2610140919 | `07dff7f2e57c3f85fd318c6b5054aded5318cb3bb04e818f456de729180e68ff` | 77463 · `[138047,150066)` |
| 133 · Razer Basilisk V2 | 2610140919 | `4bf70d68fa615e2b15b3107c66db1c8afd422f4700f78ce579ad0ad8f6b2f257` | 20783 · `[239105,250367)` |
| 150 · RAZER NAGA X | 2610140921 | `1c2a1789332ab90fd174e0d6d59219199b4ec637d9cf246301f49ca624a80659` | 9620 · `[145838,178387)` |
| 152 · Razer DeathAdder Essential | 2611260603 | `a435c4e639666320fe297c51421a995c7cf6b8cbc6a1392d3c2314c48acf9eab` | 26061 · `[63924,68587)` |

## Renderer controls and isolated observations

The original product configuration factories, renderer control constructors and rendering functions were run twice each in isolated offline Chromium. Presentation components returned their properties through an inert JSX boundary. The original polling option handler emitted each available option; the original DPI stage controls emitted the stage index, changed X and Y values and visibility toggle. No device or firmware was attached. The actual renderer controls determine the saved-profile editing scope below.

| Product | Rendered DPI min–max / step | Separate axis toggle | Wired polling options |
| --- | --- | --- | --- |
| 70 | 100–16000 / 1 | Yes | 125, 500, 1000 |
| 92 | 100–16000 / 50 | Yes | 125, 500, 1000 |
| 108 | 100–16000 / 50 | Yes | 125, 500, 1000 |
| 110 | 200–6400 / 100 | No | 500, 1000 |
| 113 | 200–6400 / 100 | No | 500, 1000 |
| 120 | 100–16000 / 50 | Yes | 125, 500, 1000 |
| 132 | 100–20000 / 50 | Yes | 125, 500, 1000 |
| 133 | 100–20000 / 50 | Yes | 125, 500, 1000 |
| 150 | 100–18000 / 100 | No | 125, 500, 1000 |
| 152 | 200–6400 / 100 | No | 125, 500, 1000 |

These observed renderer controls differ from several middleware declarations. The Mamba Elite product 70 allows single-DPI increments in the original UI despite the middleware configuration declaring step 50. Product 108 exposes step 50. DeathAdder Elite product 92 has an independent axis toggle despite the middleware configuration disabling that property. Naga X product 150 has a coupled axis control and step 100 while the middleware declares independent axes and step 50. Product 152 offers 125 Hz in the original renderer, unlike 110 and 113. The original writer subsequently retained the fine increments, axis settings and 125 Hz selection where they were authored. Razinux retains the source catalogue ID to choose the evidenced saved capability domain. Hardware capability and firmware application for these discrepancies remain unverified.

| Product | UI main SHA-256 | Polling constructor body | DPI stage render |
| --- | --- | --- | --- |
| 70 | `59a4b60e377bc25eb95727e6b86883f4e90718dadb464b23a6e7319b41f70384` | `[4887784,4892896)` | `[4872187,4873410)` |
| 92 | `6cce76e22146a92c87cfddc86ce9a9dae691d0d00555b119c7055a1123325618` | `[5208623,5213735)` | `[5193072,5194295)` |
| 108 | `2cbdf99cd8a643227322bb50121e5a1feabfcdfafd727bb9d46157865e39a88f` | `[4898989,4904101)` | `[4883392,4884615)` |
| 110 | `852cbbda238530b5960f56fcd1f5db9421de1864b5b15470826ee817992be98c` | `[5004813,5009925)` | `[4989247,4990470)` |
| 113 | `e5fce56e7314132c938502424eb625c111dfea9e722b5444954f8454aa94dddd` | `[5009294,5014406)` | `[4993728,4994951)` |
| 120 | `60445c14aee900599b441de402ffb61946ffa5090085470ff160bb2206a922c8` | `[4935648,4940760)` | `[4920051,4921274)` |
| 132 | `6125a150375050423cd8247df19a120cbd411f6d8adc692f98c657fc9b3e6ba2` | `[4990688,4995800)` | `[4975105,4976328)` |
| 133 | `8c08072af6ab68efde74c506e76868beadb27dcecf801b865847dc0eeeec47df` | `[4886338,4891450)` | `[4870741,4871964)` |
| 150 | `6bcf1f2563b504678f6a7b2b3189ce557c38047a2fb92f4e18adff2c43f0fe22` | `[5032520,5037632)` | `[5016948,5018171)` |
| 152 | `28d3d917563557ba81788233f8fa9faf70a980f211cce9ed81674d21791e3536` | `[5012572,5017684)` | `[4997006,4998229)` |

## Saved middleware authoring

The original profile writer exported the stock configuration twice per product. The isolated renderer action values were then passed to the original middleware DPI and polling storage handlers, followed by the original export writer and checksum implementation. For each product, the second stage became hidden, the fifth stage became active, and the original UI authored the upper-range X value, with Y enabled when available. The standalone DPI value, brightness and other fields were kept. The product 152 run selected 125 Hz and the other runs selected an available different rate. All 20 stock and edited exports were reproduced in separate contexts and retained as Rust fixtures.

| Product | Core chunk SHA-256 | DPI writer | Polling writer | Export writer |
| --- | --- | --- | --- | --- |
| 70 | `0988a42b5e21c4fee936c8e29535b53d4277680caa646fde6b5989bbaa50b233` | `mt` · `[1571748,1573657)` | `Nt` · `[1584569,1586645)` | `nn` · `[1621527,1623202)` |
| 92 | `fce6f199f9e1897227be5a47f7326eef86fd23d5a5720f6d340aa16e3fa68d1f` | `mt` · `[1570627,1572536)` | `Nt` · `[1583448,1585524)` | `nn` · `[1620406,1622081)` |
| 108 | `65cc1fb4171008a45b1a3c091f18282d5faf595de7e86d072336ea13c66dcdd0` | `gt` · `[1523827,1525735)` | `Nt` · `[1536646,1538721)` | `nn` · `[1573576,1575248)` |
| 110 | `8119510b373c18bd59945d504079a7b6888ba1aeaa9a5a34bd745a8de3c8803d` | `mt` · `[1578731,1580658)` | `Nt` · `[1591639,1593733)` | `nn` · `[1628888,1630569)` |
| 113 | `a57864559f3b0c8f456fbf7b51fdb2bcdea6f3935de04c37074fb048476433e5` | `mt` · `[1572097,1574006)` | `Nt` · `[1584918,1586994)` | `nn` · `[1621876,1623551)` |
| 120 | `3a794ea66f39cbe89894c8d3d2f774356b85b4a874b288bbf344e4c776733fc2` | `mt` · `[1574252,1576161)` | `Nt` · `[1587073,1589149)` | `nn` · `[1624031,1625706)` |
| 132 | `565f716ecd2bcbe66cbf043cb150ea6f429a852b7c47d09bd3bf24e4f50cabb5` | `mt` · `[1570776,1572703)` | `Nt` · `[1583684,1585778)` | `nn` · `[1620933,1622614)` |
| 133 | `77fbc9f55d941b6e2fa012511833b7d083da68bf20ce9026a9a1d3f8386933f7` | `gt` · `[1554794,1556703)` | `Nt` · `[1567615,1569691)` | `nn` · `[1604573,1606248)` |
| 150 | `de002b854e59e551a968d1f56d7ded4526770baa5938515b7f8d24985fd03bca` | `mt` · `[1530172,1532080)` | `bt` · `[1542991,1545066)` | `nn` · `[1579921,1581593)` |
| 152 | `0a125d2091cb383c0ecb74e4a53961da1b14e4607e803eb32b43ac19a1c3977a` | `mt` · `[572653,574561)` | `bt` · `[585472,587547)` | `nn` · `[622402,624074)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `545a4ff76c038c1402bc4d1b5b22623a9c5c57d89078e38cf31023b4eb9398fe` |
| `ui-controls-runtime.json` | `7812555b6c65d65927a90e15ee39b35b5c88accda9ad15db56c6fb5ff95b4d9a` |
| `stock-profile-exports.json` | `23477b06a383d6c8ff1fe6cd27e9465ba0aca524510c7f7a9d9d25928f3ca827` |
| `editor-profile-exports.json` | `ab4a55f403bde4a0c3d67728d6095ceebbdaadaf6ae27f59c4f0f9026a106178` |

Razinux imports the saved DPI stage bank, active position, stored polling, independent axes where observed, and stored brightness. The existing saved Performance editor uses the measured model-specific limits. Assignment import counts omitted mappings. Device capabilities, firmware write commands, HID identity and connected-device application for these models require separate runtime evidence.

## Independent Linux saved editor checks

The local Rust desktop and resident ran under Xvfb with no device interfaces and a private workspace. Each exported profile retained its source product, hidden stage two, available model-specific polling rates and unassigned state. The desktop staged a different available wired polling rate and selected stage three, saved only those two fields, then restarted the private resident and compared the persisted workspace.

| Product | Local desktop receipt SHA-256 |
| --- | --- |
| 70 | `5b81530312b1b63fd8b10a97f5a619a211e575e8fed1c480d75ad19e7043911d` |
| 92 | `bbea2960ee70875998eb6780e1ad61d70cfad0284c4092be50f9293fb1e0845f` |
| 108 | `dc1bb2b05f764af08d8e0be08b22d501abbeca6639bb2e641e85baade94d9a93` |
| 110 | `2600d75c5bd5a710a1d1037cafb66f0cc86750ef634a7a933b0aa8da0d6c1ccc` |
| 113 | `1b6ba21c3369a44178ef72377b29e5aaefdcc80d4f2c0cba50bd99d906cbe277` |
| 120 | `1118c70ba94022b5c10af2835e5bfd5a244698d3892bce7a7788f08b82e53ac7` |
| 132 | `307064a20ed811b6344b607db01bf17549c02e76cda78c1ac5e6ff22a5340a64` |
| 133 | `7e463ff78422214b26a34a682150f6849bb316b4d5fe9e45244c1de839106d4b` |
| 150 | `0ee5143b5542b739c7fad9f77541245a5e9198c1f2f4e18aa311e7bf1fc61561` |
| 152 | `b2caebd292b7033445e850eaa268a9e8f6256273256b7e81ab521a542da79a02` |
