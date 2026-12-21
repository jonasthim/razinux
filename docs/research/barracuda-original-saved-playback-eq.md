# Saved playback equaliser for the original Barracuda Pro and Barracuda 2.4

The current separately pinned product definitions for Razer Barracuda Pro (1337) and Razer Barracuda 2.4 (1339) expose standard and esports playback equaliser banks. The current manifests match the retained catalogue. The original product factories, renderer range declaration and preset callbacks, middleware equaliser storage writer and profile exporter ran twice in independent offline Chromium contexts. The original renderer declares 25 steps from −12 to +12 dB. Both products have ten bands spanning 31 through 16,000 Hz, standard Game selected by default and Apex Legends selected in the esports bank. Both preserve the opaque Fortnite identifier `fortnite`.

REA 6.7.0 recorded the original factory, renderer and storage projections in `ev_3baad86422deab11c92d27b7c8b714c589f9f4d8386279ae63ca7eb56c4d384a`.

| Product | Build | Manifest SHA-256 | Renderer SHA-256 | Renderer bounds range |
| --- | --- | --- | --- | --- |
| 1337 | 2611120907 | `81ebb6d61dd4929003c478f5d4727e13cb5a03c3af65c2205e0ddb9cbbc4ba92` | `3e2e834a0ed36ecf2b3d38ea910db6a1f71b4f35782c52e8060201752be6d27f` | `[5501997, 5502037]` |
| 1339 | 2611120907 | `5b0bf1b39506e6c6b29465bfd525d81be74b52f65952a188660d6b5b1bec1602` | `2dad5e222ae614cba692a227758b830625460504a9bf6abcd6ab89f2223c4266` | `[70865, 70905]` |


| Product | Middleware writer SHA-256 | Export writer range | EQ storage function range |
| --- | --- | --- | --- |
| 1337 | `5091cfdeae2a2a34863f172b5166922e00d7c70bf6325ba19936685b24d2db35` | `[1681155, 1682394]` | `[1266978, 1267677]` |
| 1339 | `4dd1fe7568c4b81b51e573167d1b1ca35fe53ef216a8f2a76eedd2dd11bdae1b` | `[1681174, 1682421]` | `[1266988, 1267687]` |


Razinux admits and edits both banks and their selected preset, default and current gain data through the existing saved Audio profile editor. The newer catalogue products 1411 and 1412 share the display names but use different current renderer implementations. Their mapping requires separate runtime evidence. Other saved audio controls, physical endpoint routing and DSP equivalence also remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `runtime-configs.json` | `7e6c7d5e98183ee6301683238426fc7afbc5e194fb4c105954b773132391de54` |
| `ui-eq-bounds.json` | `e047afd8836da7a9579cbe538594cb0b9e9ec55609fb278a6f24640be56cd5d6` |
| `stock-audio-exports.json` | `d907cd3899159a69f3177ae03075c2b88e2b0cf5bae263250b0a554be95f7663` |
| `custom-audio-exports.json` | `d5310be1fe78d3b21616f0988a607004829a6b7b1676567ec9c597e39768da8d` |
| `eq-editor-runtime.json` | `c8cb18c81bd29b61677beeeff016baec3da128dc7bc6e9ce09b09bfb65100437` |
| `edited-audio-exports.json` | `fb43d849ae5c53b66606d39ab31c5d92fb320c38fc3b08e86df2a014fb5ddea0` |
| `rea-playback-eq.json` | `d3d9315b5fb267a349b4a40baa47d8aa8e3546563277067e49be2e4a0421ee2f` |

The isolated native desktop imported the Custom profiles, selected Movie, flattened and restored it, edited the Esports CS:GO band and confirmed both banks persisted after a restart.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1337 | `49c7bce67685f88f81060ed8fad1f9d82da947e1699c8ab3a8e2b53d206ef721` |
| 1339 | `3f61ad8e34f27dd85ffcbd9cec68c94969e618098d7e6985e1296bb2900d869f` |
