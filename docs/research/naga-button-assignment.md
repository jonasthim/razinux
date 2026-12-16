# Naga Pro normal mouse-button assignment

An offline execution of the pinned Naga Pro code traced a wheel-click reassignment to secondary click. The reference task reported completion in three cases, including one where the simulated device rejected the command. A hardware control needs a separate assignment readback and a physical input observation.

## Recovered path

Offsets are UTF-16 code units with half-open ranges. These bundles were acquired for product 143. Their identities in a live assignment session remain unverified.

| Artifact | Build and SHA-256 | REA evidence |
| --- | --- | --- |
| Product UI main | 2610141010 · `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` | `ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c` |
| Middleware main and chunk 7846 | 2611161215 · main `e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`, chunk `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8` |
| Mouse onboard-memory engine, chunk 7303 | 2611161215 · `eb58dfa5b7c61795c18ba03b938a02c5b80e0e0ada399753d97c84faddcbabca` | `ev_9c49251374d6b1ca74aaaa76f726dfba4b0f904377ca1bd675d487ee408c96d8` |

The UI stores the physical wheel click as `ScrollButton` and the secondary action as `mouseGroup.mouseAssignment = "Menu"`. For the normal top view, the mapping-list action and reducer send `ON_SET_KEYMAPPING` with the list, view index and side-panel layout. The middleware dispatcher selects a feature override when supplied and otherwise calls `taskMakerSetKeyMapping`. Its software profile update and its decision to queue onboard synchronisation are separate. See UI module 61350 [4345114,4345177), reducer [4634111,4634592), and chunk 7846 dispatcher around 1748843 and task maker [594054,598385).

## Measured in an offline renderer

A sandboxed Chromium 158.0.8127.107 executed the recovered UI action and reducer with a fixture containing primary, secondary and wheel buttons. Only the wheel action changed. The UI emitted `SET_MAPPINGLIST`, one mapping broadcast and `MAPPING_UPDATED`. The harness passed that broadcast payload to the pinned default task maker with profile updating enabled. Both values of the onboard-update flag invoked the profile-save and sync callbacks. Only the enabled flag queued onboard work. Storage, scheduler and broadcast endpoints were fixtures. App Engine mapping generation was disabled in these two cases.

The separate slot task `It` in chunk 7846 [1541376,1542334) then ran with fixture slot 1 and the wheel assignment from the UI broadcast. Module 77303 in chunk 7303 [14659,18177) encoded normal mode, physical button 3 and a one-byte button action with value 2. Chunk 7846 [2041939,2043147) and its report builder generated a class 2, command 0x0c SET. The setter updated its cache after the successful acknowledgement. The harness explicitly requested the separate class 2, command 0x8c GET after the slot task returned.

| Simulated SET response | Subsequent simulated GET | Slot task result | Cached wheel assignment |
| --- | --- | --- | --- |
| Success | Secondary click (2) | Completed | Secondary click |
| Success | Original wheel click (3) | Completed | Secondary click |
| Command unsupported | Original wheel click (3) | Completed, with the per-slot error logged | Original wheel click |

The fixture supplied the slot, input map, replies and mutex bridge. The pinned encoder, report builder, response parser and slot task executed. These observations establish how those functions handle the supplied inputs. The editor gesture itself, loaded reference build, real driver, device storage and emitted input remain unobserved. Private experiment `naga-button-assignment-research-current/offline-middle-button`, result SHA-256 `07183ef347df812e736d176f59efd7e97ec2505590441f2572f2c92b58b4f9b5`.

## Physical acceptance still needed

The earlier Windows session opened the assignment editor and closed it without saving. A future authorised test needs the live build, transport, firmware, sideplate and selected profile-to-slot mapping, followed by a baseline read of the chosen button. Capture the reference edit, status, separate GET and resulting physical input, then confirm the original assignment and input after restoration. Wired, receiver, other layers and other sideplates require their own scope. [Reference screen observations](reference-screen-map.md)

