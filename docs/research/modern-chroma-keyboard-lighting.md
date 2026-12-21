# Saved lighting through the current Chroma renderer

The [additional BlackWidow V4 investigation](remaining-digital-keyboards-vi.md) and [modern keyboard layout investigation](modern-svg-digital-keyboards.md) pin the current 691, 739 and 752 manifests and entry scripts. The original renderer's separate `chromaApp` route resolved its actual lazy-loaded component chunks, including the brightness and quick-effect editors. REA 6.7.0 recorded the renderer brightness functions in `ev_d79d3f378230cd6631430c0e957394ec2fb344237ce21c98d5689cd5da599c7e`, quick-effect callbacks and reducers in `ev_c43ce1667f49d55acea7b289d2928464bbc7bbfef93828253f8f2c9fff233f5b`, and middleware writers in `ev_a643e7fbb6b195c50a259d1b52baca1cb64b6b0ce07aa8fc1bbb6efda1a14fb8`.

| Product | Chroma component SHA-256 | Brightness constructor range | Middleware core SHA-256 | Brightness writer | Effect writer |
| --- | --- | --- | --- | --- | --- |
| 691 | `7299111f4f7f2b27fa688fc90ba215a95d94e9603d238b8348de8f6db5d2e555` | `[5289, 6264]` | `37bc7ffd317e74cd95db00a11bad78390435c5a3e4216bcd8e8a7971bbb7a7ff` | `NA` · `[1562050, 1565931]` | `Ou` · `[1621550, 1624416]` |
| 739 | `f25a9372635db385bb85292a1bd7c9185824049b9fc9447d0a2519edcad290ce` | `[11815, 12790]` | `fda11ff727ce27560c5f48e901f70c7c9928adc84bbf995e34df19f7b511345a` | `ot` · `[1286729, 1289507]` | `Qt` · `[1329580, 1332413]` |
| 752 | `af3c43815b49abfe46210d1744053590321a38b3556bfeac63f5aa1c90b60c25` | `[1314, 2218]` | `a4764683043c7544dce22e31f14b2902ff263daf45b9f5c0bfa81ee613f242da` | `st` · `[1324933, 1327630]` | `qt` · `[1364740, 1367520]` |

The original component callbacks and profile writers ran twice in isolation. Brightness has an integer 0–100 slider. Selecting 0 emits the 0% level and disables the switch, while the independent switch also preserves the level. The original middleware predicates come from modules 1267, 83080 and 15540 respectively. All three profiles exported disabled-100% settings with valid checksums. Their twelve application quick effects produced forty checksum-verified transitions per model, including horizontal Wave, rotational Wheel, screen regions and the measured colour choices. The saved-profile editors admit those measured settings. Physical application, per-key layers and live audio or screen sampling remain pending.

Pro Type Ergo declares `singleProfileDevice`. The original middleware lighting paths use shared root brightness and quick-effect state when present, with the quick-effect writer propagating it to the saved profiles. Its shared device-level editor requires a separate investigation. Its renderer brightness component was recovered and replayed, and the saved-profile Lighting editor remains pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `chroma-ui-routes/rea-brightness.json` | `b019523a6e5944536e47d6855f724c379527589ce12e286413f990e5e1e31f0d` |
| `chroma-ui-routes/rea-quick-effects.json` | `80544aeb3dd9850446050e99b15f8bdfd4476235b85b30df03d4d57e50934e96` |
| `chroma-ui-routes/rea-middleware-complete.json` | `ef3a2ec335479ffaeee8ed128d5d5420364cf7384d37a7edcfea40429c0d6ef4` |
| `chroma-ui-routes/ui-route-artifacts.json` | `4cafd527fcc81298924b229fcb78a9f7aed09967ac84c195010dc17356a96822` |
| `chroma-ui-routes/brightness-ui-projections.json` | `6d700e23a2bfbf858bbe56d25db44c801d75736726b2d10a93e4faf7326b672d` |
| `chroma-ui-routes/legacy-brightness-runtime.json` | `e9c081c77edaba64c2ea625378535bffcdaf740044153f4097dc6790be13a350` |
| `chroma-ui-routes/keyboard-brightness-exports.json` | `e1e68ee294c9b10d184a92f73edb8b8393cfbc70704638cb4f07072e72d789db` |
| `chroma-ui-routes/legacy-quick-effect-controls-runtime.json` | `31f7f3ff1b954eb8cfa64e1fb705a3571c3754126a1be805d1acc34b032a55ac` |
| `chroma-ui-routes/keyboard-quick-effect-exports.json` | `914fba18f881cf2beaa0a98e001527c3d3fe5db54fcf782a2c20ae5a4cd39044` |

Formatting, Clippy, workspace tests and build passed. Three isolated Linux desktop trials confirmed the imported 100% disabled baseline, saved 25% brightness, horizontal Wave, rotational Wheel and bottom screen-area selection, then restarted the resident and compared the full saved workspace. Reclusa and Xbox first changed their imported Wave and Static selections to Spectrum. The three-trial acceptance receipt is `6de35a379a93ac46ef9834757a0fe0dbadf4d2fd76eeb6c42c6053cf14ea4047`. Device access was disabled.
