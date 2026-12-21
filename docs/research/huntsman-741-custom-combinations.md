# Saved custom Game mode combinations for Huntsman V3 Tenkeyless 8KHz

The current product 741 reference records three custom combination slots. Two original-runtime executions enabled slots, selected both keys, rejected a reversed duplicate, rejected the reserved Alt+Tab combination, rejected Application and unfocused Left Super, saved a focused Left Super combination, disabled a slot without removing its keys, and cleared that slot. The original renderer publishes the entire Game mode state and changed `combos` as a separate combination event. The current initialiser gives nested `gamingMode.customGameMode.combos` precedence over the top-level default `gamingMode.combos`. A second pair of original middleware runs stored the nested combination state and exported it using the original profile writer.

The original backend mapped E/F to analogue IDs 19/34 and Left Super/H to 127/36, sent the disabled combination as zero key count and identities, and changed only the measured three combination-enable bits while retaining the other selection bits. It repeated selected profile settings across the matching onboard slots. The physical-device API boundary was replaced with a recording adapter. These calls establish the reference software intent and do not establish firmware behavior. Independently executing the original recording catalogue and middleware key mapper identified 128 distinct recording names, 123 with a returned analogue identity, including twelve F-key names with identity zero and five DKM names without a returned identity. The saved editor uses the measured recording names and does not issue physical requests.

REA 6.7.0 recorded the original recording and middleware projections in `ev_edad158b5046fe6eed9ad6431cf58141ce14e845df78ed59bed364f2bc953d55`.

| Original artifact | SHA-256 | Function and source ranges |
| --- | --- | --- |
| Current renderer component `4556.3016a389.chunk.js` | `92e627a7c93108bd79086b78d1275d9a642005800c02ee7e90684f94adbd1e7f` | Recorder `X` `[154266, 155361]`, duplicate helpers `W`/`$`, enable `[157471, 157545]`, clear `[158391, 158581]`, event thunk `[17440, 17473]` |
| Current renderer main | `0ab45d4d41f822f7eabf0fe6f5f4ba8a8eff1908eb2beca8d03fdf29324b730d` | `gameMode` reducer `[958509, 960402]`, original key catalogue module 46114 and model module 78193 |
| Middleware `6737.1105185963d8a285d1eb.js` | `b36a482b3081027f5913bdf4e6929cb817cb5dcf3d70a4162df4619ba47805e2` | `setCustomGameMode` `[1666878, 1668813]`, original mapper module 45712, profile writer `[1325950, 1327554]` |

The isolated native editor uses the same profile-scoped slot semantics and prevents the measured invalid choices. Physical writes, actual onboard slot application, global Game mode control and firmware verification remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `custom-combos-ui-runtime.json` | `094d0ed27c4ea3b459d3077718a477be98e73ec5490a0e4c44f688d08b90581a` |
| `custom-combos-writer-runtime.json` | `81bca08b37060280d81917d260f28336b02384419e9d655702855bbf13a81d6e` |
| `custom-combos-source-keys.json` | `b9b209aa91d85888dcef7afc4639137de0f504e4da7bf683e35da2bef52ac93c` |
| `custom-combos-key-mapper.json` | `4fce8497d5422c44ec970d8617d2edd2f351634e189831f5d33c1816dce5e911` |
| `rea-custom-combos.json` | `5925a3f5d75e938ccdaf62cf658ddd3a07b0a85830c1bf621d9075e481637fce` |

The isolated native desktop imported the original nested combination export, enabled, cleared and re-enabled a slot, selected A and B through the visible key controls, persisted each edit and verified the complete profile after resident restart. Acceptance SHA-256 `0a88cedd36184d870743626b0658da93da344c964b0dbd92ebe5ee7d758adbd4`.
