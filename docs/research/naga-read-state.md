# Naga Pro read-only state observations

Alpha.8 carries seven additional getters through the existing
isolated ordinary-user worker and `naga-status`. Physical settings, mode changes
and GUI controls are outside this increment. Published alpha.7 retains the older
five-getter diagnostic.

## Recovered contracts

The contracts reuse REA6.7.0 middleware evidence
`ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`.
The selected `7846.f61ac09d901526264e32.js` SHA-256 is
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`;
main SHA-256 is
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.
The selected Naga classes inherit these getters. Static analysis does not prove
stable receiver/child identity or the full setup lifecycle. That lifecycle can
write Driver_Mode, so it was not used as a read-only template.

| Getter | Header [size, class, command] | Retained observation |
| --- | --- | --- |
| Serial | [22,0,0x82] | All22 raw bytes; printable ASCII is display only |
| Edition | [3,0,0x86] | Raw layout, edition and firmware-ID bytes |
| Sideplate | [1,0,0xb9] | Raw status; no capability or button-map inference |
| Active profile | [1,5,0x84] | Raw onboard ID, separate from software GUIDs |
| Profile count | [1,5,0x80] | Raw count from its own reply |
| Profile list | [80,5,0x81] | Reported total and every available following byte |
| Normal stage bank | [80,4,0x86], request byte0=1 | Class, active rank, advertised rows, raw IDs/axes and padding size |

## Direct Linux measurement

On 2026-12-09 an independent private collector sent these recovered getter frames
to the actual USB1532:0090 control interface0 as UID1000. The collector acquired
the same advisory lock as Rust, checked the opened kernel HID identity, and
pinned the device-node and sysfs generation before, during and after capture.
Its owned process exited0 and was reaped. Nine requests, including mode queries
before and after, each received one successful correlated91-byte feature reply.
Raw packets, including the serial, remain private.

An independent offline pass checked all request headers, zero-fill/selector,
report prefix, lengths, checksums, transaction/class/command correlation,
success statuses, timestamps, collector source hash and unchanged generation.
This verifies the retained capture rather than rerunning the producer.

| Field | Measured value |
| --- | --- |
| Firmware from the existing Rust diagnostic | Major/minor2.1 |
| Device mode before/after | 0, parameter0 in both replies |
| Current class0 axes from existing Rust diagnostic | X=1800,Y=1800,Z=0 |
| Global/profile1 polling from existing Rust diagnostic | 500Hz/500Hz |
| Edition | Layout0, edition0, firmware ID0 |
| Sideplate | Raw status4 |
| Active onboard profile ID | 1 |
| Profile count | 1 |
| Profile list | Declared total5; only one returned ID:1 |
| Class1 stages | Active rank3, count5; IDs1..5, equal X/Y400,800,1600,3200,6400; all Z0 |
| Stage reply | Declared80-byte payload;42 zero padding bytes after five rows |

The class1 getter succeeded in this observed mode0 session without changing
mode. This does not establish mode requirements for writes or other firmware.
Current class0 axes1800 differ from the class1 row with raw ID3, whose axes are
1600. Raw active3, row ID, row order and visible UI selection have not been
correlated; this does not establish a selected stage or instantaneous sensor
DPI. Neither value is filled from the other or from saved desktop intent.

The expanded production Rust CLI was then built and run once on the same
pinned generation as UID1000. The additional getter values, five stage rows and
incomplete list matched the independent nine-packet capture; both mode replies remained0. Firmware, class0
DPI and polling values came from the separate existing diagnostic.
Its display serial also matched the independently captured raw serial's filtered
text. The binary and relevant source files were hashed before this run, and the
source hashes remained unchanged afterward. The raw serial is not published.

## The short profile list

The reference decoder treats byte0 as a total and slices at most that many
following bytes. The measured reply declared a two-byte payload `05 01`.
Consequently it cannot supply five IDs. The separate count getter returned1;
that does not explain whether5 represents a device capacity, an unusual firmware
layout or another condition. Those interpretations remain assumptions.

Rust keeps reported total5 and returned bytes[1]. `ids()` exposes the available
declared prefix; `is_complete()` means only that enough bytes arrived for the
reported total. The diagnostic prints **incomplete** for this reply. It neither
manufactures IDs2..5 nor calls the list a complete physical profile inventory.
Unknown/raw ID values are preserved rather than matched to a software GUID.

## Validation and acceptance limits

Fixed replies require their measured/recovered sizes; the list requires1..80
payload bytes and retains a short declared list. The existing stage decoder
requires class1, a complete bounded row bank, valid active rank and zero trailing
padding. These are explicit validation policies, not universal firmware laws.
Typed worker replies also validate the bank's structural bounds, and nested
unknown fields are rejected. Serial text filtering drops nonprintable bytes
anywhere, including NUL, while retaining the original bytes. Empty text remains
empty and is not replaced with a storage placeholder.

At `c95f4fa`, all 515 ordinary workspace tests, formatting, strict Clippy and
the locked build passed for this read-state increment. Alpha.8 subsequently
passed 516 tests, including its new release-acceptance guard. Tests use the actual stage/list layouts and explicitly synthetic malformed,
unknown-value and serial-display cases. They never open hardware. Worker pipe
fixtures exercise typed response transfer and invalidate the session after a
malformed bank without replay. Physical observations are separate measurements,
not ordinary test coverage.

These reads do not verify cross-transport serial meaning, stable child identity,
physical capabilities, software/onboard profile mapping, mode transitions,
setting writes, persistence or reconnect behavior. No Rust physical setting has
been written. Full device and Synapse compatibility remains open.

## Published alpha.10 recheck

On2026-12-10 the actual downloaded public alpha.10 CLI completed one ordinary-user
`naga-status` run on the connected USB1532:0090 and exited0. Firmware2.1, mode0
parameter0 before/after, class0 axes1800/1800/0, both polling replies500Hz,
class1 active3/count5 and the short profile list5/[1] agree with the earlier
observations. The actual executable hash and private output are retained in
`naga-alpha10-live-read-1796900896299499878`; serial data is not published.
This is a read-only application observation, not a hardware test or setting write.
Class0 axes and the class1 stage bank remain separate values.

## Cabled Naga Pro on USB `1532:008f`

On 2026-12-10 Linux enumerated four HID interfaces under one USB parent for
the cabled mouse. The installed alpha.12 `naga-status` ran as the desktop user
on interface 0. Its executable SHA-256 was
`be0b05b66c4392b00bbcea86da058c033a428d5716269a21b1ec48707db12560`. The diagnostic exited successfully and the
observed USB parent generation and HID interface paths matched before and after.

| Getter | Wired observation |
| --- | --- |
| Firmware and mode | Firmware 2.1. Both mode reads returned 0 with parameter 0. |
| Class 0 axes | X=1800, Y=1800, Z=0 |
| Class 1 bank | Raw active 3. Five rows with IDs 1–5, equal X/Y of 400, 800, 1600, 3200 and 6400 respectively, and Z=0 throughout. |
| Polling | Global and profile 1 both reported 500 Hz. |
| Edition and sideplate | Layout 0, edition 0, firmware ID 0, sideplate status 4. |
| Onboard profiles | Active ID 1. Count reply 1. List reply declared 5 and returned only ID 1. |

An independent collector then took the ordinary-user device lock, checked the
open HID identity and sent nine getter requests on the wired interface.
Each received one correlated 91-byte feature reply with a valid checksum and
success status. Decoding the complete class 1 reply reproduced all five Rust
rows, raw active 3 and 42 trailing zero bytes. Both mode replies were identical.
The selected Synapse UI stage and the result of a DPI write on the wired mouse
still require measurement.

## Native Gear readout

In the development build **Gear → Read sensitivity stages** starts one bounded
read for the selected Naga connection. The resident resolves the card's handle,
binds interface 0 under the same kernel USB parent and takes the ordinary-user
device lock. It reads firmware, mode, the complete class 1 bank and mode again.
The readout currently requires firmware 2.1 and mode 0 with parameter 0.

The production GUI was run on a private X11 display with its own resident socket
and workspace. Clicking the wired mouse's card displayed IDs 1–5, each X/Y
pair from the independent packet capture, Z=0 and the raw active field of 3.
Holding the normal desktop diagnostic lock made the same action report a busy
mouse. This GUI measurement covers the cabled connection. The receiver has
independent getter evidence. [Gear screenshot](../images/development/wired-naga-sensitivity.png)

## First normal DPI control: reference preparation

Further inspection of the same pinned middleware distinguishes normal
Performance edits from temporary clutch settings. Module 85191, normal runner
`et`, selects class 1 bank SET `04:06` followed by bank GET `04:86`. Its `xe`
conversion sends visible row IDs starting at zero, selected visible rank plus
one, and Z=0. Module 87969 contains the corresponding bank encoder, getter and
decoder. These are recovered static facts tied to the chunk/main hashes and REA
evidence above. The observed getter instead returned IDs 1–5. Their physical
write/readback relationship and correspondence to the selected UI stage still
need a paired reference observation.

The retained Performance screenshot from the receiver session on 2026-12-08
shows stage 3 highlighted at 1600 and the 1000 Hz polling option outlined.
The wired Linux diagnostic later returned 500 Hz. These two observations
cannot establish the present selection or axis mode on the wired mouse.
The screenshot SHA-256 is
`979e69911f12fa302c6b42fa989699b2ebed244c5ca2fff5a11cff42316ea2e3`.

In UI build 2610141010, clicking a stage number selects that stage. Clicking
its numeric DPI value focuses a separate input. Module 44230 submits the value
when the input loses focus. Both Enter and Escape move focus to the wrapper in
the recovered stage input path. An experiment needs to observe the transaction
at that point before attempting any additional action. Source ranges
[233010,234990) and [5036473,5037792) are UTF-16 offsets in
`main.060d6222.js`, SHA-256
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
REA evidence is
`ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c`.
Whether the installed Synapse session loads these exact bytes remains open.

We also executed the pinned numeric component and the full stage row in an
offline Chromium 158 renderer. The fixture supplied five visible, coupled rows
and selected row 3. Clicking its numeric field selected the four digits of 1600.
Typing 1650 produced zero parent changes. Enter, Escape and an outside click
each produced one complete bank callback on loss of focus in separate runs.
Only row 3 changed, to 1650 on both axes, and the active argument stayed 3.
All six cases agreed across the component and the full-row runs.

The renderer used the React, ReactDOM and ReactRedux assets referenced by the
vendor index. React reported 18.2.0. The ReactDOM asset served under the
18.2.0 path reported `18.2.0-next-9e3b772b8-20220608`. The stage list received
fixture state, and the callback terminated in the harness. A live Synapse run
must still establish which reports it sends and what the device returns.

We passed the browser's edited row data to the pinned middleware conversion,
normal runner, setter, getter and decoder. The bridge supplied a synthetic
successful write acknowledgement, followed by a separate bank reply. With the
same transaction IDs, the compiled Rust encoder and vendor middleware produced
identical 90-byte SET and GET bodies. Neither encoder sent them to a device.

| Bank supplied by the offline bridge | Vendor runner | Rust readback check |
| --- | --- | --- |
| Original measured bank with 1600 in row 3 | Rejected | Rejected |
| Synthetic bank with row 3 changed to 1650/1650 | Accepted | Accepted |
| Synthetic bank with an unexpected change to row 4's X value | Rejected | Rejected |
| Synthetic bank with the requested axes but active field 4 instead of 3 | Accepted | Rejected |

The [replay fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-stage-edit.json)
retains the middleware’s 90-byte SET, the wired GET and its 91-byte baseline
reply, and the three synthetic comparison replies. Run
`cargo test -p razinux-protocol --test naga_read_state wired_stage_edit` to
compare the Rust encoder and decoder with these exact bytes offline.

The last case shows why Razinux also compares the active field. The independent
physical GET establishes the baseline. Only a separate physical measurement
can establish the device's response after a write.

The retained class 0 SET `04:05` caller is temporary clutch. Its getter's
1800/1800 axes cannot substitute for a normal stage-bank baseline or establish
instantaneous sensor DPI. Rust's first normal control must preserve the complete
observed bank, stage count and selection, then independently read the bank after
an explicit Apply. A transport completion or protocol ACK alone is insufficient.

The installed alpha.12 diagnostic repeated the same read-only firmware 2.1,
mode 0, class 0 axes and five-row bank observation on 2026-12-10. No setting was
written. Preparation of the current Windows app's built-in protocol logger
failed before USB attachment; the temporary access grant was revoked and the
normal app/log state restored. Neither this preparation nor the static assets
proves that the current Naga UI executed the retained JavaScript. The normal
DPI setter and physical GUI Apply acceptance remain open.
