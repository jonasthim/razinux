# Saved Buttons for five older wired mice

The pinned Synapse assets were reacquired from the official product endpoints on 20 December 2026. The [older wired mouse performance investigation](older-wired-mouse-performance.md) records the manifest builds and middleware identity. REA 6.7.0 analysed layout factories, original assignment author callbacks and middleware writers in `ev_2c93959c261960f641005aeef3b6d8b6634ce48d6145d2370b3a3695d8815288`.

| Product | Renderer SHA-256 | Layout factory range | Middleware writer SHA-256 | Writer function and range |
| --- | --- | --- | --- | --- |
| 96 | `3d8e258b6541b595d35fd57e599642bb00c99d72261887bba4df70de4a926663` | 1368 · `[138095,142939)` | `e9dde7fbecc4550b04bbb1de9d304350f3164144b5506b0fcf8e1d05abe6fe7c` | Lt · `[1542226,1546531)` |
| 99 | `2c04a5521bf29526129ff83ec732dadc1cc069eaf5515ed029a0ff67eeab6741` | 1368 · `[105739,107803)` | `29f65dc99d065bae3b4b36eb5510c4ebac63f8ff2725ba2b5c67ead354cc2ef7` | Ht · `[1593048,1597379)` |
| 100 | `12a67f2656617a87da052df9c1610f82a98ed243dc9a0954e99375b43ea7b83b` | 1368 · `[139274,143693)` | `cc05523c328b410c79e1a373cfb310d3165194a42e282996d19e9f69def4f56f` | Ht · `[1560105,1564436)` |
| 101 | `c690ebef5b6e68384e123c5182420a28722f48690e371bb3c72d44b1938386fc` | 1368 · `[141433,145356)` | `566dc7294ef709e48dea2c9c93aabb6987e08431b12ccad8624514d0c5bd7727` | Ht · `[1557441,1561799)` |
| 140 | `1e3236c279b39962b13b0bca77cba41fc0b897722db494bc66cd68609d15d31a` | 1368 · `[106514,109977)` | `a9ea55a3dd1fd66969376ebe360407a40799920c363bdf4844f9e2109d2a62a4` | Ht · `[1557443,1561801)` |

Original renderer modules and the lazily resolved assignment editor chunks were loaded offline with their pinned React dependencies. Each product was run twice. The original callbacks produced the assignment rows, including a paired second-layer hold, keyboard chord, mouse button with turbo, wheel disable, media, sensitivity cycle and linked macro. The original middleware writer and profile exporter then saved and hashed the resulting profile twice with equal output. The original editor observations and writer runs performed zero physical USB operations.

| Product | Visible input slots per layer | Model-specific measured layout |
| --- | --- | --- |
| 96 · Lancehead TE | 11 | Two left and two right side buttons, DPI up/down |
| 99 · Jugan | 5 | Primary/secondary clicks and three wheel inputs |
| 100 · Basilisk | 10 | Two side buttons, DPI up/down and clutch |
| 101 · Basilisk Essential | 9 | Two side buttons, DPI cycle and clutch |
| 140 · DeathAdder V2 Mini | 8 | Two side buttons and DPI cycle |

The rendered layouts determine saved editor slots. The 96 and 100 middleware defaults also contain identifiers outside those layouts. The current editor exposes the measured visible inputs. The measured turbo restrictions exclude the two scroll directions and DPI cycle on 101 and 140. The 99 fixture uses the wheel-down slot for a macro and a second-layer keyboard chord, with the right button holding the layer. The other four fixtures retain the original mouse, chord, layer hold, media, sensitivity, macro and profile-navigation author rows.

These are saved software settings. Transport-specific assignment encodings, live hardware writes and driver-side execution remain pending. The Naga Hex V2, Naga Chroma, Naga Left-Handed Edition and Naga Classic Edition require their distinct sideplate groups to be mapped before exposing their Buttons editor.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `lazy-button-acquisition.json` | `3ad5ba824bc1a6737036fe5fb79c7920a26187db14378d6010e71fa12c788487` |
| `modern-profile-switch-acquisition.json` | `31ca53ce15b881801a35b7e331958774452ba6ce03e199a003d67420420ae55a` |
| `button-layouts.json` | `f4e99af020c94af3a83a144f32982dd943d96de07986db157d2badb5d152cad0` |
| `legacy-button-options.json` | `978ff1f901d9baf854ff207a03f17fbfd51c9484f2a03e1b8ec6cd3e749d7dd7` |
| `legacy-button-profile-exports.json` | `7b3da0882306cdfdf342f52d86a86eedc0e044b00472066a753ce243bd343b97` |
| `rea-legacy-button-with-switch-projections.json` | `3277a25c26b3fb773ef8dd040d563d4a46404872154f97ec249ff9c460a33e3f` |
| `buttons-96.synapse4` | `402deca194d4e4bf806ceddd4aad1cbcfaeae8366a0f062eaa615c36aa31b729` |
| `buttons-99.synapse4` | `13cbcb43dd3c8e6bc46cd1fd82baefc035eb8331c441e6fad551de19d7fbbd89` |
| `buttons-100.synapse4` | `e2bc818e8ebaa4823082d7b4f331aeeb4d10829e94d0937252e043c3dbe55d56` |
| `buttons-101.synapse4` | `859a3eb2f90e99d866a38bb6336db5e50e6fb5284e17a7246e05816c6ea8a909` |
| `buttons-140.synapse4` | `8b8aaa06376984b1f2bd67ac3ac6f481db157cfd19f8d4dcfc7bd74b4f72522a` |

The retained acquisition manifests pin each resolved editor chunk and its SHA-256. The REA projections record the source callback ranges. The five original checksum-verified profile exports are retained as the Rust integration fixtures.

## Linux desktop acceptance

Five isolated 1280 × 800 desktop trials imported the original exports, edited the Second-layer mouse action, restored the paired layer hold, verified the entire saved workspace and reopened it after restarting the resident. No physical input endpoints were available in these test environments.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 96 | `0e02f4c108c259ae68c2477ebed4bcaa30eccadf721f731831ea40d34aef3639` |
| 99 | `3734f2bf7a3dc49985186625ffc5038fbfb214ff8939f172f849caf57e580760` |
| 100 | `bc585bff8aa464231a397294e2ef585d74ee9039679353174ae8ea765540b2d9` |
| 101 | `73f2576b84dfc87f8f49faca41bc346a124dbcfeac384e274b4cad8204ea12a7` |
| 140 | `173e3347bbd170601ecfed81eaf2ef99556ac49c669d08adb4c150e2694302dd` |
