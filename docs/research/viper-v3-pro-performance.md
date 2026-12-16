# Viper V3 Pro saved performance

**Profiles → Import** reads Synapse 4 product 192 files as unassigned
profiles. The preview shows the selected DPI stage, the wired and wireless
polling rates and any saved in-game polling preference. Open
**Edit saved settings → Performance** to change the ordinary rates or the
visible DPI stages. Saving those edits preserves the in-game values and the
hidden stages. The CLI equivalent is
`razinux prepare-synapse4-viper-v3-pro SOURCE PROFILE_NUMBER`.

## Pinned reference

The official product 192 middleware manifest version `1.0.1`, build
`2611250618`, matched the retained catalogue copy at SHA-256
`fd048fd654f49bfeae881aa1a8501805984459b62769ed867ba691db5feba20a`.
The renderer manifest version `1.0.0`, build `2610141505`, has SHA-256
`2132f73fa0bc5f445721ad9ac64002c2c66892b40578084f853a9f8667dad41b`.
The middleware declares USB control interface 00 and the linked receiver
product 193. [Middleware manifest](https://apps.razer.com/synapse/products/192/mw/manifest.json) ·
[Renderer manifest](https://apps.razer.com/synapse/products/192/ui/manifest.json)

REA 6.7.0 recorded the renderer and middleware projections in
`ev_044cbc764c8c82a2bce2b0061f67d94426bf77e439f8ebf2c7bca01a779379a2`.
Ranges are end-exclusive UTF-16 offsets.

| Artifact and SHA-256 | Recovered ranges |
| --- | --- |
| Middleware startup `main.d1a6a2118db9b7fe48c6.js`, `04b08e41b263ec07f004dc84c9e5307b6a8647a7c4afd8fd06f94ac90559861b` | Product factory [146704,153206) |
| Renderer `main.a2fba6dc.js`, `4550639fbf408e7aca187ad1e8fb2cd25ba1408597a7c43daa40a1d50c747b4f` | Product options [4412292,4413121), wired rate list [4413404,4413454), 8 kHz wireless rate list [4413602,4413703) |
| Middleware `6120.afd8578f3022e79f22ae.js`, `b761635b4cc196947539194c7c1ac130eeaaa95ab55f997daa1a91c15b655106` | DPI save [1536609,1538536), polling save [1549517,1551611), in-game preference save [1551611,1552440), game-transition dispatch [1552440,1553722), profile writer [1586766,1588447) |
| Profiles reader `6360.49064bb7.chunk.js`, `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Reader and checksum verification [180785,181823) |

## Measured profile behaviour

Two isolated Chromium runs executed the original product factory, storage
tasks, writer and Profiles reader. They reproduced six profiles within one
export, covering stock DPI, wired and wireless changes, a hidden stage,
disabled stages, and enabled and disabled in-game polling. A high-rate
record retained a 35,000 × 34,999 DPI stage, 1,000 Hz wired and 8,000 Hz
wireless ordinary polling, and 500 Hz wired and 4,000 Hz wireless in-game
polling. The disabled in-game record retained its two configured rates.

The renderer declares a 1 DPI increment and the middleware factory advertises
50. The writer and reader preserved the non-multiple axis value in the
replay, so Razinux accepts 1 DPI increments in saved profiles. The 8 kHz
wireless list is an upper bound for supported reference configurations.
Actual rates and quantisation depend on firmware and connection.

For the in-game record, the original task queued 500 then 1,000 Hz on the
simulated wired game start and stop. It queued 4,000 then 8,000 Hz for the
simulated wireless pair. The scheduler was inert. The capture establishes
queued settings without sending a report.

| Evidence | SHA-256 |
| --- | --- |
| Reference replay | `c5605473e8fac6a28797164b6807b957a9a0daa58e9ba13b3c9bffdea41f0963` |
| [Synapse 4 export fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-performance.synapse4) | `37abbec54a60b0b9bda209d398ae68944f4bb30e9dae4686b5250eee0a8c0e38` |
| Native desktop acceptance | `867e80ea284cf706186034d28ea06b845a278e7ebd2bd49b7e3b7068dec2f535` |

The Linux desktop test imported the high-rate record with devices disabled,
changed ordinary wireless polling to 2,000 Hz, saved it and compared the
entire workspace after a resident restart. Synapse on a physical Viper V3
Pro, Linux control-interface admission and physical polling behaviour remain
open. Linux game events have a separate runtime acceptance task.

## Saved mouse rotation

The Viper V3 Pro **Edit saved settings → Performance** page imports the
Rotation switch and signed angle. **Enable rotation** lets you edit the
angle in whole degrees from −44° to 44°. Disabling Rotation retains the
saved angle. **Save to profile** commits both fields without applying them
to the hardware.
[Razer's Rotation feature description](https://www.razer.com/newsroom/product-news/razer-mouse-rotation-and-dynamic-sensitivity)

REA 6.7.0 recorded the original widget, reducer, active-profile save task,
runner, writer and reader in
`ev_863d1b40e4f2c4b44464d11772145c89e875b5ffa3d13baaf643dc84800721e2`.
The artifact builds and SHA-256 values are in the pinned reference table
above. All source ranges are end-exclusive UTF-16 offsets.

| Artifact | Function and range |
| --- | --- |
| Renderer `main.a2fba6dc.js` | Rotation widget [5149746,5151279), action [5149225,5149259), reducer [4628672,4629172) |
| Middleware `6120.afd8578f3022e79f22ae.js` | `jo` saves the active profile [1673410,1673775), `fi` chooses the firmware or mapping-engine path [1861880,1863154), `nn` exports the stored profile [1586766,1588447) |
| Profiles `6360.49064bb7.chunk.js` | Original checksum-validating reader [180785,181823) |

An isolated Chromium replay passed the original widget callbacks through the
original action, reducer, middleware save, writer and reader. Four profiles
preserved the stock disabled 0°, enabled −44°, enabled 44°, and disabled 44°.
The one request with Apply enabled queued the selected 44° value in an
inert scheduler. The replay used fixture storage and a presentation wrapper.
Physical movement, installed asset loading and the active firmware or host
path require separate validation.

| Evidence | SHA-256 |
| --- | --- |
| Isolated renderer and profile writer replay | `c5579c59b0b8be5765c68d6d7049f1d123becc09408cb01b07c011cc35e90dee` |
| [Synapse 4 export fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-rotation.synapse4) | `7ab3939610116cd998a943920331ea20150736f7e6a69561e9c584bce13e338e` |

## Smart Tracking reference

The pinned renderer's Smart Tracking widget offers three symmetric choices.
In the absence of overrides, asymmetric cut-off offers lift-off indices
2–26 and landing indices 1–25. The replay lowered a conflicting landing
index when lift-off moved down, and raised a conflicting lift-off index
when landing moved up. The values are indices. Their physical distances
remain unmeasured.

The pinned middleware selects the Orca5 Plus calibration engine. Its
webpack registry resolves chunk 2545 to `2545.dbaf56300ff3bf2fc8f9.js`,
SHA-256 `4c2f62205b31d812b426ce771a89caddfb8f2ed25de3dcf8c79003faf201a02f`.
That file registered module 12545 in the isolated replay. REA 6.7.0 recorded
the renderer and dispatch in
`ev_29562299894a874bd39a380b16531c0faf65afd95aa3cb2915f7021091ce8cbc`
and the engine in
`ev_63b52ad960a7ba03ec32ad1b38b8b244c35141b04e19c2cbb7141ef20a2b4fea`.
The report methods and device-local save are indexed in
`ev_61d544125c018530f8a57ed8ef39f3da3f1378135e1ac3e6172f20f4368cefb2`.
[Pinned engine](https://apps.razer.com/synapse/products/192/mw/2545.dbaf56300ff3bf2fc8f9.js)

| Artifact | End-exclusive UTF-16 ranges |
| --- | --- |
| Renderer `main.a2fba6dc.js` | Defaults and reducer [4617590,4618197), Smart Tracking widget [5131525,5134304) |
| Middleware startup `main.d1a6a2118db9b7fe48c6.js` | Chunk registry [154159,159541), Orca5 Plus selection [165943,166017) |
| Middleware `6120.afd8578f3022e79f22ae.js` | Calibration constants [447487,448995), state request [821193,821613), configuration read [822497,822890), configuration write [822890,823505), lift request [828846,829490), engine dispatch [2373298,2374349), device-local save [2375221,2375821) |
| Engine `2545.dbaf56300ff3bf2fc8f9.js` | Manager [1287,1787), symmetric application [2370,3118), asymmetric application [3118,4099) |

The original engine and report methods ran with a synthetic transmission
boundary. All successful cases first requested sensor state `0b:03`
with payload `00 04 01`. The mode and configuration then depended on
the selected cut-off.

| Selection | Subsequent class/command and payload |
| --- | --- |
| Symmetric index 1, 2 or 3 | `0b:0b` with `00 04 01` followed by index minus one |
| Asymmetric pair | `0b:0b` with `00 04 04 00`, then `0b:05` with `00 04`, lift-off minus one, landing minus one and six zero bytes |

The replay exercised refusals at each request boundary. A state or lift
failure skipped the later requests. A configuration failure stopped after
all three requests. The asymmetric branch reported a generic failure and
the symmetric branch retained the failed request's status. No case sent
a restore request. Two device-local saves preserved the neighbouring
calibration fields and the ordinary profile list.

The manifest pins driver installer `PID00c0Drv_v24.0.0.0.exe` at
SHA-256 `58173d91f7a841fc5642d9fe3644a8418d72701014d0d1aa2b0e0568a0f25888`.
Its INF files associate `1532:00c0` and `1532:00c1` with interface 00 for
the mouse and with separate interface 01 and 02 entries. The five extracted
copies of `RzDev_00c0.sys` share SHA-256
`b9feb894033e4bd3b147ec6f79e62c7188904e8353edc6d47f49e9b50b7bc616`.
REA and Ghidra traced the image entry `0x140007b00` through `0x140007b2c`
to the Windows driver framework initialization at `0x14000e000`. Driver
evidence IDs are
`ev_8e2049623f125e71b101f130f5bc482150d137e9ec8bb3336295235d0cd28553`,
`ev_11554b69a3b15db87af940fdc8761d47cb5e708b6eba26c608f655010095ef4c`
and `ev_d4f731d646dc2b7555ae31ee2bc2cc7f90bd9c960d363b388fb39f3438c446e2`.
[Pinned driver installer](https://app-assets.razer.com/files/synapse/devices/192/1.0.0.1/PID00c0Drv_v24.0.0.0.exe)

| Replay evidence | SHA-256 |
| --- | --- |
| Renderer callbacks and middleware dispatch | `eb3fb3f86451cdd8290a10229169829081a9fcf3cde099a34833b32e929dd79b` |
| Engine, report methods and device-local writes, reproduced byte for byte | `85447d8bda4b645073f407db862b13c5b122c9214940283df5c25e45b2a6dd62` |

The Windows INF records describe driver binding candidates. Installed
asset selection, the active Windows device stack, physical Linux
interfaces, live request routing and firmware readback still need
separate observation. Start a hardware capture by identifying the cable
and receiver interfaces and recording an unchanged baseline. Verify the
mode and both cut-off indices before attempting a reversible setting
change. Compare the observed motion cut-offs and restore the original
setting on each tested transport. Razinux currently has no Smart Tracking
control for this model.

## Saving imported speed-dependent sensitivity

**Profiles → Import** shows the curve selection and its enabled state for
Viper V3 Pro exports that include Dynamic Sensitivity. Classic, Natural,
and Jump are preset curves. A Custom record can include five control points
and 250 compiled samples. A record saved during curve selection can have
an empty table. Razinux shows that state as **Custom · curve pending**.
Import keeps both the points and samples on a disabled curve. Editing
ordinary saved polling or DPI preserves these fields.
[Razer’s Dynamic Sensitivity description](https://www.razer.com/newsroom/product-news/razer-mouse-rotation-and-dynamic-sensitivity)

REA 6.7.0 recorded the original renderer and middleware code in
`ev_dd020fdd79fe8a3c0c8e714ac2c22ed2ffda9eb0775b750229d13db4bc038770`.
The artifact versions and SHA-256 values are in the pinned reference
table above. The ranges use end-exclusive UTF-16 offsets.

| Artifact | Recovered ranges |
| --- | --- |
| `main.a2fba6dc.js` | Action [4433233,4433284), reducer and defaults [4626862,4628299), curve presets and interpolation [5134650,5138116), sampler [5141249,5141640), mode tabs and switch [5147942,5149221) |
| `6120.afd8578f3022e79f22ae.js` | Save `Yo` [1673775,1674192), writer `nn` [1586766,1588447), Apply `gi` [1863268,1864637) |
| `6360.49064bb7.chunk.js` | Profiles checksum-validating reader [180785,181823) |

Two isolated Chromium runs used the original tabs, switch, action, reducer,
sampler, save task, writer and Profiles reader. Seven records reopened with
matching fields. The untouched product record omitted the setting. The
other records covered the three enabled presets, an enabled custom curve,
the same custom curve disabled and Custom selected before sampling.

The replay intercepted calls to the device object. The disabled case set
the acceleration state and returned. Enabled presets set the state and mode.
The complete custom curve additionally dispatched 32 blocks containing
250 four-byte floats, in sample order. The pending record selected the
mode with an empty sample table. Firmware state, physical output and
device application remain open.

| Evidence | SHA-256 |
| --- | --- |
| Renderer, save, writer, reader and intercepted Apply replay | `e9987d041a9684ca666a35b0a3ec0bb21aafcc45b1338d98237950c6acbd38ea` |
| [Synapse 4 export fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-dynamic-sensitivity.synapse4) | `2d50ef7ff4c237fd9599474dafed823001bd966753cbdaae6b8099b95a0e86f9` |

### Editing a saved curve

Open **Profiles → Edit saved settings → Performance → Edit curve…** to
enable a saved curve, select a preset or edit the five custom points.
The dialog can start a custom curve from any of the three preset templates.
**Use curve** stages the edit. The Performance dock's **Save to profile**
commits it, and **Discard** restores the previously saved curve.

The Rust compiler uses shape-preserving cubic interpolation between the
control points. It matches the pinned sampler's first rounded speed bin and
keeps the most recent multiplier when later bins have no samples. Four
isolated reference curves covered a flat line, the shortest allowed custom
domain, a domain beyond the last compiled sample, and alternating rise and
fall. Rust matched all 250 Float32 samples in each case. The workspace
test reopened a saved custom edit after a preset round trip.

The reference [curve sample fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-curve-samples.json)
has SHA-256 `2523706afe5c9c8ed94d49fe0d93b6e9c7ea143e7cda0d6244f6e1df99b3aa35`.
These comparisons cover the saved curve compiler. The effective motion
response and application to a physical mouse require separate validation.

## Saved button assignments

Import a product 192 profile, then open **Edit saved settings → Buttons**.
The editor uses both saved layers and preserves at least one base-layer
left click. **Save to profile** stores the change in the local workspace.
Scroll up, scroll down and the DPI button can be reassigned. The pinned
renderer offers Hold second layer and Turbo for primary, secondary, wheel
click and the two side buttons under the corresponding assignment rules.

The diagram and assignment table number the same inputs on the selected
layer. The top view shows the click buttons, wheel and side buttons. The
DPI button appears under **Underside**, following Razer's device diagram.
[Viper V3 Pro device layout](https://mysupport.razer.com/app/answers/detail/a_id/14045/)

The 1280 × 800 Linux desktop capture matched markers 1–8 to the table on
both layers. The same run saved a button edit and reopened the stored
assignments after a resident restart with devices disabled.

REA 6.7.0 recorded the renderer and middleware projections in
`ev_56c791301cb95309e487233b321122034abf429a7df4c34e861515d15f347967`.
The renderer and middleware builds and startup hashes are listed above.
All ranges are end-exclusive UTF-16 offsets.

| Artifact and SHA-256 | Recovered ranges |
| --- | --- |
| Renderer `main.a2fba6dc.js`, `4550639fbf408e7aca187ad1e8fb2cd25ba1408597a7c43daa40a1d50c747b4f` | Layout factory 21368 [83903,87319), product factory 78193 [4411165,4416133), layer selection [5057424,5058901), mapping overlay and left-click guard [5060349,5061747) |
| Renderer `MapMouse.22b4f1e0.chunk.js`, `4f6e132a5b4b381b45049f7229d2492b97696c0a84680edb4c7025fee47d7174` | Save [4689,5262), repeat eligibility [5363,6490), slider bounds [8620,8680) |
| Renderer `MapDisable.cc5d8ba7.chunk.js`, `5c002aaa91d8eb0b018bd3afc8aa85925503f039a38bc85d9f459417959b0de4` | Disable [723,896) |
| Renderer `MapHyper.265cf4cd.chunk.js`, `f673452327ee241cfaad37614f13ff27620d1669587736cfa3c808526b99e340` | Paired hold [745,1009) |
| Renderer `MapKeyboard.b57ceefd.chunk.js`, `9f797260cf5dd68296e5901530d78364a9f2e9d2674180de300356129a2e76ff` | Key and modifiers [13629,14529), save [14713,15406) |
| Renderer `MapMedia.2fe0cedb.chunk.js`, `5548a0745a336cc13327310ece6a6a5ae2dcd3b418dfbd98e3d80d3859047de9` | Media save [1892,2320) |
| Renderer `MapSensitivity.b10477bd.chunk.js`, `5a96045ccc7f123fa468389910a5341943424f063371d0fc11b18b3060d71667` | DPI action save [2344,2721) |
| Middleware `6120.afd8578f3022e79f22ae.js`, `b761635b4cc196947539194c7c1ac130eeaaa95ab55f997daa1a91c15b655106` | Input alias `Bt` [1559021,1559111), mapping save `Ht` [1559111,1563469), file writer `nn` [1586766,1588447) |

The isolated Chromium replay loaded the original layout and editor chunks
named by the pinned webpack registry. Both stock layers displayed eight
rows including `DKM_SB_03` as DPI cycle up. The middleware's product
factory listed the DPI input on both layers. The renderer's repeat
eligibility check enabled Turbo on the five click and side inputs when
assigning Forward.

The original editors, mapping storage task, export writer and Profiles
reader saved and reopened five records. They preserved a second-layer
Ctrl+C chord and Forward assignment, a paired side-button hold, disabled
wheel and DPI assignments, DPI cycle down, Volume Up with repeat, and a
10-per-second Forward repeat. The Linux tests import those records, check
the last-left-click guard, restore a paired hold and serialize the updated
local workspace. In the 1280 × 800 Linux desktop, with device access
disabled, restoring Side front to Forward on both layers preserved all
other assignments and survived a resident restart. USB, receiver
application and firmware readback require separate validation.

| Evidence | SHA-256 |
| --- | --- |
| Isolated renderer replay | `fe109feb0039d2c1a6bbe4cad67b3d62ec056357b83bb2b7200cf860cee99cc0` |
| Middleware writer and Profiles reader replay | `bcfb974f06e01cd820889da1c4aaa97c676dc240d87dce4954295f67ebf1cc17` |
| [Synapse 4 export fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-buttons.synapse4) | `1567c3e102182a50381a00806faad92074d89d542202c9380000517a4e2ee63b` |
| Native desktop acceptance | `8d2419d6b80d643af547c341c1d1aaca199ea05e7bfcb496e1fe8a8cf21003af` |
| Numbered diagrams on both layers | `f0592228a672e8b254c09b3573e104dd175062e5883c897879a20bd0857d9d05` |

## Saved macro assignments

The importer preserves the supported macro links on both layers and reports
the number of skipped links. In **Edit saved settings → Buttons**, select an
existing workspace macro to assign it to a button. A new assignment starts
with Once. Replacing the macro on an existing link keeps the stored playback
mode. Choose **Playback…** to change the mode before saving either an existing
or a newly assigned macro.

| Input | Playback modes in the product 192 renderer |
| --- | --- |
| Main clicks, wheel click and side buttons | Once, Repeat, While held, Toggle, Queue |
| Wheel up and down | Once, Repeat, Queue |
| DPI button | Once, Repeat, Toggle, Queue |

REA 6.7.0 recorded the original code projections in
`ev_ab20cc54d06e97bc66c0474976f644bc30f2cb139a9fe7e2bcfd52367dc0b969`.
The original webpack runtime resolved and loaded renderer module 82508,
chunk 8997, from `MapMacro.b74f7600.chunk.js` at SHA-256
`876828ffc339d4c810c9c86a0194fcf6412e79b466aa11b0f03632368ec9cfd8`.

| Recovered code | End-exclusive UTF-16 range |
| --- | --- |
| Macro editor playback availability and selection | `getPlayBackSet` [1554,2445), renderer number bounds [10633,10785) |
| Macro editor setting and saving | `changeTimes` [3965,4279), `getMappingData` [4280,4528), `saveMapping` [4529,4735) |
| Main renderer `main.a2fba6dc.js` | Physical layout factory 21368 [83903,87319), `handleChange` [254837,255377) |
| Pinned middleware `6120.afd8578f3022e79f22ae.js` | Mapping save `Ht` [1559111,1563469), file writer `nn` [1586766,1588447) |

The isolated Chromium replays exercised the original renderer and reopened
two original writer exports using the Profiles reader. All six authored
links and the paired side-button hold survived both export paths. The file
without the macro record preserved the original assignment rows, which
Razinux counts as six skipped links. The repeat input stored the count as
the string `"4"`. Both exports repeated byte for byte.

The isolated Linux desktop showed six linked assignments or six skipped
links, depending on the export. With the macro included, the desktop
displayed Queue on Wheel down and Repeat on the second-layer right click.
Assigning the existing macro to Wheel up preserved the paired side-button
hold and every other stored assignment after a resident restart.

| Evidence | SHA-256 |
| --- | --- |
| Isolated renderer replay | `8f5adedf42a24a4e9d849048889157f6b830924c3b0e905e02b4c9cfff48cb67` |
| [Export with macro](../../crates/razinux/tests/fixtures/viper-v3-pro-macro-linked.synapse4) | `ddffaad1a0edc429527448915280f911cab93f4006e8ffc8d60d2972bc1588be` |
| [Export with macro omitted](../../crates/razinux/tests/fixtures/viper-v3-pro-macro-excluded.synapse4) | `e6e01e0e619fe109f7b43a034cc514458b401a01ab7335f5b99fe2c7841107c6` |
| Desktop with linked macro | `c12248ad472ccb94f28a94c33efe29e43b5decc7c19bf0a694bfd8d79a260d8c` |
| Desktop with macro omitted | `61686b04caaa88ae0c5294b99281f2c7356212c5980ea6b2429f3e0c09bc6e86` |

### Editing macro playback

The playback editor uses the saved input and layer when staging a change.
Repeat accepts 1–99, and saving updates the selected assignment in the
local workspace. The same editor applies the previously replayed constraints
for Viper Mini, both DeathAdder V3 Pro editions and Basilisk V3.
[Viper Mini evidence](viper-mini-button-assignment.md#import-and-edit-saved-macro-assignments) ·
[DeathAdder V3 Pro evidence](deathadder-v3-pro-performance.md#import-saved-macro-assignments) ·
[Basilisk V3 evidence](basilisk-v3-scroll.md#import-and-edit-saved-macro-assignments)

A separate product 192 renderer replay used the pinned number field
`handleChange`, macro editor `changeTimes` and `saveMapping` functions
from the ranges above. For the same Wheel down macro, it authored Queue,
Repeat 99, Repeat 1 and Once. It also authored Toggle on the DPI input
and While held on the secondary click. REA 6.7.0 recorded the renderer
projection in
`ev_e2a760ef86c008c927607d2f918cbc2e812f93c5b1d594dfe4eaa5e6bfa9704c`.
The replay receipt SHA-256 is
`2ea316d2d0628defd3ea441b767a3ee58a391b96cd789bc8e6c4a541f043b506`.

The 1280 × 800 Linux desktop offered Once, Repeat and Queue for Wheel
down. With devices disabled, the test saved Repeat 99 on that input and
While held on the second-layer right click. The workspace matched after
a resident restart. The desktop receipt SHA-256 is
`ffcaa794a69b6ab438ee39a6d2eb14ffb6bb2ebd3437bdd977f1e3fc51fbe223`.

Onboard writes and physical macro playback require separate validation.

### Replacing a saved macro assignment

The assignment dropdown can replace a macro with a mouse action,
a keyboard chord or Disabled. **Restore defaults** reinstates the
factory assignment for the selected input and layer when that default
has been mapped. The macro stays available in the workspace.

For product 192, REA 6.7.0 recorded the replacement and export projections
in `ev_abd1003bc920e93f52f7a3ef7b13816c7b1cf6447b693d71ef6a097f39b88677`.
The original Chromium replay resolved and loaded the following chunks
through the pinned webpack registry.

| Artifact and SHA-256 | Function and end-exclusive UTF-16 range |
| --- | --- |
| Assignment panel `5316.ad6fb5a7.chunk.js`, `82b3b47c8355b8baa4c30196c143bbffc5d653b57eec7c2eb1af59f67111b698` | Input-and-layer lookup `Gt` [33582,33678), `saveChanges` [45914,49010) |
| Reset editor `MapDefault.cbcc7c9f.chunk.js`, `62f30b1d5342aca83f30d0bed6b4ce85c719522ea764682c7504dad679f95286` | `saveMapping` [5287,5721) |

The original default, disable, keyboard and mouse editors replaced macro
assignments on four inputs. Reset removed the base right-click override
and preserved the second-layer macro on that input. The original save
task and export writer retained the DPI Ctrl+C chord, disabled Wheel down,
Side back Forward, two remaining macro links and the paired hold. The
writer and Profiles reader reproduced the final export byte for byte.

In the 1280 × 800 Linux desktop, with devices disabled, the test
restored the base-layer right click and disabled Wheel down. It
preserved the second-layer right-click macro, the paired hold and
the macro library after a resident restart.

| Evidence | SHA-256 |
| --- | --- |
| Original assignment editor replay | `aece71ce88da4234fbad28606e89a2c0cbc96b958889571a832a70818b82ddb7` |
| Original writer and reader replay | `a79c56500719cc677786370c7cb922507a1886579a82048e9889417896a13b7d` |
| [Synapse 4 replacement fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-macro-replacement.synapse4) | `2fe1cf49163d4daa88244c9ef13ecf5a50a01544cd5e89746090094b9951377c` |
| Native desktop acceptance | `45837953ba9c56b87d53aea584e1b63c5b45a344821c0ce4873a5638a7bc38fa` |
