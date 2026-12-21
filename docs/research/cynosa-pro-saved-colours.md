# Saved Cynosa Pro colours

The [current keyboard lighting investigation](remaining-digital-keyboards-v-lighting.md) pins product 654 middleware build 2609301515, renderer SHA-256 `6b0db5091f9bf104b27ba8fcd8b43569668b505fae229bec9075f0b5d1338f3f` and middleware core SHA-256 `e8e15f0fbdb5708ad62c28490d1eb45a8fe2a414debcb232b57e48c4d7429f42`. REA 6.7.0 recorded the original controls and callbacks in `ev_98230feb2a07b3ab1fc3a9f3200687bfc949f9b03fb4078f59cafed759a21873`.

The original renderer route mounts the specialised colour picker with `customRadioPicker` enabled. The original source includes the palette `[4847156, 4847236]`, picker `[4847246, 4848250]`, effect checkbox callback `[4500217, 4500573]`, effect callback `[4848310, 4848666]` and inactive effect reducer `[4577844, 4578003]`. The original middleware effect writer `Wc` occupies `[1648745, 1651652]`.

In isolated Chromium, the original picker and checkbox callbacks ran twice, using the original saved profile's active and inactive fields as the initial state. The original effect reducers reproduced each transition. The middleware writer and exporter generated eight checksum-verified transitions twice. The measured palette includes green (`#00ff00`), blue (`#0000ff`) and cyan (`#00ffff`) for Static and Breathing and the exact three-colour gradient string for Breathing effect 194. The inactive effect's ID and setting were preserved separately on every transition, including when switching away from the gradient.

Razinux stores both colour selections in one saved effect value and keeps the inactive selection when switching active mode. The shared desktop effect controls display both choices and enable the active colour selector. Invalid gradient Static values, unsupported colours and malformed or incomplete active/inactive pairs are refused. The existing profile save transaction validates the complete effect against the device family. These original and Linux executions were isolated from hardware. Physical application remains pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `digital-lighting/cynosa-pro-colour-projection.json` | `cdc8c0a65540e69e0ee3ecc2089198bd3feb64c0f7601b3e383e784c7081c476` |
| `digital-lighting/cynosa-pro-colour-runtime.json` | `8ca5c368ec48226ac8230ba3a90fe7618eeecf50bd9ea1591e6e49e035268685` |
| `digital-lighting/cynosa-pro-colour-exports.json` | `eeb53d5137cff380f6b551e694ee17ffabad9c153a6b261e901137f9453b5e57` |
| `digital-lighting/rea-basic-effects.json` | `9958403e1562b1056aa5a7514142e3222c26d5df3c2417306d7ee0ebbaeb721b` |
| Isolated Linux desktop receipt, product 654 | `5a41e6f7d353feb71aed1f713d688f1a5b46e72685cf9bf5f65ac6413b818538` |

The isolated Linux desktop trial edited Static blue, switched to Breathing, selected the measured gradient, switched back to Static and then to Breathing again. It verified that both stored colours and unrelated profile settings survived each save and resident restart. Earlier desktop trials were retried after OCR missed the visible mode control and status notifications overlapped the colour menu. Device access was disabled.
