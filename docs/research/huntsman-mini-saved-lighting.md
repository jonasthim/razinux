# Saved Huntsman Mini lighting

The [US Huntsman Mini investigation](huntsman-mini-saved-keys.md) identifies middleware build 2609301539, its pinned manifest, middleware main, core chunk and renderer main. REA 6.7.0 recorded the original brightness paths in `ev_bad02d6dab8e956ec0a2ea417793e51db5e72ee9e1a73271921075d9450fe7d8` and quick-effect paths in `ev_2b98d55a3fc84886a75ad04e541e345d9231dc4f343b1bfaffb5d194d8fffad4`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| Renderer main | `1f21cabbd6d9edbe54e699d4fbae711c17cbc79c873a0ed020f76d19696366b6` | Brightness constructor `[5328623, 5329598]`; quick-effect selector `[5418678, 5418869]`; reducer `[5062569, 5063711]` |
| Middleware 2592 chunk | `e439ad8c51d28b875390362f571a693355df6e275cbceb1e9fa62769ead3e0d3` | Brightness writer `Zu` · `[1588653, 1592572]`; quick-effect writer `Wc` · `[1648742, 1651649]` |

The original configuration, brightness callbacks, quick-effect callbacks and reducers ran twice in isolated Chromium. The brightness writer kept the enabled switch independently of the stored integer level. The twelve original quick effects and their parameter changes generated forty checksum-verified profile exports for product 599, including horizontal Wave, rotational Wheel and selected screen areas. The original product 617 Japanese lighting execution is retained as well. Its input mapping requires further investigation before that model is added to the editor.

Razinux implements the saved controls for the US product 599. The captures did not use physical device access. Per-key layers, live audio or screen sampling and physical effect application remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `mini-lighting/legacy-brightness-runtime.json` | `bbffa5a258d5b9e44bb5d66c6d292b2f9b6c0b33538d9e8658dfdb73b514be32` |
| `mini-lighting/keyboard-brightness-exports.json` | `4ec94d1e1af60d133f7c685d5e97a74a59b5fa9405dc93aaf4b0b373b2bc9236` |
| `mini-lighting/legacy-quick-effect-controls-runtime.json` | `58b6fef4eb28cd5b36c80b996a06e0dfde2a63db458521ac987bc2ba8dc8518a` |
| `mini-lighting/keyboard-quick-effect-exports.json` | `8b2384ecf1b861b44d3821d7d08cbf688a0cc1671b1594addec3b31d932f0918` |
| `mini-lighting/rea-brightness.json` | `5df751c17ae65f7b2c6cf77de0b4d04a5277f4090817f33cffab13d45289f864` |
| `mini-lighting/rea-effects.json` | `4413da54d6650fe10600ec80add139e02ae6dfbf627266499c79e0900818eb62` |
| Isolated Linux desktop receipt, product 599 | `3e3546c3021731d75a9b8f495fe3b0a30ec5893ec07c35cfe42ba741108d3677` |

The isolated Linux desktop trial verified saved brightness, Wave, Wheel and screen-area selections, preservation of other settings and resident restart. Device access was disabled.
