# Saved keys for five further BlackWidow V4 variants

The [current keyboard catalogue investigation](remaining-digital-keyboards-v.md) records current official middleware and renderer manifests acquired on 21 December 2026. REA 6.7.0 recorded the original configuration factories in `ev_ccfc8b23491480033258791b4737683162ebe8012d180f18a12dfeba2840640f` and these five assignment, Game mode and profile export writers in `ev_dd7b796771a24782d04a88190882616fbcf2e13e16aa44d8a4941a4a20ac7ff4`.

| Product | Build | Middleware manifest SHA-256 | Middleware main SHA-256 | Configuration factory range |
| --- | --- | --- | --- | --- |
| 653 | 2609301520 | `86a361bdc753d033cf807b8eea03815f8af7ca0cab32690635258a18c4dca59b` | `0c8fe5e90ce917039c315a161be686b56a82ca6d8e322c293ed98f437bf312e8` | `[141552, 197304]` |
| 691 | 2610280854 | `e0de5ae3260e04768805c059dacd1d02720202b20f4753f235f7a3e08cc21631` | `2c858e5cdf10276ea34ac1d3e7e8495b2db7e92ae208953488a605f011dfc39e` | `[141587, 194363]` |
| 716 | 2609301542 | `ed6284f57e233c503cb7361c75dc7edf356b41bf75d4b1eb1141309913309370` | `e386c5ea3bb49b1bf8c3a5aef005036ca1ac832d28c3cd614b7d389f46e66f3b` | `[27498, 41133]` |
| 724 | 2609301524 | `3659344af450438cb1cb09375c74eff98e530bd6244ba129b7407d6b37682fa0` | `ccf0bf33997c35ba24095fa8370f7ee5ca6fdd5f1e9d74f6ff235e0a911146bd` | `[171236, 227643]` |
| 727 | 2609301526 | `51a9104b2e2f5ef86fcabaa421dafa5ef5812187ed9040702fc1fe887d4d86c6` | `fb30f12edd832af4eeffb95a2ecf036b56d90ef8369f32e08d2289e4bf0441d1` | `[171236, 221659]` |

| Product | Middleware core SHA-256 | Assignment writer | Game mode writer | Profile exporter |
| --- | --- | --- | --- | --- |
| 653 | `9b9a24883dbe8482193e61506f0d5ec6f61162a03d91e00c37a3631b8500528d` | `eu` · `[1589430, 1600066]` | `yd` · `[1702527, 1706067]` | `Qu` · `[1655737, 1657353]` |
| 691 | `37bc7ffd317e74cd95db00a11bad78390435c5a3e4216bcd8e8a7971bbb7a7ff` | `eu` · `[1589296, 1599932]` | `yd` · `[1702393, 1705933]` | `Qu` · `[1655603, 1657219]` |
| 716 | `088367aa8a25c3fefbaa87269b98180ffc400c29d7ddbedd769885fd723062f9` | `eu` · `[1238515, 1249151]` | `yd` · `[1351612, 1355152]` | `Qu` · `[1304822, 1306438]` |
| 724 | `485ef2a33a0aaff51505cd80e137aa72b804e6147df4af7149a3ac1e36a203fa` | `eu` · `[1559729, 1570365]` | `yd` · `[1672826, 1676366]` | `Qu` · `[1626036, 1627652]` |
| 727 | `1086f37556ebb0120656836c39fbb448222b2bc9b9bdeed8c09d63549977ab1a` | `eu` · `[1559735, 1570371]` | `yd` · `[1672832, 1676372]` | `Qu` · `[1626042, 1627658]` |

