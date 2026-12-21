# Saved lighting for six additional digital keyboards

The [saved key and Game mode investigation](remaining-digital-keyboards-i.md) records the current original manifests, middleware and renderer entry scripts. The original lighting constructor, callbacks, reducers and writers were recovered from those same pinned artifacts. REA 6.7.0 recorded brightness in `ev_d0b64ae2f2dbbd3f1c43db59d0d4541b5e731e21b37f31d5cf4fbc5938b5239a` and quick effects in `ev_4eae8d4c7b0b83cde832d6247d336ee1e9d36bf73b9d6f12233649374ec1dee6`.

| Product | Renderer SHA-256 | Brightness constructor | Effect selector | Middleware SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- | --- |
| 529 | `76684250dac09629dfbb16afb4cfd330e0d7b514d2a7d19365cf6bd593216766` | `[5161206, 5162181]` | `[5252117, 5252308]` | `df63a6d00d3e0e54e3b1684a68afd29a911e4bfbd70c4197e16ea25f393b230a` | `Zu` · `[1588674, 1592593]` | `Wc` · `[1648763, 1651670]` |
| 534 | `97eb5ba8058e10a1df6fb636322e811c35f89884e6f871ea29ee370830146977` | `[5355721, 5356696]` | `[5446637, 5446828]` | `eed231a69d49d7e513214da3d7d551f0e572f1b836c7ee2136b5747eb6507cd4` | `uu` · `[1586333, 1590213]` | `oA` · `[1645831, 1648699]` |
| 542 | `169ef52f8c6ba7241f134ae1e237f46f96b582a8a35b5229b226219eb0c96d45` | `[5672994, 5673969]` | `[5763905, 5764096]` | `671573e2130a880ea55734fad926b30cb8f80eeaedb37e8d2369c55c3dc24e14` | `Zu` · `[1588664, 1592583]` | `Wc` · `[1648753, 1651660]` |
| 545 | `24e7a749c42609e25b87e85b4e289b1727544c5555b6af607906bc1bebe22812` | `[5785181, 5786156]` | `[5877424, 5877615]` | `aa435e25bd8146e81fbe880067c288145338fe37ebde18ce6375df0a8adbedd7` | `NA` · `[1562945, 1566826]` | `Ou` · `[1622445, 1625311]` |
| 554 | `72ba2d351891ae754f703434b9e70148f09808906eb4ef5cdd339a6336a5de09` | `[5651027, 5652002]` | `[5741133, 5741324]` | `d51afc05462338427599020e39374b1fd4a683585db827cc204520b112c8ae45` | `Zu` · `[1592101, 1596020]` | `Wc` · `[1652190, 1655097]` |
| 556 | `812fb6cf428cb6a1053bed6b04babceff43ba6a25ef22bfda4d3be5581e0742d` | `[4853961, 4854936]` | `[4944067, 4944258]` | `df80b7731f909b1b0284c61ac2f8e745bd580417dac7ea282f96f603adab1edb` | `Zu` · `[1592107, 1596026]` | `Wc` · `[1652196, 1655103]` |

The original brightness callbacks ran twice, producing integer slider and switch events for 25%, 0% and 100%. The original middleware writer reproduced the disabled and enabled states independently of the stored level. The original export handler generated checksum-verified disabled-100% profiles.

All six renderer selectors expose twelve quick effects. The original controls and reducers emitted forty effect selections and parameter updates for each product, including Ambient screen areas, Audio Meter gain, Breathing colours and random mode, Fire, Reactive durations, Ripple, Spectrum, Starlight colours and durations, Static colour, Tidal directions, Wave Left/Right and Wheel rotation. The original middleware writer and exporter reproduced each event and emitted a checksum-verified file. Both runs were identical. The tested storage and bridge callbacks were isolated from hardware.

Razinux admits these profiles to the existing saved Lighting editor, preserving assignments and Game mode. Physical application, per-key layers and real audio or screen sampling remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `fbb3231d0600a5e726546f562d8549189c87d3b90fe7f2bf8dfb1ccb388da81a` |
| `keyboard-brightness-exports.json` | `f549941a3f9459e034f0c206519551f0524a529311f5a0aff48026d7ddf79fcd` |
| `legacy-quick-effect-controls-runtime.json` | `696cdb620d31d89daa60eb9979ea04de4957a6fe282cfb3ea730e973df3ad7db` |
| `keyboard-quick-effect-exports.json` | `45dbde4eaf7620700b16ec323f8c53a5b7ae04eb97d6851104c2c260b0fd4dfd` |
| `rea-first-tranche-brightness.json` | `c3c92ae5e3e4606589e45da3807b6bd03ee412ae3f24ddabab1f142e1ebb724f` |
| `rea-first-tranche-effects.json` | `fc176183b440b5cfb62e7cf2a6d3cd8adc2bec73bd12df5b2e4543936ab6bb7b` |
| Isolated Linux desktop receipt, product 529 | `c86643135939ee0cf373fa9f9129e6725562150802acfcbf2dc47769d9cbf2fa` |
| Isolated Linux desktop receipt, product 534 | `638cd071af2ec508a8c0e06066f92b52064a54f3006bd8f626e08d998ddfd86b` |
| Isolated Linux desktop receipt, product 542 | `cc630b161a4ee6d516addfc0c901a8a7ad889762a503a6278cd91f4f8ce6ed12` |
| Isolated Linux desktop receipt, product 545 | `362166c3228c199db6097256bb346867b1433f11e1b6582668c3f07ea208d1ac` |
| Isolated Linux desktop receipt, product 554 | `4e52a26aad2746cbfafb65188c527c4ff1774a6814943069a6c47ece99071bec` |
| Isolated Linux desktop receipt, product 556 | `621b35c0f789546ae940a5163ee6a8e8a25f2d7c628325ce537a1f55ac1e064e` |

All six isolated Linux desktop trials verified import, explicit brightness save at 25%, Wave Left, Wheel anticlockwise, Screen Bottom, preservation of other settings and resident restart. Product 529 began with its original orange Static effect and the trial additionally exercised the scrollable controls. Device access was disabled.
