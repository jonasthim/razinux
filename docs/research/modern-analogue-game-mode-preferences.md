# Saved preferences for current analogue keyboard global Game mode

The original middleware for nine newer analogue products declares global Game mode. The device cache owns `gameModeEnabled`, while each saved profile owns its Game mode preference and shortcut options. Two isolated executions of each original writer enabled the global state with a profile state of 2, switched global state off and on without rewriting the profile preference, and exported profiles that retained state 2 and the shortcut settings. The unconnected factory identity predicate was supplied from the exact original constant in module 72233. Global state is absent from the exported profile payload.

The current renderer explicitly projects the device-global disabled state to effective state 0, or profile state 2 and otherwise state 1 when enabled. The original widget emitted the same effective toggle, focus and shortcut changes in two runs per product. REA 6.7.0 recorded the original renderer callbacks and initializer in `ev_09778e596c8d68cafe060f2d345af59427d1ab473c25d1e32f35fa13996dff5e`. The Rust editor exposes the saved profile's focus and shortcut preferences, with device-wide enable state kept outside the offline saved profile editor. In particular, changing a saved preference does not perform a global enable or disable operation. The original Windows lock field follows the measured focus selection callback.

| Product | Middleware writer SHA-256 | Function and range | Renderer component chunk SHA-256 | Renderer initializer chunk SHA-256 |
| --- | --- | --- | --- | --- |
| 719 | `a9ec5ebd3cc1cc273e92aea4da524c2e5feea435be39ed8ad7e2529adaafff41` | `Xu` `[1711161, 1715024]` | `fe9e748b3b652273f133a34f8e8f9b39f7475b2f3ab3554c894a1835f7e432b5` | `b9e5e73d14a5de61f51c0caaf08b136f20204899d7ac583884051a20d933f8e9` |
| 720 | `81a244ec82cbd58f0ccd9ca2f6e20a6a287839160db4911462036f4fe3349618` | `yd` `[1381819, 1385359]` | `b501bc3b2c90814e1f23a4d500027ed6e746e5fff769068368dd6e6ef4603a24` | `dd2dcb91cc204570d907fd3e50398081632fae55601245e8c4f6bcd9f4b6eb7c` |
| 721 | `f88c11af6194858ef5efe7d12675d76fc88874dd4e69361d62883c7a22071229` | `zu` `[1732709, 1736107]` | `a128076d1a530cb385e16c90b2ed5320ed7065c53881f6a96802379186692b5c` | `1468a44f5833815159c722c868d6765554d400879157cd35870d42b03915cedb` |
| 728 | `7aa38e06aae21e936d1f9436f52ad7cfb18acaa2d77ec2bba9bc5e8dd57538dc` | `vd` `[1376046, 1379582]` | `c6a7b45d4bd6ebfc9040a0c7facee07f0e135119598b0f8d461ff805e31a9160` | `59749fdb3ce70c46d131b1b4dd6822d3c593ddc26cf0fe2e6c748d55609872a6` |
| 740 | `d202ea98a9c5c8dc1b5ccf34cfea7846aa78b821314221ad06f064b3e748ce8c` | `Zu` `[1374745, 1378608]` | `5ad38ae203cf14fdfaccd6dfcf18ab58aabd7151b77256b4dff88c0683b727e5` | `4e7825f2bf61e68daf201d4ce72724f8a957beed566febd981d405d258c6be30` |
| 741 | `b36a482b3081027f5913bdf4e6929cb817cb5dcf3d70a4162df4619ba47805e2` | `Xu` `[1374110, 1377973]` | `92e627a7c93108bd79086b78d1275d9a642005800c02ee7e90684f94adbd1e7f` | `08ea69c842f0320795e515b8ff525ed4654c035ef0a3fc8e172f78821df2f387` |
| 742 | `c98e190c02334bf7a3f0880d60976de053e7a75bbfcc95275731a0ced359c17e` | `Xu` `[1373651, 1377514]` | `99d8d7a7ba461357a44bf2865eabb1c4599046df8bf3893cf42a312a98244053` | `bff95a7f3329d51405355c24e0a20be809ef4aea45f1f5d964b6225454ecd5c8` |
| 746 | `8ac4fc43fb5561836fcacd5281062353c0d55030a39d9250dd4736f3f4e76ea4` | `Zu` `[1374745, 1378608]` | `d9c9cc16f0e2a8e5b1262a1cf9761f17fad3afa1c74fe55063ec3181f0879061` | `350ecc1b026828cf088d9d227634b4f20a4f2fe6edeac427f4ae82b4afd4c9ad` |
| 756 | `faf2ae826a378dbacab50e9f0c94326761f766abfc5ede73f964330b869771a3` | `Ny` `[1823932, 1827738]` | `95a6b2aa4b5a33e0890a2ca2082d42892028c263d30111cf2dbba562165edbed` | `5ab354de938e35d16f15e2e16e3748c55aefae986edae8583dcd6e0677c98173` |

The isolated original runtime replaced hardware tasks and notifications and executed zero physical USB operations. Device-wide enable state, physical application and the additional Alt+Space and custom combination options on product 741 remain pending.

| Artifact | SHA-256 |
| --- | --- |
| `global-analog-game-mode-runtime.json` | `c8dd1c3b92c1867ee5ceb3701739866123b8ff4085f428fdd5b5fe0daf2f1e33` |
| `global-analog-game-factory-identities.json` | `878e6fedf3b80fb16f4de171902667034b28d578f41b1c30241821a42f044d2d` |
| `global-analog-game-helpers.json` | `7addf6fe0959a28a8733564ca9cef05c339ef84563b5453894feb83b14081499` |
| `global-game-ui-runtime.json` | `88e2595fa5142735af07396074b8fd579d5de93d7857ed9fa33e9d432e2bdb2b` |
| `rea-global-game-ui.json` | `087424a48f3159c4cce1f4407f736ebaec59d3ed3ae07ed11a635483f3ede633` |

The isolated native desktop trials imported each original-export profile, edited and saved the focus and Alt+Tab preferences, verified unchanged other settings, and restarted the resident to verify persistence. Each used a private device-free session.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 719 | `831ef93ea64e079f902d0ef2e8a983273d2b3a1bf0d4e13cd5edae305e39e25e` |
| 720 | `0883078a065f358fd433026b46962e68d530a8eab7aa6a3179b371277144a97c` |
| 721 | `cd68fd9050e6de957902a95df04520fb1e16d5ab6fcfa4280e1fce4f77f94a1c` |
| 728 | `639b46d2f82bf9d59a0fbec87310e8d8144fc4d7bbc5b99986c59f4516ac6038` |
| 740 | `0a8ed51875819682ee12ab1ce2de62815590c0c2fcd91c848184c0f2cb689e60` |
| 741 | `f105090e205e4ca86c427258cdaba04b81e0d1250ac929cdfaba3e483df8cd6c` |
| 742 | `d6e9c342132f9cff2a7125a3ff41554edd000ad7a64e4c81c41e88207e49eed2` |
| 746 | `3da86b0b28fc76a2a7b78cbb9c9761f6cc586083d40abb977388f02c9722e4b1` |
| 756 | `a9e73d7e2fb8dadac089330a410cf83b064ac62854860dac443a9067e4b598e9` |
