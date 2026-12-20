# Saved Buttons for older Naga mice

The [older wired mouse performance investigation](older-wired-mouse-performance.md) records the current original manifests, build identifiers and middleware hashes. REA 6.7.0 analysed the pinned renderer, assignment editor callbacks and middleware writers in `ev_2c93959c261960f641005aeef3b6d8b6634ce48d6145d2370b3a3695d8815288`.

| Product | Renderer SHA-256 | Layout factory range | Middleware writer SHA-256 | Writer function and range |
| --- | --- | --- | --- | --- |
| 80 | `c76ff74c3eb1e069c5ab06a898a3b8adcab2a08a68d4df02c51a81cdb4fa5900` | 1368 · `[104673,113286)` | `75f0e4d348904a7aae69fa578e2375d897af8fb75e20136fda5a82ef730e91e0` | Ht · `[1596636,1600967)` |
| 83 | `6162b65a66cf319af68a3680c0d3cd26ecd407b3baeb7f498aab88d55c7c9017` | 1368 · `[105309,116935)` | `6ded8e6726a521cb9dbbd562c1825f5b9a75d209fbd73d673f70bcde43ac2c47` | Ht · `[1566986,1571317)` |
| 141 | `7a99be77e8c2f86d44a292888dbb4ca9fb9db7c1ab3aae8f99d22c6c27f2b74d` | 1368 · `[104505,115982)` | `213c864d0626a34315ecc6104e415bcaa2f50c89eeee8ef3d194e6402b4935b0` | Kt · `[1545592,1549923)` |
| 147 | `5b7cd8d0c18c4b2de51490e611d34e293d54c289b3caf53d50d4c3b021101096` | 1368 · `[105713,120967)` | `97f27dcf2864b7f2e0036094dffc819cd875bcc244b845e21160590ec4250fca` | Kt · `[1545760,1550091)` |

Original renderer group factories and assignment author callbacks were loaded and run twice in the isolated browser. The original middleware writer and profile exporter then saved and hashed each group separately on two matching runs. The group indexes returned by the renderer and middleware agreed. No physical USB operations were performed.

| Product | Top inputs | Side group indexes and names |
| --- | --- | --- |
| 80 · Naga Hex V2 | 9 | 1 · `7ButtonSide` |
| 83 · Naga Chroma | 9 | 1 · `12ButtonSide` |
| 141 · Naga Left-Handed Edition | 10 · includes cycle profile | 1 · `12ButtonSide` |
| 147 · Naga Classic Edition | 9 | 1 · `2ButtonSide`, 2 · `7ButtonSide`, 3 · `12ButtonSide` |

The top DPI inputs of 80 and 83 use `Button5` and `Button4`. The middleware defaults also use `RepeatScrollUp` and `RepeatScrollDown` for the renderer’s `RepeatScrollLeft` and `RepeatScrollRight`. 141 and 147 use `DKM_M_01` and `DKM_M_02`. 141 exposes the `DKM_SB_01` cycle-profile slot in its renderer. The same identifier appears in the 147 middleware defaults outside the visible renderer group. 147’s two-button panel has `Button5`/`Button4`, while each numbered panel has its own `KeyInput` group. The checksum-verified profile exports preserve independent paired holds, keyboard chords and linked macros per side group, even when a numerical position occurs on two panels.

Physical plate detection and device application remain pending for these four models. The software profile editor displays only the group layout observed for that product.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `naga-sideplate-layouts.json` | `1df6c4a9da0a9725d7cdb9d7661d8a3bcc0c8875ab4c529a72de01b32ca6d945` |
| `naga-sideplate-options.json` | `babda3bcc2041817df3ecc3c01cbe240d3d003d2819a5ca71bb444088898bd35` |
| `naga-sideplate-profile-exports.json` | `a8c95844042b181f4dc6d2f01b5d3380a15fe3949051b996f142c488d948d185` |
| `lazy-button-acquisition.json` | `3ad5ba824bc1a6737036fe5fb79c7920a26187db14378d6010e71fa12c788487` |
| `modern-profile-switch-acquisition.json` | `31ca53ce15b881801a35b7e331958774452ba6ce03e199a003d67420420ae55a` |
| `rea-legacy-button-with-switch-projections.json` | `3277a25c26b3fb773ef8dd040d563d4a46404872154f97ec249ff9c460a33e3f` |
| `naga-buttons-80.synapse4` | `06488675a90aa3e126746be3ce1bf0e44defebac1125cab7d7b0f9d997974a4b` |
| `naga-buttons-83.synapse4` | `0d8af05af3385f97a2c0fcaa4deaee71347f15fe50691aa7802d349aa6b1f5a5` |
| `naga-buttons-141.synapse4` | `e948898e4fd7602cb4eaa0f592a1613a2127eabd59df9cfda14cf81ce8f7420a` |
| `naga-buttons-147.synapse4` | `e097d39bf75690fc350353f46e54c4bdd6c2dff018b011d3e89ef7e7232c8fec` |

## Linux desktop acceptance

Four isolated 1280 × 800 desktop trials imported the original exports, opened the measured sideplate layouts, changed a Second-layer assignment and restored a paired hold, while preserving all remaining panel assignments through a full saved-workspace comparison and resident restart. No physical input endpoints were available in the trials. The Classic Edition test retained the two holds from the other panels.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 80 | `06ad3b2e16912725fedfb82c08d70d492c329b63038dee886ab86bded27100ef` |
| 83 | `640d5899dee4a5b9319ef2cb8e4965e14c38715fc36a5c9f0449c79b5e055ed3` |
| 141 | `92fbda28d1957145742d7cb9a6fbb29139d8b6e801347fb096b399e24173e8bc` |
| 147 | `62024582ea57091fa2517844d68c42a55bb22f24bb8b1461a1f18a0ab7967916` |
