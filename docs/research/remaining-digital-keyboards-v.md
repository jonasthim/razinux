# Saved keys for four additional current digital keyboards

On 21 December 2026 the current official middleware and renderer manifests for 23 remaining keyboard products were acquired. Original configuration factories and renderer geometry ran twice. The initial seven blocked configurations were resolved by executing the exact original webpack `hmd` helper and by comparing stable command-dial state while retaining both runs' independently generated UUIDs. REA 6.7.0 recorded the original configuration factories in `ev_ccfc8b23491480033258791b4737683162ebe8012d180f18a12dfeba2840640f` and the four ordinary-key and profile export writers in `ev_490d61aabe8314d273af3f243d200edb4488826014cdf224e97ae5d86dce2cbf`.

| Product | Build | Middleware manifest SHA-256 | Middleware main SHA-256 | Configuration factory range |
| --- | --- | --- | --- | --- |
| 631 | 2609301512 | `754a2a8cf8f19f8fd2128e622d74de35f839cd6825b15c27584b83877228003e` | `55c228d0b97731f3c06bd5132a9fd3de6c3c869e192020dd8ff6d509ff0ced2f` | `[129987, 134117]` |
| 654 | 2609301515 | `b5376dc419597d36d9f52ff3d33024f79ca62b763d68f82c433d56b497096985` | `b7bcb47e4a68464c324df20adbdc164b93035e449a01bab762f26869a5efb7d0` | `[130136, 190308]` |
| 697 | 2609301523 | `d5e521dc05b9ef79e9d5a3875b00943d043be0307da60e05e72d2f103f29083f` | `497c737c8cebaa6390290ecd052e4e6c3476fde9da435a32e73f4ca08ea63b76` | `[143402, 151367]` |
| 717 | 2609301525 | `a83cb7484bfa3fba8803e41e85cf0d520054862c3f19f5e2cd2d28ac4dc6c8ce` | `f4741b0cca0ecda1ac7002ecb8dcca0d653d0442455eb4886b13cbdde532d556` | `[146250, 188619]` |

| Product | Middleware core SHA-256 | Assignment writer | Game mode writer | Profile exporter |
| --- | --- | --- | --- | --- |
| 631 | `5a546d9b9e3ca5978d49ee2942906cfca64777b9620df9bc404a9a7cc7ec48dd` | `wu` · `[1613571, 1624210]` | `$A` · `[1726694, 1730234]` | `vA` · `[1679896, 1681512]` |
| 654 | `e8e15f0fbdb5708ad62c28490d1eb45a8fe2a414debcb232b57e48c4d7429f42` | `yc` · `[1616236, 1626929]` | `MA` · `[1731056, 1734620]` | `rA` · `[1683383, 1685026]` |
| 697 | `d4db2ab909787cfb089423daa323fe8b3edbce6666764f0d60dd220ffc086763` | `eu` · `[1590169, 1600805]` | `yd` · `[1703266, 1706806]` | `Qu` · `[1656476, 1658092]` |
| 717 | `ffff1c6143fa44cd8bfacbc8816344e396b7f82cc3e1f71b06dcd87be1183a91` | `yc` · `[1605763, 1616456]` | `MA` · `[1720583, 1724147]` | `rA` · `[1672910, 1674553]` |

| Product | Renderer main SHA-256 | Geometry source range | Ordinary keys |
| --- | --- | --- | --- |
| 631 | `eb1517e96fbe6a8e63b1bb550df18a53dff0c0f802f2fa63762b0cac073e3b90` | `[100537, 161037]` | 102 |
| 654 | `6b0db5091f9bf104b27ba8fcd8b43569668b505fae229bec9075f0b5d1338f3f` | `[99184, 159345]` | 102 |
| 697 | `2413f7f7c6157150b1ff1157101932df78e3cb81bdde73a88428f867693d6810` | `[518684, 559247]` | 66 |
| 717 | `ae2df92bb6371a74c6f40493ee03eac8051e56d8d96c34cc67f0a23f02566422` | `[108547, 163880]` | 81 |

The full-size products expose a display-only Fn control between the right Alt and Application keys. The 697 rounded physical layout exactly matches the existing 68-control Mini geometry, including the Fn and Windows display controls. Joro exposes 86 controls, including two display-only Fn controls, Windows, Screen Lock and Copilot. The original Joro geometry was measured and rounded to quarter-key units, including its half-height function row. Its unadmitted controls are shown with unique local display identities and cannot be selected as ordinary device mappings.

The original middleware writers and exporters generated checksum-verified stock and changed files twice for each product. The edited profiles contain A → B, second-layer A → C, B disabled and D linked to the recorded macro. The original Pro Type Ultra profile lacks Game mode. The other three persisted Game mode state 2 and disabled Alt+Tab and Alt+F4. All executions were isolated from hardware. Lighting, special controls and physical application remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `remaining-current-catalogue/runtime-configs.json` | `4ed2b9d8e995fb6d39f3ea672c7a068d77a03d0fd15971e2039fe061ab37a458` |
| `remaining-current-catalogue/runtime-configs-complete.json` | `8a0d657abd3c7a991cba0b6b7d0c4986eaefa0eb00747ae0117e5c294d094223` |
| `remaining-current-catalogue/ui-layout-runtime.json` | `3c9d01cd83403d20f188d5ca6841effd1c3be2a35675d5e903fd37e538770439` |
| `remaining-current-catalogue/stock-profile-exports.json` | `0f2a2a2234ddfba28c25571070ab96a256d62d6c8511de5fabc6b84b09643d39` |
| `remaining-current-catalogue/changed-keyboard-exports.json` | `2eb376527b60d096b7a3bddc8ba0a98362e8c200deb599178dabd6495d3d0f68` |
| `remaining-current-catalogue/geometry-697.json` | `feec1bd5dbdf9d3a98751bda5882acb4d886fdaf1eed4a0c7868b8dee7037cc3` |
| `remaining-current-catalogue/geometry-717.json` | `837cc8aa67289649a82160cf967b0f3a844b160cd6eae95dbc616cfaf3edb8bd` |
| `remaining-current-catalogue/rea-digital-writers.json` | `6fa3a63b411be7133eac43c6939cd0295d7b5ea3d51fc13bb912375636ba6b7e` |
| `remaining-current-catalogue/rea-configurations.json` | `187ef15514045c32c23cb9829915320d35f8884f623b13b7b0ed9d986865d827` |
| Isolated Linux desktop receipt, product 631 | `61d31c0c39b0bc5b1121932c5aafcbbaeab3ea6c83de5a2ef31b10fa33524ba8` |
| Isolated Linux desktop receipt, product 654 | `3d5090474d03d243b0e24169284aa6bcab286e23dbf4dbd73b172fc62bcbc615` |
| Isolated Linux desktop receipt, product 697 | `8f36a274d16daca6155034cdcdddf1024fec79b8fef8ed45279abbb2a45b3207` |
| Isolated Linux desktop receipt, product 717 | `17f35c65bbc3bcf14b11248d9c890bf84805500f6586b34082eca059f42e9f23` |

Four isolated Linux desktop trials verified import, base-layer assignment reset, preservation of second-layer mappings and macro links, and resident restart. The three profiles with Game mode also saved a Game mode change from Keys. Device access was disabled.