| Product | Renderer main SHA-256 | Geometry source range | Ordinary keys |
| --- | --- | --- | --- |
| 653 | `6322941c17a0c4e1ee476cd3733aedf00863c81052a62ecb02d3360d0a70841f` | `[92261, 163230]` | 102 |
| 691 | `d8f63891e35a36b68729c647ad7390287866a4d33fc3c72da3ecc0444ae1570f` | `[115418, 166037]` | 79 |
| 716 | `cc10d574925fdf72e797f41fd0d5abc111373e4a1440022358888da32357c64c` | `[102757, 173185]` | 101 |
| 724 | `bb87d23e8b5b6ba6ec9919d762d0801848117da271d365178df1f9ddd6f36726` | `[109314, 163767]` | 81 |
| 727 | `a6f478550bbfb97d6cf86ec305f340dfc40eafe0f9d7d9b95a79c1342b3f9d67` | `[107307, 161872]` | 82 |

The official renderer geometry factories executed twice in isolation. Razinux uses its own key art positioned using the measured ordinary-key geometry and the Fn and Windows display controls. The Low-profile products also have a display-only Copilot control in the former Application-key position. The Pro 75% right-arrow position was rounded by an additional quarter-key to remove a collision introduced by independently rounded source edges. No ordinary input identity was changed. The dial, media and other special controls require separate mapping evidence and remain unavailable in these profile editors.

The original middleware writers and exporters generated checksum-verified stock and changed files twice. The stock command-dial profiles generate random mode IDs. The replay used controlled randomness for repeated export comparisons, while the independent original configuration captures retained both unmodified UUID sets. Each edited profile contains base A → B, second-layer A → C, B disabled, D linked to the recorded macro and saved Game mode state 2 with Alt+Tab and Alt+F4 disabled. Physical application, Lighting, command dial and special controls remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `remaining-current-catalogue/special-digital-stock-exports.json` | `fea06eff9669668d37778422e37c383ec4e81150891a8ed046de23a2d3658bfc` |
| `remaining-current-catalogue/special-digital-changed-exports.json` | `d8935e718398ffd4cbac877099ce4c17d3627be45b183852b85925692f291cc5` |
| `remaining-current-catalogue/716-stock-exports.json` | `8913c9d6d327e92fe93fd849cd2201423d9b2e50afdf1b47bbcdfe9ec31fe9fd` |
| `remaining-current-catalogue/716-changed-exports.json` | `9d20d2f1a6e221854a35569c98cb4dc6c1831b78511eaecc973791966f6fbcc5` |
| `remaining-current-catalogue/rea-five-special-writers.json` | `a991b5294e4a78b735cbe07a443987d8276af200eec828e304522c0a37872150` |
| `remaining-current-catalogue/chunks-with-startup.json` | `d909b3d415bbebcf516b418f247c8dfad9e47898cecf7a72df26b76dcfe96e52` |
| `remaining-current-catalogue/ui-layout-runtime.json` | `3c9d01cd83403d20f188d5ca6841effd1c3be2a35675d5e903fd37e538770439` |
| `remaining-current-catalogue/geometry-653.json` | `bb4d7d76463530fd13a905fcdd6b23350859b309af2f06fcb120ee974388d536` |
| `remaining-current-catalogue/geometry-691.json` | `79a478032f1a58ebe8783572f041bd5b4f121dcd899185e19a3a76a99c9bf090` |
| `remaining-current-catalogue/geometry-716.json` | `32cb173b2e632208d1809ac407944b0784a2335efe6695448d61219ad8c614d5` |
| `remaining-current-catalogue/geometry-724.json` | `83f23026f1295aee367eb94d8efd2ec59a1e0f7f4ce254d06b054d7dd837492e` |
| `remaining-current-catalogue/geometry-727.json` | `0e363807b2a1b2ccea448eda1047996fc39a4212ce2fc2f3ec1421cf08ad3bea` |

## Linux desktop verification

The workspace formatting, Clippy, tests and build passed. Five isolated 1280 × 800 desktop trials imported the actual changed exports, opened the saved Overview and Keys editors, saved the disabled Game mode from Keys, reset only the base-layer A assignment and verified all other assignments and the macro after restarting the resident. No USB interface was available in the isolated lab. The five-trial receipt SHA-256 is `4e46f7dbfa610aa22e7763f64e1d48d1de2c661beca7b35a8248e7a00f354baa`.
