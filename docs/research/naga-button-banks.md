# Wired Naga Pro onboard button banks

The alpha.49 command `razinux naga-button-banks-status [--device PATH]`
reads the Normal and Hypershift banks of onboard slot 1 on the wired Naga
Pro `1532:008f`. The admitted operating context is firmware `2.1.0.0`,
device mode `0/0` and the six-button plate. The two bank selectors provide
a second readback path for a future edit-and-restore trial.

## Wired button banks in the desktop

On the measured firmware `2.1.0.0` and six-button plate, **Read assignments**
compares the two requested layers for each visible button against the full
onboard banks. Rows that match appear with their assignment. A row without
bank corroboration still shows its individually reported mode. The readout
reports how many buttons were checked. The comparison uses the same scoped
getter sequence as the CLI and keeps the original response bytes in the
resident observation.

An ordinary-user Linux capture first compared 33 individual reports with
both complete banks, using the same wired device generation before and
after the bank read. All 22 visible layer rows matched. The default resident
from `daee22f307e5ce75c0397ec66aa6a15b0db57f99` then reproduced the 22 rows through the desktop's read job
and reported bank verification for all 11 visible buttons in 2.55 seconds.
The physical read receipt SHA-256 is `f42cb9da9ba0138b05687022387b2ae89ce72cc1c63694a1bf081c2d9164ff7a`. The read job used getters
only. The shared reported mode byte alone still provides insufficient
evidence for a physical edit or emitted input.

## Recovered reference behaviour