The pinned Windows Naga driver separates key-list input from hardware
notifications. The physical trial can distinguish a device-side change
from Windows-side delivery by retaining the raw interrupt report and the
focused application event for the same press and release.
[Report paths and capture scope](native-driver-boundaries.md#usb-input-reports-and-remapping-capture)

## Wired slot 1 wheel readback and the layer byte

An ordinary-user Linux capture queried the wired `1532:008f` mouse on
firmware 2.1 using slot 1, physical button 3 and successive layer selectors
`0, 1, 0`. The control interface generation, device mode/parameter
`00 00`, active onboard profile 1 and raw sideplate status 4 agreed before
and after. All commands were getters. No wheel press or input-event
capture was part of this test.

All three correlated `02:8c` replies contained these ten payload bytes.

```text
01 03 01 01 01 03 00 00 00 00
```

The pinned getter in chunk 7846 [2042717,2043147) emitted all three complete
requests byte for byte in a sandboxed replay. Its decoder [1947224,1947523)
consumed each unmodified reply body. It reported slot 1, `ScrollButton`,
`HypershiftMode`, `ButtonCode`, declared size 1 and first data byte 3 on
every reply. The slot reader in chunk 7303 [11812,13260) stores the
assignment under the requested layer. The differing reply byte would not
change that key in the slot reader. REA 6.7.0 record
`ev_42ec7e3b6d34973c294e9b7550d72d67adee5ce7f706024da3a693aab0e4df98`
covers the bounded getter, decoder and slot-reader projections. The
artifact pins are listed above.

The first capture stopped after the getter because it expected the
requested layer to equal the reply byte. The follow-up kept both bytes and
completed the pre- and post-checks. The captures establish that this reply
cannot distinguish the normal and Hypershift wheel assignments on this
fixture. The cause of the shared response and the resulting wheel behaviour
remain open.

The source-built Rust command `naga-wheel-status` repeated the bounded
ordinary-user batch through the isolated device worker and displayed the
requested layer, reported mode, function ID, declared size and raw bytes.
Its test keeps the two layer fields separate and rejects unexpected
selectors and changes to the observed scope before presenting results.

Private capture `physical-wired-layer-comparison/physical-assignment.json`
has SHA-256 `70d1f48594b3ce23e32bcfdd7aaa72deed846a1b3d972046b17837e789b063cb`.
Its offline `replay.json` has SHA-256
`f5bd261a02b084db094ac49942e2616bb0a21a38bab8eb6d862a9ca0061d6ff6`.
The physical Rust command output has SHA-256
`f48fd27753499a3245464892f8f3ba18b488ead22b045f836c676657ca4608a4`.
The repo fixture extracts only the three slot 1 request and reply pairs.

## How the Synapse slot reader imports layer replies

The pinned mouse slot reader in chunk 7303 [11144,13260) reads the selected
slot twice. It stores each function and payload under the requested layer
and passes that same layer to the mapping constructor [13948,14658). The
getter and reply decoder in chunk 7846 retain the layer reported by the
device. REA 6.7.0 recorded the bounded reader and wire-decoder projections in
`ev_8f0d17aaf5ec55d3060c9265d3b9d98c318532db09824050d4dbee965b224ffe`.
The bundle versions and SHA-256 values are listed above.

Offline Chromium executed the pinned getter, decoder and complete slot
reader. It replayed the first twelve side-button exchanges from the wired
six-button capture with firmware 2.1, mode 0/0 and slot 1. The harness
matched every outgoing report byte, including the transaction byte, and
fed the captured replies unchanged. All twelve replies reported mode 1.
The slot reader populated both assignment maps and marked only the second
map as Hypershift. For side button 6, both maps held key 6.

A separate replay changed only the six returned Normal-mode bytes to 0
and recomputed the checksums. The resulting assignment cache was identical.
Changing only the Hypershift payload for side button 6 to key 7 in a third
replay changed only that entry. Both comparisons used synthetic replies.
The selected slot, active side-button list and HID bridge were fixtures.
The replay executed no SET and measured no physical input.

The returned layer byte alone cannot explain the alias or confirm which
layer the hardware uses. Capture the live Synapse profile-to-slot mapping
and the emitted input in each layer during the physical edit and restore.
The Linux lab can also verify the sixth button's plain-key edit against
both complete onboard banks when the individual mode bytes agree.
[Shared-mode lab evidence](naga-button-banks.md#shared-mode-in-the-isolated-edit-and-restore-trial)

- Six-button physical capture SHA-256 `4cacec736198e47d5eb02b1e5455f486e0576c85ba9760011eccbcf6432e0d93`
- Slot import replay SHA-256 `5d052e35933e4bf8e7c5134c354cf6f00a877fb4c1dcbf64e8bbae61eef86cd5` in `naga-slot-layer-import-current`

### Refused assignment reads

In middleware build 2611161215, the slot reader in chunk 7303
[11144,13260) resets each assignment row before it reads both layers. The
per-button catch logs a refused GET and continues. The profile loader in
the same chunk [5504,7900) returns its profile cache after the assignment
reader finishes. The chunk SHA-256 is listed above. REA 6.7.0 recorded the
profile loader, slot reader and decoder under
`ev_2b39ecb909d05ee6c02bc50f90d29fd9922ad742d1d66b8ec21c426ddd22a954`.

Two identical offline Chromium runs replayed the captured slot 1 traffic
and injected correlated `command not supported` replies. Refusing either
layer for side button 6 left that layer empty and populated the other from
its successful reply. A seeded key 7 from an earlier read did not survive
a refusal. With all twelve GETs refused, both layers stayed empty for all
six side buttons. The pinned profile loader still returned slot 1 in the
single- and all-refused cases. Profile metadata, unrelated setting readers
and the HID bridge were fixtures. The result establishes the cache outcome
on these inputs. The installed UI and physical refusal behaviour remain open.

Razinux requires complete, correlated readback before an assignment can
serve as an edit baseline. The replay shows why a returned profile object
cannot verify an individual assignment. Use the independent
[readback and input checkpoints](naga-side-button-linux-input.md) for a
physical edit. Private replay `naga-slot-read-refusal.LRNkbiSw` has result
SHA-256 `b24e7aadfe3a8e7704c57ad2d4caac72f02f563ae115420f0e69f2d397b66685`.

## Wired slot 1 top buttons

The same wired interface and firmware 2.1 were observed with active onboard
profile 1, mode/parameter 0/0 and raw sideplate status 4. A getter-only
capture queried the five selectors below in each of three passes
(normal, Hypershift, normal). The USB parent and HID generation, profile,
mode and sideplate matched the pre-capture observations afterward.
All 15 correlated replies returned the Hypershift mode byte, including the
two normal passes. Each button's full payload was identical across passes.
No buttons were pressed.

| Requested top button | ID | Reported function from pinned decoder | Raw first data byte |
| --- | --- | --- | --- |
| Primary click | 1 | ButtonCode (1) | 1 |
| Secondary click | 2 | ButtonCode (1) | 2 |
| Wheel click | 3 | ButtonCode (1) | 3 |
| Sensitivity up | 11 | DPI (6) | 1 |
| Sensitivity down | 12 | DPI (6) | 2 |

REA 6.7.0 analysed the two pinned middleware chunks listed above
(`ev_6a6d862a3c3c43fbfaac0843ee03d6959add8aa1dfc82eb282c8214c54e13984`).
The recovered top-button selectors come from module 58701
`[1028069,1041408)` in chunk 7846. An isolated Chromium run executed
the existing getter and decoder ranges against all 15 physical responses.
It reproduced every 90-byte request, including the requested normal
or Hypershift selector. The decoder returned the fields in the table.
The installed Synapse assignment path and its effect on physical input
remain unobserved.

The source-built Rust command `naga-buttons-status` ran through the locked
diagnostic worker on that same generation and matched the independent
capture for each button, requested layer, reported mode, function and
payload. The diagnostic only requests wired slot 1 and retains the
requested and reported layer fields separately. `naga-wheel-status`
remains available as the wheel-only query.

Private evidence `naga-wired-top-button-baseline-current` binds the
capture and execution to Rust commit `cdbd93e`. Verification SHA-256
`92e8acb716c1c356838024fe1f8ef21138442253591fa9198962aacc8a2ba606`.
These observations support a readout of the five top buttons. Distinct
Normal and Hypershift assignments, emitted input, sideplate button mapping
and any assignment write and restoration remain unverified.

## Wired desktop readback

In source commit `1fdcfb4`, **Gear → Razer Naga Pro → Configure → Buttons**
requests the same getter sequence only after **Read assignments**. The resident
checks firmware 2.1, mode/parameter 0/0, active slot 1 and sideplate status 4.
It returns a complete observation only when the two normal requests agree and
the USB connection is still current. The desktop discards the read when the
connection disappears or the user leaves Buttons.

The source-built desktop ran at 1280 × 800 under X11 as the ordinary user
with private workspace and session directories. On physical USB `1532:008f`,
it displayed Left click, Right click, Middle click, Sensitivity up and
Sensitivity down. The Base layer view displayed requested mode 0 and the Second
layer view displayed requested mode 1. Both displayed returned mode 1 in
all five rows. Leaving Buttons and reopening it cleared the observation.
The page sent the getter sequence and no configuration writes. Assignment
editing and sideplate mapping remain open. [Desktop screenshot](../images/development/wired-naga-buttons.png)

Private evidence `naga-wired-button-page-current/acceptance.json` records the
binary and screenshot hashes. Its SHA-256 is
`64b4065d7d35b2cc233a716022ff428e673ff229f06e4c72255a8f8eb84fc437`.

## USB receiver button readback

The active USB receiver `1532:0090` returned the same five assignments in
three ordered passes using normal, Hypershift and normal selectors. The
ordinary-user Linux collector checked interface 0, firmware 2.1, mode `0/0`,
active profile 1 and sideplate status 4. It checked the receiver link before
and after the batch. All 15 assignment replies reported mode 1. No button
presses were generated or collected.

The pinned middleware getter and decoder from the wired readback ran in an
offline Chromium context configured as receiver product 144. The original
firmware replies supplied the data. The getter reproduced all 15 request
bodies and the decoder reported the same five functions and mode bytes.

**Gear → Configure → Buttons → Read assignments** now uses the receiver
readback. `razinux naga-buttons-status` and `razinux naga-wheel-status` accept
its control interface as well. The 1280 × 800 Linux guest replayed all 24
captured exchanges through the native desktop, resident and USB worker.
Opening Buttons sent no reports. Clicking **Read assignments** showed the
five readbacks, switching layers showed the requested mode separately,
and reopening Buttons cleared the result. The receiver worker discards the
batch if the link or the measured context changes. Distinct layer assignments,
physical input behaviour and assignment editing still require verification.

Private evidence directory `naga-receiver-button-reference-current` records
physical capture SHA-256
`b72741878ad1154ebe66fe0549dd411582d57c52e31198d6e9139203cb009b97`,
vendor replay SHA-256
`a509e9a699b3809a94ef259781bda0d46dbd702c196fa939fda5cce0a834af01`,
physical Rust diagnostic SHA-256
`1fc553c8696606274d3db91880faf186dd2d7702380db185a0b458ade3f7bf4c`
and guest desktop transcript SHA-256
`5cc36ede1ba883bad2de62234e3c3b0b3c504e7204c95cf90f9dfb87e550981a`.

## Wired six-button sideplate

REA 6.7.0 inspected bounded source from pinned middleware build 2611161215
and recorded `ev_eaf116a442f7ee5d4e9104a52dd3354551085206de1c7f39623ad061266c79fa`.
The artifact digests are in the table above. Main module 3298
`getButtonSideName` [14134,14293) maps raw sideplate status 4 to the
six-button layout. Chunk 7846 module 58701 [1033160,1034258) lists
`HPAD_NUM_1` through `HPAD_NUM_6` with selectors 80–85. The existing
`getSingleButtonAssignment` and decoder ranges apply to these selectors.
These are static observations from the pinned artifacts.

Ordinary-user Linux read the six assignments over cable on `1532:008f`.
Before and after the batch, firmware was 2.1, mode was 0/0, the active slot
was 1, and the sideplate status was 4 on the same USB generation. All 18
correlated replies across requested layers 0, 1 and 0 reported mode 1 and
function `KeyCode` with two data bytes. The first byte was 0 and the second
was `1e` through `23`, the keyboard usages for 1–6. Independently, the pinned
Synapse getter reproduced every 90-byte request in a sandboxed renderer and
its decoder reported the same fields. No settings or input were changed.

Razinux uses the verified context checks before and after the same getter
batch. The wired desktop and CLI include the six side assignments alongside
the top buttons. Other plates and the side assignments over the dongle still
need physical verification. The results describe stored assignments and the
reported mode. Layer differences and the emitted keystrokes remain unverified.

- Getter capture SHA-256 `4cacec736198e47d5eb02b1e5455f486e0576c85ba9760011eccbcf6432e0d93`
- Pinned getter replay SHA-256 `2b05d791d111b0fdd3195cb9fe8cedd99a7067b62c0811c86eb0ab9d91e5af9f`

The source-built Rust CLI and desktop confirmed the 11 assignments on the
same cabled mouse. The ordinary-user X11 run at 1280 × 800 scrolled to the
sixth side button, switched request layers and returned to Buttons with the
read cleared. The desktop receipt SHA-256 is
`98cadbbc9ee34c4677a322a2b8a296fca61f91e47af1a9d0cb0a1ed19e028efc`.

## Six-button assignment edit in the USB lab

A sandboxed replay changed side button 6 from key 6 to key 7 and staged the
reverse edit from the simulated updated state. It used the same pinned UI
and middleware builds listed above. REA 6.7.0 evidence
`ev_10a70c04787c052e9f441ac59908a5070fed71705a92929967bb7f6f7eb70e6d`
covers the side-panel action [4346272,4346351), reducer [4635984,4636387),
default middleware task maker and the slot task and packet routines documented
above. The UI fixture supplied six side buttons, view index 2 and raw plate
status 4. The recovered path updated the six-button list while retaining the
separate top mapping. The slot runner used the unchanged physical selector
85 with `KeyCode` function 2 and two data bytes. The browser bridge and slot
persistence were fixtures.

The synthetic edit wrote the bytes `00 24` after the function and size fields.
The reverse edit wrote `00 23`. The saved slot task reported completion when
a correlated acknowledgement arrived without the requested change, when the
simulated setter rejected the command, and when the subsequent getter echoed
layer 1 for the normal request. Those results establish the exercised
reference control flow. They do not measure physical firmware writes or
input behaviour.

The Rust proof is gated by `naga-side-button-write-lab`. It checks firmware
2.1, mode 0/0, active slot 1 and plate status 4. A candidate write requires
a distinct returned selector for each requested layer and an exact saved
normal assignment. The operation retains the raw alternate assignment and
asks for both layers again after one correlated SET. A changed alternate
report, unchanged normal readback, altered slot or uncertain acknowledgement
leaves the result unconfirmed. Restore is a separate guarded transaction.
The platform only admits the checked wired generation under `dummy_hcd.0`.

Nine disposable Linux USB cases passed. The normal case issued one edit and
one restore, followed by a fresh read of both layers. The physical alias
reply and stale baseline each stopped before SET. A changed alternate layer,
a stale readback, a changed slot and a refused SET each stopped after one
assignment SET. Receiver and wrong-generation cases sent zero reports.
The guest replay combines captured context and the exact physical alias
reply with explicitly synthetic distinct layers, edit and restore replies.

A fresh ordinary-user read from the published alpha.22 binary on the wired
mouse again returned mode 1 for requests 0, 1 and 0, so that observation
cannot admit a normal-layer write. Physical enablement requires a measured
Synapse session with the matching loaded assets, operating mode and profile
slot, independent layer-selective readback, recorded input and restoration.

- Renderer replay SHA-256 `dcbeaa2988cf1c6b84b4fb5b7022a4e34a35964c43a9a2bbd36fb133ce0a947e`
- Linux receipt in `naga-six-key-remap-current/linux-replay` SHA-256 `b653da8df4c190d52778ad90d60b3bcc3c0e6ea9a34941be398b78e9b7a7b997`
- Published CLI physical readout SHA-256 `b55e22a315d2862dc2da54a5a0d90af63db29cdb45231ca6f2f84160d711d7fa`

### App Engine and onboard mapping routes

In middleware build 2611161215, the mapping task [594054,598385) supplies
the active sideplate mappings to the App Engine payload builder
[549509,550744). The builder calls the mapping encoder and filters its output
at [582737,583285). REA 6.7.0 recorded the bounded chunk 7846 analysis as
`ev_c51f916113cda7cc9a152750a5c76853fc8102f6b936f341167a0d7e3ee3c7ba`.
The main and chunk 7846 digests are listed above. The renderer additionally
loaded dependency chunk 432, SHA-256
`98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`.

With fixture plate status 4 and selected view 2, the pinned task passed all
six side-button assignments to the engine formatter. With fixture plate
status 3, it saved the six-button edit in the software profile and supplied
an empty active mapping list. The onboard flag controlled whether the task
queued an onboard update. Its two active-plate cases produced identical
engine payloads.

The formatter's keyboard input resolver could not obtain a scancode for
the `HPAD_NUM_*` identifiers in this fixture, so the engine payload contained
no mappings. A synthetic `KEY_6` input identifier produced a press and a
release entry in the same formatter. The profile, plate selection, storage
and scheduler were fixtures. The result does not establish how the live
App Engine or driver handles a Naga side-button event. A live test needs the
engine mapping payload if one is emitted, the independently correlated
onboard reports and the input seen by a focused test application.

Private renderer receipt `naga-app-engine-route-current/route-proof.json`
SHA-256 `b9ebbcda69ae59149ed3a14d8beb5c3600ddf7d670287976d7384cf265e332db`.

### Where the second-layer trigger is assigned

The pinned product 143 middleware build 2611161215 has no
`hyperShiftGroup` row in the stock assignment table. REA 6.7.0 recorded the
table and software output mapper in
`ev_3aaae5db5c2c640f22879d5c5fec868fc00498eb598229889e8e63475ec0aaf5`.
The stock table is in the pinned main chunk [15602,25435). In chunk 432
(SHA-256 `98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`),
the input lookup is [80394,80583) and the trigger emits separate press and
release actions at [102982,103075).

REA evidence
`ev_83dbcb030c175568741299b9ae96622109337c89c14c59ec0a6e886983a7b260`
covers the onboard assignment converter in chunk 7303 [14690,16933) and
the `ModeButtonkey` encoder in chunk 7846 [31040,31170). The pinned chunk
hashes are listed above. Two isolated Chromium runs of the host formatter
produced a trigger press and release for the simulated two-button
`Button5` assignment. They emitted no mapping for the simulated
`DKM_M_02`, `HPAD_NUM_5`, `HPAD_NUM_6`, `SPAD_NUM_5` or `SPAD_NUM_6`
trigger inputs.

Separate Chromium runs exercised the onboard task, converter and device
methods using simulated USB replies. On slot 1, each targeted Normal-layer
side-button trigger used function 12, size 1 and data byte 1. The
independently requested GETs consumed the fixture's stored payloads.
The restore operations wrote the corresponding original key 5 or 6.
The pinned writer and Profiles reader also preserved an authored Normal
trigger row in the saved sideplate mappings, with either an omitted or an
empty trigger-group object in the authored input.

The current physical wired six-button read returned ordinary key 5 for
button 5 and key 6 for button 6 under both requested layers. These two
responses provide no trigger to hold during the side-button 6 capture.
The remainder of the current trigger state requires a live Synapse
observation. Record the assigned trigger and its physical press and
release independently before attributing an emitted key to the second
layer. The two-button host mapping and onboard request do not establish
which path is active on physical firmware.

| Private evidence in `naga-layer-trigger.xTPBNfAf` | SHA-256 |
| --- | --- |
| Host formatter replay | `4cd8aa53914cbfd5bd1050c5a7ce573d92c68c0befa6549702580014432cc328` |
| Onboard replay | `a96d33ee940add52393cbc06e1f0b1985e4b818fc9665715672e33667eab72e9` |
| Profile export and reader replay | `3781d5b797e0718182fd4222a03cd4535d19ff402e4f85ba439f69c798f2f6dd` |

### What the Customize layer switch changes

In product 143 UI build 2610141010, the rendered toggle [4998817,4999121)
uses the handler at [4994177,4994500). Module 61350 [4344125,4345041)
dispatches `IS_HYPERSHIFT_ON`. The two reducer branches at
[4593242,4593427) and [4634061,4634111) remember the selected layer for
the current software profile and update the Customize page state.
The update path [5023494,5025277) selects the current view's mappings
and re-filters them. REA 6.7.0 recorded the selected UI components in
`ev_0a3a7fff457d5a8b5fad4c5a93cad2342380a6086f5fcee4b5f6cd990401efbf`.
[Pinned UI artifact](#recovered-path)

Two identical offline Chromium runs invoked the rendered control's click
callback for Top and each of the three sideplate views. Each clean case
switched to the stored second-layer rows and back to the stored standard
rows. The same layout-0 geometry module supplied the button definitions
in both views. The previous profile's cached layer stayed intact.
With a pending mapping change, each click instead opened the existing
save prompt and deferred the layer change. The replay stopped at the
prompt in those four cases.

Both replayed paths had zero middleware broadcasts before the prompt
or through the clean toggle. The browser adapters, current software
mappings, dispatch loop and final row rendering were supplied by the
harness. The six- and twelve-button cases reached the row-rendering
boundary with plate-specific mapping IDs `HPAD_NUM_6` and `SPAD_NUM_6`.
The geometry defines `KEY_6` for both. The replay does not establish
which assignments the installed Customize page ultimately renders for
those IDs.

Record the UI tab and the held physical trigger separately in the
reference capture. A clean tab change selects cached assignments in
this path. A separate firmware/input observation is needed to determine
the active layer or understand the two identical getter replies.

Private evidence `naga-hypershift-tab-route.DNPCZBvw` contains the projection
and deterministic replay. Receipt SHA-256
`a83c72bd141860b7b93f740fcebf2165be475b00e9182d6f5f4d66893d2765c2`.

### Software mapping by sideplate

The pinned product 143 UI build 2610141010 identifies the two-button editor's
first position as `Button5` and its second as `Button4`. Both are `MouseInput`
sources. The middleware's firmware table gives those identities selectors 5
and 4, respectively. Display order and firmware selector are separate fields.
The six- and twelve-button firmware identities use `HPAD_NUM_*` and
`SPAD_NUM_*` respectively. The
[artifact inventory](naga-pro-reference.md#frontend-and-middleware-are-separate-artifacts)
pins the UI main bundle. The middleware hashes are listed above.

REA 6.7.0 recorded the selected UI reducer, middleware task and formatter
bodies in
`ev_fccfa1545576b5a82beb46ff7c64c6de3ad49c8dff4af695a4c647b8c5504ee4`.
Ranges are UTF-16 offsets with an exclusive end.

| Artifact | Range and recovered boundary |
| --- | --- |
| UI main `main.060d6222.js` | [74274,75226) two-button editor rows, [4535445,4535581) editor view names, [4635984,4636387) reducer that sends the selected view and current hardware layout separately |
| Middleware main, build 2611161215 | [15602,25435) default mapping entries in both layers |
| Middleware chunk 7846 | [1029441,1029721) selectors 4 and 5, [593964,598385) mapping task and active-layout normalization |
| Middleware chunk 432 | [80394,80583) keyboard lookup, [82702,83585) mouse input encoding, [83980,84541) keyboard input encoding, [86819,87531) input/output pairing |

An offline Chromium renderer executed the pinned reducer and middleware task,
then passed the actual task output through the pinned App Engine formatter.
The harness supplied the edited assignments, active layout, profile storage
and task queue. The two-button replay set the first position to key 6 in
Normal and key 7 in Hypershift. Its native mapping payload had down/up entries
for both layers, distinguished by the input's Hypershift field and the
output scan codes 7 and 8. Enabling the onboard flag kept the same software
payload and added an onboard task to the fixture queue.

Editing the two-button view while the fixture reported raw plate 4 saved the
two-button mappings but generated no active entries. With the matching
views, the six- and twelve-button tests passed 12 and 24 default assignments
to the formatter respectively. Neither set produced software entries for
those stock side-button IDs. These results establish distinct replayed routes
for the tested payloads. Capturing a live edit still needs to show which
route changes the delivered input for each plate and layer.

REA 6.7.0 with Ghidra 12.1.4 followed the corresponding native parser in
`mapping_engine.dll` 1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The list reader at `0x1800e8b08` reads each `input` and `output` separately
(`ev_b4392d7786281f8b3c6a1bdf6d2c626d17d90b2c76a882f5d8e16e254f1fe11c`).
The input parser at `0x1800ee371` reads `hypershift` into the input record
before delegating input-type parsing
(`ev_fc83a3a1c4c1c0d72eaa70e6847f5f71151a951e6b39309afd3cedf1cabb2b02`).
The output dispatcher is separate at `0x1800ef6f0`
(`ev_9d283276c9eb2cd49276c5cb0071b75d8d1479bbb22aa748c60e48a7cd5fc8a4`).
These native observations corroborate where the replayed field is consumed.
Actual profile activation and input delivery through Windows remain open.

The alpha.30 CLI repeated the read-only measurement on the attached wired
firmware 2.1 Naga Pro. It again reported plate 4, slot 1 and mode 0/0. The
two-button plate was outside the Linux observation. Its selectors remain
unadmitted until the firmware reports the plate and returns correlated
assignment replies for them.

The private focused-input checker now records a matched Back or Forward
press and release as well as key 6 or 7. It records only the matched event
in an armed, focused trial and stops on a mismatched sequence, focus loss or
timeout. The replay verified the checker with synthetic Chromium input. A
physical acceptance trial should collect this receipt alongside the loaded
reference assets, independent assignment reads and restore readback.
Linux sysfs declared `BTN_SIDE` and `BTN_EXTRA` on wired interface 00,
and `KEY_6` and `KEY_7` on its interfaces 01 and 02. The receiver
declared both families on interface 01. These are endpoint capabilities
for planning the capture. No input event was collected.

| Private evidence in `naga-sideplate-assignment-boundary-current` | SHA-256 |
| --- | --- |
| Pinned UI and middleware replay | `7b865485704ed177eecdad5db2b2584f3c95bee29acd46f053e3a2233e8666bb` |
| Focused input checker verification | `bc480b7cd1347b5488bea7bc5c08769309d4b53ccf7a543db4a1ce213e7a6787` |
| Current wired Linux readback | `dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f` |
| Linux input endpoint declarations | `c96b5f4f2e1f747bb2c2a1c178ad6b3eb273e64322d5413deaa74a5b0292c64e` |

### Native lookup keeps the two software layers separate

**Recovered.** REA 6.7.0 and Ghidra 12.1.4 followed the input parser through
wrapper construction and table lookup in `mapping_engine.dll` 1.3.17.2,
SHA-256 `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The parser stores the `hypershift` byte at offset 8 of the input record. The
list reader uses the wrapper result as the table key. On the ordinary wrapper
branch, the virtual input identity supplies the leading bytes. The wrapper
appends the layer field using the `:hs:` marker. The table hashes the resulting
string and checks all of its bytes before selecting a matching row.

| Recovered boundary | Address | REA evidence |
| --- | --- | --- |
| Input parser | `0x1800ee371` | `ev_fc83a3a1c4c1c0d72eaa70e6847f5f71151a951e6b39309afd3cedf1cabb2b02` |
| Wrapper dispatch | `0x1800f90be` | `ev_b74f9cdc82aa36ed5e7e408c14b227d0b7035adaa4e58571db41fd0328de513f` |
| Ordinary wrapper | `0x1800f9884` | `ev_da5c24901d89835acf0cf725fca4f48e13eeeb3a309bcd09aae99b5affcfdcd9` |
| Mapping list | `0x1800e8b08` | `ev_b4392d7786281f8b3c6a1bdf6d2c626d17d90b2c76a882f5d8e16e254f1fe11c` |
| Table lookup and key comparison | `0x180060722`, `0x180060394` | `ev_0edcd3ae7ae106babdae5945af6f7f46b4846378ccbe350067e39a522815c2c5`, `ev_ea0acab5029dbd8af8f652357a30a6b85b86ad5caaf16dd6efc48fae2eea3100` |

**Measured.** Two runs loaded the pinned x64 DLL in an isolated Wine 11.23
prefix and called the recovered ordinary wrapper, hash and table lookup. A
fixture supplied the same input identity and the two layer flags. The DLL
reported version 1.3.17.2, produced `input-4:hs:0` and `input-4:hs:1`, and
resolved each key to its own fixture row. With the base row forced to have
the second-layer hash, the DLL still skipped the base row and selected the
second-layer row. Removing the latter returned an empty lookup. The private
replay transcript in `native-mapping-key-replay.IgiqOn` has SHA-256
`be801f1d0c3fc91f754bec6f7b2303f4f570844a86a0aabcaab5dab01dcdc11e`.

The pinned renderer replay above separately measured the two-button editor's
generated software payload. The DLL trial supplied a stub input identity and
a fixture table. It did not run the installed Synapse input hook or attach a
physical device. The result establishes layer isolation at this lookup. It
leaves the live layer trigger, any caller-level fallback after a lookup miss,
the actual HID event and the delivered key event open. Keep both requested
layers and the physical press/release in the paired acceptance capture.

### A miss in the native software assignment selector

**Recovered.** REA 6.7.0 and Ghidra 12.1.4 followed the other direct
caller of the input wrapper in the same pinned `mapping_engine.dll`
1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The selector at `0x1800e6876` builds the layer-qualified key before it
chooses a table. The byte at offset `0x18` of the outer request chooses
between two table pointers. The key's layer byte comes from the embedded
input record. Each branch searches its chosen table once and returns an
empty result on a miss. Its caller at `0x18008e988` passes that result and
the original input to another routine. The tables' relationship to live
device modes still needs a Windows capture.

| Recovered boundary | REA evidence |
| --- | --- |
| Input wrapper callers | `ev_ce8410b9967065b879316c5376fcb10c85ba23b54fd6a95a54cf416c1fb6c4d1` |
| Request table selector and miss return | `ev_ed85a1755dfc0d3ea1feba95587f3ab12c7c88fccd22e01b9e51fb46874d9593` |
| Exact-key table search at `0x180061422` | `ev_c0cd9cc66adc8420d177d1d43ffa6382b7e385db7045df09ceea174246bcb2ff` |
| Caller that consumes the result | `ev_071d77e0c2f1665d9fd40f4aa695aca5341101c054eacf103f0241f63394f250` |

**Measured.** Two isolated Wine 11.23 runs called the pinned selector with
independently varied table and layer fields. The fixture supplied an input
identity and one row in each table. Requests resolved the populated base
and second-layer keys. A request returned empty when the matching key
existed only in the other table. A second-layer request also returned empty
when its selected table held only the base key. A base-layer request to that
same table returned the row. Both runs produced the same private transcript
in `native-mapping-fallback.6JeoN2`, SHA-256
`9648a650c15e2859483e20f0870f4e8e2faf721b8b68914fb327ff702a32b8d3`.

The alpha.36 source build repeated a read-only Linux check on the wired
Naga Pro `1532:008f`, firmware 2.1, mode 0/0 and plate 4. In on-board slot
1, the five measured top buttons and all six side buttons returned mode 1
with identical assignments for both requested layers and for the final
repeat of the Normal request. The private readback matched the previous
capture byte for byte, SHA-256
`dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f`.
The separate on-board status read confirmed active profile ID 1.

The Wine replay covers the selector and its two fixture tables. The Windows
input hook, the caller's response to a miss in a physical input sequence
and the delivered key remain open. The live acceptance trial needs a
base-only assignment, a physical second-layer press and release for that
input, and the same observation after adding a second-layer assignment.

### Rechecking active requests when device data changes

**Recovered.** REA 6.7.0 and Ghidra 12.1.4 followed the device-data apply
path at `0x1800aa2c8` in the same pinned `mapping_engine.dll` 1.3.17.2,
SHA-256 `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
One branch rechecks its existing active requests against the current
assignment tables. A missing row yields a false comparison. The caller
then calls the device callback with the original retained request and
erases its active entry. A row found by the selector goes through an
additional input comparison and an output-side comparison. The alternate
apply branch posts work to the device thread. Which branch runs on the
installed Naga Pro still needs a capture.

| Recovered boundary | Address | REA evidence |
| --- | --- | --- |
| Device-data apply branch | `0x1800aa2c8` | `ev_2b0ddb5ddf7a336314100b1db183a97dfc3949d49091f971bc602a27e491b52f` |
| Active request recheck and callback | `0x18008e988` | `ev_071d77e0c2f1665d9fd40f4aa695aca5341101c054eacf103f0241f63394f250` |
| Missing-row and present-row decisions | `0x1800f9fee`, `0x1800fa056` | `ev_e6fbd87e39033513c8a0f97d96564ab3712da0548ed0ead6a4f6d60294a0bd84`, `ev_f6f5d271acb9769fd06dde4c630a410cc0c317c039d0bfd98da47dc9dc5e91dc` |
| Active-entry removal | `0x1800a3090`, `0x18006127c` | `ev_7ec5e4d4cb3df3eeec418c23d2906076273c7c061c6375bb9255f5e264115794`, `ev_295fbc2e410c1bd0c2cf41c304ebf80b8bf25b38b6772b3cc3d4c02d0281b2d3` |

**Measured.** Two isolated Wine 11.23 runs called the pinned recheck
routine with fixture requests, empty assignment tables and a recording
device callback. The empty active list returned without a callback. For
both the Normal and Hypershift misses, the callback received the original
request and its retained reference. The fixture stopped at the callback.
It measured neither entry deletion nor the output of the real callback.
The private transcript in `native-mapping-event-dispatch.khPAfyIS` has
SHA-256 `b54b207a03c2ea32ffd327b0aac5db6c6f0242c63774c751e0f3f210bb09a00a`.

For live profile-transition acceptance, capture what the focused
application receives when a mapped side button is held across an assignment
removal or profile switch, then when it is physically released. Record the
loaded build, active profile, layer and mapping publication alongside that
sequence. This covers an already active request. A fresh press after a
lookup miss remains a separate input observation.

### Publishing the profile to the native mapping engine

The same pinned middleware build 2611161215 prepares the storage document in
module 77846 [1345499,1346114) and conditionally sends it to the native bridge
in module 96183 [2263416,2265441). Ranges are UTF-16 offsets with an exclusive
end. The chunk SHA-256 is listed above. REA 6.7.0 recorded the selected bodies
in `ev_b84b1f763c6b2609bb7d02b79d0bdafe9ee045b0d62014c037570ff07d8639f2`.

A separate offline replay ran those two bodies with a fixture storage adapter,
device identity, mode flags and a recording native bridge. Its baseline and
edited side-button profiles came from the renderer replay above. Their side
assignments differed and both generated the same empty `appEngine.mappings`
list and hash. On the fixture's ordinary device branch, the first save
dispatched one call to the native bridge. Saving the side-button edit kept
the call count at one. Changing the active profile GUID or `appEngine.gamemode`
each dispatched again. A version-only change left the count unchanged. The
empty non-onboard linker fixture skipped the call. A rejected bridge call
followed by a retry with the same profile signature produced one attempt in
this replay. These are observations of the supplied JavaScript bodies and
fixture bridge. The native DLL and Windows driver did not run in this replay.

REA 6.7.0 with Ghidra 12.1.4 also inspected the pinned mapping DLL 1.3.17.2,
SHA-256 `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
The native profile formatter at `0x1800e7820` finds the profile whose GUID
matches `activeProfile` and reads its `appEngine` object. The matching-hash
branch reuses the parsed object and updates its game-mode field. The default
mapping formatter at `0x1800e757a` has its own hash comparison. The native
mapping-table formatter at `0x1800e899e` reads `mappings` and calls the list
parser at `0x1800e8b08`. The latter has a successful empty-list branch. These
are recovered code paths. The selected firmware path and resulting physical
input still require a live edit, readback and restoration.

| Recovered boundary | REA evidence |
| --- | --- |
| Profile selection and reuse | `ev_1f7cd85d5a409f721af37a6934192002ef9e79e8297afeb4150a141c0b0429cb` |
| Default mapping reuse | `ev_56a45120653baad7ad4f28c3b47b2ad1f1a0e2ab88b79bf8e568aeb994e51827` |
| Native field names and mapping list | `ev_7a0b27c715b15a5df82a9902120e67809f5f0214f425efc144e9b182817a06d9`, `ev_15de8318ce837c7b4038e31abf74380c5cf8bb0fbc0ebb5036878b9d76de6683`, `ev_b4392d7786281f8b3c6a1bdf6d2c626d17d90b2c76a882f5d8e16e254f1fe11c` |

For the live capture, record the generated mapping hash and whether the
storage hook called the native bridge, alongside the onboard report trace
and the emitted input. The private fixture replay receipt SHA-256 is
`eaeedd0539ec23a80e2b9f4f7a00a9048e0e5c6c01f22a3f889bd92ad283491d`.
The native records are in private sessions `1797033173934` and `1797033308599`.

### Device mode in the assignment capture

The published alpha.29 binary read the cabled Naga Pro `1532:008f` on
firmware 2.1, with plate status 4, active onboard slot 1 and device mode
0/0. All 33 assignment responses reported layer 1, including the two
normal requests and the second-layer request for side button 6. The three
responses for that button contained the same Key 6 assignment. This was
a read-only Linux observation. No button presses were collected. The
receipt SHA-256 is
`dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f`.

The pinned Synapse middleware has a different default for its own device
setup. In build 2611161215, main module 70035 [146689,146712) declares
driver mode 3/0, normal mode 0/0 and standby mode 6/0. In chunk 7846,
module 87190 calls the mode helper during setup [1825672,1826696) and
resume [1838964,1839538). It obtains the requested mode and getter policy
from the configured device feature, with defaults if those fields are
absent. The shared helper is in module 87887 [1899152,1900015). Its mode
getter and setter are in module 12844 [125195,125663), and their report
descriptors are in module 14397 [167542,167635). The chunk hashes are listed
above. REA 6.7.0 recorded the selected bodies in
`ev_f7ee2eb3e0f2d1758d0d0d2c9428b565a115c63dfb1b1cfa0ff71543af246970`.

An offline replay ran those bodies against a fixture command transport.
Default setup starting at 0/0 sent GET `00:84` followed by SET `00:04`
with 3/0. Resume already in 3/0 sent only the GET. A refused SET still
let the shared helper return true and there was no subsequent GET in that
call. The ignore-check fixture skipped the first GET. Standby setup under
the fixture's power flag requested 0/0 before requesting 3/0. The generic
cleanup path requested 0/0, while the Chroma-marked cleanup fixture skipped
that path. These results do not establish the loaded Naga feature override,
the mode reached on real firmware or an effect on layer readback.

The private parser now keeps a mode SET and its return status separate
from a successful mode GET. It records assignment replies between two
matching mode reads when the selected log records have no intervening
mode write or unresolved exchange. Replaying the pinned logger's output
for earlier measured Linux exchanges found 18 assignment replies bounded
by successful reads of 0/0. The same test preserves each requested and
reported assignment layer. The formatter metadata was synthetic. It
does not identify a live Windows connection or rule out an unlogged change.

Capture mode before and after the Windows assignment reads and identify
the active software profile and onboard slot. Use the independent mode
GETs, physical layer trigger and observed button output to interpret the
assignment replies. The shared helper's true return and a SET
acknowledgement are insufficient to establish the mode. Keep the edit
gated until the live baseline can distinguish the layers.

Private evidence in `naga-assignment-mode-route-current` includes the
offline replay receipt SHA-256
`abcd7fcfc0224fcba014f5e58e980518f2c5c7388eeddf4480b5a8f347c0fbed`
and the logger parser replay SHA-256
`c1d1902404b0195006b84e9e2ed8db78bef64e1b330559ca1cb18f6e59ed97d9`.

#### Stock wired Naga configuration

In the pinned product 143 build, main module 99897 [261474,261539)
registers `rzDevice25` with `isDualLinkDevice` and no mode override.
Modules 35924 [93527,94003), 47973 [101947,102321), 80759
[161461,164007) and 93305 [243867,245073) supply the initial runtime
cache, defaults, feature registration and accessors. The cache marks the
product as a Chroma device. In chunk 7846, module 87887 takes the regular
wired constructor branch [1895717,1896162) for product 143 and resolves
the constructor to module 87969 [1892379,1892422). REA 6.7.0 recorded
these selections in
`ev_80a8b767f3cf77569631112377cb7d690c1237cd8a5deccb298cb3afac16d88c`.
The build and bundle hashes are listed above.

An offline replay used that registration and the pinned setup, resume and
cleanup bodies with a fixture constructor and command transport. Starting
at 0/0 requested 3/0. Resuming at 3/0 used only the getter. A refused SET
in the resume fixture still returned true through the helper. The
independent getter added by the replay read 0/0. The Chroma cleanup branch
issued no mode request. A capture should therefore measure the baseline
again after closing the reference app and before handing the device back.
These observations describe the pinned configuration and fixture replies.
Live configuration, mode changes and distinct assignment readback still
need to be measured on each supported connection and firmware.

| Private evidence in `naga-product143-mode-config-current` | SHA-256 |
| --- | --- |
| Stock registration and wired constructor replay | `9f6706492808974c73e8dc98b346bc36dd5b6ea4d5a4b6ce7d9c02f258c5444e` |
| Mode replay and independent reads | `8face6b039f64f5a79de2c80edf0088fb5a1ece0a715c3cf791744eba70c2717` |

#### Alternate mapping getters

REA 6.7.0 recorded the adjacent button getters in middleware build
2611161215, chunk 7846, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Evidence `ev_bdad6094404ddb1c4b40c5f73639fb4dc55d8028f828483d6dd4fc17731c4896`
covers these methods and descriptors.

| Getter | Method and descriptor ranges | Recovered request and reply |
| --- | --- | --- |
| `getButtonAssignmentList` | [2043147,2043770), [1941248,1941307) | `02:8e`, 80-byte payload starting with three selector bytes. On success it exposes the returned class, mode, offset and remaining bytes. |
| `getButtonMappingMode` | [2064844,2065143), [1944674,1944702) | `02:a5`, a button selector followed by zero. The decoder at [1951159,1951268) exposes the echoed selector and mode on success. |

Two identical offline executions confirmed that the list decoder
preserves the returned mode when it differs from the request. The
mapping-mode decoder exposed the fixture's echoed selector and raw mode.
Both returned refusals without decoded assignment or mode data. The
retained Naga Pro onboard assignment reader invokes the single-button
getter. Later firmware analysis recovered the bulk request selectors,
and a separate Linux capture measured both banks on wired firmware
`2.1.0.0`.
[Bulk getter and physical replies](naga-button-banks.md)

A separate ordinary-user measurement on wired `1532:008f`, firmware 2.1,
slot 1, mode 0/0 and plate status 4 issued 15 read-only exchanges on
the same Linux connection. The mapping-mode getter returned status 5
for wheel selector 3 and side selector 85. The replies echoed their
selectors with a zero byte, and the refusal supplies no mapping mode.
The three single-button requests for selector 85 before the probe and
the three after it all returned mode 1 and the same assignment. Device
mode, slot and plate readbacks agreed before and after. No settings
changed and no input events were collected.

Two isolated Chromium runs fed the captured replies through the pinned
report builder and command receiver. All six single-button requests and
both mapping-mode requests matched the physical outgoing bytes. The
reference transport reported both refusals as command unsupported, with
no decoded mapping mode. It left the six successful assignment reports
on their reported layer 1.

| Private evidence in `naga-alternate-button-getters.ZOXDLqpC` | SHA-256 |
| --- | --- |
| Pinned getter replay | `0796675ef136736a166860d95beb7b1e127d253ab8dcf2f15aced34f5353f3a8` |
| Manual wired trace | `f0894c58cb7100124277a80f7978505acb5b27234a630fd084f556635e309eca` |
| Independent request and reply verification | `f9ee2bf338acea1566538e2807833c7bea5f0133649fa621762acf452efd3bd1` |
| Reference transport replay of the captured replies | `0c439b3738aeba4ba4388874976637a5be173b774043e2ed71932878b2faa8f4` |

The mapping-mode refusal applies to this wired firmware and mode.
Independent layer readback and input delivery in the live reference
session still need verification.

### Resident service replay

The optional lab feature exposes the same side-button 6 edit and restore to an
ordinary-user client through the resident and its isolated device worker. The
staged operations are key 6 to key 7 and key 7 to key 6. Each operation requires
a currently admitted simulated wired connection. The client that starts an
operation owns its result.

Eight disposable guest cases verified 95 request and reply pairs through the
resident, native HID worker and Linux `dummy_hcd.0`. Editing and restoring used
one assignment SET each and verified both layers. The physical alias fixture
and stale baseline stopped before SET. Changed alternate readback, stale normal
readback, a changed slot and a refused SET returned an unconfirmed outcome.
The receiver was rejected without issuing any HID reports. An independent
client could not collect the owner's result. The public build keeps the
assignment editor disabled.

- Resident Linux replay SHA-256 `5a01829e5eb7f782267807369e3db583503dd42c0d81aa95bb11f4527ccbbb49`
- Evidence directory `naga-side-button-resident-current`

### Buttons page in the lab

The optional editor appears for the measured normal-layer side button after
the resident admits the simulated wired connection and the current readout
matches one of the two staged operations. The dropdown changes a draft.
**Discard** clears that draft. **Apply to device** starts the guarded operation.
A confirmed result triggers a fresh assignment read before the next edit.
An uncertain result clears the displayed assignments and leaves readback to
the user. The desktop does not offer a dropdown when both requests return the
same layer for that button.

The 1280 × 800 headless desktop test used a private service with software
providers and a replayed dummy USB parent. It verified that staging and
discarding do not reach the Apply provider. A separate click sent each of
the edit and restore, and a fresh read showed the restored value. Replaying
the physical layer alias suppressed the editor. The USB replay above records
the native worker and transport separately from this UI test.

## Wired twelve-button sideplate

The pinned middleware build 2611161215 maps raw sideplate status 3 to the
twelve-button layout in main module 3298 [14134,14293). Chunk 7846 module
58701 [1030963,1033160) maps its numbered controls to selectors 64–75.
The artifact digests are in the table above. REA 6.7.0 recorded these
selections in
`ev_8a1665422ae56c51a1e23bca0f65534503d8947a33517b33d621a98a0915e52c`.
These are static findings from pinned assets.

An ordinary-user Linux experiment read the cabled Naga Pro `1532:008f`
on firmware 2.1, mode 0/0 and on-board slot 1. The USB generation and
sideplate status 3 stayed the same throughout. All 17 buttons were read in
the order normal, Hypershift, normal, for 51 correlated replies. Both layer
requests returned the same reports. Side buttons 1–6 reported mode 0.
Side buttons 7–12 and the five top buttons reported mode 1. The side
assignments were key usages for 1–0, hyphen and equals. No settings were
changed and no physical button presses were measured.

The pinned Synapse getter and decoder ran in an offline Chromium renderer.
They reproduced every request and every decoded assignment after the
collector used the recovered 0–30 transaction ID cycle. The Rust CLI
matched all 51 replies. The 1280 × 800 X11 desktop showed all 17 rows,
including Side button 12, and cleared the displayed readout when leaving
and reopening Buttons. Linux tests replay the captured frames without
opening HID.

Razinux selects the side buttons from the observed plate and checks it
again before showing the result. Swapping the plate during the read
invalidates that observation. The results describe stored assignments and the
reported mode. Assignment editing, emitted keystrokes and the two-button
plate remain open.

- Physical capture SHA-256 `083537741d414244bfe97c1b9360c49e11189769e2d2182e0561eb5317bb8f5a`
- Pinned getter replay SHA-256 `4c6120e60604fa7d4e3e91e9b5b8e1e2b1ae2b86c34f44f6d41ace9538be8b72`
- Rust CLI and desktop receipt SHA-256 `52ec6f5fe6affbfa1fa8310a69844e45dad35e5a1a6cdbfeff337ff957d3af07`

The Buttons observation now carries the reported plate in session protocol
12. A package upgrade can retire an idle protocol 11 resident that owns
the expected workspace before bringing up the new one. The published
alpha.22 portable binary verified this path in an isolated X11 session.
Separate runs preserved the old resident when another client was connected
or the workspace differed. The stored workspace matched before and after
all three runs. Upgrade receipt SHA-256
`702acdf575711d2c9ed06ecd3ec8bb9b0f0e5b23c0a9603221b30326e97a8140`.

## Twelve-button sideplate through the USB receiver

The same build 2611161215 sideplate and selector ranges described above also
produced the twelve-button requests in a pinned offline renderer configured
for receiver product 144. REA 6.7.0 recorded the capability scope in
`ev_1c165f5d8c5e1fb8a2beed52c03ea69edaca262e0c164ed4b860d4b1309b2e32`.

An ordinary-user Linux capture queried receiver `1532:0090`, interface 0,
linked to a Naga Pro reporting firmware 2.1, mode 0/0, slot 1 and raw
sideplate status 3. Both link checks returned active and the USB generation
stayed the same. All 17 buttons returned assignments in normal, Hypershift
and normal order. Both layer requests returned the same reports. The
collector used monotonic transaction IDs. Offline comparison with the
pinned renderer and the Rust frame test normalised request and matching
reply transaction IDs to the recovered modulo-31 cycle. The assignment
data and checksums stayed the same. A later source-built Rust diagnostic
completed the read over the physical receiver with the recovered cycle.
An independent 1280 × 800 X11 desktop using that receiver showed
Side button 12 after an explicit read and scroll.

The native Buttons readout now accepts this receiver context and discards
its result if the link or plate changes during the read. The six-button
receiver readout still covers the five top buttons. Side buttons on the
six-button receiver, the two-button plate, assignment editing and emitted
keystrokes remain open.

The receiver update uses session protocol 13 so the desktop can detect a
resident that still enforces the previous receiver scope. The existing
idle-resident recovery also accepts protocol 12 and checks ownership of the
expected workspace before requesting shutdown.

- Physical capture SHA-256 `ecdfbf62d1676474e836550915bd6866aa34bc9d55280bd91ecf11f968eb6c36`
- Pinned Synapse replay SHA-256 `6e09e511669a0114dde3fd65e1fc2e42f746fcbd12d5c670d14fa2678038e2b6`
- Physical Rust diagnostic SHA-256 `4ee62d8954c0dd12393c27ec4d054931b9cd315a9ea2f72b7458feb93b8ec8ad`
- Physical desktop receipt SHA-256 `38e1cf117edaa8652bd6a3138e7dbadec4ae55362a9502724d92a59ff2f05d0b`

## Numbered sideplate diagram

REA 6.7.0 analysed two bounded side-view definitions from the pinned
product 143 frontend build 2610141010. The main bundle SHA-256 is
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
The six-button definition is at UTF-16 range [75236,79046) and the
twelve-button definition is at [79056,85441). The REA evidence is
`ev_13faf629409e0ab5b654945835eb55c57bec6aabef4171ca8e5b9b3d546d4a1f`.

Measuring the centres of those definitions established the reference order.
The six-button view places keys 6 and 1, 5 and 2, then 4 and 3 from left to
right in successive rows. The twelve-button view puts consecutive keys in
four three-button rows. These are recovered layout facts from the retained
frontend. The [Linux getter measurements](#wired-six-button-sideplate)
independently establish which selectors are available on the supported
transport and firmware combinations.

Buttons uses Razinux's original mouse art and numbered markers. The selected
layer's validated readback is the source of each marker and table row. The
number in the diagram matches the row, and hovering over the row number
shows the raw device selector. A changed or unavailable plate clears the
old marks with the old assignments.

The attached wired Naga Pro again reported firmware 2.1, mode 0/0, slot 1,
plate 4 and all six side assignments. The real USB getter did not measure
emitted input or make assignment changes. The desktop regression replays
the measured twelve- and six-button observation shapes through the
resident, checks their marker positions, and verifies that the twelve-button
markers disappear after the plate changes.

| Private evidence in `naga-button-diagram-current` | SHA-256 |
| --- | --- |
| Artifact extraction ranges and counters | `aaa6ffb8df7bab42028f6d25ade4f641b935eb8bf94d349434d857aab44f221b` |
| Reference grid order | `c0e25399315a2dcb83746ce31bdd471d8e67d47f2d5784d625bad86eb3b00fb7` |
| Current wired CLI readback | `dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f` |
| Wired six-button desktop at 1280 × 800 | `07e06e2f99afc6f3f7449c2444a8eaf88dcca3c2116f15b1c61af829bdecfa8b` |

## Automatic refresh reference

Synapse's pinned middleware build 2611161215 routes a keypad module change
through a fresh hardware-module status read. The handler then publishes the
layout and may refresh mappings from the active profile. REA 6.7.0 recorded
the handler and getter path in
`ev_8aedc3319ff79f25c7f632f2e7b6f44168d20141652447d25d91feea1c5b2fe5`.
In middleware chunk 7846, see the event table at [938690, 938725) and the
handler at [1461817, 1462917).

The same build lazily loads
`rzHardwareEventsProtocol25Parser.11cde63e824e4c16d359.js`
(SHA-256 `a487d0e0d6eca3b179c45fe1c6a6693e727507b49d95d44f249a81e3ef5813e0`).
Parser module 87262 [622, 1415) takes the record ID from byte 0.
The notification branch [1415, 1844) reads the event ID from byte 1 and
the module value from byte 2 for event 14. The middleware maps ordinary
notifications to record 5 and secondary receiver notifications to record 9
in module 49065 [936755, 937305). REA evidence
`ev_9bfef7df9fe1f158e4c5a28f12a5adfd7bf29c76c1534dc9398ff4b49e8c17ce`
covers the pinned parser. An offline Chromium replay of that module
decoded sixteen constructed notifications spanning both record IDs, four
values and the profile-change control case.

Linux exposed a 16-byte numbered report 5 on interface 01 of both
`1532:008f` and `1532:0090`. The receiver also exposed a 16-byte report 9
on that interface. The descriptor observations establish report IDs and
lengths. A physical swap with before-and-after getters is still required
to identify the actual report and confirm that it tracks the plate change.
The prepared capture retains only time and the first three bytes of events
matching the candidate record and event IDs. No physical input reports were
recorded in this check.

After an explicit **Read assignments**, the alpha.27 desktop checks the
current plate every five seconds while Buttons has focus. The interval is
a Razinux choice. A changed status clears the old table and starts a full
read. A lost receiver link or failed context check also clears the table.
Leaving the page stops observation. The resident uses firmware 2.1, mode
0/0 and slot 1 bookends, and checks the active link on both sides of a
receiver read. It uses the measured status getter rather than listening
for the candidate notification packet.

The installed-desktop protocol advances to 15. The existing upgrade
guard recognises an idle protocol 14 resident that owns the matching
workspace. The regression with a software provider confirmed one full read
for the initial twelve-button context, one lightweight check with no
assignment transfer on the unchanged context, and one full refresh after
switching to the six-button context. Reopening Buttons cleared the result.

An independent check of the installed Arch alpha.26 build also read all
twelve side assignments from the cabled firmware 2.1 mouse with plate
status 3. It reopened Buttons in a private 1280 × 800 X11 desktop, confirmed
Side button 12, switched the displayed layer and confirmed that leaving and
returning cleared the observation. The dongle reported an inactive link.

- Linux descriptor receipt SHA-256 `a2d985dffe6701949320b4d6e071a5643b41a6b489ba45e52bc118cb2bb55979`
- Offline parser replay SHA-256 `44e36a0c191c749a982c81d34e85ffa0e29da509a1a31b126b2312a3d4d26416`
- Installed desktop receipt SHA-256 `c52473f5b9657001b2494031a63c3be10787aa6e59a04ee764b68993aa204f06`

## Keyboard assignments for both wired sideplates in the lab

**Recovered.** REA 6.7.0 examined the pinned Synapse 4 middleware build
2611161215 and the retained Naga Pro frontend projections. Evidence
`ev_0b2f6b9859cdd35162590c3be15ddb6c48a33b5a25beee7a34d374f6e2f612ba`
covers the default keyboard rows from frontend main
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`
at UTF-16 ranges [4539762,4540745) and [4540746,4542716). Middleware
chunk 7846
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`
contains the selector table [1030958,1034257), slot task [1541376,1542334),
and separate setter and getter [2041939,2042717) and [2042717,2043147).
Those ranges connect the six-button positions to selectors 80–85 and the
twelve-button positions to selectors 64–75. The keyboard payload uses the
standard key usages for 1–0, hyphen and equals.

**Reference replay.** An offline renderer ran the pinned slot task and
device functions with a simulated HID bridge. It emitted and matched 396
setter/getter pairs covering each of the 18 positions, every different key
in the supported set from that position's default, and the reverse
operation. The getter and setter replies were simulated. This establishes
the recovered call and frame format under replay. Physical acceptance,
per-layer behaviour and the installed Synapse UI remain unverified.

**Linux validation.** On the physical wired mouse, previously recorded
reads for the twelve-button plate returned aliases in both directions. The
first six positions reported Normal for either request. The last six
reported Hypershift for either request. The fresh six-button read also
returned aliases. The feature-gated Linux implementation requires the
isolated `dummy_hcd.0` USB parent, firmware 2.1, mode 0/0, slot 1 and the
plate corresponding to the selector. It requires independently reported
layers, the expected base assignment and an unchanged alternate
assignment after SET. One guest fixture edited the twelfth button from
equals to hyphen and restored equals. A fresh HID session confirmed both
reports. Replaying the two physical alias cases or a simulated plate
change produced zero SET frames. The guest used physical context reads
and simulated independent layer replies for the positive case.

At 1280 × 800, the feature-gated desktop exposes each eligible base-layer
assignment. The desktop test edits and restores the twelfth button through
the displayed key menu. Staging and discarding send no Apply, and aliased
reports leave the rows read-only. Editing controls remain off in release
builds. Physical writes, emitted key events and persistence remain
unverified.

| Private evidence in `naga-slot-key-remap-current` | SHA-256 |
| --- | --- |
| Offline renderer receipt | `4ef1834e87f621cf40fc84dc0f7a3464fdcde697e7516b2c083212e0dbdefb5e` |
| Fresh wired six-button read | `dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f` |
| Linux dummy USB acceptance | `9beb5bc661a8ee4278a5c9dcdc7577415410fc5cca4f571f41f75725861b69d3` |

### Second-layer assignments in the wired lab

REA 6.7.0 recorded the layer-aware converter and device methods in
`ev_f9f3b97adb12e1e12440a2b3a5742348ea92f5d81acaf4be1f9da32c7030ba81`.
The pinned middleware is build 2611161215. Chunk 7303 [14690,16933) selects
the assignment layer from the stored mapping. Chunk 7846
[2041939,2043147) encodes the setter and getter. The chunk hashes are
listed above.

Two byte-identical isolated Chromium runs exercised one Second-layer key
edit and its restore for each of the 18 wired six- and twelve-button
selectors. The reference sent layer 1 in the SET and queried each layer
separately. The transport fixture applied the write only to layer 1. The
private replay SHA-256 is
`96566009f8f96140f1a61f9dfcdc3bfa5da28c1268eb58f4d01ec2f7315084cd`.
[Second-layer request fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-second-layer-set-replay.hex)

The feature-gated Rust draft keeps the selected layer through the desktop,
resident and worker. The request starts only after independent layer
replies and a matching baseline. After SET it confirms the selected key
and checks that the other layer is unchanged. The desktop keeps the
selected layer visible while there is a pending draft. The lab tests
cover the edit, restore, aliased readback and a provider reply with the
wrong layer.

Nine cases also passed in a disposable Linux guest using the measured
USB descriptors through `dummy_hcd.0`. The successful case sent two
assignment writes for the Second-layer edit and restore, then reopened
the HID session to read both layers. The alias, stale baseline, receiver
and wrong USB generation cases sent no assignment write. The
cross-layer, stale readback, changed slot and refused cases each sent one
write and retired the unconfirmed session. Linux guest receipt SHA-256
`ab95e90114a254d0d15137cd11e8c474f24e118f2cdc7fd3d54c1c3f11ef8adc`.
Physical key output and persistence remain open.

### Letter assignments in the wired lab

REA 6.7.0 recorded the generic keyboard catalogue and assignment encoding in
`ev_71fde0892bfd8689515c2e3d09790dca6a178775cee7b766e0fb9088097f03c1`.
In middleware build 2611161215, chunk 7846
(SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`),
the catalogue at UTF-16 offsets [1041424,1045909) identifies A–Z as
unmodified keyboard page 7 usages 4–29. The converter [33056,33700)
encodes them as `KeyCode`. The setter and getter are at [2041939,2043147).

Two identical isolated Chromium runs exercised 1,872 assignment writes
and subsequent reads. Each covered edit and restore for all 26 letters,
both layers and the 18 wired six- and twelve-button selectors. The fixture
applied each write only to the selected layer and returned its state and
the other layer separately. The replay SHA-256 is
`7f7fb7bdc0d4cf5717a9c0911221f7983f0ec1750eb68c904ce7b4b245539938`.
The Rust lab compares whole requests, allowing its own transaction
counter, against the [reference frames](../../crates/razinux-protocol/tests/fixtures/naga-wired-letter-set-replay.hex).
Physical keyboard output, mode transitions and persistence remain unverified.

In a disposable Linux guest, the wired USB fixture on `dummy_hcd.0`
changed Second-layer side button 6 to Z and restored the original key.
Reopening the HID session confirmed both layers. The guest matched all
32 request and response pairs in this scenario, including the two
assignment writes. Eight admission and readback cases produced the
expected zero or one assignment write. The guest receipt SHA-256 is
`7f90d77d9a259dddb1074a03803a96a73814614d988b8ac8e9a95d5aca9ec99e`.

A separate read-only Linux check on the cabled Naga Pro
(`1532:008f`, firmware 2.1, onboard slot 1, mode 0/0, sideplate status 4)
returned identical assignment data and reported mode 1 in all three
passes (Normal, Hypershift, Normal). It did not exercise the setter.
Receipt SHA-256 `f82dfe64e46dc0e460d42d6b8865eeaffa2c93f9cc7fb86451c278f8923f0f92`.

### Base-layer plain keys on the wired six-button plate

The 0.1.1 build enables Base-layer plain-key changes for all six positions
of the cabled Naga Pro six-button plate in the default desktop and service. The row
has to match its slot-one bank, and the worker confirms both full banks
before and after one write. It keeps existing Second-layer assignments in
place, even when they differ from Base. The same readback gate applies to
an explicit restoration. Other assignment kinds and plates remain scoped
to the isolated USB lab.

The scope uses the selector and encoder ranges above. Independently
projecting the pinned renderer receipts found 312 Normal edit and restore
frames for A–Z and 132 for the digits, hyphen and equals across the six
positions. The Rust replay matched all 444 complete report bodies with the
transaction byte aligned. The private evidence receipt has SHA-256
`ecc5250afffda2047c50f877c928713eab9ed5f3959e189c057f56cd9afaf69a`.
The [digit and punctuation frame projection](../../crates/razinux-protocol/tests/fixtures/naga-wired-base-key-set-replay.hex)
is from the stock-slot replay described above. The frame and bank checks
are Razinux confirmation policy. The replay simulates the setting application.

A fresh Linux sweep on the same wired device generation as the earlier
[physical button 6 trial](naga-side-button-linux-input.md#apply-and-restore-from-buttons-in-the-wired-validation-build)
confirmed both original 30-row banks and the six Normal key selectors
80–85. The physical Base layer emitted **6 → 7 → 6** on side button 6 and
**5 → A → 5** on side button 5 during the
[supervised Linux trials](naga-side-button-linux-input.md#verify-a-letter-assignment-on-wired-side-button-5).
Both trials verified all 60 original rows after restoration. Other selectors
and keys, persistence after device restart and the installed Synapse hardware
route need separate physical observations. A default build leaves the
synthetic USB lab setters disabled.

For supervised input checks, the read-only example offers
`--verify-base-key-tap 5 5`, `--verify-base-key-tap 5 A` and
`--verify-base-key-tap 6 6`. It checks the selected Normal key and original
Second-layer key with both banks immediately before and after the tap.
Once armed, the listening window lasts 25 seconds. The command keeps one
device lock and rejects any extra or mismatched key event.

### Holding a button for the second layer in the wired lab

The lab Buttons editor offers **Hold for second layer** on the Base layer
of the mapped wired six- and twelve-button plates. It checks both layers
and the original assignment before writing. After the write it checks that
the selected assignment changed and the other layer matches its baseline.
The same editor can replace the hold assignment with a key.

REA 6.7.0 recorded the onboard converter and mode-button encoder from
middleware build 2611161215 in
`ev_a4aa9270f7c78b67ca70587131c655f07917cf1b7412761291f8ac8d7b642`.
The converter is in chunk 7303 [14690,16933) and the encoder in chunk 7846
[31040,31170). The setter and getter are in chunk 7846 [2041939,2043147).
The pinned chunk hashes are listed above.

Two identical isolated Chromium runs covered all 18 mapped selectors.
Each assigned the hold function on the Base layer and restored the
original key. Each operation independently queried its target and the
Second layer through the simulated transport. The hold request used
function 12, size 1 and data byte 1. Replay SHA-256
`7e5e6474342e740161ec1c459ec94742ea6831aa8ecb22ba0304fe63e8645822`.
[Hold and restore request fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-trigger-set-replay.hex)

A disposable Linux guest using `dummy_hcd.0` matched all 32 request and
response pairs for a Base-layer hold edit and restore on side button 6.
The guest confirmed the restored assignments for both layers after
reopening the HID session. Eight additional cases verified write refusal
or an unconfirmed result when admission or independent readback failed.
Guest receipt SHA-256
`354ad4b5c3bca8c6fb8cad8c52f2b6fd4eccfe8041f759f8cfefb8a901f366cd`.
Physical hold, release, input delivery and persistence remain open.

### Click and Disabled assignments in the wired lab

The lab Buttons editor can assign Left click, Right click, Middle click
and Disabled to the mapped side buttons on either layer of the wired
six- and twelve-button plates. The edit still requires distinct layer
replies, a matching baseline and readback of both layers. The supported
write selectors exclude the main mouse buttons. Razinux requires another
left-click assignment on the same layer before replacing a left click.
The transaction reads that assignment again after the write. This is
Razinux's validation policy for preserving a usable mouse.

REA 6.7.0 recorded the Synapse 4 middleware build 2611161215 mouse
assignment encoder in chunk 7846 [28040,30025) and the slot converter in
chunk 7303 [14690,16933) as
`ev_700ab6e0812b0b00b9950e9a0bfedb279886867b7ef8319d02eb8d2c2cf4889e`.
The pinned chunk hashes are listed above. The three click choices use
function 1 with a one-byte selector from 1 to 3. Disabled uses function 0
with a zero-length payload.

Two identical isolated Chromium runs covered 288 edits and restores
across the 18 mapped selectors and both layers. Each edit and restore
independently queried the selected and other layer through the simulated
transport. Replay SHA-256
`1e51d5b77dab4a7e2a6aa86f4de85493892dd174c46359eeda183e79e9515117`.
[Click and Disabled request fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-click-set-replay.hex)

A disposable Linux USB guest verified disabling the Second-layer
side-button 6 and assigning Middle click on its Base layer in separate
runs. Each run matched all 32 request and response pairs and verified
remaining and restored assignments through independent layer reads.
The guest restored a Left click to its original key after checking the
primary button before and after the restore. A separate case with the
side button as the last left click refused the edit before sending SET.
Eight additional cases checked write refusal or unconfirmed results
when admission or readback failed. Guest receipt SHA-256
`febcdbb924deb25ae9fb61ebd2d10d40311a392a72aa25020000e4c208b177ba`.
Physical click delivery, disabling and persistence remain open.

### Turbo clicks in the wired reference replay

The same pinned mouse encoder and slot converter sent function 14 with
three data bytes for enabled turbo clicks. In middleware build 2611161215,
chunk 7846 [28960,29510) computes the delay in milliseconds as the integer
part of 1000 divided by the requested rate. An absent rate uses 7. The
function enum at [769658,769715) assigns ID 14 to this group. The encoder,
chunk hash and REA evidence are listed in the preceding click section.

Two identical isolated renderer runs exercised left, right and middle
click on both layers at the first side-button position of each wired six-
and twelve-button plate. Rates 1 and 9 produced delays of 1000 and 111
milliseconds. An omitted rate produced 142 milliseconds. The three
data bytes carried the click selector followed by the high and low delay
bytes. The experiment matched 72 edit and restore operations, with
separate queries for the selected and other layer. The transport and
responses were simulated. Rate limits, emitted click timing and the
physical setting still require validation. Private replay
`naga-turbo-click.DCXypnHL/wire-replay.json` has SHA-256
`313f938622a657df32586525a7b34cf49dac1b1e5cdb5aa09802a6389f15a10c`.

### Repeat-while-held clicks in the wired lab

On a simulated wired Naga Pro, **Buttons → Read assignments** exposes
**Turbo…** on the editable side-button rows. Choose the click to repeat and
a rate from 1 to 20 clicks per second. **Done** creates a draft and **Apply
to device** writes it. After verification, **Discard** restores the original
assignment and independently checks the selected and other layer. Gear
shows the stored interval on read-only replies even when editing is unavailable.

The Rust writer uses the pinned function 14 encoder described above. Two
identical offline renderer runs expanded the earlier replay to all 18
selectors, both layers, the omitted rate and each of the 20 explicit
rates. For each of the three clicks, the replay compared the SET and both
individual reads and restored the original key. The 4,536 SETs and restores
are available as the [captured request fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-repeat-click-set-replay.hex).
The projected metadata, simulated replies and exact requests are retained
in `naga-connected-turbo.DpP8kwRQ/replay.json` with SHA-256 `06ff741fadad67f7b5920f8e3ffb5f3b01c063f15611c2114801a1031a7c4368`.
The request fixture SHA-256 is `30fa566638f12979c2c891b5fe6dad684abeaa9fbd87d08facc7ff091dfb8265`.

On the measured shared-mode six-button layout, the isolated worker admits
the repeat edit for side button 6 only after matching the two complete
banks. Replacing a repeating Left click requires a separate plain Left
click in the same layer, checked against the selected sideplate's inputs.
The worker validates both complete banks after writing. The shared-mode
tests exercise exact restore, a change to the wrong bank, and refusal
when the repeat is the last Left click. The wired desktop with distinct
layer replies uses its existing scoped assignment transaction. Physical
click timing, application and restoration remain open.

The 1280 × 800 desktop test staged a nine-clicks-per-second Right
click on the shared-mode Second layer, discarded it without Apply,
then applied and restored it through the Buttons dock. It verified that
the Base layer kept its original key. A separate disposable Linux guest
ran the production resident and worker as UID 1000 on the measured
descriptor through `dummy_hcd.0`. It changed Base side button 6 to the same
repeating Right click and restored key 6. The alternate bank stayed at
key 6. Both runs matched the same 249 USB exchanges, including exactly two
assignment SETs. Resident receipt SHA-256 `cfec74d52df2439e731d1b03762dd7bd5065c04e6658a4cbdb6973f806407291`.

### Keyboard chords in the wired lab

The lab Buttons editor offers **Keyboard key…** on the mapped side
buttons. The picker can combine one supported primary key with any of
the eight sided modifiers. **Choose key** updates the draft, and
**Apply to device** runs the existing transaction. Reading assignments
shows the modifier names with the key. Synapse 4 profile imports continue
to preserve their original modifier sequences.

REA 6.7.0 recorded the Synapse 4 middleware build 2611161215 keyboard
encoder, modifier mask encoder and modifier tables in chunk 7846
[33056,33700), [33861,33971), [69649,69830) and [860324,860428) as
`ev_aff857a6a1b198528322b7b6c78616dbe81d1f617e7f5d67132aa2b803ca26fd`.
The pinned chunk hash is listed above. A keyboard assignment uses
function 2, size 2, with a modifier mask followed by the primary HID
usage. The eight bits represent Left Control, Left Shift, Left Alt,
Left Meta, Right Control, Right Shift, Right Alt and Right Meta.

Two identical isolated Chromium runs covered 1,656 edit and restore
requests with simulated replies. The onboard task accepted its own
sided modifier names. It ignored the export-style `KEY_LEFT_CTRL` names
when passed directly and encoded Left Control plus Right Shift as 33
in either order. The pinned decoder expanded all 256 masks on both
layers in a fixed order. These replays measured configuration data.
Physical modifier press and release order remains unverified.

| Private evidence | SHA-256 |
| --- | --- |
| Pinned assignment replay | `3801af1a17f2d85ccfcddc0b2527ea6240553376b371ed4c075eb21ab79f80bc` |
| Pinned modifier decoder replay | `2215d9bf573a6867edc528a42abdd4fcc3f339c3f1aba6b3ca62dc64a7fd6312` |

The Rust lab matches 648 requests from the replay for the eight single
modifiers and one combined mask, including restores. [Chord request
fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-modifier-set-replay.hex)

A disposable Linux USB guest assigned Left Control + Right Shift + A
to Second-layer side button 6 and restored the original key. It matched
all 32 request and response pairs and reopened the HID interface to
confirm both restored layer values. Eight further cases checked refused
or unconfirmed edits. Guest receipt SHA-256
`cd183910a1551527f5cb89b05e14b9c43cb5fe065ee2b18aa945b8dcf9625df7`.

### Using a saved key in the wired lab

The keyboard picker offers **Use saved key** when the active profile has
a plain key for the selected side button and layer. Razinux resolves the
saved mouse through its independently verified wired identity and
matches the reported plate before offering the key. It uses the same
supported HID usages and setter covered by the pinned keyboard replay
above. Selecting the saved key fills the picker. **Choose key** stages
the assignment and **Apply to device** runs the existing transaction.
The profile keeps its stored bindings throughout.

The lab desktop exercises a twelve-button plate with separate Base and
Second-layer bindings, a six-button binding at the same position, and
a profile entry for a second mouse. It stages the matching key from
the saved workspace, discards it, stages it again, applies it, checks
the other layer, and restores the original assignment. Ordered chords
remain in the imported profile. Mapping them to the onboard mask would
need separate evidence for physical modifier ordering.
[Wired identity evidence](naga-connection-identity.md)

### Saving a key to the active profile in the wired lab

The Buttons dock offers **Save to profile** for a plain-key draft when
the active saved profile is assigned to the verified wired Naga Pro.
The commit replaces the binding for that sideplate, position and layer.
The other layer, other sideplates and other mice keep their bindings.
The normal **Apply to device** action continues to apply a draft without
changing the profile.

Razinux commits the workspace revision before requesting the existing
assignment write. A concurrent workspace change aborts the save before
device Apply. A refused write leaves the saved key in the profile and
the desktop reports the failure separately. This is Razinux's
persistence policy. The reference middleware also has distinct
profile-save and onboard paths, as shown in the pinned renderer
observations above.

The desktop lab test exercises save, device readback and restoration,
a stale workspace revision, and a device baseline refusal after a
successful save. The feature remains scoped to the isolated wired lab.
Automatic profile application and physical remapping still need acceptance.

### Keeping or undoing an applied key

After **Apply to device** verifies a plain-key draft for the active
bound profile, the Buttons dock offers **Save to profile** and
**Discard** during that Buttons session. Saving commits the verified
key without sending another assignment write. Discard uses the existing
transaction in reverse, requiring that the trial key still matches the
selected layer before restoring the original assignment. Both layers
are read separately. A conflicting fresh read clears the trial controls
and preserves the later device assignment.

The desktop lab test verified that applying leaves the saved revision
intact, saving uses one device Apply in total, and discarding restores
the original assignment without changing the saved revision. A
synthetic external edit invalidates the trial without another Apply.

### Editing a saved profile without a device

**Edit saved settings** opens Buttons from the Profiles card menu. The
page lists saved keyboard assignments by layer and retains each
assignment's input and sideplate. It shows the modifiers in their
stored order. The primary key choices are the usages already admitted
by the saved profile format. They use the existing labels from the
pinned [keyboard assignment replay](#keyboard-chords-in-the-wired-lab).

Changing the primary key creates a workspace draft. Discard drops
the draft, and Save to profile commits it through the workspace
revision check. Apply to device remains disabled. The desktop test
imports the ordered-chord fixture into an inactive profile without a
hardware target, changes one primary key, and verifies that the active
profile, mock device settings, other bindings and exported modifier
sequence retain their original values.

### Changing saved modifiers

The development saved Buttons page reuses the **Keyboard key** dialog.
It offers the seven sided modifiers already admitted by the
[pinned profile formatter replay](synapse4-profile-files.md#preserve-named-modifier-chords).
Enabling a modifier appends it to the saved order shown in the preview.
Disabling a modifier removes it while preserving the order of the rest.
These are local editing rules for the saved profile.

**Cancel** closes the dialog without staging a change. **Choose key**
stages the key and modifier list in the selected row. **Discard** clears
the draft, and **Save to profile** commits both fields together against
the original binding. Search and the background assignment controls are
unavailable while the dialog is open. Leaving the page dismisses the
dialog and retains edits already staged with **Choose key**. The desktop
regression reorders the modifiers on an
unassigned Second-layer assignment. It checks that every other saved
binding, the active profile and the mock device settings retain their
values. The exported profile contains the same ordered chord.

A source-built 1280 × 800 X11 trial edited the saved Second-layer wheel
assignment from Left Control + Right Shift + Equals to Right Shift +
Left Alt + Left Control + Equals. The same key and new modifier order
reopened after restarting the resident. Cancel and Discard preserved the
workspace generation. Ctrl+K kept the chord dialog open. The trial used
private storage and no physical
devices. Its receipt SHA-256 is
`90bbecff1a507e683308799aed1db440c71f133e069721094d6a568cce09d822`.
