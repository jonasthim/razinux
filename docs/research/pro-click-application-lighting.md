# Pro Click V2 saved application-profile lighting

The [Pro Click V2 application-profile investigation](pro-click-v2-application-profiles.md) records the current original manifests, build identifiers, and active profile accessor. REA 6.7.0 analysed the original brightness components and middleware writer in `ev_90dd3acf4a9341568bfd6bffb4afa1c9b0906521145468e53c3dea516538c433` and quick-effect choices, controls and writers in `ev_3057b0e37a7412a95ca51fe92edc7ce458586d0726d4fdb228ffee46f01b7e0d`. Both renderer Lighting views load through a pinned lazy component.

| Product | Loaded Lighting chunk SHA-256 | Brightness component constructor range | Middleware writer SHA-256 | Brightness and quick-effect writer names and ranges |
| --- | --- | --- | --- | --- |
| 199 | `42fd9cae8d2784a005c7490bf8e20ea60716eb2b25ff197595c945c4997d264f` | `[20839,21814)` | `77b81cb14714492efa583f3b5102bf3fa48ea29332bb1167ea8617b03f03c42a` | at · `[1786840,1789640)`, Ht · `[1828707,1832295)` |
| 208 | `0d5ba6d8f7362f81a7c2782f43f59d85470a49c9ace2c998772170f41776ae01` | `[20814,21789)` | `3011518b8b88596f535d68b736e14495ee82aa75a05269a4fa430206451002ec` | at · `[730768,733568)`, Ht · `[772635,776223)` |

The original brightness and effect components ran twice in isolated Chromium. The middleware replay used the original device-local factory, original profile accessor, checksum function and profile exporter. All seven brightness events changed the device-level brightness and left the selected nested application record without any brightness field. Each of twenty-eight quick-effect events changed the selected application record, while the top-level quick-effect value remained Spectrum. The original exporter included the nested quick effect and omitted brightness. Every original export passed the original checksum.

Both products expose Static, Breathing, Spectrum cycling, Reactive, Starlight, Audio Meter, Tidal and rotational Wave. The original top-level factory supplies Spectrum when no application effect has been saved. Razinux preserves the missing application effect until a saved change is made and uses the measured factory default for the editor. It retains explicitly stored effects independently across application profiles, alongside existing button assignments and optional polling rates.

Device-level DPI and physical identity require a separate implementation. Physical application, live receiver behavior and active Audio Meter processing remain pending. No physical USB operations occurred.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `modern-performance-route-requests.json` | `6ee3558d29efaa9f77b73c37e4751b2e5543ba83959eafb05fa8cb05506fba1e` |
| `modern-performance-chunk-acquisition.json` | `10d2e498c23ec0d4461867a459520f4cb17fb015449a6571771995f487615933` |
| `pro-click-device-brightness-runtime.json` | `03941d2f10ca01104b790403b6f1a789e68d1fd86cc61fd6a3ebeaa81648e765` |
| `pro-click-device-quick-effect-options-runtime.json` | `4e91281e359177b62640d0381f1795667c68a04440cd9b218994773a7faaa3eb` |
| `pro-click-device-quick-effect-controls-runtime.json` | `0d3e8c0da5f723faadad66b0d83c11b0f3b997c89ea3bd5f9762133da87d6b32` |
| `pro-click-device-lighting-writer-runtime.json` | `dca948b05511a125863b22e46dd4d9d10995fa3a9ee5d36f158ae92f2eb3ec73` |
| `rea-pro-click-device-brightness.json` | `44ecaf5e23a5120fd32887bb084db71a18701d0280f6b91481e32b5b9e6b8780` |
| `rea-pro-click-device-quick-effects.json` | `d5e2a3ebae8596c4b4a49a475f6a988cbd09920c5dc17df1c30d7a1e1eaf7497` |

## Linux desktop acceptance

Two isolated desktop trials imported application profiles without an explicit effect, opened saved Lighting, staged a custom Static colour and then clockwise Wave, and verified the complete workspace after each save and after restarting the resident. Neither application profile gained device-level brightness, sensitivity or other settings. No devices were exposed.

| Product | Desktop verification SHA-256 |
| --- | --- |
| 199 | `ee08690750c595cbe2f9d06ca5ec39ff79a00a90c0747f7b97385c5273c16cde` |
| 208 | `13a61e817ca885f54f9960b2e74be47105d95ac1d3450bd23a4ed420089cb720` |

## Workspace-level device brightness

Razinux adds a local device brightness default for each of the two Pro Click V2 models. Until a brightness change is saved, the editor uses the original factory value, 33% enabled. The original brightness callback changes the switch based on the slider value and preserves the level when the switch is disabled. The workspace holds the saved brightness independently of application profiles, and changing it in one profile changes the local default in another profile for the same model. Effect settings remain independent and a brightness-only save preserves the absence of an effect in the application record. Individual exported application profiles retain their original scope. These local templates are keyed by catalogue product; pairing them with individual physical devices remains pending.

Both isolated desktop tests changed the workspace-level device brightness to 25% before saving any application effect, confirmed the application record still lacked both brightness and effect, then saved independent Static and Wave effects. The complete workspace matched after resident restart. No devices were exposed.

| Product | Desktop verification SHA-256 |
| --- | --- |
| 199 | `2eaccb12cfe09c6c3254f421a1b276438d9298b3eae56eb6e05b77d4561e1a1b` |
| 208 | `d349c4526f36942f5efb68660dd85fe80ff716d239e14d4bf85e960a719130e5` |
