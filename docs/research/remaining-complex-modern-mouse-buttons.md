# Saved Buttons for four additional modern mouse models

The current official product renderer and middleware distribution was reacquired on 20 December 2026. The original renderer layout factories and both-layer lazy assignment controls were executed twice, with the physical bridge isolated. Original mapping writers and profile exporters produced checksum-bearing profiles for the Basilisk Mobile, Cobra HyperSpeed, Basilisk V4 Pro and Basilisk V4 HyperSpeed. The original default factories were also invoked and the AI prompt editor callbacks replayed for these products.

REA 6.7.0 evidence `ev_2ce094a7076769f7455e1309604b4880386cecfb4acdd8be67856277a8f4bbcc` identifies the retained exact layout, editor callback and mapping writer projections.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Factory range |
| --- | --- | --- | --- | --- |
| 211 | 2611250617 | `8d9925879a562aed6be972c958bb07752958366b36862124d2c2a8ac795e740e` | `f2ca77212c008ee0168822d6be7f9f6502016bd467beb59129015a48f3265ae0` | 1734 · `[242051,254123)` |
| 218 | 2611250731 | `b6dcaacb30b8b450105a61d6411cb220af293ceac5ae1080ac7727f58406b8f8` | `0150a8570faea66ad67f0e94562f04e308b21ec96b02963823c3d6bd08ee06cf` | 3298 · `[7171,18231)` |
| 226 | 2611161221 | `3a8e38bbb7ad5b9bd2325d813e507624574ea4f3e868584772fbdb698aa5ed29` | `6c381782e407a29da5f813e5db6bef178fb42fc74fd92a873a9fce3cddb8da6b` | 3298 · `[228150,242185)` |
| 235 | 2611161215 | `1a0ba7f34dc956f6cf2686c7a4e9b42c8d654dee02fff15a1cae822ef5b915c0` | `46674c969f259d9fc51245fad9867b4c0568c955b0d98077c5912670c0e013f1` | 3298 · `[228128,240263)` |

| Product | Renderer main SHA-256 | Layout factory range | Middleware writer SHA-256 | Mapping writer range |
| --- | --- | --- | --- | --- |
| 211 | `b34f57c0830b47a8ed90c4abb3da2e6f8b3e5890771f1bc80a22a30f546c446d` | 1368 · `[120011,124685)` | `db017b485e7e85c44f65c3a4aacd6a8d124693eb2a5aa298d0fa2d81edb392f9` | `[1537575,1541906)` |
| 218 | `7f004107c5e49b8b33fe9b93dd95e427115705d8cd558e986077c89b19f6655a` | 1368 · `[121492,125851)` | `f775abc7f0b3f3767652cda94eac5ac301bbecab84c72283eb064504d7f9c915` | `[594929,599260)` |
| 226 | `37c7cbaf8f6e271c689ff7c086649964b582ae6ad14c83d9946bebc8430e8d1e` | 21368 · `[55100,61753)` | `57efd94f4524122d9e1ac5f940dfa7395e84d2bb170d56cf3edf0c7e67fe0fa4` | `[1554276,1558581)` |
| 235 | `233bce9bf0a0716d2c682757793aa5f651546a6cd2b046e963ce6a24c266e71f` | 21368 · `[56715,62387)` | `cb1aaf73c19d83ff28bdb2b02520e8f6d817a7e3c2aff653145ad26d6e2b8a21` | `[1554276,1558581)` |

| Product | Input slots per layer | Editable slots | Turbo inputs | Wheel-mode remapping | Dedicated AI prompt |
| --- | --- | --- | --- | --- | --- |
| 211 | 11 | 10 | 8 | No | Yes |
| 218 | 10 | 10 | 7 | No | Yes |
| 226 | 14 | 14 | 12 | Yes | Yes |
| 235 | 13 | 12 | 10 | No | Yes |

