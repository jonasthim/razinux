# Wired Viper Mini on-board button assignments

The pinned product 138 middleware exposes a mouse-specific on-board assignment
route. The route can display an assignment under a requested layer even when
the reply identifies a different layer. This was reproduced in an isolated
renderer. Viper Mini firmware assignment replies remain unmeasured.

## Recovered reference path

REA 6.7.0 inspected Viper Mini middleware 1.0.0, build 2610140919, commit
`72cbf870cd37f949d4b201b0c1356cdd00ad24c9`. The loader in common module 88928
loads chunk 7116 and creates its on-board engine around the protocol 2.5
device. The [Viper Mini reference inventory](viper-mini-dpi.md#pinned-reference-assets)
records how the main and common chunks were acquired.
The loader's chunk table identified the matching on-board engine asset.
[Razer middleware asset](https://apps.razer.com/synapse/products/138/mw/7116.08c614e2871487fae643.js)

| Artifact | SHA-256 | Recovered boundary, UTF-16 offsets with exclusive end |
| --- | --- | --- |
| Main `main.55f51258861ac8e90982.js` | `d20f1a4c0afca24d155a5fa8d4a4c08b6cf59fd5dc3bb0cf38e42afaba732931` | Module 93868 [159036, 159347) declares supported on-board mapping types. |
| Common `6120.86c7a03e55cb165f0b3e.js` | `ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758` | Module 88928 [1428832, 1428863) loads the engine. Module 7755 [880847, 882055) builds the single-button requests and [786127, 786426) decodes the returned layer. Module 50540 [651153, 651172) maps the Back and Forward inputs to selectors 4 and 5. |
| On-board engine `7116.08c614e2871487fae643.js` | `140b6fb48d6ae7467518ea20ef79a44aeed2d382638e8f6c6f8241135181fdbb` | Module 27116 [4843, 5559) derives the selector list from the UI mappings. [11200, 13316) reads both layers, [14715, 16989) encodes the mapping, and [16990, 18233) sends the write and updates cached state on success. |

The bounded projections and relationships are recorded in REA evidence
`ev_a515d0a8880b7323cb56af200ff17c44df45e136530929d61226383c299f9a86`.
The engine uses a separate mouse assignment pair from the shared
[keyboard commands](keyboard-assignment-transport.md#recovered-code).

## Isolated renderer observations

Chromium 159.0.8154.58 loaded the pinned module factories and ran the vendor
on-board engine and actual protocol class against an inert feature-report
bridge. The startup dependency `517.8df6d4018718b7d1fc25.js` had SHA-256
`7dae9f27efc8563a70ab56bf1a491a90310874ef82b3e513420c8e4d1c6ab53b`.
The engine derived selectors 1, 2, 3, 4, 5, 9, 10 and 96 from the product's
declared list. These are reference selectors. The fixture supplied profile 1,
two layer entries for selector 4 and every report reply.

The engine requested normal and alternate layers as modes 0 and 1. Its GET
was class `02`, command `8c`, with three leading arguments for the profile,
button and requested mode. Its SET used class `02`, command `0c` and the same
three arguments, followed by function ID, data size and data. Both calls
declared ten payload bytes for the measured path.

| Bridge reply behaviour | Observation |
| --- | --- |
| Replies preserved the requested layer | The alternate assignment changed from Forward to wheel click and back. Independent GETs reported mode 1 and the changed then restored bytes. |
| Both GETs returned mode 0 | A successful SET updated the cached alternate assignment. The next independent GET still returned the normal Back assignment with mode 0. The engine's full read put the returned Back assignment into both rows, with the alternate row labelled as such. |

Each run captured ten paired feature reports, including the two separate SETs
and their following independent GETs. The private receipt in
`viper-mini-assignment-reference-current` has SHA-256
`96b2fa4400bfdf9f92d94482caf07a44d263bf23aaea660c1e98fd15268a0659`.
The separate frame verifier receipt has SHA-256
`1f3e4cf7d68b8f96bb6ff143410ae7711e9965dbbcc6d01914eadf7025c2529d`.
The renderer sent zero reports to real hardware. The test exercised the
selected engine methods without opening the installed Synapse UI.

## Alternate-layer edit and restore in the isolated Linux USB lab

The optional `viper-button-write-lab` transaction uses the assignment
frames retained from the pinned Viper Mini reference replay.
For onboard slot 1 and physical selector 4, the reproduced write changes
alternate-layer Forward to wheel click. Restore changes it back to Forward.
Both operations require normal-layer Back at baseline and after the write.

The platform checks the measured interface 00 descriptor and admits the
USB generation only under `dummy_hcd.0`. The transaction requires firmware
1.3, mode 0/0 and active profile 1. It uses independent readback before
and after the single SET. A changed baseline or an aliased reply prevents
the write. A successful acknowledgement still requires matching readback.

The earlier selector-only Linux replay matched 32 frame exchanges in
each of two edit and restore runs. Two runs each rejected an alias
before SET, treated a successful acknowledgement with unchanged readback
as unconfirmed, rejected a changed active profile after SET, and rejected
an altered descriptor before any exchange. The guest uses the directly
measured HID descriptor and firmware and mode replies. Assignment replies,
the active profile and writes are fixture behavior. Physical setting
changes and emitted clicks remain unverified.

Private Linux receipt `viper-mini-button-edit-lab.zVKqxk39/linux-replay/acceptance.json`
SHA-256 `432d49bdc289c6b46c1150b928a1cfefb4b63e8417855fc588654a6be5e4a960`.

### Verify every assignment in the lab

The edit and restore each read all eight selectors in Normal, Hypershift
and Normal order before and after the write. They use the full getter sweep
from the [assignment capture](viper-mini-assignment-capture.md#reference-evidence),
including profile, firmware and mode checks. Every reported mode must
match its request. The second Normal pass checks that the first pass has
stayed consistent. Razinux compares the complete post-write snapshot with
the baseline plus the one intended change. A change to another assignment
or an ambiguous layer makes the outcome unconfirmed. This full comparison
is a Razinux verification rule.

Fresh isolated Chromium runs of the pinned build `2610140919` reproduced
both the 58 getter pairs and the edit/restore request bytes documented
above. A separate disposable Linux guest ran the Rust USB example as UID
1000 through `dummy_hcd.0` and matched all 118 report pairs in each of two
round trips. The suite also ran twice with an alias on another button,
an acknowledged but unapplied write, a changed active profile, a changed
assignment on the unrelated selector 96, and an altered HID descriptor.
The alias and altered descriptor produced no writes. The other failures
were unconfirmed after the single requested write. Both assignment layers
and the active profile in the guest were simulated.

Private Linux receipt `viper-button-all-rows.abj7KLcu/linux-replay/acceptance.json`
SHA-256 `b2b165745b3de69c4826857101a8c3907c4f7d24ed667f372a7035d1d099eb3c`.
The receipt includes the two pinned Chromium replay hashes, the measured
HID descriptor hash and the Rust example binary hash. Physical firmware
assignment replies and emitted clicks still require a hardware run.

## Resident edit and restore

The same feature enables the native resident to submit the bounded edit
and restoration through a one-shot worker. The request names the current
USB connection generation and the operation. Only the client that started
the job can poll it. The resident and client verify that the reported
layer and assignment match the requested operation. The platform checks the
pinned descriptor and simulated parent before sending the first report.

In the earlier selector-only replay in a disposable Linux 6.18.67 guest, the native resident and its client ran
as UID 1000 against the recorded USB interface through `dummy_hcd.0`.
Each of these cases ran twice. The replay matched the complete HID trace.

| Case | HID exchanges | On-board SET values | Resident result |
| --- | ---: | --- | --- |
| Edit followed by restore | 32 | 3, 5 | Both confirmed with separate readback of both layers |
| Both layer requests return the same mode | 8 | None | Refused before writing |
| Acknowledged write leaves the old assignment | 16 | 3 | Unconfirmed |
| Active profile changes before the verification reads | 16 | 3 | Unconfirmed |
| A different HID descriptor still enumerates | 0 | None | Refused before writing |

Every run refused the job's poll from another client and reaped both the
resident and the USB fixture. An inert service regression also passes
a physical-shaped connection and a forged normal-layer result to confirm
that they cannot start a write or verify a second-layer restoration. Worker
tests exercise the framed Apply and Restore requests directly. Both close the
worker after the result. A getter session, an inventory session or a relative
runtime directory prevents the request from reaching the driver.

The guest uses the measured descriptor, mode and firmware seed with
simulated assignments and active profile. It covers the service and HID
exchange. Physical assignment changes and emitted input still need
acceptance. Private receipt
`viper-mini-button-apply-lab.QQ2WrBvD/linux-replay/acceptance.json`
SHA-256 `99d43326476ffd4944ebf2bb73fbdc09dcfb1cc910075419dba60c8045030ea0`.

### Buttons desktop editor

The optional lab desktop exposes the edit after a complete slot 1 read and
resident confirmation that editing is available. Under **Second layer**,
Button 4 offers **Forward** and **Middle click** when that button's base
and alternate readbacks match the measured baseline or its verified edit.
Making a selection opens the shared floating dock. **Discard** drops the
draft. **Apply to device** submits the edit. A verified response replaces
only that row in the displayed observation. An uncertain result clears the
observation and requires another explicit read. A mismatched reported mode
for that button keeps its row read-only.

A 1280 × 800 X11 run exercised the native window through real session IPC
with a simulated connection and inert providers. It verified that staging
and discarding sent no Apply requests, that Apply and restoration reached
the provider in order, and that the base row still showed Back after the
round trip. An uncertain result cleared the editor. The following explicit
read returned the base assignment for both layers of Button 4 and did not
offer a dropdown. The guest receipt above covers the USB exchange
independently. Physical edit, layer activation, and emitted input remain
open.

Private desktop receipt
`viper-mini-button-desktop-lab.BPeiRpCK/desktop/acceptance.json`
SHA-256 `1ac5d743bc4038e07bdcf25707b7c5ccec0cbd1665ad6bca8a22c72659e1ee06`.

## Saved button assignments in Synapse profiles

Import a Viper Mini `.synapse4` file in **Profiles**, then choose
**Edit saved settings → Buttons** on the imported profile. Each layer
includes default actions for inputs with no saved mapping. The editor
preserves supported saved mappings for the primary and secondary buttons,
wheel click, wheel up and down, side front and back, and sensitivity cycle.
Supported rows include clicks, scroll, Disabled, keyboard keys and chords,
mouse turbo, media, and sensitivity actions.
Choose **Hold for second layer** on the Base layer to set a paired hold.
It appears on both layers. Replace it on the Base layer to restore the
Second-layer default, or select **Restore defaults** to restore both.
Changes go through **Save to profile**.

The pinned product 138 renderer build `2610141009` declares the inputs in
`main.b5ba5a24.js`, SHA-256
`74a895dc9932559259912bf1a3806bc1260f606cae35c6d03d1724ea9732b1a5`.
Its loader selected `MapMouse.d8aa9393.chunk.js` `[4947,5246)`,
`MapKeyboard.c2a15041.chunk.js` `[6313,7006)`, and
`MapHyper.3cda9b58.chunk.js` `[739,1003)` for the mouse, keyboard and hold
row builders. The assets have SHA-256 `e37505e4da366c9e04187725b6aa415d292e009597ad0341e71a10cef1774404`,
`4ed83ca11ed8b0cd140e16af1901da90edd64c891f887543e6138676e7c3cba0`,
and `06cb43d92f95baf8b85e40563629ca7aef232d2f15e6f01101f8f2d6ee2b0284`,
respectively. Middleware build `2610140919` stores the main mapping list at
`[1592920,1597251)` and exports it at `[1620392,1622067)` of chunk 6120
pinned above. REA evidence is
`ev_b104affb7211566032bac0bc95f1095fe706b93f7980279a8990c38f999c9994`.

An isolated Chromium replay ran 13 pinned editor saves, including a side
back assignment that kept Back on Base and used Middle click on Second.
The renderer's stock wheel-click output used `ScrollClick`. An explicit
Middle click edit used `ScrollButton`. Razinux keeps the same action for
both spellings in Viper Mini profiles.
The keyboard editor emitted Left Control + A. The mouse editor emitted
seven clicks per second, the media editor emitted Volume up with repeat,
and the sensitivity editor emitted backward stage cycling. The hold editor
emitted one row per layer for the same button. The storage task, writer and
reader preserved 16 assignments in each of four profiles. The private
replay receipt SHA-256 is
`d748f2e07a62c579c7c50c0b7cba00b5f1f1a00d0b1af3d5f526025778564e92`.
The Rust importer matched all 64 assignment rows in the four exports.
The comparison has SHA-256
`6bfa7bf3f30c9d4440cfb03f5462c03e0e326016d7fb8150e85bbafc4ff5110c`.
The Linux desktop imported the edited reference profile, saved Forward on
Side back in the Second layer, and preserved the other 15 assignments
across a resident restart. Its isolated X11 receipt has SHA-256
`5c940781c64d7170f6011d595f0f7b57c818d88075248d666177dd565203f175`.

The same renderer’s Top view layout module 1368 `[105865,109364)`, product
module 6625 `[4271753,4298385)`, layer filter `[5094878,5096355)`, and
button update `[5097803,5099201)` define the defaults. REA evidence is
`ev_06075865eb114c97781a62a4fc34648786b920f1486a7545c679196a3134addd`.
The pinned Chromium replay gave eight defaults on each layer for an empty
mapping list. With a Base-layer Side front Disable row, that one row
changed and the Second layer kept Forward. The replay receipt SHA-256 is
`a05653e93934074be01b9ff8a03d4c9248cacd10a223c08f3e3f3fceae6e31ab`.
The Rust importer matched all 16 defaults for the unedited mapping list
from the reference export in comparison receipt
`0fcef16525b5469ebff845f4a5f6bd2e8afd7af3f7c84376edc3df822b78f19f`.
Razinux leaves an explicitly occupied slot without an editable row when
its saved action is unsupported. If an entry cannot be assigned to an
input and layer, Razinux only imports the supported explicit rows.

The pinned assignment panel `5107.f00cae1b.chunk.js`, SHA-256
`6243b0b54ab5712582032c68dbf2673076b77eb8ad328faa22bd821bed3ed499`,
loads the hold and reset editors and merges their authored rows in
`saveChanges` `[49933,52773)`. `MapDefault.731f1270.chunk.js`, SHA-256
`dad933174db96ae769b8fd57f1cf77e2f3504ed89a2a40da353d0eb4ac08396d`,
authors the two reset rows at `[5277,5711)`. REA evidence is
`ev_ba90e3a953a24ac5165635c4ff1dd150b124e5d2392caf04eb903ce70a2418fb`.
The Chromium replay replaced an explicitly mapped Second-layer Side back
and assigned Hold to both layers. A Base-layer Right click replacement
removed the Second-layer hold. Reset removed both stored rows and left
both layers at their defaults. The pinned writer and Profiles reader
preserved the three resulting mapping lists. Replay receipt SHA-256
`676f7d5f9a2374b7a8c141e22bb9544d9bbdc9aa240ca3d7f0c3572c9f98b60f`.
The Top view definition allows the hold on the primary, secondary, wheel
click, both side buttons and the sensitivity button. Wheel up and down
have no hold option. Razinux reserves both layers for the operation and
keeps the existing last-left-click validation on each layer.
The Rust importer matched 48 displayed assignments across all three
exports. Comparison receipt SHA-256 `562dcf72e152f9c96d0fe4c5fcdc99fbd2b1ea354308b918dee8bb818ca13ff3`.
The isolated Linux desktop created, replaced and reset the Side back
hold, then restored the workspace after a resident restart. It preserved
all 14 unrelated settings. Desktop receipt SHA-256
`56516c46030bf16339b4d38b3ef99acc516c5dbd4847a204c32a07f3d39a786f`.

These are saved software settings. The physical button, layer, and output
checks below remain open. [Viper Mini profile performance](viper-mini-dpi.md#import-saved-viper-mini-performance)

## Import and edit saved macro assignments

The product 138 renderer 1.0.1 build 2610141009 and middleware 1.0.0 build
2610140919 matched the official manifests by SHA-256 `8a9ec510e659e67c511e42ba303d7ce0965146846cc9594a2f2ec56d2da0b557`
and `e78c6be5b7b0861b3f527eb474f8bad051041e0968c70ee07fce09be67af907f`.
The original webpack runtime in `main.b5ba5a24.js`
(`74a895dc9932559259912bf1a3806bc1260f606cae35c6d03d1724ea9732b1a5`)
resolved and loaded `MapMacro.4426d6b4.chunk.js`
(`3289c9d8b59c258d14d8c315fc056c5b6974c49eed88f6568cd01c8bb34b2842`)
in an isolated Chromium replay. REA 6.7.0 recorded the original
`getPlayBackSet` `[1538,2429)`, `changeTimes` `[3949,4263)` and
`saveMapping` `[4513,4719)` in
`ev_db4ea300bd471cde902b2187739a3cfef12ccd79733459dab835c909f5c5d27d`.
The middleware bundle `6120.86c7a03e55cb165f0b3e.js`
(`ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758`)
saved assignments through `Ht` `[1592920,1597251)` and exported through
`nn` `[1620392,1622067)`.

The pinned editor offered Once, Repeat and Queue on Wheel up and Wheel down.
The six other inputs also offered While held and Toggle. The writer and
Profiles reader preserved five authored links across both layers, including
the text repeat count `"4"`. A second export kept an existing Side back
hold on both layers alongside four independent links. The writer emitted two
identical macro records when the same macro was included in two profiles.
Excluding the macro kept its assignment rows and emitted zero macro records.
The included and excluded trials repeated byte for byte. The renderer
receipt SHA-256 is `72ce7f69a2af476c4e26ff8d53e3485b917041f4b42f8e1c0d01731634a68ca2`.
The paired export SHA-256 is
`1b76c416b24dc4031791fab6b0a61d8ba2dde65a9d60c45addab3f141997db75`
with the macro and
`5232c95a132ce1d88f655d117869cca1feffa8a8e8021a7fad06613a13f8f5eb`
with the macro excluded.

Open **Profiles → Import** or run
`razinux prepare-synapse4-viper-mini SOURCE PROFILE_NUMBER`. Razinux keeps
supported links, folds identical records for the same GUID into one local
macro, and reports skipped links. A skipped link keeps its original slot
free of an editable fallback assignment. The desktop's **Edit saved settings
→ Buttons** shows playback modes and can assign an existing workspace macro.
The paired hold stays on both layers. These software tests cover export,
import and saved profile changes. The isolated Linux desktop showed Wheel
down Queue, Secondary click Repeat four times and the Side back hold on
both layers. It saved the workspace macro on Wheel up and reopened the
same settings after restarting the resident. In the excluded file case,
the preview showed four skipped links and preserved the hold. Desktop
receipt SHA-256 values are `a750644b372a75409f8792d6955b36646ce05e27914bf0b50f48a770f32b289d`
and `b6c87890f80f233e4a9bf087c62ba6cd1daaec35093906e5f622d1b873db003a`.
Installed Synapse playback and physical Viper Mini button writes still
require verification.

## Physical acceptance

Earlier Linux captures observed USB `1532:008a` with interfaces 00, 01 and
02. The control endpoint on interface 00 carried the measured firmware 1.3
and mode 0/0 performance getters. The actual report descriptor SHA-256 is
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
The physical getter capture SHA-256 is
`c048220ef2ee18b25a965cf604106c880b8ccafd423d1bfee11c7d1f994447ff`.
Those captures do not include assignment reports. The Viper Mini was absent
from the current Linux USB inventory.

The [Rust capture procedure](viper-mini-assignment-capture.md#capture-on-a-connected-viper-mini)
compares the returned slot, selector and mode across both requested layers.
It preserves the capture's USB generation and device mode and repeats the
normal layer to detect changes during the sweep. The Linux guest measured this
boundary with the retained descriptor and simulated assignment replies.
The first physical assignment capture remains pending.

A separate Windows edit-and-restore trial needs the installed Synapse build
and loaded engine identities. Read both assignments before editing, after
editing and after restoration. Observe the delivered press and release for
each layer at those same checkpoints. Physical layer isolation and Viper Mini
button changes in Razinux remain unverified.
