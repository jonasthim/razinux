# Observe a wired Naga Pro side-button tap on Linux

This diagnostic identifies which Linux input interface delivers the expected
key during a controlled sixth side-button tap. Its scope is the cabled Naga
Pro `1532:008f` with the six-button plate. Use it with separate assignment
readback at the baseline, edited and restored checkpoints.

## Reference and measured scope

REA 6.7.0 and Ghidra 12.1.4 recovered separate input paths from installed
`RzDev_008f.sys` 1.0.0.71, SHA-256
`6c88125e071a2964680efc333ee6d239951bd9e3cb64123941d5af7fcefccaa3`.
The completion routine at `0x140003604` feeds USB interrupt reports into the
input method at `0x1400037d0`. Evidence
`ev_e0bc057134a75e7a5a49b50a7e357207e50685a19a31b5100115a38de82ce6dc`
and `ev_eedc2ca8d55bcf2f32329d006243472cd53c730a69320135483c18ca08a1c74a`
cover those paths. The INF binds both wired interfaces 01 and 02 to input
filter roles. Capture both Linux endpoints to determine where Linux reported
a tap. Keep the USB interrupt trace and Windows focused input as separate
evidence. [Driver and report evidence](native-driver-boundaries.md#usb-input-reports-and-remapping-capture)

The live wired mouse exposed one digit-capable evdev node on each of
interfaces 01 and 02. On this connection they were `/dev/input/event11` and
`/dev/input/event7`. The metadata-only inspection SHA-256 is
`c7bf3d21ec415f7d858bc6fde9d186c7cb7c5b10d331870c8cb9d7baaf12c595`.
The installed alpha.31 diagnostic independently read firmware 2.1, slot 1,
mode 0/0 and plate status 4. Both requests for selector 85 again reported
mode 1 with the same key-6 assignment. The button readback SHA-256 is
`dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f`.
The separate receiver reported an inactive link. No physical input was
collected in this observation.

## Run the diagnostic

Run as the desktop user. The node selection follows the currently attached
wired device. The metadata inspection opens no input stream.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- --inspect
```

At each authorised checkpoint, take independent assignment and context reads
before and after the tap. Release the mouse buttons first, then tap only side
button 6 once at the prompt. Set the expected top-row key to `6` for baseline
and restoration or `7` for the staged reference edit. Choose a separate output
file for each checkpoint.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- --observe 6 > baseline-tap.json
```

The example opens both selected evdev nodes read-only without grabbing them.
The capture requires one press and release for the expected key on one
interface within eight seconds and checks for extra events on both interfaces
for at least 120 ms after release. Each success receipt contains the interface,
expected Linux code and monotonic timestamps. Any unexpected key, repeat,
stream loss or changed device generation invalidates the observation. The
operator's tap identifies the physical button. The receipt alone establishes
neither a firmware layer nor an assignment change. Correlate it with the USB
trace, context reads and independent restoration checks. [Linux EV_KEY and SYN_DROPPED](https://docs.kernel.org/input/event-codes.html)

### Capture numbered interrupt reports

Use the optional raw capture for the selected report ID on wired interface
01. The command checks the measured descriptor and device identity, opens
the node read-only without grabbing it, and prints byte arrays and monotonic
observation times. It samples for up to eight seconds and completes after a
quiet interval following the last selected report. Run each report ID
separately. Tap only the intended button at the prompt.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- --observe-interrupt 4 > report4.json
```

The supported report IDs are 1, 4 and 5. The capture leaves the payload
uninterpreted and checks the USB and HID identity again before publishing
it. In the isolated guest the Rust example ran as UID 1000 and reproduced
both complete synthetic reports in two runs per ID. A seventh run requested
ID 5 while the gadget sent only ID 4. It expired without a receipt. The
gadget refused HID feature requests and the guest had no physical device
passthrough. [Reference replay and measured report routes](naga-text-activation.md)

### Observe the raw reports and the key in one tap

For the sixth side-button remap trial, use one capture window for both
input paths. Choose expected key `6` at baseline and after restoration,
or `7` at the edited checkpoint. Read both onboard banks and record the
active sideplate and the physical Hypershift trigger state independently.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- --correlate-tap 6 > baseline-tap.json
```

At the prompt, tap the intended button once. The result gives the evdev
press and release timestamps and interface. Its `hidraw` section holds
all observed interface 01 reports with IDs 1, 4 and 5, in read order.
The kernel timestamps the evdev edges. Razinux timestamps raw reports
on receipt against the same monotonic clock. The observer waits for quiet
after both the release and the last selected raw report. A valid tap on
interface 02 can leave the interface 01 report list empty. A raw-only
observation needs the separate `--observe-interrupt` command.

The Linux 6.18.67 USB guest repeated six scenarios twice. The correlator
retained a report 4 marker before the key and a report 5 marker after
release, including all bytes in both report 1 frames. The interface 02
key produced an empty interface 01 raw list. The raw-only and wrong-key
cases produced no correlated receipt. The original standalone evdev and
interrupt observers retained their results. The guest used the measured
wired descriptors and synthetic packets. The raw markers provide
neither a physical button identity nor an assignment-layer observation.
Private receipt SHA-256
`01cebe331f811e4c42ed6c2d59f2df1f469ebead223e40b27f209ba7b29ddab4`.

### Check both banks and the Normal tap together

Use `--check-normal-bank 6` for preflight. It checks that side button 6
has key 6 in both banks and returns all 60 stored rows for comparison.
It opens no input stream. Use `--verify-normal-tap 6`
at an authorised baseline or restoration checkpoint. For an authorised
Normal-layer edit to key 7, pass `7`; the Hypershift bank must still store
key 6. These commands use the [measured slot-one bank reader](naga-button-banks.md#physical-linux-observation)
on the wired Naga Pro, firmware `2.1.0.0`, mode `0/0` and the six-button plate.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- --check-normal-bank 6
cargo run --locked -p razinux-platform --example naga_side_button_input -- --verify-normal-tap 6
```

The tap command holds the same device lock across the initial bank read,
bounded evdev and hidraw capture, and final bank read. It checks all rows
for equality around the tap and confirms that the USB and input generation
is unchanged. The receipt includes the bank rows, the generation key for
this Linux connection, and the monotonic timestamps around the tap. Compare
the generation key and full bank rows across baseline, edited and restored
checkpoints. The operator identifies the physical button and confirms the
layer state independently.

Two isolated Linux runs per case accepted the correlated key with equal
banks, rejected the wrong key, rejected a change to an unrelated bank row
and refused to arm when the initial assignment differed. These trials
compared every feature exchange with the retained measured bytes and
provided synthetic interrupt input. The private receipt SHA-256 is
`d2d35ea7b12ed232846b77a39db5ce4d46c2b558de7321c8bcae4fca8e2383d4`.
On the connected mouse, the getter-only preflight reproduced the previous
60 rows and refused an expected key of 7. Physical preflight receipt
SHA-256 `43d6caa95f8952372f00b451c01c936aefdabd26cd18a380444bc1b896a749e5`.
On 2026-12-16, the operator tapped physical side button 6 once in the
Normal layer on the wired six-button Naga Pro. The checked context was
firmware `2.1.0.0`, mode `0/0` and slot 1. Linux evdev interface 02 emitted
keycode 7 (the top-row **6** key), with 108 ms between down and up. All 30
Normal rows and all 30 Hypershift rows matched before and after the tap,
under the same device lock and USB generation. The capture opened interrupt
hidraw interface 01 but received no matching markers. This records the
Normal evdev baseline. The trial below records the later edit and readback.
Separate Hypershift output remains open. Private tap receipt SHA-256
`f05c546d736dd291f2c6af29df08a103ab3ff9b7e48364f9b70507162bba76d7`.

### Apply and restore from Buttons in the wired validation build

The `naga-side-button-wired-trial` feature enables the same **Gear → Buttons**
flow for a cabled Naga Pro. The release build uses the default features.
The validation build offers one editable row when the measured six-button
plate is active and both verified bank reads have the expected key shape.
Select top-row 7 for Base-layer side button 6, then press **Apply to device**.
After verification, **Discard** restores key 6. Reopening Buttons can also
stage the reverse change from a fresh read of key 7. The trial uses a direct device draft with Apply and Discard.

This scope reuses the [pinned Synapse 6 → 7 → 6 setter replay](naga-button-assignment.md#six-button-assignment-edit-in-the-usb-lab),
REA `ev_10a70c04787c052e9f441ac59908a5070fed71705a92929967bb7f6f7eb70e6d`,
and the measured [wired bank reader](naga-button-banks.md#physical-linux-observation).
The middleware is build 2611161215, chunk `7846.f61ac09d901526264e32.js`,
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The ordinary-user Linux control interface 00 on the connected wired mouse
reported descriptor SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.

The worker checks the pinned USB generation, interface, descriptor,
firmware `2.1.0.0`, mode `0/0`, active slot 1 and plate status 4
before the write. It requires the shared reported-mode shape corroborated
by both full banks, with key 6 on the untouched Hypershift row. It sends
one SET and checks the resulting banks and context. A successful response
without the expected readback remains unconfirmed. These scope, admission
and confirmation checks are Razinux validation policy.

The protocol and desktop tests use synthetic state changes. Let the input
observation finish before clicking the next button so the diagnostic can
release the device lock.

On 2026-12-16, an operator used the validation build from
`f1586a61ddb764639b1f6a523722133d44563850` on the cabled six-button
Naga Pro. The operator staged Key 7 and pressed **Apply to device** in
Buttons. A separate Linux collector read both banks around a physical tap.
Side button 6 emitted top-row **7** as evdev keycode 8 on interface 02,
with about 80 ms between press and release. Only Normal selector 85 changed.
The Hypershift bank and every other row matched the original physical baseline,
with the same Linux boot and USB generation.

The operator pressed **Discard** in the trial window. A separate getter
sweep confirmed that all 60 rows matched the original baseline exactly, with
Key 6 on side button 6 in both banks. After the initial capture windows
expired, a fresh 25-second window recorded the restored top-row **6** on
evdev interface 02, with 93 ms between press and release. A separate offline
review confirmed **6 → 7 → 6** on the same connection and Linux boot,
with all 60 original rows restored. The edited and restored tap receipts
record zero matching raw interrupt samples. The installed Synapse hardware
route, separate Hypershift input and persistence still need acceptance.

| Physical receipt | SHA-256 |
| --- | --- |
| Edited banks and tap | `55d8e0ee150fc4e9e3947dc1c05a8431342e357b79b39618c4c660c5e387bb95` |
| Restored bank sweep | `55524c9518cb41bbb71cd6b072ae4ed7f220ff4913469d6a008b5f5f5368303c` |
| Restored banks and tap | `74ec2917e5b25f8994b0fe1be3f6e61f96ad4c06ad8a6f1e9d35a441db9f7b3c` |
| Reviewed **6 → 7 → 6** cycle | `c2eac5409ff6343550569620dbdc20b9ecf5b8a8e9b54ce561d6d73b09098967` |

### Verify a letter assignment on wired side button 5

On 2026-12-16, the operator used the six-position validation build from
`e46d5562511ca06bb5ac18b4e02844ffa8d88ef4` on the same cabled Naga Pro
`1532:008f` with firmware `2.1.0.0`, mode `0/0`, active slot 1 and six-button
plate. During each of three supervised taps, Linux evdev interface 02
reported one press and release. It reported top-row **5** (Linux code 6)
before the change, **A** (code 30) after **Apply to device**, and top-row
**5** after **Discard**. The tap receipts retained no matching raw
interface 01 interrupt samples.

Readbacks on both sides of each tap held the same device lock and USB
generation. While **A** was applied, only Base-layer selector 84 changed.
Its key payload changed from HID usage 34 to usage 4. Every other row and
the entire Hypershift bank matched the original. After Discard all 60
rows matched the original again. An offline review compared the ordered
bank rows and the three evdev captures on the same Linux boot.

| Physical receipt | SHA-256 |
| --- | --- |
| Baseline banks and tap | `bb27a2ea4a2c4e7d5b768989a0053dd56c75d81dfb4393a969bc49834c87d8ab` |
| Edited banks and tap | `08acc80e8b77ebb99fb570f5eb11b0cd9a037f8cf066b9f41d33cf7752c3de53` |
| Restored banks and tap | `fba362a212cef8950c8c0f84d944dbb9641125266af8e97f683fdfe5ea0535c5` |
| Reviewed **5 → A → 5** cycle | `2dd8fb6981e13dafa4c8cac4ca0297866669b9c7e2c75057dc7b616e78e0d3de` |

The native evidence covers the two measured Base-layer changes on the
wired six-button configuration. Other positions and keys have protocol
replay coverage, and the installed Synapse hardware route, device restart
persistence and other transports remain open.

### Review the completed Linux trial

Save one `--verify-normal-tap` receipt at each checkpoint. The expected keys
are 6 at baseline, 7 during the edit, and 6 after restoration. Keep all three
receipts from the same Naga connection and Linux boot.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --review-normal-cycle baseline.json edited.json restored.json
```

The reviewer reads the files offline. It checks the Linux boot ID, device generation,
input timestamps and both complete 30-row banks before and after each tap.
The edited receipt must
change only Normal side button 6, and the final two banks must equal the
original readback. The operator still identifies the tapped physical button
and confirms the active layer at each checkpoint. A separate authorised
reference capture establishes what Synapse changed.

Two getter-only checks on 15 December 2026 confirmed the same 60 rows on a
single connected generation. Side button 6 stored key 6 in both banks. That
preflight included no taps or assignment writes. Its private receipt manifest
SHA-256 is `9b5a1f22db664e1a953bff279a100fd724d633c8681df20eae2e7f034358131a`. The offline review tests
exercise acceptance and reject stale input, incomplete or changed banks
and mismatched generations using synthetic checkpoints.

## Isolated Linux verification

A disposable Linux 6.18.67 QEMU guest used the measured USB report descriptors
through `dummy_hcd.0` and `raw_gadget`. Two runs each delivered a synthetic key
6 on interface 01, key 7 on interface 02, an unexpected key, or duplicate
input across both interfaces. The first two cases produced matching evdev
observations. The latter two failed without a receipt. The gadget rejected
any HID feature request. The acceptance receipt SHA-256 is
`cea858999f9829dee65f8eccbcb5c2bb55994d754f307a82951ee63d69a11673`.
Physical side-button presses, live Synapse layer separation, setting changes
and restoration still require the reference trial.

## Edit, input and restore in one guest

An isolated Linux USB guest combined the feature-gated
[six-button edit and restore](naga-button-assignment.md#six-button-assignment-edit-in-the-usb-lab)
with the evdev observer on the same cabled-device fixture. It reused the
measured HID descriptors, the pinned Synapse setter replay and the earlier
Linux context reads. Independent layer replies and interrupt input came from
the fixture. The Rust session verified the edit, restored the assignment and
opened a fresh session to confirm both layers after restoration.

Two runs produced key 6 at baseline, key 7 after the edited readback, and
key 6 after restoration. Two more runs returned identical feature replies
but emitted key 6 throughout. In those runs the input observer rejected the
edited checkpoint and produced no input receipt. Restoration still completed
and the final key 6 press and release validated. Each run matched all 32
replayed USB exchanges, issued exactly two assignment SETs, and collected
press and release reports from interface 01 at all three checkpoints.

The private receipt SHA-256 is
`f6b9085ac8bb824d164127fec30b461ad0dcf0203a7b0bbaa8b49b486e49202d`.
This verifies the Linux test can distinguish assignment readback from input
delivery. The physical trial still needs a measured Synapse reference session,
independent layer readback and input observations from the mouse.

## Correlate the reference trace with focused input

The published alpha.40 diagnostic read wired firmware 2.1, slot 1, mode
0/0 and plate status 4. Side button 6 returned mode 1 and key 6 for the
Normal, Hypershift and repeated Normal requests. The read-only output
matched the earlier capture, SHA-256
`dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f`.

The private capture checker uses the pinned [Synapse feature logger format
and layer fields](naga-button-assignment.md#device-mode-in-the-assignment-capture).
It pairs six focused browser receipts with the baseline, edited and
restored wire phases. Each browser trial records when the checker was armed
and when the key was pressed and released. A matching phase begins after
both assignment replies and ends before the next write or the closing mode
read. The checker uses the reference guest's observed UTC offset for the
feature log and derives the expected alternate key from its unchanged
assignment. It rejects a stale or wrong key, overlapping receipts and other
assignment writes during the bounded trial.

The checker also rejects an on-board slot selection request that overlaps
the trial, even when the request is refused or a later request returns to
the original slot. The [pinned slot command](naga-onboard-profile-selection.md#recovered-reference-behaviour)
uses `05:04` for selection and `05:84` for independent readback. The trial
still requires the measured slot at baseline and after restoration.
The verification combines the retained dummy-controller assignment and
slot-selection exchanges in a fixture with synthetic logger metadata.
All 23 checks passed, including a request that starts before baseline
and completes inside the trial. A selection entirely after the closing
context stays visible in the receipt. The private evidence receipt in
`naga-remap-slot-boundary.f1GbzP7V` has SHA-256
`d7b298549bde9f85d87ce5072e464f6adc86456911315f0c1045afc1313c7317`.

The replay used the previous lab exchange bytes with synthetic timestamps.
A separate offline Chromium test verified timestamp order and focus loss
with synthetic input. The private evidence in
`naga-remap-window-correlation.EEN18BiG` includes the CLI receipt SHA-256
`f4cad0b94d444ba4a9039560a9e55091f68ce45ac6e9e271f9f42b479ee2dfd4`
and the focused page SHA-256
`457ce11b98881f01971f28b1aa9bbb0aa6f201bf0f3ff2e3d7156ddb9b77feb6`.
The real trial still needs the operator's physical trigger observation,
correlated transport evidence and the identity of the loaded reference
components.

Use the Standard and Hypershift tabs to record which stored assignments
Synapse shows. Observe the actual button held as the layer trigger
independently. The pinned clean tab switch reads the software mapping
list for the selected view and issues no middleware broadcast in the
offline replay. A dirty tab switch opens a save prompt, so record the
resulting save separately if the trial includes one.
[Tab-route evidence](naga-button-assignment.md#what-the-customize-layer-switch-changes)

## Review a capture with shared mode replies

The measured wired firmware `2.1.0.0` returned a shared mode byte for
the individual reads. The bulk getter `02:8e` echoed the requested bank
separately. The maintained offline checker offers a bank readback option
for a trace that contains complete bank captures. It compares all 30
rows in each bank at baseline, after the Normal edit, and after
restoration. It requires the per-button actions to agree with the
requested banks, the other 59 rows to stay the same after the edit, and
all 60 rows to match baseline after restoration.
[Firmware version evidence](naga-extended-firmware.md) ·
[Synapse getter evidence](naga-button-assignment.md#alternate-mapping-getters)

Each checkpoint needs all four pages for both banks, with offsets 0, 9,
18 and 27. Record the individual Normal and Hypershift reads as well as
the full firmware, mode, slot and plate readbacks. Arm the focused input
check after the first complete, correlated readback for that checkpoint.
Collect the Normal and Hypershift taps before the following write or final
mode check. Record the physical layer trigger independently of the focused
receipt. The retained Synapse slot reader uses individual reports, so a
typical Synapse log may lack the bank pages. Keep the command capture and
focused receipts from one device generation and clock.

The private `physical-trial-verifier` evidence contains the CLI replay,
33 passing checks, and retained source hashes. The manifest SHA-256 is
`c9e3cd32a4b9af5da506fda0156d23aad6613976898b2b2c6810e371a4e59355`.
The replay projects the isolated USB guest's exchanges into the pinned
logger format with synthetic time and input receipts. It accepted six
correlated key receipts and rejected a stale edited key even when the
bank readback matched. Physical isolation of an edit between the banks
and physical input on both layers still require the live trial.

## Checking temporary Hypershift provisioning

The physical wired bank snapshot on firmware `2.1.0.0`, mode `0/0`,
slot 1 and plate status 4 contains no function 12 row across its 60
assignments. Normal side button 5, selector 84, currently holds key 5.
The snapshot records onboard storage. Synapse software triggers and
physical Hold behaviour require separate observations.
[Physical bank receipt](naga-button-banks.md#physical-linux-observation)

Pinned Synapse middleware build `2611161215` uses function 12, size 1
and data byte 1 for the recovered onboard Hold write. The REA converter
and encoder evidence is
`ev_83dbcb030c175568741299b9ae96622109337c89c14c59ec0a6e886983a7b260`.
The pinned renderer replay issued that Normal write for selector 84 and
restored it to key 5 with simulated device replies.
[Synapse converter and replay](naga-button-assignment.md#where-the-second-layer-trigger-is-assigned)

The private `trigger-trial-verifier` adds independent bank probes
before temporary Hold provisioning and after its restoration. The verifier
requires the two acknowledged trigger writes, the isolated side-button 6
edit and restore, six focused key receipts, and equality of all 60 original
and final rows. It rejects a successful acknowledgement if the final
bank data still differs. Record the physical Hold press and release
separately. The 53 passing checks and positive and rejected CLI replays
use synthetic timing and input receipts. Their manifest SHA-256 is
`e7123f9b15c7daa19cef33232b313b2d20fd6e5a5b3b035cf3c6902c5a99bfdc`.

## Isolated guest trial with a temporary Hypershift trigger

The bank-verified lab writer can temporarily change Normal side button 5
from key 5 to Hold, then restore key 5. The fixture uses the wired Naga
Pro in slot 1, mode `0/0`, firmware `2.1.0.0`, with the six-button
plate. Provisioning requires the observed key 5 baseline and a complete
bank read without another onboard Hold row. Restoration verifies the
current Hold row before writing key 5. The lab tests compare both outgoing
frames with the pinned Synapse renderer requests.
[Trigger mapping evidence](naga-button-assignment.md#where-the-second-layer-trigger-is-assigned)

Source `15a3a2220ad881352712d7cd7dd253ff22e93079` repeated the four-write trial twice through the
ordinary-user resident and USB worker in an isolated Linux guest. It
assigned Hold, changed Normal side button 6 to key 7, restored side
button 6, then restored side button 5. Each run matched all 237 feature
exchanges. A separate CLI read compared all 60 rows at five checkpoints.
Only the intended rows changed and the final two banks matched the
original two banks byte for byte.

The private guest receipt SHA-256 is
`a326cd2fab7b730caf98e7f759b775c525c744363e7b4ac9f9ab1bc6d249c6a7`.
The guest used the measured USB descriptor and bank rows. The write
acknowledgements and changed readbacks were simulated. Physical trigger
press and release, emitted input and restoration require the live trial.

## Capture and review both layers in one Linux trial

Run the combined preflight before arranging the tap. It checks access to
the two digit-capable evdev interfaces and the measured interrupt hidraw
descriptor on the same cabled mouse. It checks that both evdev interfaces
report all keys released and reads the original button banks while those
nodes are open. It reads no input events and sends only getter requests.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --check-trial-ready > readiness.json
```

The receipt identifies the Linux boot and USB generation and includes the
60-row baseline. A permissions error or a changed device indicates that the
tap capture cannot start on that observed connection.

Two combined checks ran as the desktop user on the same physical wired
Naga Pro generation. Both opened evdev interfaces 01 and 02 and interrupt
hidraw interface 01. Both checks and a separate getter run agreed on all
60 original assignment rows. This establishes access and the baseline for
the tap trial. Private receipt manifest SHA-256
`4f9a3b55682a2f991cd5566d44f89c964fd5200b23b304675045e783cc4c1164`.

The isolated Linux USB guest repeated the successful check twice and
matched 21 getter exchanges each time. The same guest refused access when
either interrupt hidraw or evdev interface 02 was restricted. Both
refusals occurred before any feature request. Private guest receipt
SHA-256 `9fe8d52111209d346ebf74dbbfc39c86901cce059d3ce8db1c8d6de67d3f67cb`.

The read-only `--check-trigger-baseline` command checks both complete banks
before provisioning Hold and after restoring it. It requires key 5 on Normal
side button 5, key 6 on side button 6 in both banks and no stored Hold action.
It records the Linux boot ID, wired control generation, bank rows and
monotonic observation time.

At each authorised checkpoint with Hold already assigned, use
`--verify-layer-pair`. This requires one Hold on Normal side button 5 and
keys 6 and 6 on side button 6 before the edit, 7 and 6 while the Normal edit
is applied, and 6 and 6 after that edit is restored. The command keeps one
device lock over both input windows and both bank reads. Follow the first
prompt with side button 5 released. At the second prompt, hold side button
5, tap side button 6, then release side button 5. The operator confirms the
physical trigger press and release. The receipt observes the key output in
those two ordered windows.

```sh
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --check-trigger-baseline > initial.json
# After authorised Hold provisioning
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --verify-layer-pair 6 > baseline.json
# After the authorised Normal side button 6 edit
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --verify-layer-pair 7 > edited.json
# After restoring Normal side button 6
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --verify-layer-pair 6 > restored.json
# After restoring Normal side button 5
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --check-trigger-baseline > final.json
cargo run --locked -p razinux-platform --example naga_side_button_input -- \
  --review-trigger-cycle initial.json baseline.json edited.json restored.json final.json
```

The offline review requires all five checkpoints from the same Linux boot
and wired generation. It compares all 60 rows at every checkpoint, including
the Hold row and the isolated Normal-side edit, then requires exact equality
between the initial and final banks. During the edited capture the expected
Normal output is key 7 and the Hypershift output is key 6. The review also
checks that the six taps occurred in order and that each pair is bracketed
by equal bank reads. The [separate Synapse reference capture](#correlate-the-reference-trace-with-focused-input)
records vendor writes. The Linux reviewer checks readback and input.

The Hold row and slot limits use the [pinned REA and renderer evidence
above](#checking-temporary-hypershift-provisioning). Two fresh getter-only
checks on the connected wired Naga Pro confirmed the required starting
assignments and equal banks on one generation. They captured no input and
made no changes to the mouse.

The disposable Linux USB guest used the previously measured descriptors and
bank seed. Two full cycles each matched 168 getter exchanges, captured six
synthetic taps and accepted restoration of all 60 rows. Two runs refused
stale Hypershift output. Two more refused an unrelated bank change after
both inputs arrived. The guest simulated Hold and the edit in its getter
replies. The physical change, layer activation, input and restoration still
require the authorised trial.

Private guest receipt SHA-256 `f10ca192845c78ff877bb69a5ac951e873961732f1bb02fcebdd3056eab8c9c2`.
Private physical preflight receipt SHA-256 `58a7ca2184ad55ae27d296ab32b2788fca4d6c37635b2222ec87f7359c33a9ec`.