The Basilisk Mobile and Basilisk V4 HyperSpeed describe their wheel-mode button with an empty assignment-function list. Razinux renders its fixed action and disables saved reassignments. The Basilisk V4 Pro permits reassigning the wheel-mode action on twelve inputs per layer and includes a dedicated second-layer hold with a factory hyper-shift row on each layer. The Basilisk V4 HyperSpeed also exposes a dedicated second-layer hold. The original Cobra HyperSpeed sensitivity-cycle slot excludes paired holds and held macro playback. Its dedicated AI button and the Basilisk V4 HyperSpeed AI button exclude sensitivity and relative profile navigation. The Cobra HyperSpeed AI and cycle slots expose the distinct combined keyboard/mouse editor, which remains pending.

The original AI prompt editor offers Text and Image. Its mapping callback produces an aiLauncherGroup containing OPEN_PROMPT_COMPOSER and chat or image. A separate voice-input field is preserved as stored intent, including values authored by the original callback. The currently retained renderer does not display a separate voice-input control, so Razinux preserves the field when changing the prompt type. The original AI service selection and its Linux prompt launching and voice behaviour remain unimplemented. Saved-profile edits can represent the measured prompt assignment and do not invoke the vendor service.

The stock factory lists specific default rows, including prompt composer and dedicated second-layer hold. Some factory defaults refer to hidden inputs omitted by the editable renderer; those remain pending. The renderer describes the fixed wheel-mode controls, while physical behaviour and unassigned firmware fallback remain unverified.

Razinux derives input slots and restrictions from the exact catalogue product and imports checksum-bearing standard and prompt assignments. Tests verify both layers, the fixed wheel-mode assignments, macro links, paired hold restoration and unassigned-profile persistence. Physical application, advanced action types and combined keyboard editing remain pending.

| Retained evidence | SHA-256 |
| --- | --- |
| `remaining-mouse-button-layouts-runtime.json` | `ef5ee529bc0ac714bff27c63c5a8cdc05061d00b77823fef250e393a54666245` |
| `lazy-button-acquisition.json` | `d614d2fa643e7e718d24f5728571f45605b1ea736a5b550fcb1b097b13c30fcd` |
| `modern-profile-switch-acquisition.json` | `02c5029803427059bb57f73324a05b8beeba056d5baf59a663290d654c075e65` |
| `remaining-mouse-button-options-runtime.json` | `7c1e4a858d9fe1bacb3e12119972a119b4a60b67affc5cb289849b6fce4aefe4` |
| `remaining-default-ai-acquisition.json` | `9256751115b34c6c0f7c886dd3beb231f681d8981632675870dec56cafc0cf31` |
| `remaining-default-ai-runtime.json` | `df06a6b558882f423fc693981a41cffae5389f93eca75b51b4751273de5be3da` |
| `remaining-modern-default-mappings-runtime.json` | `af980e949d38d60ec0149e91f6e701c2b0d656fa4e01919d6c93ef7446b6f48b` |
| `remaining-complex-modern-button-exports.json` | `2bcce1c925be378a490c807fe8ce9ecc3213dc56d7e366488f7d0fc3106f2c22` |
| `rea-remaining-complex-modern-buttons.json` | `9068cb58556ea2909f438f46eafae71eff0eccb1586f718d5a158d0116985e60` |

Original checksum-bearing exports are retained as Rust test fixtures.

Four isolated desktop trials passed. Each changed secondary-layer Secondary click to the AI image prompt assignment, restored a paired hold, saved to the unassigned profile and confirmed persistence after restart. The aggregate receipt SHA-256 is `a6a93f4063d2e683d3ab2d6d43cb04efe511b45e5c85f60ed80b4615472761e7`. The desktop executable SHA-256 is `ca1a4c118b321da01f070c77c130c445d6cf3663221bdc179afc6979f53cbdd6` and the resident executable SHA-256 is `12b6c563d17c3571e886c3655d2d11e72acbdf77f9912e43e29fd4fc270cb118`.

The later [Pro Click V2 application-profile investigation](pro-click-v2-application-profiles.md) recovered and exported ordinary keyboard chords through the combined editor. Standalone keyboard chords are now supported on the affected dedicated inputs. Keyboard-and-mouse combination and predefined application actions remain pending.