Synapse middleware build `2611161215` exposes the bulk getter in chunk
`7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The method and report descriptor are at bytes `2043147..2043770` and
`1941248..1941307`. The method preserves the three returned selectors.
[Synapse getter evidence](naga-button-assignment.md#alternate-mapping-getters)

The official Naga Pro updater `v2.03.02_r1`, SHA-256
`6ce8d05cdfebe7eb203b548cb94b7c66be444097dae5cf8134c4624508863c23`,
contains a wired image at flash address `0x27000`. The wired bytes have
SHA-256 `49db55971a3967c85854bf06ce4761bf5925401856aba25d0b82f3c1ecf86917`.
An ARM ELF projection preserved those bytes exactly and set the opening
Thumb entry from the image vector table. REA 6.7.0 and Ghidra 12.1.4
decompiled the class 2 handler at `0x452e4` and its bulk reader at
`0x2861c`. The evidence IDs are
`ev_5c2802e9f5a9f77ec33c14ee32b22580e45290cbc634f95a7fa8f2094f43f497`
and `ev_934097f7b64b82e09ed6ec7e2f386a8febd19fef2f4a79d311d06a284e951045`.
[Firmware artifact and physical version boundary](naga-extended-firmware.md#updater-version-boundary)

In the newer image, the stored single-button path uses the request layer
to select the bank's function, data size and five data bytes. The layer
byte in its reply comes from a field shared by both reads. The setter also
stores its layer byte in that shared field. This accounts for how the two
reported mode bytes can agree even when the action bytes come from separate
storage.

For the bulk path, the handler passes the slot, bank and start row to the
helper. Each eight-byte row contains one button selector, function, data
size and five data bytes. With an 80-byte payload, the helper can copy
nine rows at a time, stopping at 30 for a slot. The four measured offsets
are 0, 9, 18 and 27. The final page therefore contains three rows.

## Physical Linux observation

An ordinary-user HID feature exchange on the measured wired mouse read
`2.1.0.0`, mode `0/0`, active slot 1 and plate status 4 before and after
the bulk reads. The same Linux device generation answered all eight
`02:8e` requests, echoing the requested slot, bank and row offset.
Each bank had 30 unique selectors in the same order. No action differed
between the two banks on this device profile. Both banks reported key 6
for side button 6, selector 85, and matched the independent individual
assignment before and after the batch. The single-button replies still
both reported mode 1. No assignment writes or input events were collected.

The physical receipt SHA-256 is
`be5deec73064caffe8d5fe77728bc0306a1281944749d0fee924fcd43cb532a8`.
The observation establishes that this firmware accepts the bank and page
selectors. With identical stored assignments, it cannot establish that
editing one bank preserves the other. The 30 stored rows include selectors
for sideplates beyond the attached one.

Razinux checks the response selectors, complete page sizes, bank ordering
and uniqueness, and consistency with both single-button observations
before printing. The diagnostic remains read-only. The physical trial
still needs to verify the edited bank, the unchanged bank and emitted input,
then verify restoration.
[Physical side-button trial](naga-side-button-linux-input.md)

The compiled Rust diagnostic reproduced all 60 measured rows on the
same mouse. The CLI receipt SHA-256 is
`89eb1ad24c04835389ea17fd9d5b4f70299f0757c85353975`.

### Stored wheel assignments

Synapse middleware build `2611161215` identifies selectors 9 and 10 as
`ScrollUp` and `ScrollDown`, and 52 and 53 as `LeftTilt` and `RightTilt`.
The identifier table is at UTF-16 offsets `[767764,769462)` in the pinned
chunk and hash above. The mouse configuration entries at `[1030569,1030958)`
also connect left and right tilt to selectors 52 and 53. They default to
repeating scroll up and down at seven steps per second. The chunk's plain
and repeating button-action decoders are at `[23188,23354)` and
`[24165,24404)`. The encoder at `[28573,30025)`
uses function 1 for plain scroll and function 14 with a direction and
big-endian interval in milliseconds for repeat. REA 6.7.0 recorded the
projections in
`ev_2be053d7e3aa10cd9dbef1d880a4142943dd362de8b85a1c3dacebe999b78a74`.

A fresh read with the verified alpha.50 Arch candidate reproduced the
same 60 rows and receipt hash. On wired firmware `2.1.0.0`, mode `0/0`,
slot 1, six-button plate, selectors 9 and 10 stored plain scroll up and
down in both banks. Selectors 52 and 53 stored scroll up and down with a
20 ms repeat interval in both banks. These are stored assignments. Emitted
scroll direction, repeat timing and application of edits still need physical
verification.

The CLI keeps the raw rows and adds **Stored wheel assignments** for these
four inputs. It reports each bank independently. The semantic readout is
limited to the two measured vertical output directions and leaves invalid
lengths, zero repeat intervals, unrecognised values and nonzero padding
unmapped. The raw rows remain available for those values. On the physical
mouse, the new Rust readout reproduced all 60 raw rows and reported the
four expected wheel assignments in each bank. The full CLI read receipt
SHA-256 is `1b4cd096b1840355057b20ee1ddec9c5d9cd131a62a02f5ef10a3f1064eb4109`.

#### Desktop wheel readout

**Buttons → Read assignments** adds the four wheel inputs to the diagram
and assignment table when the wired six-button bank read succeeds. Each
layer shows the wheel rows from its own bank. These rows come from the bank
getter. The individual button getter and its reported mode continue to
describe the separately read buttons.

The 1280 × 800 Linux desktop connected to an ordinary-user resident and the
physical wired Naga Pro. Both layer tabs showed the four wheel inputs and
the two stored 20 ms repeat intervals. All 60 raw assignment rows were
identical before and after the desktop read. The physical desktop receipt
SHA-256 is `67574b55ed02d28b26b90efe313b32b4149f1c74bc3fedd562a4266392cd6572`.
An isolated desktop test also varied one layer's interval to confirm that
switching tabs displays the selected bank without a new device request.

### Stored profile switch assignment

In product 143 renderer build `2610141010`, `main.060d6222.js`
identifies the profile button as `DKM_SB_01` at UTF-16 offsets
`[73794,74263)`. The pinned middleware `2611161215` configures that input
as selector 14 with `CycleUp` in both banks at `[1029733,1029903)` and
`[1036283,1036469)` in chunk `7846`. The selector enum at
`[767764,769462)` identifies 14 as `ProfileSwitch`. REA 6.7.0 recorded
these projections in
`ev_5ace1bd5bf6ac04589ed07776a49eae3c1ff2418453c98b08a68d13ed3b53b49`.
[Pinned renderer artifact](naga-button-assignment.md#recovered-path) ·
[Naga Pro hardware layout](https://mysupport.razer.com/app/pre_page_check/redirect/%2Fapp%2Fanswers%2Fdetail%2Fa_id%2F3260)

A fresh read with the published alpha.50 binary on wired firmware
`2.1.0.0`, mode `0/0`, slot 1 and the six-button plate reproduced
selector 14 with function 7, data size 1 and byte 4 in both banks. A replay
of the pinned decoder interpreted both records as `CycleUp`. The Linux
bank receipt SHA-256 is
`89eb1ad24c04835389ea17fd9d5b4f70299f0757c85353975`.
[Codec evidence](synapse4-profile-files.md#profile-switching-in-naga-pro-button-assignments)

The diagnostic names the selector and shows the stored action in each
bank. **Buttons → Read assignments** exposes the same row for the
selected layer and places its numbered marker under **Underside**. An
unmapped output retains its raw function in the desktop and its bytes in
the CLI. A stored numeric profile ID remains separate from any Razinux
workspace profile. The 1280 × 800 Linux desktop displayed the physical
mouse's profile switch row in both layers. The 60 raw assignment records
matched the published alpha.50 read and stayed byte-identical across the
desktop observation. The desktop receipt SHA-256 is
`e2963c1f2ee70b359fe3fbfe71a43bb850ecb96b33907e71709a2bdc3b352410`.
Actual changes to the active profile and input delivery still need hardware
verification.

## Shared mode in the isolated edit and restore trial

The feature-gated Linux lab can verify a plain-key edit to side button 6
when both individual replies report the same mode. It first compares the
individual assignment against each complete bank. After one SET it checks
both banks again and requires the expected change in exactly one row. The
context reads check the active slot, sideplate and device mode. The bank
path also checks the four firmware fields before and after the write. An
unexpected post-write result leaves the assignment unconfirmed and sends
no second SET.

The Rust tests retain the physical bank rows and model a shared mode byte
derived from the updater firmware handler. They cover edit and restore on
each layer, a repeated page selector, an acknowledged write with no change,
and corruption of the other layer or a different button.

The isolated Linux USB guest exercised the native HID session with the
measured descriptors, the Linux bank response bytes and synthetic edit
replies derived from the pinned Synapse setter. Two runs accepted the
emitted key sequence 6, 7, 6. Two runs returned the same settings readback
with stale key 6 at the edited checkpoint. The input check in those runs
failed as expected, and the final restore readback and key 6 passed. All
four runs matched 76 correlated exchanges, with exactly one edit SET and
one restore SET. A fresh session reread both banks after restoration. The
private acceptance receipt SHA-256 is
`086a9437e4e05c67111b8fea30699ac091dffd883d894a807a35ecd6848a5ee8`.

This exercise uses simulated USB settings and simulated input. The public
desktop still requires physical evidence that a reversible edit changes
only the intended bank and changes the emitted key on the attached mouse.

## Lab desktop staging with shared mode replies

On the isolated wired connection, the worker can corroborate shared-mode
side-button 6 reports with both complete bank reads. The worker checks the
extended firmware, device mode, slot and plate on the same connection. It
keeps the original reported mode bytes. After corroboration the Buttons
page offers plain keys for that row on each layer. The apply transaction
checks both banks again before and after the write.

The simulated desktop test chooses key 7 on the Base layer, discards a draft
without an Apply request, applies a fresh draft, confirms key 6 on the Second
layer, and applies the restore. A shared-mode read without bank corroboration
keeps the row read-only. This tests UI admission and assignment job routing.
The separate USB guest above tests the transport. Physical setting changes
and input delivery remain unverified.

## Shared-mode resident and USB worker replay

Source `b9368640aaff6b455d8ab02cf97dd26feaf52cc6` ran the ordinary-user
resident and its actual USB worker in an isolated Linux guest. The fixture
used the measured wired control descriptor and bank rows. It projected
individual replies from those rows and reused the prior lab setter replay.

Two edit and restore runs each matched 249 correlated USB exchanges. The
resident read Base key 6, key 7 and restored key 6 in separate jobs. The
Second layer stayed at key 6 and both banks corroborated each checkpoint.
The resident rejected Apply-job polling from a different IPC peer. Two further runs
initially reported Base key 7, then returned key 6 consistently from the
bank reads and their individual checks. Each of those runs matched 61
exchanges, kept the initial read available without edit eligibility, and
sent zero assignment writes.

Two fault runs modelled a write that changed both banks. Even with a
successful setter reply and matching individual and bank reads, the worker
reported an unconfirmed outcome. Each run matched 94 exchanges and sent one
assignment write.

The private success and stale receipt SHA-256 is
`a877af9be87862f3106eda8bd9d2f783736eab2281984a7947992a97de5021c6`.
The cross-layer fault receipt SHA-256 is
`075097fbf5eeb02648403683f8f11944055d4a0b0321f04f73992bec76860b8f`.
The guest validates resident messages and simulated USB exchanges. The
physical mouse still needs separate edit, restoration and emitted-input
verification.

## Wired rebind through the Linux desktop and USB worker

The 1280 × 800 X11 desktop built from `298ee88` used its actual resident
and USB worker as an ordinary user in an isolated Linux guest. The fixture
used the measured wired interface descriptor and the two 30-row banks for
firmware `2.1.0.0`, mode `0/0`, slot 1 and the six-button plate. The guest
had no physical USB passthrough. Write acknowledgements and subsequent
assignment reports were simulated.

REA 6.7.0 rechecked the pinned `2611161215` middleware projections in
`ev_1811c4ee2c865f2ff180bf267a52882153eba1286ae12f0b52cc2b0e118874a8`.
The selector table and `setSingleButtonAssignment`,
`getSingleButtonAssignment` and `getButtonAssignment` in chunk `7846`
were projected from the pinned asset. The guest reused the measured Linux
bank replies and the retained setter replay for the changed rows.
[Setter and selector ranges](naga-button-assignment.md#keyboard-assignments-for-both-wired-sideplates-in-the-lab)

Opening Buttons sent no assignment requests before **Read assignments**.
The Base layer showed Key 6 for Side button 6. Selecting Key 7 staged an
edit, and **Discard** returned the row to Key 6 without a write. Selecting
Key 7 again and clicking **Apply to device** changed the Base layer to
Key 7. The Second layer still displayed Key 6. Applying Key 6 on the Base
layer restored the original bytes in both complete banks. Each of the two
runs matched 249 replay pairs, with exactly two assignment SET frames.
The verifier counted the desktop's separate periodic sideplate reads as
getter-only exchanges.

Two further runs gave the desktop an initial Key 7 individual reply while
the bank still held Key 6. The read remained visible, but Side button 6
had no editor or Apply dock. Each run matched 61 getter pairs and sent zero
assignment writes. The private receipt includes the serial and screenshot
hashes for all four runs. Its SHA-256 is
`3b7e2d4a45bc957b32169182f48a184ba8bf0c34035b79e56bb2f957c9ade2d1`.

This completes the simulated desktop-to-USB round trip for this exact
wired configuration. Live button editing stays disabled in public builds
pending the physical edit, emitted-key and restore trial.
[Physical trial procedure](naga-side-button-linux-input.md#capture-and-review-both-layers-in-one-linux-trial)
