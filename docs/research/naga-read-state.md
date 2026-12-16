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


## On-board profiles through the USB receiver

The Device page offers **Read on-board slots** for the linked Naga Pro USB
receiver `1532:0090`. It shows the occupied count, active profile ID and
returned profile IDs. The reported list header stays visible in the
tooltip. Capacity remains unavailable over the receiver and the count is
shown on its own. The wired read continues to use its separately measured
capacity getter.

REA 6.7.0 evidence
`ev_b834b878ef9e18a80165f0218d4765f976a278fda4d3c3b23d81c50e4736197e`
covers the three profile getter bodies in chunk 7846, Naga middleware
build 2611161215. Its SHA-256 is
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The active-profile body is in [2039738,2039961), the count in
[2037161,2037472) and the ID list in [2037472,2037822). The pinned code in
a sandboxed Chromium receiver context generated the same three requests
as the original Linux capture. Its decoders returned active ID 1,
occupied count 1 and a list with header 5 and IDs [1].

The Rust read checks the active mouse link before and after the batch,
holds the same Linux USB generation and rechecks mode and active ID. Three
Linux guest cases exercised the resident and isolated HID worker over
`dummy_hcd.0` using the captured receiver descriptor and replies assembled
from the two earlier receiver observations. The linked case returned all
three fields after nine getter exchanges. The idle case stopped after the
link check. The link-loss fixture changed the final link reply and
discarded the data. A 1280 × 800 desktop regression shows **1 used** and the
two ID rows, then clears the readout when revisiting Device. On the host,
the current receiver reported an idle link. The wired mouse still returned
one occupied profile and five maximum slots in its source-built CLI read.

| Private evidence | SHA-256 |
| --- | --- |
| Earlier physical receiver profile reads | `adeee6b58005cff17efec1f8c2cb32355bef241ac09e715c7aa977b2d7475b30` |
| Earlier receiver link and context capture | `60d7a3fb0d0423b03af09b7f7c7590d2cd7bebd785857f19b9389ac24175b871` |
| Pinned receiver replay in `naga-receiver-onboard-current` | `bd463e180c209848f32b7fa44bce10ad99a2c08342211e1581cc9de421898c12` |
| Linux guest acceptance in `naga-receiver-onboard-current` | `a3f6c5e924da09d6de9d964fdb0130ee4b6660036c805a9701d25c7509134d32` |

## The short profile list

