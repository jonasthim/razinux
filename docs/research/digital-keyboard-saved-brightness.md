# Saved digital keyboard brightness

The pinned original BlackWidow V3 (590), V3 Mini HyperSpeed (600), V3 Pro (602), V4 X (659), DeathStalker V2 (661) and V4 75% (677) renderer brightness controls were executed twice per product. The original slider accepts integer percentages 0–100. A slider value of zero disables brightness. The independent switch retains the saved level, including disabled 100%.

The original middleware registration for each product declares `deviceUI.config.brightness.hasTwoMode` false. The original storage writer was executed with that recovered single-mode configuration and its original profile-brightness predicate, reached through the pinned forwarding module. The writer received the recorded renderer events and generated an original checksum-verified export for the disabled 100% state. Hardware operations were disabled during the original storage replay.

REA 6.7.0 recorded the original renderer and middleware writer source projections in `ev_80e738ef680ee4091ea411100193f4978fe38c409c3f0632b67d28f1183e2ceb`. The original application artifacts, acquisition and product builds are recorded in the [digital keyboard research](digital-keyboard-family.md).

| Product | Renderer SHA-256 | Constructor range | Middleware SHA-256 | Brightness writer range |
| --- | --- | --- | --- | --- |
| 590 | `d38d7651f93407b5004612c1c36f7c39e72636d3960d682f23ad6b1b4b0cd448` | `[5971857,5972832)` | `076e46342f3fc75fb6f80a4cc256447bbc72667c33092ee5aced6d38687000c5` | `Zu` · `[1588664,1592583)` |
| 600 | `ed094048c41d25a196f7f370d72a1f75536e9c80b4e4112a0238516b8e6f689b` | `[5592538,5593513)` | `ec7b24a57b8d1bd2674d4aced43d9974c86634f538d9a6fa61ffe05133d30cbb` | `NA` · `[1562909,1566790)` |
| 602 | `280418c8eed81f07d01266c0222ed3e3a16db0705b77c17ca3a4d7633a93c690` | `[6133301,6134276)` | `39bd22af5ea86f4f780f1753ac2ef10d2bdf771d986c938594918aaa9aeba78f` | `NA` · `[1562927,1566808)` |
| 659 | `966159e156ba5f16279056c42cde9626867a4fea4cf39c355b8e9d029fb6567f` | `[6014312,6015287)` | `59af6e6cb481499b14739ac4e3ae1ae228bb7087500edcb2cbe8542dfe9cac68` | `UA` · `[1236455,1240332)` |
| 661 | `2e4f2486c1bbb5f0f3e87e0f57af5af3d6319723a1076066a08e6428929d19f7` | `[6180863,6181838)` | `a95b29b2ab4eb2449719bd822cc7219a3444627e1ca57c30939b229e96555046` | `NA` · `[1562182,1566063)` |
| 677 | `54b958c34190d3b9f05e64373d49ea427e2737086778bf5f5a6a00f890230268` | `[5128141,5129116)` | `44c160bf83e9eabe917a35603be66359603f45baa37fc131b734dd1443792a7d` | `Zu` · `[1588670,1592589)` |

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-brightness-runtime.json` | `fba26333c1dc94ce2f1307afc28e97200c2ff1c67979adba76701df354d61b49` |
| `keyboard-brightness-exports.json` | `e9e9e6d4715998d5d44bf3d4dbe3fe607a9c5aebe5132db3618562322373ca93` |

Rust retains measured single-mode keyboard brightness in the imported profile. The saved Lighting page reuses the measured keyboard geometry, shared level and toggle controls, and saved-profile dock. Keyboard assignment and Game mode changes can be saved atomically with the lighting level. Per-key layers remain visibly unmapped, and physical lighting application remains pending.

## Linux desktop acceptance

Six isolated Rust desktop trials imported a disabled-100% reference profile, opened the saved Lighting page, enabled brightness, changed the slider to 25% and saved. They compared the complete workspace snapshot and verified it after restart.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 590 | `8c1ac458d15de9390e7ab2fb63cdaa00997432724a4e6e2c10cf07501be942e8` |
| 600 | `85b1ce1d57e7b1c366cbe826654a0bd49b17649c1c2bd0f8ae4d5b0b357e15c1` |
| 602 | `327f548921f2b08c4d4f1b27093f8f56afee5b5bb5dcabb31abf78cf12ad65e0` |
| 659 | `96029e3284eab0124ddf247d6b5b4beeaca3bc441ffb17b0583225e025b6103c` |
| 661 | `70ce2f6f97670aadfd951116331365762d54525615a0d1a497a78e7f80e4e486` |
| 677 | `867e2fc6c8fe8952eae1dd52b12ef78b112a5b5f9c525f33df702169d3f19ca4` |
