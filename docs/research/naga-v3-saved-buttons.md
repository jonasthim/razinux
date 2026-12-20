# Naga V3 Pro interchangeable sideplate Buttons

The current official product renderer and middleware distribution was reacquired on 20 December 2026. Its original layout factory exposes thirteen top inputs and three distinct sideplate groups of two, six and twelve inputs. The original lazy assignment editor controls were invoked twice for each input on each plate, including the duplicate KEY_1 through KEY_6 identities. The original mapping writer was invoked separately for the top group and all three sideplate groups before exporting its checksum-bearing profile. Physical device access was isolated throughout.

REA 6.7.0 evidence `ev_fb8a856779581043a1bb9042fb3c9cdc90bdc49734d0826a20786112fd2e46df` identifies the retained exact layout, editor callback and mapping writer projections.

| Artifact | Version or range | SHA-256 |
| --- | --- | --- |
| Middleware manifest | 1.0.0 · 2611170440 | `da526f6f466f4bc086398b86af3fca1a839b4146e3853157fd968ae32d42c390` |
| Middleware main | 20783 · `[235872,258592)` | `484e9f63633d5a27bbac74719146651fc34e8446bb98a2073d5cdab174f20371` |
| Renderer main | 1368 · `[139807,156768)` | `f8fc900abae3a8a274b9635fb1fc0d9269adb82bd20ebb6d745ec73264995736` |
| Mapping writer | `[1594368,1598947)` | `fa7ca84b1f6632a8b1fb319629b0dc659ff5653cb9a6a01d7256c2e13a7b6165` |

The original getButtonSideName factory method returns 2ButtonSide, 6ButtonSide and 12ButtonSide for selector values 1, 2 and 3. It aliases selector 4 to 6ButtonSide. The original mapping writer saves independently under those names. The six-button and twelve-button plates both identify their numeric keys by KEY_1 through KEY_6; the six-button plate has positions 1, 2 and 3 on the right, and 6, 5 and 4 on the left in the original renderer. The two-button plate uses Button5 and Button4.

The exported fixture independently stores a Control+C assignment on the first two-button plate input, a Forward assignment on six-button plate button 1, and a Disabled assignment on twelve-button plate button 1. Its second-layer assignments include another Control+C chord and separate macro links on the two- and twelve-button plates. The top-layer fixture includes separate prompt-composer assignments, relative profile navigation, supported turbo and wheel-mode defaults. The original renderer exposes a dedicated second-layer hold, a prompt button, and a wheel-mode button.

Razinux preserves the separate plate identities and renders all 33 input slots per layer. Its saved profile editor supports measured standard assignments, macro links, paired holds, relative profile navigation and supported turbo. The original prompt button excludes the ordinary keyboard assignment, sensitivity and profile-navigation choices; the distinct combined keyboard/mouse editor remains pending. Firmware fallback for wheel tilt and on-the-fly sensitivity scrolling, physical plate detection and device application, advanced action types and AI launching remain pending.

| Retained evidence | SHA-256 |
| --- | --- |
| `remaining-mouse-button-layouts-runtime.json` | `ef5ee529bc0ac714bff27c63c5a8cdc05061d00b77823fef250e393a54666245` |
| `naga-v3-sideplate-button-options-runtime.json` | `66a25fc34e84d87589e241ba4b401ecf76477acbe9e2736fc3ac24e88c11dba2` |
| `remaining-default-ai-acquisition.json` | `9256751115b34c6c0f7c886dd3beb231f681d8981632675870dec56cafc0cf31` |
| `remaining-default-ai-runtime.json` | `df06a6b558882f423fc693981a41cffae5389f93eca75b51b4751273de5be3da` |
| `remaining-modern-default-mappings-runtime.json` | `af980e949d38d60ec0149e91f6e701c2b0d656fa4e01919d6c93ef7446b6f48b` |
| `naga-v3-sideplate-button-exports.json` | `1b55ad688e83db6c5b8685e6c3d80c9348f13ce8b63b7b919b187e89ba78317a` |
| `rea-naga-v3-buttons.json` | `c27731a70e0364832bdb69675d17bffe14126072c9bde22ce1a98df737307f0a` |

The original checksum-bearing software profile exports are retained as Rust test fixtures.

The isolated Linux desktop rendered all three plate groups and changed six-button plate button 1 to Back, while twelve-button plate button 1 remained Disabled. The saved workspace persisted after restarting the resident. Desktop acceptance receipt SHA-256 `65c82c1fbbae69f09a8c3b2544b671e6b97a20383f9d609e8a2d9224026fd9a8`. Desktop executable SHA-256 `875d70ae2248db51b16ac33d0420cc9309d60bff8bdcaaa0974a3a468638d902`; resident executable SHA-256 `3955fa755b374dc3ca878de12eb60625e386a43aee2123d15f1cafbfc902996e`.

The later [Pro Click V2 application-profile investigation](pro-click-v2-application-profiles.md) recovered and exported ordinary keyboard chords through the combined editor. Standalone keyboard chords are now supported on the affected dedicated inputs. Keyboard-and-mouse combination and predefined application actions remain pending.