The reference decoder treats byte 0 as a total and slices at most that many
following bytes. The measured reply declared a two-byte payload `05 01`.
The separate count getter returned 1. A later capacity query on the wired
device returned 5, which matches the list's first byte in this observation.
The measurements do not establish how the list reports sparse slots or how
visible slots map to hardware IDs. [Wired capacity readout](#wired-onboard-profile-capacity)

Rust keeps reported total5 and returned bytes[1]. `ids()` exposes the available
declared prefix; `is_complete()` means only that enough bytes arrived for the
reported total. The diagnostic prints **incomplete** for this reply. It neither
manufactures IDs2..5 nor calls the list a complete physical profile inventory.
Unknown/raw ID values are preserved rather than matched to a software GUID.

## Wired onboard profile capacity

The independent Linux capture selected wired USB `1532:008f`, interface 0,
and matched the endpoint generation before and after the batch. Firmware 2.1,
mode/parameter `00 00` and active profile 1 passed the context checks. Eight
getter exchanges returned:

| Getter | Class and command | Payload |
| --- | --- | --- |
| Current profile count | `05:80` | `01` |
| Profile ID list | `05:81` | `05 01` |
| Maximum profile capacity | `05:8a` | `05` |

REA 6.7.0 evidence
`ev_287a8e9a6493d23db51a1e5d4c3d77b4cf45d21143b2fd035195204de692595b`
locates the four base profile getters in Naga middleware module 87969,
build 2611161215, chunk SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The half-open UTF-16 ranges for capacity, count and list are
`[2036835,2037161)`, `[2037161,2037472)` and `[2037472,2037822)`.
The final expression in capacity header binding `si` `[1956955,1957035)`
selects `[1,5,138]`.

The pinned transport and getters ran in sandboxed Chromium with the
unmodified physical replies. The complete logical requests matched the
Linux capture, and the decoders returned `maxProfilesSupported: 5`,
`numOfProfiles: 1` and `total: 5, idList: [1]`. The Linux capture SHA-256
is `8ae956673026d7e1fe098a5ecba48d65cee3fd8e4b95f46d3d1ea9e68d8df412`.
The browser replay SHA-256 is
`a277500dca1c7ae4c8cc243128ee06646062d82d36e323187cbffe2eb09b6e0f`.
The private evidence is in `naga-onboard-profile-read-current`.

The `naga-onboard-status` CLI reads and labels the active ID, count, raw
list and capacity separately. It checks the measured context before the read
and rechecks mode and active ID before printing those observations. The
profile ID list stays incomplete because only one of its five reported
entries arrived. The source-built CLI returned the same values through the
normal isolated device worker on the physical mouse. The private acceptance
receipt SHA-256 is
`07b13ab06a8c7660afdca4926099b91db5c78809b63b1f2f2bb0839eeab1c509`.

The resident's typed onboard read uses the same getter sequence and context
checks as the CLI. An explicit request selects the current wired USB
connection, and the isolated worker rechecks that generation during the read.
The peer that starts the read owns its result. The response preserves the
active ID, count, capacity and declared list with its raw bytes independently.
An unprivileged resident in a QEMU Linux guest reproduced the eight captured
getter exchanges through `dummy_hcd` and `raw_gadget`. With a simulated
change in the final active-ID reply, it discarded the result after the seventh
getter. It rejected the receiver before sending a report. The replay receipt
in `naga-onboard-resident-current` has SHA-256
`331f0060201eefd359cd8954118c3e2df3ab985289773370ac37f847a3f305c5`.

The wired Naga Device tab shows the observed count and capacity after
**Read on-board slots**. In the 1280 × 800 Linux guest, the desktop showed
**1 of 5 used** and **Partial**. It cleared the readout when revisiting the
page and offered no on-board action for the receiver. The USB trace contained
eight getter exchanges in the wired scenario and zero receiver reports. The
desktop replay receipt in `naga-onboard-desktop-current` has SHA-256
`e29a335a56d0e48753412223058e21cd178e3496d73f1b91afb8bda769edd888`.

### Active and reported profile IDs in Device

REA 6.7.0 inspected the pinned middleware build 2611161215 profile reader
and decoder. In chunk 7303, SHA-256
`eb58dfa5b7c61795c18ba03b938a02c5b80e0e0ada399753d97c84faddcbabca`,
UTF-16 range [5777,6568) builds profile records by the separate profile count
and accesses the returned ID array. Chunk 7846, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`,
range [2037472,2037822) reads the list header and slices only the available
bytes. Evidence `ev_c269181bdc33fae182eecac28692418fcf7630e24bb706578f5969294470b329`
covers the bounded projections.

The isolated consumer replay took the earlier physical getter payloads as
inputs. The separate count was 1, the list header was 5, and the returned
ID array contained 1. The recovered reader constructed one record with ID 1.
The current ordinary-user Linux CLI repeated the wired observation with
active ID 1, one occupied profile and five maximum slots. The list still
returned ID 1 with header 5. The header's general meaning across firmware,
multiple profiles and sparse IDs remains open.

The Device page shows the occupied count and capacity, the active profile ID
and the returned profile IDs in separate Information rows after **Read
on-board slots**. The button tooltip retains the raw list header and returned
count. The desktop regression verifies the measured list shape and clears
the information when reopening the Device page.

| Private evidence in `naga-onboard-details-current` | SHA-256 |
| --- | --- |
| Pinned profile consumer replay | `ba99bbbf31294f49c13756b7a436e26e1a6d39ece3a2f3d040740d90af2f071a` |
| Current wired Linux readout | `f210d231c7013289a4c7ea4bd631159be7f345294549b390d2549a9391c84552` |
| Wired Device page at 1280 × 800 | `ef48767e64324deac0d62b1526df7fe9203cfa15abd2188f05b916ee662bb0e0` |

### Names for additional on-board profiles

The pinned product 143 middleware build 2611161215 leaves the first profile
record's name untouched and reads names for subsequent entries in the reported
list. REA examined that loop in chunk 7303, module 77303 [5558,7898),
SHA-256 `eb58dfa5b7c61795c18ba03b938a02c5b80e0e0ada399753d97c84faddcbabca`.
The fragment request builder and decoder are in chunk 7846, module 87969
[2037822,2038467). Its name structure reader is in module 48825
[880287,882306). The chunk SHA-256 is
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
REA 6.7.0 recorded these boundaries as
`ev_68b9b78ce856cdfd9ce1fbd7c71de1ab0db19216948e300de95bf0b5d5428e00`.

The current wired Naga Pro again returned active ID 1, one occupied slot and
capacity five. The cabled mouse and idle receiver were observed separately.
An isolated Chromium run fed the measured list shape to the pinned loader.
It made three inventory reads and issued no name request. With the synthetic
lists `[1, 4]` and `[4, 1]`, the loader issued four `05:88` requests for the
second entry in each case.

The requests used offsets 0, 64, 128 and 192. Their declared payload lengths
were 69, 69, 69 and 63, including five header bytes. The two size bytes in
each request were zero. The bridge supplied a synthetic 250-byte record and
the loader decoded the UTF-8 name from byte 16 through the first terminator
in the following 100-byte field. An independent verifier checked reply shape,
class, command, transaction, checksum, selected slot and offset for each
fragment.

This identifies why reading an on-board profile name requires a device with
an additional occupied slot. A physical acceptance trial needs to correlate
that slot and all fragments while the connection and active profile remain
stable. The current evidence supports the on-board ID display. Physical name
readback and editing remain open. The [shared metadata reader](profile-metadata-transport.md)
matches the Naga and Huntsman renderer captures and retains all 250 bytes.

| Private evidence in `naga-profile-name-reference-current` | SHA-256 |
| --- | --- |
| Current wired Linux readout | `f210d231c7013289a4c7ea4bd631159be7f345294549b390d2549a9391c84552` |
| Pinned renderer replay | `aaf9330b7972fe4babd6b9907925fcd142087470c8197213d9dd48193ca68977` |
| Independent frame verifier | `e1faf09d94f36ef0c942e299444bdd80cf5e92ed9e9f2ca3d1c0168c31c7d772` |

### Active profile selection reference

REA evidence
`ev_07cdd1eb6daaeea6ef3124af094307336196f299c651345c56fbbcc363201237`
covers the active-profile functions in the same pinned middleware chunk
7846. The descriptor range [1956642,1956724) and wire methods
[2039738,2040306) identify a one-byte profile selection at class
`05`, command `04`, and the separate active-profile getter at `05:84`.
The decoder [1957495,1957590) reads the returned profile ID from a
successful nonempty response. The cache method [99495,99679) accepts the
new requested ID on success status.

An inert replay of those exact functions staged profile ID 2 from fixture
profile 1. The recovered cache adopted ID 2 when the command succeeded,
including when a separate getter still returned ID 1 and when the command
acknowledgement carried no payload. A rejected setter kept the previous
cached ID. This is measured behaviour of the pinned JavaScript with
synthetic replies. The physical Linux observation above exercised only
the getter and returned ID 1.

Selection needs an independently observed change and restore on a device
with more than one occupied profile. Slot editing, mapping a physical ID
to a desktop profile and receiver or other firmware support remain open.
The private selection replay SHA-256 is
`9a0e1b38e8d9aa30cf894138119ba7eda1fe0074c2c100d00d27577cf6d6090c`
in `naga-onboard-details-current`.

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
mode 0, class 0 axes and five-row bank observation on 2026-12-10.

The original logger preparation stopped before USB attachment because it
sent an empty baseline array through the PowerShell pipeline. That provided
no JSON text for UTF-8 encoding. The corrected serializer passes the value
as an explicit input object and handles null explicitly. A Windows
software-only test armed and restored the App Engine 4.0.896 logger (engine
SHA-256 `a66a5e3755f4d2520f03e1a63753796cc57f07bacd129e5bec3bec261ae2e447`).
The independent observer timed out in that run. A separate capture run
completed its runtime checks with insufficient time left in its lease to
attach. A later handoff stopped before attachment when VirtualBox could
not uniquely match the USB proxy. [PowerShell 5.1 ConvertTo-Json](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/convertto-json?view=powershell-5.1)

An isolated Linux PowerShell 7.5.8 replay reproduced the old failure and
verified that the corrected function preserves empty and populated arrays,
records, null and exclusive file creation. The result SHA-256 is
`30afeb324e94301ef296882641a1ba3214b6e185ba82db7e42adce0e43862b2c`.
These runs establish logger preparation behavior. The normal DPI setter and
physical GUI Apply still require a device capture and restoration readback.

## Replay of the Rust edit and restore transaction

The candidate transaction in
[`wired_edit.rs`](../../crates/razinux-protocol/src/naga_pro/wired_edit.rs)
uses the pinned normal class 1 runner and the captured wired GETs above.
The first supported draft covers the active row of a five-stage coupled
bank. It preserves the selection, stage IDs and the other four values.
A fresh firmware 2.1, mode/parameter 0/0 and full-bank read must agree with
the draft baseline before the transaction attempts its SET. It rechecks mode
before the SET and after the independent full-bank readback.

The replay tests exercise both edit and restore. With the transaction counter
aligned, the Rust SET and GET bodies match the full vendor requests. For
restore, the pinned middleware received the original 1600/1600 value from the
captured baseline with the other four rows intact. Its isolated bridge
returned a synthetic acknowledgement. The runner rejected a synthetic
1650/1650 readback and completed when the bridge replayed the older measured
1600/1600 reply. Those two cases do not establish physical restoration.
The independent restore experiment is retained in `offline-restoration`
under the wired evidence directory. Its result has SHA-256
`83ec1c2ac23590f92287a1aa62201495b08f21c3f9d1964928485b932c00d51b`.

The replay fixture retains the physical firmware, mode and class 1 replies.
The firmware and mode replies are from the six-exchange capture identified in
[Naga polling](naga-polling.md). The SET acknowledgements and edited replies
are simulated. The tests verify that a stale baseline or a changed mode
prevents a SET. A lost, rejected or miscorrelated acknowledgement leaves the
write unconfirmed. So do a stale readback, a changed active row, a change to
another stage, or a readback failure. The transaction issues one SET per
attempt. A caller needs a fresh observation before offering a retry.

Run `cargo test -p razinux-protocol --test naga_wired_edit` to replay the
transaction without a device.

## Linux USB replay

The wired Naga control interface `1532:008f` exposed a 94-byte report descriptor
in sysfs with one unnumbered 90-byte feature report. Its SHA-256 was
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
A disposable Linux 6.18.67 QEMU guest used that descriptor on a simulated
full-speed USB interface 0. The guest enumerated it through `dummy_hcd`,
`usbhid`, and `hidraw`. An ordinary-user Rust client read the baseline using
`DiagnosticSession`, then exercised the candidate transaction using the
shipping `transport25::exchange` with hidapi 2.6.7 and the per-device advisory
lock. The fixture used no physical USB passthrough. [Linux USB Raw Gadget](https://docs.kernel.org/usb/raw-gadget.html)

| Guest scenario | Result observed on the USB control endpoint |
| --- | --- |
| Edit 1600 → 1650 and restore 1600 | Exactly two DPI SET reports, one per transaction. A Busy reply caused one extra IN and no additional OUT. Full-bank readback matched the edited bank and the original bank after restoration. A fresh diagnostic session also read the original bank. |
| Changed baseline | The Rust transaction rejected the newer bank before emitting a DPI SET. |
| Successful acknowledgement with the wrong active stage | Exactly one DPI SET. The transaction returned an unconfirmed outcome after checking the whole bank. |
| USB removal immediately after the SET reached the endpoint | Exactly one DPI SET and no correlated reply. Linux removed the interface and the transaction returned an unconfirmed outcome. |

The endpoint trace matched the retained REA middleware's SET and GET bytes
after adjusting the transaction counter. Firmware, mode and baseline replies
replay physical measurements. The gadget synthesizes SET acknowledgements,
edited replies and the fault scenarios. All four guest processes shut down
normally and removed the synthetic interface. The private evidence
`naga-wired-kernel-replay-current` includes the descriptor, build and launch
inputs, kernel traces and independent verifier. The acceptance record
SHA-256 is `90154d62abd1288bed35128a1c1258c62ec6244a7987355ad199205697a36424`.
This verifies the candidate through the Linux transport. Physical Synapse
edit and restoration, independent Linux device readback and native resident
and GUI Apply remain open.

### Locked HID session

The `naga-dpi-write-lab` feature lets the test guest call the candidate edit
through [DiagnosticSession](../../crates/razinux-platform/src/hid/wired_dpi.rs).
The session owns one pinned handle, transaction counter and advisory lock
across the entire edit and its readback. The platform checks the expected USB
parent generation before and after each exchange. If an admitted transaction
fails, the session rejects subsequent queries and edits. The lock remains
held until the session closes, so a new attempt starts with a new session and
a fresh observation. The default CLI and GUI builds exclude the lab feature.

REA 6.7.0 reanalysed the pinned middleware chunk from build 2611161215,
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`
and evidence ID
`ev_d0d25bcb7f3eda223a11529fdb10b4edb9e9c3a93845362884efc9d7f2d218ba`.
The isolated runtime executed the same normal `et` runner and
`Ml.setDPIStages` and `Ml.getDPIStages` source ranges described above.
It reproduced the command bytes and the vendor comparison's acceptance of a
wrong active stage. The runtime record SHA-256 is
`e825ae679b0d678ca41f683b7302e915fd064e919c217c139d2888bccffcf441`.
This is offline execution, with measured baseline bytes and synthetic
acknowledgements and changed readbacks.

The locked-session guest repeated the four Linux USB cases above. Two more
cases supplied a mismatched USB parent and a device advertising the receiver
PID `0090`. Both failed before the Apply transaction sent a report. The
receiver case reuses the wired descriptor to test admission only. The guest
confirmed that a second lock attempt failed until the first session closed
and that uncertain results produced no automatic retry. All six guests
exited cleanly. The private evidence `naga-wired-session-apply-current`
binds the runs to platform source `1c35aca`; the acceptance record SHA-256 is
`6a69310fd12f38b684f33c362bf7beee033fe4a32753014e567a865409af9dc8`.

### Split-axis bank replacement

The offline runner used the pinned Synapse 4 middleware build 2611161215,
chunk SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`
and REA evidence
`ev_d0d25bcb7f3eda223a11529fdb10b4edb9e9c3a93845362884efc9d7f2d218ba`.
It executed the retained `xe` conversion [1510803,1511205), the normal
`et` runner [1522567,1524096), and the class-1 getter and setter
[2007042,2007387) and [2007387,2008122). The input included separate X and Y
values and every row count from one through five. Synapse emitted one
`04:06` SET followed by the same `04:86` GET. Each SET carried the new
active rank, row count, zero-based IDs, independent X and Y values and
zero Z.

The Rust lab uses the measured firmware 2.1, mode 0/0 observation and a
complete fresh baseline comparison before one SET. It verifies the returned
count, active rank, one-based IDs, both axes and Z values. The protocol
regression matches each 90-byte request to the pinned runner and replays
restoration to the measured five-row bank. The reference bridge and Rust
replay used synthetic acknowledgement and changed reply bytes. The
full-bank edit remains available only through the existing simulated USB
controller gate. Physical application and restoration remain open.

The private replay in `verified-wired-split-dpi.xHBTeVEh` has SHA-256
`4042b4f713a6fbf7ea86d13c76ac09836b25f5e5cb80df20d9417ed47fc2dbcb`.

### Isolated device worker

The lab feature routes one candidate edit through the existing private
device worker. The worker binds the expected USB generation and returns
a verified whole bank, a stale-baseline result, a failure before any SET,
or an unconfirmed outcome. The tagged response belongs to the same worker
request and the worker exits after replying. A default-build test confirms
the lab operation is unknown outside the feature.

The Linux guest repeated the six session cases through the compiled
`razinux` worker and checked two additional cases. A second owner holding
the device lock prevented the worker from starting the transaction. In the
deadline case the USB endpoint received one SET and held its response until
the test client timed out. The pending ioctl kept both the worker slot and
the advisory lock occupied. Once the endpoint completed the transfer, the
worker exited and the lock became available. The late acknowledgement did
not confirm the timed-out request and no second SET was sent. A fresh
diagnostic read then observed the edited synthetic bank.

The private evidence `naga-wired-device-worker-current` binds all eight
guest runs to worker source `dd4945f`. The acceptance record SHA-256 is
`c9eb7aa9e32f58d0183220d570047224b9409944358afd2308375bedbed99bef`.
The guest client exercised the private worker exchange directly. The
physical edit, readback and restoration still need independent validation.

### Resident session replay

The lab feature routes an explicit DPI Apply through the ordinary per-user
Unix socket and the isolated worker. The request names the observed USB
connection and supplies the baseline bank and one target DPI. The resident
assigns a job to that peer and checks the USB generation before reporting a
result. The resident and client both check that a verified bank agrees with
the requested edit. The native lab provider admits only the simulated
`dummy_hcd.0` USB controller. Default builds exclude that operation.

Six disposable Linux guests ran the actual resident and a Rust session
client. The normal case covered inventory, the normal DPI read including
the sampled profile 1 polling rate, Apply, restoration and a fresh read.
A stale draft produced zero DPI SET reports, the receiver was refused,
and matching axes with a different active stage remained unconfirmed.

After a client disconnected during the simulated USB write, the resident
retired its operation. A second peer's Apply was refused before writing
while the kernel still held the earlier worker slot and device lock. The
deadline case explicitly returned an unconfirmed outcome under the same
conditions. Each case received a late acknowledgement and a new read then
observed the edited synthetic bank. The endpoint recorded one DPI SET in
each case. No retry or restoration was inferred from the missing result.

The private evidence `naga-wired-resident-apply-current` binds the six guest
runs to source `d16faa2`. Acceptance record SHA-256
`e0d70409331ea2ffde97277825ca8c3ae6e9057167c2e168bcb77faa36cfb5fa`.
These runs cover the resident path with simulated firmware on the measured
descriptor. Physical edit, readback and restoration remain open.

### Performance editor in lab builds

The lab desktop shows a slider and number field for the active stage after
the resident reports the simulated wired connection's Apply capability and
the returned bank passes the existing wired validation. The input range
uses the pinned product metadata's 100–20,000 DPI in increments of 50. Edits
stay in the draft until **Apply to device** in the floating dock. **Discard**
clears the draft. Profile storage is outside this lab workflow.

An isolated X11 run exercised the lab and default desktop binaries against
the normal resident IPC with an inert provider. The lab editor accepted
keyboard entry. Discard left the observed 1600 DPI and produced no Apply
request. Explicit Apply displayed the confirmed 1650 DPI bank. After an
unconfirmed attempt, the editor cleared its baseline and a new read showed
1700 DPI from the fixture. The workspace snapshot was preserved. The
default desktop displayed only the readout in the same fixture.

Separately, a disposable USB guest verified that the native lab resident
advertises the candidate range for the simulated wired connection and
withholds the capability for the receiver PID. The wired case repeated the
verified edit and restoration. Guest and X11 runs did not write to a
physical mouse.

Both evidence records bind to source `838f2bc`. The
`naga-wired-desktop-apply-current` record SHA-256 is
`dddcf1e245e09f7c43ed8bbf3e3a50802aa5a194e2ab89b68620c00d4f102fcc`.
The `naga-dpi-advertised-capability-current` record SHA-256 is
`09a9f280acd216080e50a4487ddfdc0588a9252fdbcb443ecb94184755960a2b`.
The physical wired Naga still uses the read-only Performance page pending
physical edit, independent readback and restoration.

### Opt-in wired DPI validation build

On 2026-12-16 the 0.1.1 diagnostic reread the physical Naga Pro on USB
`1532:008f`, interface 00. The kernel reported the same 94-byte descriptor
digest documented above. Separate ordinary-user reads reported extended
firmware `2.1.0.0`, mode `0/0`, active onboard slot 1 and active stage 3.
The five coupled rows remained 400, 800, 1600, 3200 and 6400, with Z zero.
The separate class-0 getter still reported 1800 on both axes. These reads
made no setting changes.

REA 6.7.0 reported the scoped analysis provider ready for the pinned
middleware chunk from build 2611161215, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Its normal setter evidence is
`ev_d0d25bcb7f3eda223a11529fdb10b4edb9e9c3a93845362884efc9d7f2d218ba`.
The `et` runner, `xe` conversion and `Ml.setDPIStages` and `Ml.getDPIStages`
ranges above still produced the same request bodies and four comparison
outcomes when replayed offline in Chromium 159.0.8154.58. That bridge
supplied the measured baseline and synthetic write replies. The replay
establishes requested bytes and response handling. A physical Synapse
write and the resulting device state remain open.

The `naga-dpi-wired-trial` feature adds a supervised route to the native
**Gear → Configure → Performance** editor. The existing DPI field accepts
1600 and 1650 for active stage 3 on the documented five-row bank. The
editor requires a recent bank and a confirmed physical target, descriptor,
firmware, slot and mode. **Apply to device** stages one coupled edit through
the normal resident and device worker. The worker holds the device lock,
checks the USB generation and live context, compares the full baseline,
sends one SET and verifies the entire bank again. The exact two levels,
firmware, slot, mode and baseline bounds are trial admission and
confirmation policy.

A supervised run starts from 1600. Apply 1650 and obtain an independent
getter read of all five rows. Use the same Performance editor to apply 1600,
then independently recheck the complete original bank. If the resident
reports an unconfirmed result, obtain a fresh observation before taking
another action. **Discard** only clears an unapplied draft. An accepted
bank readback verifies stored settings. Measuring pointer displacement
needs a separate physical observation. The earlier packages kept this DPI
write route disabled pending the physical trial.

| Private evidence | SHA-256 |
| --- | --- |
| Kernel interface and report descriptor observation | `a6db8ce684605800a52d67a8980736c8784ceb165f728320cc2f7424a4088259` |
| Physical DPI baseline | `f3933675a29652c2fc53fe92dca446326c7d062b6f7ed9f793059b27979ef87d` |
| Physical extended firmware and onboard slot | `010ed9dd6645d3fbc408f090e9a08169c593312e08e3ea0a6ac73d8fd9fdff79`, `f210d231c7013289a4c7ea4bd631159be7f345294549b390d2549a9391c84552` |
| Scoped REA provider audit | `9665f85f57219f348df0e4a44c70fc4316038244ee470a4902d51f4eb244db7e` |
| Repeated pinned middleware execution | `d0ec477d5e4c0116477f554579cc5eaf0af24d80ff543746f93ae398690cf6ea` |

#### Physical Linux edit and restoration

On 2026-12-16 the operator used validation build
`0463b60616a76de446956d806d419256d1e66f69` and pressed **Apply to device**
for 1650 DPI in Gear Performance. A separate 0.1.1 diagnostic reread the
physical wired device and found 1650 on both axes of stage 3. The other
four stage rows retained their original IDs and axes. The active stage
remained 3 and the onboard slot remained 1.

The operator applied 1600 DPI again. The diagnostic confirmed both axes
at 1600 and the original five rows, firmware and mode. All three
observations came from the same Linux boot and USB parent generation.
A separate reviewer compared the ordered receipts and the complete row
sets. These observations establish the stored-bank round trip for this
Linux Apply path. Pointer displacement, persistence after device restart
and the installed Synapse write route remain open.

| Physical receipt | SHA-256 |
| --- | --- |
| Baseline | `b5473facd8090ca86cd4bbb0d5ab4d014d887515561a7900c5955cc306ac589b` |
| Applied 1650 DPI | `667e29b1e287126ce887e99b24270e1701fb51e49e4be86305531a64a06fc049` |
| Restored 1600 DPI | `8b4a8cee200916a2c592e78b851c704556aa330857b7ffa4aa0452216017cc53` |
| Reviewed **1600 → 1650 → 1600** cycle | `18dfb0fd7dcb76c0babfcb5eff1dbfd7056cb554dc2e7c69398534ba562958cb` |

#### Default desktop editor

The 0.1.2 default build admits coupled edits to the active stage on wired
`1532:008f` with the measured report descriptor, firmware `2.1.0.0`, mode
`0/0`, active onboard slot 1 and a five-row coupled bank. The editor uses
the recovered 100–20,000 DPI range in steps of 50. It rereads the complete
bank and onboard context after Apply. Selection and range outside the
stage-3 1600/1650 round trip have protocol replay coverage. Physical
pointer displacement and restart persistence remain open. The isolated
USB lab uses a separate scope.
