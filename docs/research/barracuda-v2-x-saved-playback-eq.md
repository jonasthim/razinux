# Saved playback equaliser for Barracuda V2 X

The current separately pinned Razer Barracuda V2 X product 1459 configuration exposes a single standard playback bank with Default, Game, Movie and Music. Its ten bands span 31 through 16,000 Hz. The current manifest matches the retained product catalogue. The actual renderer page invocation supplies the product-specific −6 to +6 dB range (13 steps) and firmware adjustment flag. The original preset editor permits modifying the selected preset.

REA 6.7.0 recorded the original factory, renderer, storage and firmware feature projections in `ev_d4b40937f61b601f6ee75b5acebe2cbf748b74e9a935a0afc6509c509692868a`. The original factory, renderer range and preset callbacks, selected lazy middleware equaliser storage method and profile exporter ran twice in independent offline Chromium contexts. The saved export retained the full current and default gain arrays, including a flattened Movie preset and edited Default preset. The configuration declares firmware indices Default 0, Game 1, Music 2 and Movie 3. The inspected firmware method has separate device-class dispatch branches. Actual hardware application and routing remain pending.

| Artifact / function | SHA-256 | Source range |
| --- | --- | --- |
| Product manifest build 2611020313 | `f58f9eaa89eeb7493a4218dab0271c62ed9e37938bc1b5e1defcba8069e4aad4` | — |
| Renderer range | `46426664ed8fafc52069b17b81c4f7e9f8ecacd1c4299e554c387de55579df20` | `[67637, 67675]` |
| Renderer invocation | `46426664ed8fafc52069b17b81c4f7e9f8ecacd1c4299e554c387de55579df20` | `[4780042, 4780207]` |
| Main feature configuration | `03eb490ec00a6f94d7ffcfd897bd84bdcf6096e92bc564d23d4c825780fbc98e` | `[1744636, 1744790]` |
| Export writer | `03eb490ec00a6f94d7ffcfd897bd84bdcf6096e92bc564d23d4c825780fbc98e` | `[1172805, 1174052]` |
| Lazy feature storage writer | `87b48127e0e3040ebcc34ccc1e30368e49345bd2497a117009bab91d6dba6bb0` | `[5564, 6263]` |
| Lazy feature firmware dispatch | `87b48127e0e3040ebcc34ccc1e30368e49345bd2497a117009bab91d6dba6bb0` | `[5047, 5564]` |

The isolated native editor uses the measured preset list and gain range and preserves all saved curves. The Rust workspace reproduces the original six-action sequence and verifies rejection of unsupported modes and gains. Physical firmware behavior and DSP equivalence remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `ui-eq-bounds.json` | `ccfb9bb575237fb7ddada0fef909f7bf36856102eb16b4768f12823f390a9ce6` |
| `stock-audio-exports.json` | `2ffb32ba482f34c659890fc4a6063316ad1c1354b809d25421ee08df7a6343f7` |
| `default-audio-exports.json` | `d0f75cf272879905bd0f364f4147ad47243414515df332ad5ce82354220a29ea` |
| `eq-editor-runtime.json` | `65c1a65a4c50931459709a1c5218bc96c368d9a5cd4a127c41fbf11f0cfe377b` |
| `edited-audio-exports.json` | `7e38ede920eb97558f4ad5bf44ef49f8fe400e178b90dccf5374ba7d62e901a0` |
| `v2x-eq-routing-projection.json` | `f946114c66cbcb26d81c537f7444437b870a166268d370703cea61a6c13e22f1` |
| `rea-playback-eq.json` | `44a664ddc4f22eddec8b08cd260c1e70bc3d3939fcd1725f88078cebbef644f4` |

Native desktop acceptance receipt SHA-256 `5ab16c639ad3193cd944481b70fd6334c884a1fc3f6b9060275c6d9631344e02`. The isolated trial verified the saved Default and Movie profiles, restored and flattened Movie, and confirmed persistence following restart.
