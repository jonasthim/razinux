# Saved lighting for four additional current digital keyboards

The [saved key investigation](remaining-digital-keyboards-v.md) records the current original manifests, middleware and renderer entry scripts. REA 6.7.0 recorded the original brightness paths in `ev_a4aa07ecb277f94936cb2fa96845a141794c4a86b9d83206669f4285499fc5bb`, advanced quick effects in `ev_48d4dd3c3f26cc41e23d9600f067784dd63bacbc7f5f091414924d4cd4f227d6` and the basic effect and Cynosa Pro colour callbacks in `ev_98230feb2a07b3ab1fc3a9f3200687bfc949f9b03fb4078f59cafed759a21873`.

| Product | Brightness constructor range | Middleware writer | Effect writer |
| --- | --- | --- | --- |
| 631 | `[5323815, 5324790]` | `uu` · `[1586327, 1590207]` | `oA` · `[1645825, 1648693]` |
| 654 | `[4840983, 4841958]` | `Zu` · `[1588656, 1592575]` | `Wc` · `[1648745, 1651652]` |
| 697 | `[5587717, 5588692]` | `NA` · `[1562923, 1566804]` | `Ou` · `[1622423, 1625289]` |
| 717 | `[5486917, 5487892]` | `Zu` · `[1578183, 1582102]` | `Wc` · `[1638272, 1641179]` |

The original brightness components, middleware writers and exporters ran twice for each product. They preserve integer levels and the enabled switch independently. The 631, 654 and 717 middleware writers consume the pure predicates re-exported by module 90809 from 11772. Product 697 uses the corresponding predicates from module 66059 through 1267. All four exported disabled-100% settings with valid checksums.

Pro Type Ultra mounts the basic two-effect component without a colour selector. Its original writer overrides the generic green renderer events with its fixed white Static and white/white Breathing settings. BlackWidow V4 Mini HyperSpeed exposes twelve saved quick effects. Joro exposes three saved quick effects, including Static and Breathing with editable colours. Their original callbacks, reducers, writers and exporters produced forty and eight checksum-verified effect exports respectively, twice. Razinux supports these measured saved controls and all four brightness editors.

Cynosa Pro mounts the basic component with its colour selector enabled. Its original palette comprises green, blue and cyan, with a separate three-colour gradient choice for Breathing. The original picker, checkbox and reducer retained both active and inactive effect values, including effect ID 194 for the gradient. The writer and exporter produced eight checksum-verified transitions twice. This distinct colour contract requires a dedicated editor. Physical application, per-key layers and live audio or screen sampling remain pending. These reference executions were isolated from hardware.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `digital-lighting/legacy-brightness-runtime.json` | `1d375569c201e653e5436bd5c93386a5a635821fb7eb80fc7c526c548bc642dd` |
| `digital-lighting/keyboard-brightness-exports.json` | `702a3238f298996cd46a8fa096cd9b542285b65b73223a06d73dff0dd1a1958a` |
| `digital-lighting/legacy-quick-effect-controls-runtime.json` | `df70cde5ec9bcb399864ab28693da6f7ec057956016fe15276d7dea7be833ef5` |
| `digital-lighting/keyboard-quick-effect-exports.json` | `80c26804e883065a186a04d1a79800745272d9d0555380131da69712cef91a96` |
| `digital-lighting/basic-effects-runtime.json` | `e8ef11b528a448cf770e6bb8c8780c63e401629e03d04da3821074c88c480175` |
| `digital-lighting/keyboard-basic-effect-exports.json` | `263df9d3d0dd3ef4ce2eae69539f9bdc3030982267645bcd0500e4637e9032e6` |
| `digital-lighting/basic-effect-route-evidence.json` | `b6f6aee7dd65a2345f77d6dc47429902307f0e1b71b01155fbf2ec40df6fe524` |
| `digital-lighting/rea-brightness.json` | `221c8ed482918ea47c455f486dffe2513877c3484f4a8720511d80be5163b10b` |
| `digital-lighting/rea-effects.json` | `26ad05defa00f5230ada7532532e4dd1051a8e3e562eab30e7193d83dd9cddcf` |
| `digital-lighting/rea-basic-effects.json` | `9958403e1562b1056aa5a7514142e3222c26d5df3c2417306d7ee0ebbaeb721b` |
| `digital-lighting/cynosa-pro-colour-runtime.json` | `8ca5c368ec48226ac8230ba3a90fe7618eeecf50bd9ea1591e6e49e035268685` |
| `digital-lighting/cynosa-pro-colour-exports.json` | `eeb53d5137cff380f6b551e694ee17ffabad9c153a6b261e901137f9453b5e57` |
| Isolated Linux desktop receipt, product 631 | `1c5c8b18546e6f5eeef3d93b29990c59f9f610babf2a9b28e9184420f80264de` |
| Isolated Linux desktop receipt, product 654 | `3ad0ba5032871502cad140344ff5acdf4d70f9fbb9c7d73cbc45e786b34ad90c` |
| Isolated Linux desktop receipt, product 697 | `93f09192cfdc6e0b32c212079088efbb119877e73853ebb256755c92c71d95ad` |
| Isolated Linux desktop receipt, product 717 | `c70545e841ac111b9fcf65f0c21a91bae2c8efcc7dd57f922772961ce027dee7` |

Four isolated Linux desktop trials verified saved brightness and resident restart. Pro Type Ultra verified both fixed effect colours, product 697 verified Wave, Wheel and screen-area selections, and Joro verified an explicitly entered Static colour and Spectrum. Joro's first desktop trial was retried after OCR missed the visible profile card. The Cynosa Pro trial verified brightness alone. Device access was disabled.
