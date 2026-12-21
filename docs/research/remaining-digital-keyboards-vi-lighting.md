# Saved lighting for four further BlackWidow V4 variants

The [saved key investigation](remaining-digital-keyboards-vi.md) pins the original current middleware manifests, renderer entry scripts and their SHA-256 digests. REA 6.7.0 recorded the original brightness paths in `ev_ff10ddf563003e6517a76a2cf375f6805ad6bcc71ef5e378a392a8c1e9b6f8e2` and quick-effect paths in `ev_0b447d057b6419c8500fdcc146819ec612415db4680992cb2c2856526cc5ab0b`.

| Product | Brightness constructor range | Middleware brightness writer | Middleware effect writer |
| --- | --- | --- | --- |
| 653 | `[6426242, 6427217]` | `NA` · `[1562184, 1566065]` | `Ou` · `[1621684, 1624550]` |
| 716 | `[5688675, 5689650]` | `NA` · `[1211269, 1215150]` | `Ou` · `[1270769, 1273635]` |
| 724 | `[5748756, 5749731]` | `NA` · `[1532483, 1536364]` | `Ou` · `[1591983, 1594849]` |
| 727 | `[5667817, 5668792]` | `NA` · `[1532489, 1536370]` | `Ou` · `[1591989, 1594855]` |

The original brightness components, middleware writers and exporters ran twice for each product. They preserve integer levels and the enabled switch independently, with 0–100 bounds and step 1. The original middleware predicates come from module 1267, through the observed aliases `Vl` on 653 and `jl` on 716, 724 and 727. All four exported disabled-100% settings with valid checksums. Original renderer callbacks, selectors, reducers and profile writers produced forty checksum-verified effect exports per product, twice. Each exposed the same twelve application-profile quick effects, including Wave, Wheel, Ambient and Tidal. The independent hardware-effect selectors differ by model. This implementation covers the application-profile selections and stored values. Hardware effects, live audio and screen sampling, per-key layers and physical application remain pending. The 691 product uses a newer renderer and its separate lighting contract remains pending. Reference execution had no hardware access.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `special-lighting/ui-lighting-config-runtime.json` | `a16d7546222d78a35a3bd1f3eaacf9d4a419e522c588cf2d06c3ad47e3047cdd` |
| `special-lighting/legacy-brightness-runtime.json` | `b243c7dfb333189cf150d9e82f465fdaa74171299edf3950cdc32d3c89b9df2b` |
| `special-lighting/keyboard-brightness-exports.json` | `46699f737fbb3c69c11dd13abf5ec8b38a6bda23d89552c14a82d46c6fffbba3` |
| `special-lighting/legacy-quick-effect-controls-runtime.json` | `9b7b99933dd3d110a7d9b2c395e08c199a07ddc1bcba83427740c0d554eb2fd6` |
| `special-lighting/keyboard-quick-effect-exports.json` | `cf35bcdeb4f0ec0fe590c2fdbd184abff3849a8402a6f8f860e2a2d4ccb70ca6` |
| `special-lighting/rea-brightness.json` | `9cc0e9b3c249c05ae96a6e60a674d40a10ecc1d131547bd300b8f8096998d42c` |
| `special-lighting/rea-effects.json` | `1de9c1e39138d98b3080ba3a0f4620b9d43870af21bcbad577bc5fb699659fec` |

Formatting, Clippy, workspace tests and build passed. Four isolated Linux desktop trials confirmed the imported 100% disabled baseline, saved 25% brightness, horizontal Wave, rotational Wheel and bottom screen-area selection, then restarted the resident and compared the full saved workspace. The Low-profile models first changed their imported Tidal selection to Spectrum. The four-trial acceptance receipt is `5d47eee517fe3930eb4670644028e4847a49b4e3e0f8874a841b7105c467f06b`. No device interfaces were available to the isolated trials.
