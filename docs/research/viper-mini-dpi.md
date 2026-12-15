# Viper Mini DPI reference

The product-specific UI and middleware for USB `1532:008a` have been inspected
and exercised in an isolated renderer. Linux previously observed the Viper Mini
with three HID interfaces. The direct Linux readback below covers interface 0
and firmware 1.3.

The separate button capture records the active profile and both requested
layers through the Viper Mini interface in the Linux lab.
[Viper Mini assignment capture](viper-mini-assignment-capture.md)

## Pinned reference assets

The official product 138 middleware manifest retrieved on 2026-12-10 is
byte-identical to the retained manifest: version 1.0.0, build 2610140919, commit
`72cbf870cd37f949d4b201b0c1356cdd00ad24c9`. Its SHA-256 is
`e78c6be5b7b0861b3f527eb474f8bad051041e0968c70ee07fce09be67af907f`.
The UI is separately version 1.0.1, build 2610141009, commit
`3893748c67ad54328192c8d5f4948601ca15e18a`.

| Actual downloaded artifact | SHA-256 |
| --- | --- |
| Middleware `main.55f51258861ac8e90982.js` | `d20f1a4c0afca24d155a5fa8d4a4c08b6cf59fd5dc3bb0cf38e42afaba732931` |
| Middleware `6120.86c7a03e55cb165f0b3e.js` | `ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758` |
| UI `main.b5ba5a24.js` | `74a895dc9932559259912bf1a3806bc1260f606cae35c6d03d1724ea9732b1a5` |

Locators came from the pinned AppEngine/background-manager loader, the actual
official HTML and the middleware startup chunk table. These are hashes of
downloaded bytes; filename hashes were not treated as SHA-256. Mutable public
routes were sufficient for acquisition. Cache preference means these downloads
do not establish what a running reference app loaded.

## Recovered normal stage path

REA 6.7.0 evidence
`ev_eaf0d88a0a1cf91c34205843a81635c17e877a28d6202fd738845e067542cef1`
analysed bounded exact-body source projections. Wrapper scaffolding is labelled;
parent hashes and UTF-16 ranges identify the vendor code.

UI `bE` at `[4566920,4568863)` emits `ON_STAGES_CHANGE`. Middleware `mt` at
`[1570613,1572522)` queues normal `dpiSetting` through runner `mJY`. Viper's
injector selects `setDpiStages`; middleware `et` at `[1770213,1771742)` sends
class 1 bank SET `04:06`, then GET `04:86` and compares returned rows with sent
IDs plus one. Converter `xe` at `[1758448,1758850)` packs visible zero-based rows,
X/Y and Z=0, with selected visible rank plus one. These ranges refer to the UI
file or middleware 6120 chunk above, respectively.

Middleware main module 93868 declares DPI 200–8500, step 100 and no independent
X/Y support. Those are reference declarations, not measured firmware limits or
authority to enable controls. No Naga observation is substituted for Viper.

## Offline edit through the Viper components

In Chromium 158, the pinned Viper UI's default profile supplied five coupled
rows with stage 3 at 1600 DPI. Entering 1700 in its numeric field and pressing
Enter emitted one complete bank callback, with that row at 1700 on both axes.
The Viper normal conversion and middleware runner then generated class 1 SET
`04:06` and GET `04:86` against a simulated device bridge. A synthetic reply
containing the original bank failed the runner's comparison. A second run with
the edited bank completed. Both runs used synthetic replies and sent zero USB
reports. These observations establish software behaviour for the pinned Viper
components only.

Actual loaded-module identity, initialisation/mode behaviour, UI selection versus
raw state, a paired reference edit/report/readback and independent Linux
validation remain required. Private acquisition receipts, source slices, loader
REA records and compressed source evidence are retained in
`viper-mini-dpi-reference-current`; vendor assets are excluded from releases.

### Checking all axes and the active stage

REA 6.7.0 recorded the same stage converter, setter, getter and task runner
in `ev_4bed92f031f7c6f401c30e3a0307cac398e56049e95825910127717897c713b3`.
The Viper middleware chunk 6120 uses `getDPIStages` [845950,846295) and
`setDPIStages` [846295,847030). The converter and runner ranges and the
pinned chunk hash are listed above. The decoder returns the raw active
rank, row count and all three axes. The runner compares each row's ID
and three values until the returned ID is zero. Its comparison omits the
active rank and declared row count.

