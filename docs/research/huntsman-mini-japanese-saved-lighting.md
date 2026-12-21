# Saved Japanese Huntsman Mini lighting

The [Japanese Huntsman Mini investigation](huntsman-mini-japanese-saved-keys.md) identifies middleware build 2609301509 and its pinned artifacts. REA 6.7.0 recorded the original brightness paths in `ev_bad02d6dab8e956ec0a2ea417793e51db5e72ee9e1a73271921075d9450fe7d8` and quick-effect paths in `ev_2b98d55a3fc84886a75ad04e541e345d9231dc4f343b1bfaffb5d194d8fffad4`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| Renderer main | `d7e03691a30980d752240e5455c8c4886ec77a1072085fb342b41c869c28129f` | Brightness constructor `[4986555, 4987530]`; quick-effect selector `[5078747, 5078938]`; reducer `[4733408, 4734550]` |
| Middleware 6737 chunk | `5e4de807264b46cced1a844c41c9e5667e2fdea5589e95363675e1b5b5107606` | Brightness writer `NA` · `[1562362, 1566243]`; effect writer `Ou` · `[1621862, 1624728]` |

The original product 617 configuration callbacks and reducers generated the same twelve quick-effect choices as the US product 599. The original brightness callbacks generated seven enabled/level states and the middleware writer generated an independent disabled-100% export. Forty original quick-effect events generated checksum-verified profile exports for the Japanese product, including horizontal Wave, rotational Wheel and selected screen areas. Each reference execution ran twice in isolated Chromium. Razinux supports the measured settings in the Japanese model's saved profile.

The [US lighting investigation](huntsman-mini-saved-lighting.md) records the shared capture hashes for these two separately executed original products. The original executions were isolated from hardware. Physical effect application, per-key layers and real audio or screen sampling remain pending.

The isolated Linux desktop trial verified saved brightness, Wave, Wheel and screen-area selections, preservation of other settings and resident restart. Its receipt SHA-256 is `926ce849bc967e3e1624b5892ec697db69d238b8583e408bb8cc55e4c5294a94`. Device access was disabled.
