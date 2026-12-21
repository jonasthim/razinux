# Saved subwoofer level for Nommo V2 Pro and Nommo V2

The pinned product 1370 and 1372 renderers (middleware version 0.0.1, build 2611120909) expose a subwoofer level from 1 through 7 in unit steps. The new-profile exports store level 4 and an enabled flag. The current renderer exposes a slider without an enable switch. Its action always writes `isEnabled: true` and the selected level.

The original component invocation and firmware comparison, callback, reducer and middleware storage writer ran twice in independent offline Chromium contexts. The original component enables the slider when the reported firmware is absent or at least `1.6.1.0`, and disables it for older reported versions. All seven levels were replayed and the original profile exporter emitted the final level 7 while preserving the existing spatial and equaliser settings. The observations concern the saved profile and renderer gate. Actual firmware response and physical subwoofer behaviour remain pending.

Razinux implements the saved subwoofer level through the independent audio profile editor. The firmware gate will be applied when physical device routing and firmware identity are available. The saved profile retains its imported enabled flag until a level edit sets it to true.

REA 6.7.0 recorded the original code projections in `ev_560763b245c4164b95699377c0e5a8da5d395996e082333bfb6fab523b7fa274`.

| Product | Renderer SHA-256 | Control / firmware comparator / reducer ranges | Middleware writer SHA-256 and range |
| --- | --- | --- | --- |
| 1370 | `ca8651d5af50cd526b718aba368e33b8f0186ae9d4893f0d0c21fb763738cff5` | [5229709, 5230471], [5229524, 5229687], [4912107, 4912506] | `f8f344606fd44ba21d98cae73c5fd1a85e9b3ece44c08d29197e1b238fcc27ac` [1725650, 1726174] |
| 1372 | `c462aeed024aafd4dff019073d26d01a19b5bc9c24db203cb1b1d110d1efe67c` | [5282138, 5282900], [5281953, 5282116], [4919566, 4919965] | `70956aaa87070b3f3ce7a31442ebadbbbf7dc460ab0deffba4eca7b496e2cbe9` [1720658, 1721178] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `nommo-subwoofer-runtime.json` | `a4340deb2d9f12939a88ee355e803728626efda72ea50956f3a75b238528052f` |
| `subwoofer-audio-exports.json` | `c4ccc16aaa1857ca0c9c37f617c814670dbdd54a53f318a8be2e85ad23dabe42` |
| `rea-nommo-subwoofer.json` | `71fe985ec64328e632908114e0a95fa56de74632fdab83c2417f849a94ccba35` |

Native desktop acceptance imported both profiles, adjusted the subwoofer to level 7, discarded the draft, applied the same choice again, saved it and restarted the isolated resident. The final profiles retained the original equaliser and spatial settings.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1370 | `c5e0fbd25921cfb5754e3d8e48d14454a0562266ba835f512347b90520d9bfe7` |
| 1372 | `32d8d0fee470a15fb84957bd5e940e76ccc2f112b67eae34ade8227d32292c32` |
