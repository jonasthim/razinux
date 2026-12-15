# Basilisk V3 wheel mode, acceleration and Smart Reel

The reference is the Basilisk V3 Synapse 4 middleware `0.0.14`, build
`2610140936`, product 153. The startup registers `rzDevice25`. The mouse
factory declares control interface 03 and a stored scroll wheel capability.
Its saved defaults are Tactile mode, acceleration off and Smart Reel off.
These are middleware defaults. Factory firmware defaults remain unmeasured.
[Razer's product manifest](https://apps.razer.com/synapse/products/153/mw/manifest.json)

REA 6.7.0 recorded the selected original bodies in
`ev_aa9f40eff2f220706fae0b8a0a14488832262880555eb429e8bf4352661551fe`.
The following ranges are UTF-16 code units with exclusive ends.

| Original artifact and SHA-256 | Function and range |
| --- | --- |
| `main.13212a9fcf9f63d3e397.js` · `bd9378b78754c01c45d0065baa7a7c99e671bfeddafdfdb54f49c70930df00b3` | Product factory 20783 [219607,233523) and feature registration [247996,248492) |
| `763.a34404889c2c905e8256.js` · `cb256717fc70f4df0db691d4ef7a620eff0fb300feb3d772f04ede26ab9b1d46` | Wired constructor in module 96204 [2267742,2267899) and protocol transport in 7755 [825605,830135) |
| Same chunk | Wheel mode methods in 7755 [887086,887817), acceleration methods [889644,890429) and Smart Reel methods [890429,891190) |
| Same chunk | Profile save and task creation in 25947. Acceleration [1647830,1648412), wheel mode [1648995,1649598), Smart Reel [1649598,1650299) and first matching saved slot [1678690,1678902) |
| Same chunk | Task execution in 96571. Slot selection [1842461,1842600), acceleration [1842600,1843477), Smart Reel [1844267,1845093) and wheel mode [1845842,1847048) |

## Offline renderer replay

Two fresh Chromium `159.0.8154.58` runs executed the original task makers,
selected task runners and protocol class. The harness supplied saved
profile and slot state, a scheduler that invoked the queued callbacks and
an inert bridge returning fixture feature replies. The browser was offline.
The installed Synapse UI and mouse firmware were outside the replay.

All three settings used interface 03, report ID 0 and command class `02`.
Requests and replies used 90-byte report bodies. The captured connect probe
included a separate report-ID prefix. Each setter used a slot selector and
value in the first two payload bytes.

| Setting | Get · Set | Declared payload size | Values exercised |
| --- | --- | ---: | --- |
| Wheel mode | `94` · `14` | 2 | `0` Tactile and `1` FreeSpin |
| Virtual scroll acceleration | `96` · `16` | 2 | `0` off and `1` on |
| Smart Reel auto-switch | `97` · `17` | 80 | `0` off and `1` on, with zero padding |

The task makers saved the requested profile settings before queuing the
write. With active slot 1, all three routes wrote slot 1. With active
slot 3, all three wrote slots 1 and 3. In a separate fixture with a second
saved slot carrying the same profile GUID, Smart Reel also wrote slot 4.
Wheel mode and acceleration stayed on 1 and 3. The unrelated slot 2 kept
its original values.

In the acknowledged-but-unchanged case, the stub echoed successful writes
and kept its stored settings. All three task results reported success. The
wheel mode task also dispatched the requested FreeSpin value. The harness
then issued fresh reads through the original getters, which still returned
Tactile and both options off. A successful task result alone cannot confirm
an applied setting.

The existing Rust protocol 2.5 encoder and reply decoder matched all four
connect requests and 76 paired report bodies. This included the transaction
sequence wrapping from 30 to 0 in the longest trace. The decoder also
accepted the same fixture replies with a zero report-ID prefix. The trace
establishes wire-format agreement with the replay.

| Private receipt | SHA-256 |
| --- | --- |
| Renderer replay | `4764a3f4421413a5640d775110ac74bf7ed3d625a17ff382924bc5acee0398c6` |
| Independent frame and provenance verification | `b28e3d2a435f6c7c4a0ceb700b5722d1aa7b9d712b3a71d189ce9309083d8d5b` |
| Rust frame comparison | `21ec4c9430750bbc500117d1baf5bdad0be91fb3315f9bd9da7b2f8f64df9386` |

Linux still needs a physical descriptor and firmware capture, a read-only
baseline on the control interface, and a measured edit and restore cycle.
That cycle should check which on-board slots change and measure actual
wheel behavior after readback and reconnect. Smart Reel threshold controls
and other wheel modes remain outside this capture.

## Import a saved Basilisk V3 profile

**Profiles → Import** reads Basilisk V3 Synapse 4 exports as unassigned
profiles. The import preview shows the saved wheel mode, acceleration and
automatic switching. Razinux retains these settings independently, along
with the saved brightness, polling rate and active DPI stage. The command
`razinux prepare-synapse4-basilisk-v3 SOURCE PROFILE_NUMBER` emits an
importable Razinux bundle.

REA 6.7.0 analysis
`ev_1fb5881832a5756937488fd70f029a75dd6c2205d698bf4e48151b6cda17383a`
binds the pinned product factory and storage functions to this file shape.
The product factory declares 100–26,000 DPI in steps of 50, independent X/Y,
and polling choices of 125, 500 and 1,000 Hz. In the 763 chunk pinned above,
the DPI stage save is at [1565179,1567088), the polling save is at
[1578000,1580076) and the profile writer is at [1614958,1616633). The
Profiles reader in `6360.49064bb7.chunk.js` [180785,181823) uses the
per-record checksum. Its SHA-256 is
`3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1`.

Two isolated Chromium runs used the pinned default profile, original setters
and original writer to produce five exports. The Profiles reader verified the
stored defaults, Free-spin by itself, acceleration by itself, automatic
switching by itself, and all three settings together. The combined profile
also saved 26,000 × 25,950 DPI in the fifth stage at 500 Hz. Software storage
and task scheduling were fixture boundaries. The test recorded six queued
wheel tasks and sent zero USB reports. The byte-identical exports have SHA-256
`5758762236b1d0c099c73f74baf36370557a4074fd4d7157315719c738b620d6`
and their runtime receipt has SHA-256
`08f82c628db78781e31464f31cfb1d961b3541c94dcec92832bdf24f63fbbf85`.

The Rust regression checks each wheel state and both axes through import and
workspace serialization. The Basilisk V3 was absent from the Linux USB
inventory during acceptance. Applying these settings and measuring the
physical wheel behaviour remain separate acceptance tasks.

The native Linux desktop preview showed Free-spin and both wheel toggles on.
The saved profile reopened unchanged after a resident restart with devices
disabled. The desktop acceptance receipt SHA-256 is `57e4bc680e4388e5c98005c8841090755571f5e63fdee6018383ef33a4e5ad51`.

## Edit saved wheel settings

Open **Profiles → ⋯ → Edit saved settings → Performance** to select Tactile
or Free-spin and toggle scroll acceleration and automatic wheel switching
independently. The controls appear when the saved profile contains the wheel
settings. **Save to profile** keeps existing sensitivity, polling, lighting
and button assignments.

The original profile writer and reader replay above created all three
adjustments individually and together. The Rust regression compares the
wheel fields with each of those exports. An isolated 1280 × 800 Linux
desktop imported the stock record, set Free-spin and enabled both switches.
The profile only changed on Save. After restarting the resident with devices
disabled, all three wheel settings and the remaining profile values matched.
Desktop receipt SHA-256 `97fd0ff2d18816bc0d0d53deb99684c5675a9b2c0bc4af87e2fd6e821e19461c`.

Physical wheel behaviour, slot readback and restoration still need a device
test.

## Edit saved brightness

Open **Profiles → ⋯ → Edit saved settings → Lighting** to edit the saved
Basilisk V3 brightness. Its stock preset starts at 70% with brightness on.
The switch keeps the selected percentage. Moving the slider to a nonzero
value turns brightness on and setting zero turns brightness off. The
Lighting page is available on imported profiles containing the brightness
field. **Save to profile** keeps the brightness alongside the other settings.

REA 6.7.0 analysed the pinned renderer and middleware function projections.
The static evidence IDs are `ev_a3b405fad53e5c8d143540376861f3e9df25c9c5bdfecf9831bd658749a7358b`
and `ev_75eb5d5468179ec8367c6c0836b32a110e07cbdc462de875e5802d71d0fdb602`.
In the product renderer `main.25544445.js` pinned below, the toggle and
slider are at [4912610,4913104) and the reducer is at [4585551,4586411).
In the 763 middleware chunk pinned above, the value task `at` is at
[1549936,1552736) and the enable task `ct` at [1553646,1556620). The
original writer and Profiles reader use the ranges in the import section.

Two offline Chromium runs executed the original control handlers, reducer,
profile tasks, writer and reader against a fixture profile store. They
produced identical records with 70% enabled, 25% enabled, 25% disabled,
0% disabled, and 61% enabled after moving the slider from off. The original
polling rate, DPI bank and wheel settings matched during both replays.
The runtime receipt SHA-256 is `4491173ee70340b21497251057efa3aee5b9d34c1f137beff297f5b93d52b9c4`.
The [exported regression fixture](../../crates/razinux/tests/fixtures/basilisk-v3-brightness.synapse4)
has SHA-256 `385624744b2f1341b7cedf66098f45891a1dc006cd080cf5221215003a1e971c`.

The 1280 × 800 Linux desktop imported the disabled 25% record, saved 61%
enabled, and then saved 0% disabled. The workspace reopened after restarting
the resident with devices disabled. The other profile fields matched.
Desktop receipt SHA-256 `a1e237993f8eb73ac586c161f89de4eeae4a06467b82ac8495b21ae871e9c144`.

Physical lighting, zone output and write/restore behaviour still require
device validation.

## Start from Basilisk V3 defaults

In **Profiles → New profile**, choose **Basilisk V3 defaults** under **Start from**.
The saved Buttons page opens after creating the profile. Both layers start with
the 13 stock controls. The preset keeps the five saved DPI stages and the third
stage selection, 1,000 Hz polling, 70% enabled brightness, and the Tactile wheel
with acceleration and automatic switching off.

The settings match the first export from the pinned factory and writer replay
above. The preset uses the same stock assignment definitions as the importer.
A Rust regression compares the preset to the actual imported reference record.
An ordinary-user Linux desktop test created the preset at 1280 × 800 with
device access disabled, opened both button layers and reopened the same profile
after a resident restart. Desktop receipt SHA-256
`e12af53e10be437b3105560b9d8d4a974855ca0f4323b7e639cae5744cdc5a56`. Firmware defaults and live Apply still require device verification.

## Edit saved button assignments

**Profiles → ⋯ → Edit saved settings → Buttons** opens an imported
Basilisk V3 profile without a connected mouse. Both layers show the 13 stock
controls, including wheel tilt, the wheel mode button and the sensitivity
clutch. Key and button edits are written to the profile by **Save to profile**.

REA 6.7.0 recorded the original sources in
`ev_00dfb13fd548300e6d695ec01490318b5f9072b51c974bb7452fbea5185785a2`.
The product renderer is version `0.0.14`, commit
`dba0bde48d72763c9b786d864c3c88ab0154e7b7`. Ranges are UTF-16 code units
with exclusive ends. [Product renderer manifest](https://apps.razer.com/synapse/products/153/ui/manifest.json)

| Original artifact and SHA-256 | Function and range |
| --- | --- |
| `main.25544445.js` · `fe3bd364b86a4226f38cb886b45fdb97700d0dd502402bc71783e5d3d62941a8` | Loaded product module 1057 [94279,106732) and button geometry 1368 [117890,123722) |
| Same renderer | Mapping filter [4854812,4856289), renderer update [4857737,4859135) and default initializer [4863154,4864198) |
| `MapMouse.2c26322c.chunk.js` · `fd7b37484b6d2d105a9a4887e298ae77d379f6166d616fdaf22cdcb1f56be9b6` | Loaded mouse assignment editor |
| `MapDisable.c02b292a.chunk.js` · `0751b52a5fe024ba4e78e2c0389423f6bce39d4ebdeb719ef32310750aefa119` | Loaded disabled assignment editor |
| `MapKeyboard.76d7f3c1.chunk.js` · `a7db5386823ce0bf01b652624329f45b61193627613dbc35c41dec0201b5c64b` | Loaded keyboard assignment editor |
| Middleware `main.13212a9fcf9f63d3e397.js`, pinned above | `DEFAULTMAPPINGS` [223637,225112) |
| Middleware chunk `763.a34404889c2c905e8256.js`, pinned above | Wheel tilt alias normalization `Bt` [1587396,1587486), assignment save `Ht` [1587486,1591817) and profile writer [1614958,1616633) |

Two isolated Chromium runs loaded the pinned renderer and lazy editors
and drew the same 13 stock controls on each layer. The renderer and
middleware agree on horizontal repeat for stock wheel tilt. The editors
produced Forward for the Second-layer secondary click, Disabled for the
Base-layer wheel mode button and Ctrl+C for the Second-layer clutch. Two
middleware replays saved those rows and verified the exported records
with the original Profiles reader. The stock record omitted its mappings.
Neither replay used a device bridge or sent USB reports.

Razinux inserts the measured stock assignments for omitted controls and
keeps the explicit edits on their original layer. A known input with an
unsupported explicit assignment reserves its slot, which prevents a
stock row from replacing it. The saved-profile editor keeps the last
primary click on a layer and stores edits independently of hardware.
Live remapping and firmware behaviour remain unverified for this model.

| Reference receipt or fixture | SHA-256 |
| --- | --- |
| Renderer replay | `97a75a68b310ee80e3300d423e2ef507260f67a88f14223b8942c7a7a52905f8` |
| Middleware save and reader replay | `0915546ab8fd3b789b2109322d293fe43b5fab89cda2801daef9a0ac0583f60c` |
| Stock and edited Synapse 4 fixture | `9ccc5cbf0231f9066118dc8c2aad1e3a5fb8d543840406252dea75a24179b300` |

Native Linux desktop acceptance used a private X11 display with devices
and networking disabled. Import preview showed 26 assignments. The
editor changed the Second-layer secondary click to Forward, saved it and
reopened the same workspace after restarting the resident. The other 25
assignments and the unassigned mouse entry were unchanged. The native
receipt SHA-256 is `e8ab3ebaccaf8b9e5b98c56b8638f890c1b82a99fa1fd0ce5dccaaf075caf026`.

## On-board assignment route

The pinned product 153 middleware starts the mouse on-board engine in module
27116. The middleware build is `2610140936`. REA 6.7.0 recorded the ranges
below in `ev_a10768bb79e53f84b036e276da066b042422ff16329ef0d32540eff38f2c900a`.
The on-board chunk has SHA-256
`56c86fdf67fd6940e7c0f78dcdd35c1a70232c245ab4566fa7c5dd296fc68b3b`.
The middleware bundle hash is listed above. [On-board engine chunk](https://apps.razer.com/synapse/products/153/mw/7116.6df70dada5663425e06d.js)

| Original artifact | Function and UTF-16 range, exclusive end |
| --- | --- |
| On-board engine `7116.6df70dada5663425e06d.js` | Derive button selectors [4881,5563), read both layers [11236,13320), encode and write one mapping [14750,18237) |
| Middleware `763.a34404889c2c905e8256.js` | Start the mouse engine [1430283,1430979), save profile mappings [1587486,1591817), resolve slots `qe` [1544159,1544321), schedule `tt` [1545110,1546308), execute `ht` [1783596,1784555) |
| Same middleware | Single assignment request methods [882311,883519), reply field decoder [787594,787890), profile mapping filter [2210966,2214609) |

Two identical offline Chromium replays ran the original scheduler, slot
writer, on-board engine and device transport through an inert bridge. The
engine derived selectors `1, 2, 3, 4, 5, 9, 10, 14, 15, 52, 53, 96, 106`
from the product configuration. Each complete slot read queried those
selectors on Normal, then Hypershift. USB interface 03 used class `02`
with getter `8c` and setter `0c`. Both on-board operations passed a size
override of 10. An independent direct getter with its default arguments
sent the full 80-byte payload.

The fixture used Button 4 on Hypershift, starting at Forward. The edit
changed it to Middle click. A profile linked to slot 3 scheduled a write
for slot 3 and then slot 1. When slots 3 and 1 already shared the edited
profile, the scheduler wrote to slot 1 twice, in order `3, 1, 1`. An
unrelated slot 4 retained its assignments. The complete readbacks showed
that only the intended entries in slots 3 and 1 changed, and that both
restored to the original values.

An acknowledged but unapplied setter left the previous assignment in the
next independent read. In the alias case the fixture answered a Hypershift
request for Button 4 with the Normal mode and its Back assignment. The
engine placed Back in the Hypershift cache row. The independent reply
still reported Normal. A readback used to confirm an edit must retain and
check the reported mode. Successful acknowledgements, slot scheduling and
cache updates are separate observations.

The Rust protocol encoder and reply decoder matched four connection
probes and all 970 report pairs, including the zero report-ID prefix. A
workspace regression preserves the 13 selectors on both layers, the
repeated slot 1 writes, the alias and the default 80-byte getter.

| Evidence | SHA-256 |
| --- | --- |
| Private Chromium replay `basilisk-v3-onboard-buttons.az0PGFS2/replay-scheduled.json` | `e639f250a82d79f3c0d45e71ea9df16dc0fd5d0044c1650f27034295c0c9ba39` |
| Private independent readback comparison `verified-replay.json` | `0eadf4588aafdd016fb9b8a06a7e4d7f9922f4407d1f02dfb007c9951d7f2848` |
| Independent Rust wire comparison | `0380b7a9e0a8c5b47e807f855b0cf46344c0f68797e55764d7b9d7475b2378ef` |
| [Rust report fixture](../../crates/razinux-protocol/tests/fixtures/basilisk-v3-assignment-replay.hex) | `285d0bb681ccba4b890773f88cc5f057078e192b65a61935b11f986e5711ba92` |

The replay used simulated profiles, replies and assignment state. The first
physical Linux capture needs the real `1532:0099` USB parent, HID interfaces,
report descriptors and firmware. Use the measured control interface for
getter-only reads of the active slot and both assignment layers. A later
edit and restore trial should compare the linked slot and slot 1, retain an
unrelated slot as a control, and capture the mouse input before, after and
following restoration.

REA 6.7.0 and Ghidra 12.1.4 independently reproduced the control-child
procedure `0x140004134` in `RzDev_0099.sys`, SHA-256
`88749670a107bb61860020aa428eed6fd0ac8081d8316eee05332f430c7a24d2`.
The pseudocode in
`ev_c3f298078ae8fe29a9f21b3cbde2e781157442ce1453328a47e97ed0ef2aac1a`
matched the retained control-role analysis byte for byte. The INF and the procedure record the Windows control-child setup.
The middleware replay supplies the separate assignment frames.
[Windows driver role evidence](basilisk-v3-driver-roles.md#native-role-selection)

## Import and edit saved macro assignments

Development builds import standard macro assignments through **Profiles → Import**.
The preview counts saved and skipped links separately. The imported profile stays
unassigned. Open **Edit saved settings → Buttons** to see a macro name and its
playback mode, replace the linked macro or assign a saved macro to a supported
button. A new assignment defaults to Once. Saving an existing link keeps its mode
and layer. The saved-profile editor protects the last primary click on a layer.

The current renderer and middleware manifests match the pinned `0.0.14`
artifacts. Their SHA-256 values are
`933d78efe1a9428c030cb12545c00670a2db9c7b65ba1733f63ee7751b8edc9c` and
`e818fb2065b64b58c96d9c4fc5af5358461e5549aea1ea42a19e94c96eb60505`.
REA 6.7.0 recorded the renderer and middleware projections in
`ev_36f8725bc189f8c6268911d679d3e2e0a0d27faa1fe65cdf74e01623d5e8bba7`.
The original webpack registry resolved chunk 8997 to
`MapMacro.2a7652e6.chunk.js` and isolated Chromium loaded it. This chunk's
SHA-256 is `b7f51504537d0286125e7c9d7b3fc9244890b222662a9c5be4243598c8af096b`.
The choices, count setter, data author and assignment author occupy
`[1542,2433)`, `[3953,4267)`, `[4268,4516)` and `[4517,4723)`. The number
field's change callback and parent dispatch at `[205258,205909)` in the
pinned main renderer passed `"4"` as text. Another replay passed `"04"`.
Offsets count UTF-16 code units with an exclusive end.

The original choices offered Once, Repeat, and Queue for vertical wheel
steps on both layers. The other eleven controls also offered While held
and Toggle. The number field specifies 1 through 99. Razinux enforces
that range when it imports or validates a Basilisk V3 macro assignment.
The full options receipt SHA-256 is
`da7d8db8e453d820a6a90510099402ccc91e09bcee83e1f873330a4a0300e4d3`.

The original save and export operations in the pinned middleware ran twice
with the macro included and twice with it omitted. Both exports kept the
five observed mappings on their original layers. `RepeatScrollLeft` kept
its input ID through save and export. The reader accepted the records in
both cases. Rust turns the five references into assignments to one saved
standard macro. With an absent or unsupported macro, Rust skips its links
and keeps the available mappings and other profile settings.

| Input and layer | Saved playback |
| --- | --- |
| Right click · Base | Once |
| Right click · Second | Repeat four times |
| Side front · Base | While held |
| Sensitivity clutch · Second | Toggle |
| Wheel left · Base | Queue |

The two reference exports have SHA-256 values
`17283e44442dfacc0d68bf57d424845d44cec285247cb9c572e79f3a700a8882` and
`f33ff66648d2ec03d1fada7216e1717dde3486f6f1f2ff367a85a197005ec74e`.
The replay used isolated callbacks and storage. Physical playback and
firmware writes still need acceptance.

In private 1280 × 800 X11 trials, the linked file showed five assignments
in **Profiles → Import** and the excluded file reported five skipped links.
Both retained 21 other button assignments and reopened their saved settings
after a resident restart with devices off. The saved Buttons page showed
Queue for the Base-layer left tilt and the Second-layer secondary click's
full label read **Repeat 4 times** on hover. The linked and excluded desktop
receipts have SHA-256 values
`6353ee84be0274043a97566feff00f94a4f5bef0d2467f351a2dcec71c763172` and
`70a5a4f2e46d2a97469f263b3ce1492e414446f950223d6a81e26340bd0db5b7`.
