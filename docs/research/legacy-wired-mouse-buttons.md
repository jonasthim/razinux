# Legacy wired mouse saved buttons

The same ten pinned Razer product variants and current reference manifests from [legacy wired mouse performance](legacy-wired-mouse-performance.md) were used. The pinned renderer factory at module 1368 produced the original group and input IDs, default labels and assignment choices for every button. The original lazy module resolver selected each Mouse, Keyboard, HyperShift, Disable, Media, Sensitivity, Macro and Switch Profile editor, and the downloaded original chunks were hash-matched before invocation.

REA 6.7.0 recorded the original layout, editor authors and middleware writer projections as `ev_db4c5e64a5d1316712abcdd40fb342a09c18f0976b6aa4116dfd65b0b61089bf`. The original renderer's public helpers were executed twice in isolated Chromium. They authored mouse repeat, keyboard chord, paired layer hold, disable, media, sensitivity cycle, relative profile navigation and linked macro values. The actual per-input function lists and macro playback choices are retained. The Mamba Elite product 70 scroll inputs exclude macro assignment; the other nine expose once, repeat and queue on scroll inputs. Turbo eligibility follows the measured renderer result, including the Viper and Naga X sensitivity-cycle restrictions.

| Product | Visible inputs per layer | Renderer SHA-256 | Layout module source range | Middleware mapping writer source range |
| --- | --- | --- | --- | --- |
| 70 | 11 | `59a4b60e377bc25eb95727e6b86883f4e90718dadb464b23a6e7319b41f70384` | `[105874,110742)` | `Ht` · `[1594055,1598386)` |
| 92 | 9 | `6cce76e22146a92c87cfddc86ce9a9dae691d0d00555b119c7055a1123325618` | `[132827,136769)` | `Ht` · `[1592934,1597265)` |
| 108 | 12 | `2cbdf99cd8a643227322bb50121e5a1feabfcdfafd727bb9d46157865e39a88f` | `[134871,140240)` | `Kt` · `[1546127,1550458)` |
| 110 | 7 | `852cbbda238530b5960f56fcd1f5db9421de1864b5b15470826ee817992be98c` | `[104493,107497)` | `Ht` · `[1601233,1605591)` |
| 113 | 7 | `e5fce56e7314132c938502424eb625c111dfea9e722b5444954f8454aa94dddd` | `[105548,108552)` | `Ht` · `[1594404,1598735)` |
| 120 | 10 | `60445c14aee900599b441de402ffb61946ffa5090085470ff160bb2206a922c8` | `[137586,141979)` | `Ht` · `[1596559,1600890)` |
| 132 | 10 | `6125a150375050423cd8247df19a120cbd411f6d8adc692f98c657fc9b3e6ba2` | `[115619,120031)` | `Ht` · `[1593278,1597636)` |
| 133 | 13 | `8c08072af6ab68efde74c506e76868beadb27dcecf801b865847dc0eeeec47df` | `[118484,124314)` | `Ht` · `[1577101,1581432)` |
| 150 | 18 | `6bcf1f2563b504678f6a7b2b3189ce557c38047a2fb92f4e18adff2c43f0fe22` | `[123768,132723)` | `Kt` · `[1552472,1556803)` |
| 152 | 7 | `28d3d917563557ba81788233f8fa9faf70a980f211cce9ed81674d21791e3536` | `[104505,107509)` | `xt` · `[594953,599284)` |

The original middleware default mapping factories were also executed. Product 70 exposes wheel tilt but no visible underside profile button. Product 108 exposes the profile button and reversed tilt scroll defaults; product 133 uses forward tilt-to-scroll-up and an 800 DPI clutch. The Naga X groups six top inputs and twelve fixed side buttons, using the original middleware side selector 1 and `12ButtonSide` bank. The complete default and authoring outputs were retained; unsupported assignment types are not silently presented as working controls.

