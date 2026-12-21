# Original and updated Barracuda 2.4 saved spatial audio

The original and updated Barracuda 2.4 (products 1339 and 1412, middleware 1.0.0, builds 2611120907 and 2611120910) expose the stereo/spatial switch on the current playback page. Their stock profiles contain `thxSpatialAudio: {isEnabled: true, mode: "auto"}`. The current renderer switch and the original legacy THX V3 profile writer were each exercised twice. Switching to stereo, spatial and stereo emitted the corresponding Boolean through `ON_SET_SPATIAL_ENABLE`, and the writer retained the `mode` field. The original exporter emitted `isEnabled: false` with `mode: "auto"`.

The original profile converter also maps `SpatialApplications.Mode` from the legacy `Manual` value to `manual`, and other mode values to `auto`. The converter was executed with both inputs, and a profile seeded by its Manual result was passed through the same reference storage and export sequence. The Manual mode was preserved on both products. The current playback page does not expose a manual/automatic mode selector. Razinux retains this imported mode as immutable profile metadata when editing the spatial choice.

Like the two Barracuda Pro variants, these original renderer lifecycle methods disable Esports mode and move the live renderer to Standard when the spatial toggle is enabled. Repeated isolated component and reducer execution demonstrated this interaction and showed the mode-only renderer action modifying local state. The profile storage writer preserved the saved equaliser. Razinux preserves the stored equaliser when editing an imported spatial setting. Physical rendering and live playback routing remain pending.

REA 6.7.0 recorded the original code projections in `ev_91be81aba917a909cde713b824ade6dc5d253ec58536c969bfd123d7a6146e46`.

| Product | Renderer SHA-256 | Switch / lifecycle source ranges | Middleware SHA-256 / writer range |
| --- | --- | --- | --- |
| 1339 | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | [5324082, 5324577], [5343637, 5346365] | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b`, [1542786, 1544582] |
| 1412 | `0b85ac88d8e8614d40b8e1cd7b18eea4511ec62b46d3c612970227ffaced4ddb` | [275625, 276111], [295138, 297866] | `d73ee8fc02a220888a56dd3bb01bf62487999a4528e5969ce0636c8801b16671`, [1399988, 1401778] |

Renderer entry source ranges for the converter and mode reducer are [7018, 7807] and [5027096, 5027140] on 1339. On 1412, they are [294448, 295237] and [283007, 283066] in `ui-main.js`, SHA-256 `d41ea47a7002ef03c3060b42faa9b1632737e711d9ddfef0f706542a65627639`. Both reference executions made zero physical USB operations.

| Evidence artifact | SHA-256 |
| --- | --- |
| `spatial24-renderer-runtime.json` | `5b13c18157ca4bbb915cca291fcf83d5073e83baba8ada613b6823ee21729325` |
| `spatial24-audio-exports.json` | `1e4d1fec70ed126cfeec3624cec729c153f7e5d0e31766b48081ed8fbf079cf5` |
| `spatial24-manual-audio-exports.json` | `a27f778b36845dd041752acdc48611daca856e2eb4d33120393f32a8d8f7b4c9` |
| `spatial24-eq-interaction-runtime.json` | `189ce8648b8a027822705ee68e1a201af7d5559c734addd04f260f07eb273237` |
| `rea-spatial24-mode.json` | `c1fa170074061ce4599c297f12b51a4dd9b5725a6679e9f8e8b265e283e2eb21` |

Native desktop acceptance imported both edited equaliser profiles with Auto mode, toggled and discarded the spatial choice, toggled and saved it again, and restarted the isolated resident and desktop. The stored mode and both equaliser banks were preserved. Device operations were disabled.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1339 | `5083fe33e4c7ed8d4a88c67db47454836d5af9034009efc429400af587cae022` |
| 1412 | `614a4202e8f1487314618e392f365109306426df957906b29718b1bad4696781` |