Two isolated Chromium 159 runs exercised the pinned route with the
[measured firmware 1.3 bank](#physical-linux-readback) as the starting
state. The captured rows had X, Y and Z equal at each of the five values.
The tested restore and 1600 → 1700 DPI edit both emitted the full class-1
bank with zero Z values and active rank 4. In the first replay case the
original measured reply bytes, with only the transaction ID changed,
were returned as the restoration readback. The remaining cases altered
the captured reply in the test harness.

| Reply supplied to the reference runner | Result |
| --- | --- |
| Original five-row bank with the measured Z values | `data not match` |
| Original X/Y values with Z set to zero | Completed |
| Edited X/Y values with Z matching X/Y | `data not match` |
| Edited X/Y values with Z set to zero | Completed |
| Edited zero-Z values and active rank 2 | Completed |
| Edited zero-Z values with the final row absent | Completed |
| Unchanged X/Y values or a different row ID | `data not match` |

An independent Rust replay matched all eight setter frames using the
class-1 codec. Its strict readback comparison confirmed the complete
zero-Z edit and restore fixtures. It rejected the wrong active rank and
the shortened bank that Synapse accepted. This comparison exercised the
codec in isolation.

The physical capture measured a getter in mode 0/0. All edits and restores
above ran through the pinned code in isolation. The first live acceptance
needs independent raw banks before the write, after the edit and after
restoration. Check all row IDs and axes, the full count and the active
rank before accepting either result. The firmware's post-write treatment
of Z and its ability to restore the original bank remain open.

| Private evidence in `viper-mini-stage-readback.6QNRo3bv` | SHA-256 |
| --- | --- |
| REA export | `5110ffb2891d9dfff144483bff0bb35dd625ce7fa729deb9b2f2b55bbec169b8` |
| Two identical isolated replays | `fc1d5ec92b15fb38654073c791e1e8e904b3d628abaaa1b446d76bb3b9a188de` |
| Independent Rust comparison | `77531afebb4159545c1ef0220f14dcb4f3c7115d9ae915ff606ef9d232b4e4d4` |

## Connection and readback in the offline middleware

The follow-up used the same pinned middleware main and chunk 6120. REA 6.7.0
parsed twenty exact-range source projections and exported evidence
`ev_42364728864862ca1c6541f9e74f0b3bfba8b01aceba7fde3ecfea626830f7dd`.
The export records partial relationship coverage. The separate scoped provider
check found Ghidra 12.1.4 and Java 27.0.1.1 ready for native work.

The product startup registers the `rzDevice25` and onboard feature flags
in the main chunk at `[178952,178995)` and `[179235,179371)`. In chunk 6120,
factory `z` in module 96204 `[2341137,2344891)` selects the wired constructor
in module 7755. Product 138 leaves the claim interface unspecified. The base
constructor in module 62023 `[772010,774678)` supplies interface 0. The product
declares one onboard slot and enables DPI storage. Its onboard polling-rate
flag is false.

Four sandboxed Chromium contexts ran the selected factory, original device
class and original report codecs against an inert Electron bridge. The connect
method `[819863,821098)` supplied a firmware query with a leading report ID 0.
A forced connect failure repeated the same probe before synthetic success.
The harness then called four getters explicitly and observed the following
90-byte logical reports. This was a targeted read sequence.

| Read | Class and command | Declared length | Selector |
| --- | --- | --- | --- |
| Firmware | `00:81` | 2 | — |
| Device mode | `00:84` | 2 | — |
| Device-wide polling rate | `00:85` | 1 | — |
| DPI stage bank | `04:86` | 80 | Class 1 |

The polling selector `be` in module 96204 `[2358973,2359348)` took the
device-wide branch after the product's high-speed and onboard-rate flags were
evaluated. The pinned app offers 125, 500 and 1000 Hz. The decoder in module
84816 `[662360,662649)` returned those values from synthetic bytes `08`, `02`
and `01`, respectively. The same decoder returned its 100 Hz fallback for
synthetic `fe`. That fallback does not establish a Viper Mini firmware rate.
All replies, including the firmware version and stage rows, came from the
fixture. The installed Synapse process and physical device did not participate.

Current Linux metadata showed only the wired Naga Pro. The retained physical
Viper Mini observation identifies interfaces 0, 1 and 2, without descriptors
or a feature exchange. Use the actual interface descriptors and the selected
parent identity to validate the proposed read path when the mouse is present.
The first hardware checks remain firmware, mode, the raw device-wide polling
byte and the class-1 bank with a repeated identity and mode check. That run
requires no mode switch or settings change. Keep the Viper Mini inventory-only
until the read path has direct Linux evidence.

Private evidence in `viper-mini-read-reference-current` binds the original
source ranges, four bridge traces, scoped provider check and Linux observation.
The acceptance receipt SHA-256 is
`8b6f3d6756a57ee247d7de937a6f972468bb84085ab24e9122cf565cf6414bf2`.

## Device-wide polling-rate edit in the offline middleware

REA 6.7.0 evidence
`ev_edcdb6d9978eb2e5453512262c264016bdc30d50b77fef013be161a4322ccd05`
ties the polling runner and device-wide setter to the pinned chunk 6120
above. In module 96571, runner `it` at `[1773737,1774892)` reads the
current rate and skips the write when it already matches. Otherwise it calls
the selected setter and compares a fresh GET with the requested rate.
In module 96204, setter selection `Ne` at `[2359352,2359615)` chose the
device-wide branch using the product's startup flags. The wired device
method at `[843571,843654)` delegates to codec `w` in module 84816 at
`[662749,663374)`. The locations are half-open UTF-16 ranges in the
artifact with SHA-256 `ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758`.

Five isolated Chromium 158 contexts ran the selected factory, original
device class, polling runner and codecs. The bridge supplied a synthetic
reply for each report. Each rate GET used `00:85` with declared length 1.
The device-wide SET used `00:05` with a single rate byte. The bridge recorded
claim interface 0 and report ID 0. No profile selector was sent.

| Target and synthetic state | Reports after connect | Runner result |
| --- | --- | --- |
| 500 → 1000 Hz, GET returns 1000 Hz | GET, SET `01`, GET | Completed |
| 500 → 1000 Hz, SET succeeds, GET still returns 500 Hz | GET, SET `01`, GET | `data not match` |
| Already at 1000 Hz | GET | Completed |
| 500 → 125 Hz, GET returns 125 Hz | GET, SET `08`, GET | Completed |
| 8000 Hz passed directly to the runner at 500 Hz | GET, SET `01`, GET | Clamped to 1000 Hz and completed |

The final case exercised the runner directly. The product declares 125, 500
and 1000 Hz. The Chromium trace SHA-256 is
`99d07df035d4c55d721072571bb0dba5175a54a62ae2bba42594ce7a84f9ec66`.
The receipt in `viper-mini-polling-reference-current` has SHA-256
`bc967dfdb92e7a4e1d353644e69528fc55a2e8ecbd9bc83b83e72509bb723e45`.
The Viper Mini was absent from the host USB inventory. Installed Synapse
module identity, physical GET and SET behavior, report cadence and restore
verification remain open.


## Import saved Viper Mini performance

**Profiles → Import** accepts Viper Mini Synapse 4 exports with product ID
138 and category `MOUSE`. It saves the visible coupled DPI bank, active
stage and wired polling rate in an unassigned mouse entry. The CLI can
prepare the same portable draft.

```sh
razinux prepare-synapse4-viper-mini SOURCE PROFILE_NUMBER > viper-mini.json
```

The importer accepts one to five visible, enabled stages within the
product's 200–8500 DPI range at 100 DPI steps. It accepts 125, 500 and 1000 Hz.
The profile holds these performance settings locally. The saved Buttons
editor shows supported assignments when the export includes them. Physical
profile application needs separate acceptance.
[Saved Viper Mini assignments](viper-mini-button-assignment.md#saved-button-assignments-in-synapse-profiles)

REA 6.7.0 recorded the product 138 writer and storage tasks as
`ev_fd45dee3358d4b37ac6cf57d44032edb34368ed44ce27dbc0985562c47b80387`.
The middleware build is `2610140919`. The default `I` in `main.55f51258861ac8e90982.js`
is at `[159963,160546)`, SHA-256
`d20f1a4c0afca24d155a5fa8d4a4c08b6cf59fd5dc3bb0cf38e42afaba732931`.
The DPI task `mt`, polling task `Nt` and writer `nn` are at
`[1570613,1572522)`, `[1583434,1585510)` and `[1620392,1622067)` of
`6120.86c7a03e55cb165f0b3e.js`, SHA-256
`ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758`.
The hash module used the pinned `517.8df6d4018718b7d1fc25.js` at SHA-256
`7dae9f27efc8563a70ab56bf1a491a90310874ef82b3e513420c8e4d1c6ab53b`.
The independent Profiles reader is in `6360.49064bb7.chunk.js` at
`[180785,181823)`, SHA-256
`3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1`.

An isolated Chromium replay loaded the pinned Viper product and hash
factories, performed ten storage operations, and ran the writer and reader
on six records. It round-tripped the defaults, the measured wired bank at
stage 4 and 500 Hz, an authored 1700 DPI edit at 125 Hz, and records with
hidden, independent or disabled stages. The last three remain inspectable
in their export. The private replay SHA-256 is
`6117d48686307cb808e154ea3a1ca8123e4b2a8802c73ac486d1f81f8665785a`.
The [physical Linux readback](#physical-linux-readback) independently
establishes the five wired stage values, 3200 DPI active stage and 500 Hz.
The edited values and profile export came from isolated reference runs.

The Rust importer matched all three supported records and refused the
three unsupported banks. The native Linux desktop imported the measured
record in isolated X11, displayed 3200 DPI and 500 Hz in Profiles, and
reopened the same unassigned entry after the resident restarted. The
private comparison SHA-256 is
`8bfe10b21a8e9ab2e89a45ece3c5acf4172677fb819c210bceea21e3f04d239d`.
The desktop receipt SHA-256 is
`1125f2762874f010d7b235d9eee557489976131941eda54a9a17860f0653c6a1`.

### Edit saved wired performance

The isolated Linux desktop opened the saved Viper Mini Performance page and
staged the reference 1,700 DPI and 125 Hz settings. Discard left the workspace
unchanged. Saving from Buttons committed the same DPI and polling values,
kept the button assignments, and reopened the edited profile after a resident
restart with devices disabled. Desktop receipt SHA-256
`bc1b5462641233813bca1d7b5d64399dfff5aca3712db7784164a8657936725a`.

## Physical Linux readback

The directly observed Viper Mini (`1532:008a`) had USB descriptor release
`0200` and three HID interfaces. Interface 0 reported an actual 94-byte report
descriptor with SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
The ordinary-user Linux capture exercised the four getter packets from the
pinned product 138 Chromium bridge above. It preserved the same interface,
node and USB parent generation before and after the exchanges. The capture
receipt SHA-256 is
`c048220ef2ee18b25a965cf604106c880b8ccafd423d1bfee11c7d1f994447ff`.

The selected interface returned firmware `01 03`, mode `00 00`, global polling
byte `02` and a class-1 DPI bank. The final mode was `00 00`. Its five rows
were 400, 800, 1600, 3200 and 6400 DPI with active rank 4. Each returned Z value
matched X and Y. The decoder sees these as raw fields. The pinned Chromium
middleware independently replayed the unchanged physical replies and returned
firmware 1.3, normal mode, 500 Hz and the same stage bank. Replay receipt
SHA-256 is
`4e7bb570ac6a671b5fd3edf4b062faff6108ee61096bc931a4d1f2ff370627cc`.

`razinux viper-mini-status [--device PATH]` sends these getters through the
isolated ordinary-user worker. It requires firmware 1.3 and mode `0/0`, and
publishes the sample after the final mode check. The physical Rust diagnostic
matched the captured responses. Its output SHA-256 is
`3992e2281a4b3803e96ccc107db407eedd8d983f60b70fe515a39291306d1ac6`.

The native Performance page reads the same sample on request from **Gear →
Configure → Performance → Read sensitivity stages**. The Linux USB guest
replayed all five measured responses through the ordinary-user resident
and desktop. It showed 500 Hz and highlighted stage 4 at 3200 DPI. No
reports were sent just by opening the page. The desktop replay SHA-256 is
`5b6bbd746ed4be6c9446f75ca615368a3ecfddfa65ee2b90fb7eb5eafe99950f`.
The packaged release, other firmware and physical Apply remain open.

## Normal stage-bank edit in the isolated Linux lab

The `viper-dpi-write-lab` feature reuses the class-1 stage encoder used for
wired Naga Pro. The Viper path checks firmware 1.3, mode 0/0, all five
baseline rows, and their active rank and raw axes before issuing one `04:06`
SET. The fresh `04:86` readback must confirm every row and the unchanged
rank in mode 0/0. The draft uses coupled axes and the recovered 200–8500 DPI
range in increments of 100. These checks are Razinux validation policy based
on the measured baseline and pinned reference declarations. See the [product
138 artifact and REA ranges](#recovered-normal-stage-path) and the [pinned
readback replay](#checking-all-axes-and-the-active-stage).

An ordinary-user Rust example ran through `hidraw`, `dummy_hcd.0` and
`raw_gadget` in a Linux guest with no host USB attached. The guest used the
measured interface 0 descriptor, the physical firmware and mode replies,
and the captured stage bank. The simulated 1600 → 1700 → 1600 DPI cycle at
stage 3 matched both complete reference SET frames in 14 exchanges.
Stage 4 remained selected. The last read confirmed the original X/Y values
with zero Z, while the original physical getter had returned Z equal to X/Y.

Three additional cases each sent one SET and refused to confirm it when the
readback returned the physical nonzero Z values, the wrong active rank or a
shortened bank. A changed baseline Z value and a mismatched report descriptor
were refused before any setting SET. Across all six runs the guest matched
38 request and reply pairs. The edited replies were simulated. Full raw-bank
restoration and physical DPI application remain unverified. The Viper Mini
Performance page continues to show the device-reported bank.

- Linux guest acceptance receipt SHA-256 `d7f19d94d6b104449c9e40171bc09b20467d7f1da5cdc88117473c508e2d85be`
- Linux scenario manifest SHA-256 `54c0c1b8cd39bc7e7c66866dc2bcb971a054eb298b82cdb38b6b3b5631c95009`

### Resident service and Performance page in the USB lab

The `viper-dpi-write-lab` Performance page offers the sensitivity slider
for the active stage after **Read sensitivity stages**. The resident only
advertises the edit capability for the dummy-controller Viper Mini. Moving
the slider stages a coupled X/Y bank, keeps the active rank and opens the
existing **Apply to device** dock. **Discard** clears the staged change.
A desktop test at the handoff window size verifies
that a physical-shaped connection stays read-only and that only Apply sends
the staged bank to the provider.

The stock resident and worker in an isolated Linux guest matched 44
request/reply pairs across three scenarios. The ordinary-user client read
firmware 1.3, the measured stage bank, and 500 Hz. It edited and restored
stage 3 while stage 4 stayed selected, and independently confirmed the
zero-Z readback after restoration. The other cases rejected a wrong active
rank after one SET and refused a stale Z baseline before any SET. The worker
now exits and releases its USB generation before the resident returns a
sensitivity read, so an immediate Apply can acquire the same interface.

The guest used the previously pinned [stage transaction](#normal-stage-bank-edit-in-the-isolated-linux-lab),
USB descriptor and simulated replies. Physical DPI output and full raw-bank
restoration remain open.

- Resident input and outcome receipt SHA-256 `392769122804f0eb0c2626834e0c343a4899131615db90809ee1d0e5c7d2c042`

### Restoring the captured raw stage bank

The pinned product 138 middleware exposes two distinct operations. Its
normal task calls `xe` at UTF-16 `[1758448,1758850)`, which supplies zero for Z.
The device method `setDPIStages` at `[846295,847030)` packs all three axis
words supplied by its caller. The adjacent getter at `[845950,846295)` and
its result decoder retain those raw axes. These are functions from the
pinned chunk 6120 in the [artifact table](#pinned-reference-assets). REA 6.7.0
recorded the projected functions in `ev_6c49ac09c0daad9c7687b7a81018122fb337fd8e6aeab52ee387ff4744b5255c`.

Two isolated Chromium replays called that original device method directly
with the captured five-row bank. The outgoing `04:06` report preserved each
captured Z, the zero-based write IDs and active rank 4. The independent
readback comparison accepted the supplied original reply and rejected
zeroed Z, a different rank, a missing final row and a changed ID. This is a
simulated reference probe. The normal Synapse task still sent zero Z and
rejected the same original reply in the replay.

The Rust USB lab example supports `--restore ORIGINAL.json` with a separate
current bank. It checks firmware 1.3, the pinned interface, mode 0/0 and all
current rows before one SET. It confirms the original rank and every raw
axis through a separate GET. In an isolated Linux guest the example
matched 45 exchanges over seven scenarios. One cycle verified the normal
edit and the full raw-bank restore against simulated replies. Wrong rank,
count, ID and zero-Z readbacks returned unconfirmed. A stale bank or changed
report descriptor produced zero setting writes. Physical firmware acceptance,
restore persistence and delivered DPI still require a hardware run.

- Identical Chromium replay results SHA-256 `ebd0cff85fb702c4f2f384a88eb4d8f0eef410f98c9dd08d9c555e639c4e2112`
- Linux raw-bank restore acceptance SHA-256 `0a16b1573eff32615c8fe6c685b660babfb8acfa064c52bc281b677a58a3411a`

## Device-wide polling edit in the isolated Linux lab

REA 6.7.0 recorded the same pinned polling functions and codecs in
`ev_72ce66bceafa77f642fdd00de0cd6cf3b04e7cb76d3cf44c7a4d56d27cb0955a`.
The [polling-rate reference](#device-wide-polling-rate-edit-in-the-offline-middleware)
lists the artifact hash and source ranges. Two runs in Chromium 159
reproduced the five earlier scenarios. They also ran a 1000 → 500 Hz
restoration using a device-wide `00:05` request with byte `02` and an
independent `00:85` readback. The renderer used simulated device replies.

The Rust lab transaction checks firmware 1.3, mode 0/0 and the staged
baseline before sending a device-wide polling change. It confirms the
result with a fresh rate read and mode check. An acknowledgement with
an unchanged rate leaves the edit unconfirmed. This stricter admission is
Razinux policy based on the measured Linux context. The caller must pin
the measured interface 0 report descriptor and a dummy USB generation.

A Linux guest replay used that report descriptor and the actual Rust
example through `hidraw`, `dummy_hcd.0` and `raw_gadget`. It verified the
500 → 1000 → 500 Hz sequence, rejected an acknowledgement with stale
readback, and sent no setting writes with a stale baseline or a changed
descriptor. The physical observation supplies the baseline, descriptor,
firmware and mode. The edit and restoration replies in the guest were
simulated. Physical Apply and delivered polling cadence remain open.

| Private evidence in `viper-mini-global-polling-lab.uukGexo2` | SHA-256 |
| --- | --- |
| REA export | `e5fbe6eaaec40e6fd8046d8d461670e91c5330a78d5b561d42aed6c61bf1970e` |
| Pinned browser replay | `3e201612c9b300070374aaeb3e379fe7eb5e01ead62c671cd2d5df381047a4bf` |
| Isolated Linux acceptance | `a7a203ee2505c11608eb3fcb8f8e827780de808f9ae808663f00cb07a2493362` |

### Editing device-wide polling from Performance in the USB lab

A `viper-polling-write-lab` build exposes the supported rates after **Read
sensitivity stages** for the measured Viper Mini on the dummy USB
controller. The selector stages a device-wide rate. **Discard** clears the
change, and **Apply to device** sends it through the device worker. The
current Viper rate is displayed without an onboard profile number. A
physical-shaped Viper Mini exposes the observed rate through the same page.

The native resident exercised the 500 → 1000 → 500 Hz sequence through
Linux `hidraw`, using the pinned [device-wide polling
runner](#device-wide-polling-rate-edit-in-the-offline-middleware), measured
interface descriptor and simulated replies. The guest matched 45
request/reply pairs in three cases. It confirmed the edit and restoration
through fresh reads, returned an unconfirmed outcome after an unchanged
readback, and rejected a stale baseline with zero setting writes. The
worker exits before reporting a confirmed rate, so the interface is
available for an immediate read or restoration. Hardware Apply and report
cadence are still unverified.

- Resident USB acceptance receipt SHA-256 `1766c9680c22ce582df37e34099cc1076a89f5d1dbd2a9eff8e2e1c431621fb5`
