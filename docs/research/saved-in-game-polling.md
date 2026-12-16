# Saved in-game polling

In **Profiles → Edit saved settings → Performance**, Viper V3 Pro and DeathAdder V3 HyperSpeed profiles have an **In-game polling** switch and separate wired and wireless rate selectors. Switching the preference off keeps both selected rates. **Save to profile** stores those preferences with the ordinary polling and the rest of the profile. A saved wireless rate is a profile preference whose availability on the device depends on the receiver and firmware.

## Reference recovery

The replay used the pinned product renderer, factory and REA-indexed middleware for each model. Ranges are half-open UTF-16 offsets.

| Model | Renderer reducer and SHA-256 | Factory default range | Middleware writer |
| --- | --- | --- | --- |
| DeathAdder V3 HyperSpeed, product 196 | `[4557971,4560065)`, `bb2a7191b78d156fe3c75b60357e3e6f2638573fb110388a4f8b0a5903f67ede` | `[148196,148246)` | `Rt [1551611,1552440)` |
| Viper V3 Pro, product 192 | `[4624767,4626861)`, `4550639fbf408e7aca187ad1e8fb2cd25ba1408597a7c43daa40a1d50c747b4f` | `[148335,148385)` | `Rt [1551611,1552440)` |

The per-model evidence records the exact middleware and factory hashes, versions and REA evidence IDs. [DeathAdder V3 HyperSpeed artifacts](deathadder-v3-hyperspeed-performance.md#reference-artifacts) · [Viper V3 Pro artifacts](viper-v3-pro-performance.md#pinned-reference)

The factory preference for both models is disabled with 1,000 Hz stored for each transport. A saved profile without a preference starts its dormant controls at those values. Opening such a profile preserves the missing field until the user edits the preference. The replay initialized each original renderer reducer from the factory record, enabled the setting, changed only wired to 500 Hz, changed only wireless to 8,000 Hz, disabled the setting and enabled it again. Both reducers sent the same five requests. The two rates remained present in the disabled request and were reused on re-enable. The original widget disables the in-game rate selector while the preference is off. Replay SHA-256 `f1b1c3276db195813b60b398ea966ac2d85161d7e058f52f5640721a36cd9946`.

The Rust workspace validates both in-game rates against the model's separate saved-profile lists. Unit and integration checks keep ordinary rates, hidden DPI stages, Rotation and curves intact during edits, reject invalid transport rates and round-trip both models through the workspace codec. Runtime game detection, transport negotiation and actual device application need their own Linux and hardware acceptance.

## Linux desktop verification

The stock desktop imported the reference DeathAdder profile and kept its ordinary rates of 500 Hz wired and 8,000 Hz wireless. The saved editor changed only the in-game rates to 1,000 Hz wired and 2,000 Hz wireless, disabled the preference and preserved those values when saving. The isolated resident restarted with both rates present. The reopened desktop enabled the preference again and saved the same rates. Workspace generation stayed fixed while the draft was open. The resident ran with devices disabled. Desktop receipt SHA-256 `c4f93749606eb9646a8284a06fea750d3be71ef2408f59f18d3a71a75b10c1f8`.
