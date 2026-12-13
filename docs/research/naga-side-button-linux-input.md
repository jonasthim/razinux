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
