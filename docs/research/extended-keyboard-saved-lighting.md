# BlackWidow V4 and Huntsman V3 Pro saved lighting

The pinned standard software profile renderers for BlackWidow V4 (647) and Huntsman V3 Pro (678) expose twelve and thirteen quick effects respectively. The original brightness controls expose an independent switch and integer slider from 0 to 100. Their saved profile writer retains disabled brightness at the selected level. Both renderers expose horizontal Wave, rotational Wheel and five Screen areas. Huntsman additionally exposes Radiate with single colour and a gradient pattern switch that disables the colour control. The original gradient toggle preserves the selected colour.

The exact renderer selector, reducer and parameter callbacks were exercised twice per product. The original middleware storage writer and profile exporter then saved, decoded and checksum-verified all 84 selections and parameter states. The renderer and writer replays made zero physical USB operations. REA 6.7.0 recorded the effect projections in `ev_94ae84d431ddddd75774d0cde4d26eca77bea99910cee5dd65f835016bebd730` and brightness projections in `ev_5f8d2f50f0f1cce43204377e83507b7016626702a141c1a164dd63332e04845f`. The JavaScript analyzer ran with the pinned artifacts and healthy Node runtime.

| Product | Middleware build | Renderer SHA-256 | Brightness controller range | Effect reducer range |
| --- | --- | --- | --- | --- |
| 647 | 2609301522 | `23973e389472cbdeec3565053ce1a76cd4f958b342a2a75403c46a671f24f3d6` | `[6006707,6007682)` | `[5636745,5637883)` |
| 678 | 2610210956 | `67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0` | `[5612037,5613012)` | `[5195218,5196360)` |

| Product | Middleware writer SHA-256 | Brightness writer | Quick effect writer |
| --- | --- | --- | --- |
| 647 | `99bdfcd2b40c068a7440dc4b79a92029a64ea0c4b8cccd312e43b4546a835b88` | `Zu` · `[1578392,1582311)` | `Wc` · `[1638481,1641388)` |
| 678 | `7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451` | `TA` · `[1563282,1567107)` | `pu` · `[1620412,1623193)` |

The `ZD` Radiate renderer component lives at `[5643966,5645155)` in the product 678 renderer. The original feature module 481 enabled the gradient pattern control during the isolated run. The existing [assignment and profile investigation](synapse4-profile-files.md) documents the pinned renderer versions and original profile writer.

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `21a18c9a63c3fe9462347adb3f9e1ac2774d64b998c0a01021c1b80080dc6ae3` |
| `keyboard-brightness-exports.json` | `5757ccc2eb701632dd0425ee20573be8cfc7ab6992bd4cb620091abe9ddd7531` |
| `legacy-quick-effect-controls-runtime.json` | `61d62c25f5a2e9c548b5bb60fa26db71b8eaec7b3f219b04e92801870f490206` |
| `keyboard-quick-effect-exports.json` | `c1cb5d279b6f56e1fe658986995c9a276cd115e9bbfaa5310356ff89844f7afa` |

The Linux workspace admits Radiate only for Huntsman V3 Pro and preserves existing actuation, assignments, macros and Game mode settings when saving lighting. Exact original exports exercise imports and persistence; Rust validation rejects invalid horizontal directions and other model effects. Device application, live preview, screen capture and per-key layers remain pending.

## Linux desktop acceptance

Both isolated desktop trials imported a reference saved Spectrum profile, saved brightness at 25%, horizontal Wave Left, anticlockwise Wheel and Screen Bottom. The Huntsman trial also saved Radiate with the gradient enabled. Both trials verified the complete saved workspace after restarting.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 647 | `0c8d16607a9bb483f0949e5f932ea54417b315c5129793c38f4849395af752e0` |
| 678 | `bb9457dcd04467cbcb9d218a6f95e9206a27f60ec55114b5dac68147e80b007e` |