| Runtime evidence | SHA-256 |
| --- | --- |
| `button-layouts.json` | `aba0b3215956f5915db595650a831fefbd5d2db8c9ca925f58bd35b261b17f98` |
| `legacy-button-options.json` | `c3974df01661dfe7a164c5035499ea38303ce8a27c30fe18b868ddf03eef33c1` |
| `legacy-button-profile-exports.json` | `504e0f641f22fc4468dd994de93f2936c10b9f4c343540d0b8f99c99f839d39a` |
| `lazy-button-acquisition.json` | `5343dcf158bb7c838fa6eb09858d2232b328f3e81854e1a8578510175593b92f` |
| `modern-profile-switch-acquisition.json` | `0092d0beed86b247f0c368ceb26eab29b55dbdda5ef920fea86505901df6ccd8` |

The product 113 export uses the previously recovered locale device name from the original profile-export replay. The writer exports were checksum-verified and reproduced in two contexts for each product. The Naga X original writer admitted the top and side group independently. The final ten profiles are retained as Linux Rust fixtures.

## Original editor author locations

Each row records the exact downloaded original chunk and the `saveMapping` function source range. The earlier product investigation records the middleware artifact and core chunk SHA-256 for each product.

| Product | Editor | SHA-256 | Module and author range |
| --- | --- | --- | --- |
| 70 | disable | `25f69d2fc5a2faa78c9fdcfa01cff5d1e96c0dcdb760ee4350888fd7732ee8c0` | `6764` · `[706,879)` |
| 70 | hyper | `f7458fc93ee10866b83e88b609bea0e4cec06768e6f7d2149b6abfc11fd2973e` | `4918` · `[725,989)` |
| 70 | keyboard | `8483c6f50dd3e6ae16ef41dde07cba11b17d603c3d578421f65defd0c542e538` | `6223` · `[6299,6992)` |
| 70 | macro | `6e12dd5b8ceedc3ee352ac32ec72e27bdb0e777f925d44f46618903b71496173` | `2508` · `[4499,4705)` |
| 70 | media | `881f237f3d963ece0437a53b693e7b020c49122e51e9c9499c7d3c7b050ad94b` | `7068` · `[2090,2301)` |
| 70 | mouse | `751124e4893dd10e1b464889a08011f58bfa097fba60de952d6db8e115f61648` | `9119` · `[4933,5232)` |
| 70 | sensitivity | `5427e6b2ff0b371cda77ba142cbd7084fc493624074522adcf4c824ef4bb1b30` | `6903` · `[3920,4098)` |
| 70 | switchprofile | `e4889a3b21ab1c12eb2bb9a709a203072a9846c6ab4e457983dd44d1052dc025` | `8361` · `[3788,3977)` |
| 92 | disable | `e87fca28cee2075d3f0d96d9e2de63c32e04f27491215df42a221ce63697e9e2` | `6764` · `[734,907)` |
| 92 | hyper | `3ed4e02b0206ccc37c8737b6efec937759cdf64fde7c402b214838f6e250d44f` | `4918` · `[753,1017)` |
| 92 | keyboard | `ae278f671da2875feb97d4bb0d388e190b1f2e8dd4831fbc77da9c6d9754a4b1` | `6223` · `[6326,7019)` |
| 92 | macro | `68d5976c4fc35b160c5d10f33b46f848a0027ce2a5ef2f69d0b7592f2b3af0ae` | `2508` · `[4526,4732)` |
| 92 | media | `f93c1c186a5efbb5c415a962340fe852ab964dc7d4f2ccbdec553d92d90d6f30` | `7068` · `[2117,2328)` |
| 92 | mouse | `e269ff09f64cb110fcd1b75a089f2431a453ad6b1144ac5fc521f701a72cba90` | `9119` · `[4959,5258)` |
| 92 | sensitivity | `8e5e1c573eec3279a860b6887adae24544ccc1a2aeffa73c411b6ea072358365` | `6903` · `[3946,4124)` |
| 92 | switchprofile | `8d38b5b5e2352253474bccc836d253e97943a59701260b28c7b713ce92d8119b` | `8361` · `[3815,4004)` |
| 108 | disable | `dbad917a105a456d7df82eb196717422024a9050ab30023d729e4ca7aba2c2a5` | `6764` · `[728,901)` |
| 108 | hyper | `d8d24015b5345ae3c85eb3e210c69ddc5bf4e6399ddbfa2d9b4243305daa9106` | `4918` · `[747,1011)` |
| 108 | keyboard | `ba1937818b0e60d6bb2d370afc52d8f15e91ca70f7e592740da9f2c04db5936a` | `6223` · `[6318,7011)` |
| 108 | macro | `c1249d5f76191baa31917c2b3f6a039ec5d3203f95a76e2629c81a5490c51c13` | `2508` · `[4518,4724)` |
| 108 | media | `df7fd3ee80c23f9e7d08ea9935ebed89c3f3ef9b306ab63cc873234ebd65fc17` | `7068` · `[2109,2320)` |
| 108 | mouse | `0e93aaf8fec4a2b8e0ad79e365a9e68f514592dc90ddb163113465645ed30fed` | `9119` · `[4949,5248)` |
| 108 | sensitivity | `9edbe5692608714746d0e79f6404f35f882ee98cfca2a3d78393b3e952f9de9a` | `6903` · `[3936,4114)` |
| 108 | switchprofile | `7d4fda89d19a71aadc92838d50ba298230d955232a1d0d8d843e1c94db468a86` | `8361` · `[3807,3996)` |
| 110 | disable | `834f7815726f3c5a5e097fdaf4e721301cbcd7dfa126a15d2993c254d21a1edc` | `6764` · `[723,896)` |
| 110 | hyper | `27ee9b243d81e018d4c056e320c7c61e2f7d02d3bde4a3bc900009d302002d8d` | `4918` · `[742,1006)` |
| 110 | keyboard | `9243fa12ed2d412eef3334264a0c1f5f4d0814493f08b181bd940d4495eef3cb` | `6223` · `[6315,7008)` |
| 110 | macro | `18666681759f76296575cb6038dd6fdcfc03b3356bb2f7139c2b05fd13e566f8` | `2508` · `[4516,4722)` |
| 110 | media | `1dc1ff07678037aaa7b3c06698d0c8eb2e2b0f537279ffab0ecc4ce38fa0781d` | `7068` · `[2107,2318)` |
| 110 | mouse | `384534103dcb112694f82920539bc12c7a22837380e921841e4c6735140f409f` | `9119` · `[4950,5249)` |
| 110 | sensitivity | `72a6909b7e2644875543d0cc99bafce1de836fb1fe38fb3cf41ce43fec075b97` | `6903` · `[3937,4115)` |
| 110 | switchprofile | `72c47c577a983b2d700b19b66922e7f41989e5188063b7545b91b86e7667afcd` | `8361` · `[3805,3994)` |
| 113 | disable | `9ddd3a564cfa10e2b9d1d5b2552237fc1a3fdf286d108031a8f46071d2e25e9a` | `6764` · `[724,897)` |
| 113 | hyper | `f046650dfd487bee890aa9422ee5bf0eeac13ea3b83d14f89d04c4cfaa4a8477` | `4918` · `[743,1007)` |
| 113 | keyboard | `4c08759547d2f1d5218f82e62641e4d3110cf271b6905b30d75ddd12d7814e82` | `6223` · `[6317,7010)` |
| 113 | macro | `1e1d6c84c3e549f15ce6ad7d72801f2a4ee171ecf2ae6b9b57825ab5d271704d` | `2508` · `[4517,4723)` |
| 113 | media | `b9ab5bfc698f7bc0549bebaeec493271424e133ab68633c68cce0f15a4d3a67f` | `7068` · `[2108,2319)` |
| 113 | mouse | `21309b65c1216cb1308280d3f88f4b3dd4a27fa9c71095768967f1c72b833a15` | `9119` · `[4951,5250)` |
| 113 | sensitivity | `13aff59a46a2015a526d0d59ece2a5f7bae0c4055a8b8f5aaf55975550de7809` | `6903` · `[3938,4116)` |
| 113 | switchprofile | `0587a353cf975192b13cc5ca51dfcbafdb366f4960b2589c8ecda98e91cefebe` | `8361` · `[3806,3995)` |
| 120 | disable | `92ffd879810d2d73575048cdef2b64fd2da1bf184d96bf4eafdf9396bc5a724e` | `6764` · `[712,885)` |
| 120 | hyper | `992f8b99d90546c0356cc2f3eae971f8f4c393efcaa2bdc6826259a6dd1882d3` | `4918` · `[731,995)` |
| 120 | keyboard | `04878f4c093c5dbea425599d3a443b5d1a84559e2a2f1d78c2f25f523adfbd80` | `6223` · `[6302,6995)` |
| 120 | macro | `9b0b24fd480791dc5633e7264411b3df708e26401bc22e681c1fce571672793f` | `2508` · `[4502,4708)` |
| 120 | media | `6c2aff897e90acb856cd44f2e3d798d55823c3e9c0ef8190edfaa142a037c1c8` | `7068` · `[2093,2304)` |
| 120 | mouse | `a1c9326200c572c75380dff742e342da2c0484ff3c0049d1186a092d86e70327` | `9119` · `[4933,5232)` |
| 120 | sensitivity | `3f386a37571eaffd4913e07b56c474eac599ccdbb8e2cf96185889e79596a545` | `6903` · `[3920,4098)` |
| 120 | switchprofile | `84e59bb469ff26348198c7c0e88b95c80e96dd6b21324b68cc8d3020fe416905` | `8361` · `[3791,3980)` |
| 132 | disable | `ecb73f4f47ae25742ed32e8fd2e7a151d9efb9f698d422c0c9f430c16e150012` | `6764` · `[724,897)` |
| 132 | hyper | `a9c14a17a85d1f738a6a0fdd9cee01ca7be49c963eae1a7f4936c9fed95444f9` | `4918` · `[743,1007)` |
| 132 | keyboard | `138c68fb35192ee1d348cbfec3ce339fc5297b57a04a62659103b0e0a6fd7562` | `6223` · `[6317,7010)` |
| 132 | macro | `5ba5aca4b8d956a5b0501642ea723076f944bea8af94130ae35e930254158b05` | `2508` · `[4517,4723)` |
| 132 | media | `3ca4ba5d64ad4448a75bbc67021e3512f5475240df6d3341307ef3ceae0834ef` | `7068` · `[2108,2319)` |
| 132 | mouse | `702fc50bfc5f910ed4fe6e19140096bc0a41bb1c30acdc13a0659dfd4ee15326` | `9119` · `[4951,5250)` |
| 132 | sensitivity | `17eb09369dfc400354d28b4a600c761aece70630afd5b82f93eb716105ad7795` | `6903` · `[3938,4116)` |
| 132 | switchprofile | `1df73376c8cc5fa55e5a60bdea5ef36eaa79b37710db6be3006f59abe7971483` | `8361` · `[3806,3995)` |
| 133 | disable | `7f1df72c2431913de900a5d39bada13a17bc51477c75b00937adedda414125cf` | `6764` · `[724,897)` |
| 133 | hyper | `f80b6a1a7bffec2a817d843a120e1496685f7d7f22f068d8be683c160a32293d` | `4918` · `[743,1007)` |
| 133 | keyboard | `583ec3a1865d04ca68526e5d47c26110254fc79fd9032c98db1fc94e13b6e936` | `6223` · `[6317,7010)` |
| 133 | macro | `5d2f6ed03bbe6ded4e44564d8f74b4ce5f134e2f52df81f8be44114c5d8f53b6` | `2508` · `[4517,4723)` |
| 133 | media | `84277687684ab0ac3d0829a76441f18d405ffc850a4d39cebca731b7094bcfbb` | `7068` · `[2108,2319)` |
| 133 | mouse | `985b991d38ebbe3431831cd5d12c2610aa3b009c3c5afa589a2998c71348db63` | `9119` · `[4951,5250)` |
| 133 | sensitivity | `2d4e9f7655d0d15c1fa87aa6041b5e59570f751a59a8cacd102a1ab8f0bcfe82` | `6903` · `[3938,4116)` |
| 133 | switchprofile | `8c59e07f3d9281e3d96360b905d1baac2e2a4cea173fae324049939a5ad21b68` | `8361` · `[3806,3995)` |
| 150 | disable | `09405a846f8a9d24990804d2e2b923373951a85eed3183b0c4a6f758a9469d29` | `6764` · `[711,884)` |
| 150 | hyper | `4791aa446b16d5353c8b786ed86b8598428be54f2e406a9fe36d0aa15278910c` | `4918` · `[730,994)` |
| 150 | keyboard | `d106bdcb1cc1031767e99ab98d5c40b621c83b909c8b6d11f2f9e6b5be278ad9` | `6223` · `[6302,6995)` |
| 150 | macro | `d5358dec79a7e304ee0a5317d266f7fcae355eb804dfaa39ef88ce079e3c4bd5` | `2508` · `[4503,4709)` |
| 150 | media | `6a15a6f7b67c6f3a13096a7308dd234ddc093a4f8311bf0c5923e11a1a49bead` | `7068` · `[2094,2305)` |
| 150 | mouse | `618e4072628e8a178b831b2ec77aff88c1876a9bafc528ed7777337f3f31ecc5` | `9119` · `[4936,5235)` |
| 150 | sensitivity | `aa00cc42b86fa568c452e41aeb7bbe8265bf2b77fa98cadd472c26e716232285` | `6903` · `[3923,4101)` |
| 150 | switchprofile | `d3466919fcc2111467ff99f2328215508352bb13dbe7f178fa0f129a4002b5ad` | `8361` · `[3792,3981)` |
| 152 | disable | `c67b99c22bec908947f85a85922c635c0cc8528323211fee03a9beef13e6e06f` | `6764` · `[673,846)` |
| 152 | hyper | `f232b7f0f511338132859b2744585303a529576955667cfca996ea6debcb94b0` | `4918` · `[692,956)` |
| 152 | keyboard | `5211f027ff559138b0abd094031b9aae9052fdf5c014618d4ad10f461eb6a857` | `6223` · `[6266,6959)` |
| 152 | macro | `25f96d655164fbb4ea4bba49897b37b6bd68dd130a2876fc1b87bee60c841172` | `2508` · `[4466,4672)` |
| 152 | media | `fbafb8890a8eec91e66bf5d0a920a04bf69457c83fbc4891a7275cef77594556` | `7068` · `[2057,2268)` |
| 152 | mouse | `0cb0bcb2a352dcee54bb0aadf84d8462385efd121dbcef3ee392f5ed8b3ce673` | `9119` · `[4900,5199)` |
| 152 | sensitivity | `16640112c0d3e327ddf2b092cd01a0006cb0414239f7953ef70f611bab8d36c5` | `6903` · `[3887,4065)` |
| 152 | switchprofile | `d9b90c755fb1bde62d6de60a2f34c8476c96f885aac5050185c86c0b2b97988b` | `8361` · `[3755,3944)` |

