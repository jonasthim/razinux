# Pro Click V2 device-level Performance defaults

The [Pro Click V2 application-profile investigation](pro-click-v2-application-profiles.md) and [remaining modern mouse Performance](remaining-modern-mouse-performance.md) record the current original manifests, build identifiers, device-local factory and original middleware profile accessor. REA 6.7.0 evidence `ev_ef5d78387029d1bdd558ca6d30359b6e19b6465ee8cb60995fd1e7f2c8bfad3f` records the exact lazy Performance parent components with their stage-mode callback, numeric bounds and renderer.

| Product | Loaded Performance renderer SHA-256 | Constructor and single-stage calculation source ranges | Middleware DPI writer source range |
| --- | --- | --- | --- |
| 199 | `aaf48bab18ac97814062e18073653fe4b66403587bbc848d5c387afb2da30c6f` | `[212763,215572)`, `[215847,215989)` | `[1802076,1803984)` |
| 208 | `43bb7f901dea553ecf8ebfbb95931053ee48c7b32a4b03433a13142e90d64f42` | `[212152,214961)`, `[215236,215378)` | `[746004,747912)` |


Both original configurations expose five stored stages. The factory stage bank is disabled. The initial selected stage is 2 (800 DPI) on product 199 and 3 (1600 DPI) on product 208. The original component loads a single-stage control in this mode with 400–6400 DPI in 50-DPI steps. The full stage bank supports 400–30,000 DPI on product 199 and 100–30,000 on product 208. Both expose 50-DPI increments, a minimum of two visible stages, and no separate X and Y control.

The original renderer callbacks ran twice. Selecting the full stage bank enables it, stage edits preserve individual values and hidden stages, and switching back to the single-stage mode emits a clamp of every stored stage to the 400–6400 range. The original writer was replayed twice with the exact emitted events, keeping the separate top-level 1800-DPI field. The original writer persists a disabled-bank intermediate state and then the clamped values. Razinux validates and saves the completed state atomically.

Both wired and receiver modes offer 125, 250, 500 and 1000 Hz. The original factory uses 250 Hz on both modes for product 199 and 500 Hz for product 208. The original polling writer updated the top-level preference and the currently selected nested application record. Both 1000/125 and 250/250 exports passed the original checksum. The nested exports preserved the polling fields but omitted the device-level sensitivity bank. The renderer root hides the polling control in BLE mode.

Razinux exposes the device-level local defaults after importing an application profile, shares the device bank across application profiles for that model, and retains original nested polling values independently. Explicit wired or receiver polling edits update the selected application preference and shared device default. Changing DPI preserves the application's existing polling values. Individual application-profile exports preserve the absence of the device-level DPI and brightness fields. Physical pairing, firmware application, and actual profile-switch behavior remain pending. No physical USB operations occurred.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `modern-controls-runtime.json` | `2e9841041c2bf8a71b06614512a16ed2a3070535bcb3ba7f9ead2274991ebcae` |
| `single-profile-device-settings-runtime.json` | `febed1af24e771ddfefcbe50dc4c2eb2c8ec7521b7ec6807efe2cc5e27a24f5f` |
| `pro-click-performance-parent-runtime.json` | `85b229aed364fd28ef1e2e6f58757174dbe339d73ac0a5897b32b54d43a2c3cd` |
| `pro-click-device-performance-writer-runtime.json` | `1a93c3b80fa67a4ef8b0c4d88e49a8975838e6a0e6f329c7552c6de73daf638c` |
| `rea-pro-click-device-performance.json` | `4fac83e4a02a9666b1de2e4c68e289c1c7b76add20d17918539a09daa1c50823` |
| Isolated Linux desktop receipt, product 199 | `2807b3fb3d4d0068a6380a64104d891a0533674caf4580b25cb0841196e8a0cd` |
| Isolated Linux desktop receipt, product 208 | `150feae98e917a37f517a704935dc5c4b2db3f1c36378c23ae44f6ba421ff12a` |

Both Linux desktop trials exercised the stage-mode switch, numeric editing, stage visibility, separate wired and receiver polling, explicit save, clamp and resident restart. They verified the exact saved workspace document with device access disabled.