The saved editor uses Razinux’s shared original diagram and assignment table, preserving the exact variant identity and per-layer mapping. The Naga X fixed side group uses the twelve-button diagram with a separate sensitivity cycle marker. Physical key mappings, firmware assignment application and device-side effects require independent validation.

## Independent Linux saved editor checks

Ten isolated desktop trials imported the original edited profiles and retained their variant-specific slot count, macro and modifier chord. Each changed Secondary click from Forward to Back on the Second layer while keeping repeat, restored the paired layer hold to its original assignment on both layers, and verified saved state after resident restart. The fixed Naga X side button two returned to HID usage 31 on both layers. The isolated desktop had no device interfaces.

| Product | Local desktop receipt SHA-256 |
| --- | --- |
| 70 | `b93c72e5dcfa376c84b170047b0d45583d9697ec6cdc6dd94199ea8517e514e2` |
| 92 | `295f366d6a019f73473e7850c5c840d6cd34d5ac959935ea05ed564023f904c8` |
| 108 | `4ce9e51e751fd2e24f60fc8f61a42971814c3c728ea93d034762f913da0f893f` |
| 110 | `badf567365fe521ceaa798ca40cbe0c669283eec66f1364300e16294947f889a` |
| 113 | `662c5e61909628c9c045f470b52cb34f0355897eb38cc9a875becb4cd9264071` |
| 120 | `9bc87d69c50d1118e11bad736f2e5c91f772018d99ff12a092a53a22d12e1aa6` |
| 132 | `0b3abb35bd0923d322fad9fa141fc4abc222abd0a06b22b8094760808447e570` |
| 133 | `7ec7c0470405c797b2d4db6946d3420f021e2e357e5791335d78358657c4a885` |
| 150 | `ed3e16ae04627020af7f4badad41e5a211c821ed4630965ef32ac058403a503b` |
| 152 | `27f6a3c60363798cf89334045664a7d429a3d26ad60020bb40cd5a9ff1a8efa5` |
