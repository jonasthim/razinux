# Protocol 2.5 classification provenance

Reference: App Engine package 4.0.896, downloaded from the official release manifest on 2026-12-08.

- Installer SHA-256: `a8314ba4ef6124a0a5f6af32654bced378e90b28662cdd198c07fac05ef6bac7`.
- ASAR SHA-256: `e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec`.
- Exact selected source paths: `electron/Protocol/protocol25.js`, `electron/Protocol/protocol25Const.js`.
- REA CLI 6.7.0 evidence: `ev_a822a897b86e7683b7a6e2aec40bbcd8e07921184b8f6f765255354def64ab70`.
- Complete local record: `/home/thim/Repositories/razinux/.analysis/evidence/protocol25-contract.json`.
- The package's unpacked native modules contradict their declared ASAR hashes. REA recorded those contradictions under record-and-continue; those bytes were not executed on Linux. The two selected JavaScript modules were analyzed as inert text. Unselected sources and runtime behavior remain outside this record.

## Recovered classification contract

| Packet length | Status index | Payload-size index | Command class/index |
| --- | --- | --- | --- |
| 90 | 0 | 5 | 6 / 7 |
| 65 or 91 | 1 | 6 | 7 / 8 |

A matching command maps status 0/1/2/3/4/5 to new/busy/success/failed/timeout/unsupported. Other status values fail. A different command is unsupported regardless of status. Unsupported packet lengths fail.

Device-mode identification also requires payload size 2 and command 00:04. Lighting identification checks only the command pairs 03:0a, 0f:02 and 03:00. It does not check status or payload size. The source declares a separate custom mismatch value of 225, but its classifier returns unsupported on command mismatch; it does not return 225.

The Rust implementation is independently written against this contract. The tests use literal byte headers and expected statuses, including prefixed layouts, malformed lengths, unknown statuses and wrong commands. They are static contract tests, not captured physical-device transactions.

## Acceptance boundary

The classification-only module sends no packets. Its tests alone establish neither transport behavior nor device support. The later frame/transport observations below have their own scope.

## Frame reconstruction from Naga middleware

The separate `frame25` module consumes Naga middleware build 2611161215, REA evidence `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`. Its selected chunk `7846.f61ac09d901526264e32.js` has SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`; main SHA-256 is `e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.

Webpack module 87969, class `Ml`, contains `_createDataSend`, `_calculateChecksum`, `_getTransactionId` and correlated response handling. Inert local AST projections retain the exact method ranges. Those projection files corroborate the REA input and are not separate REA evidence IDs.

The body is 90 bytes: status 0, transaction at 1, zero remaining/protocol fields at 2–4, payload size at 5, class/command at 6–7, payload at 8–87, XOR checksum at 88, reserved zero at 89. Checksum covers bytes 2 through 87, excluding status/transaction. The transaction sequence is **0 through 30, then 0**: the source resets at 31 before returning a post-increment. Payload is zero-padded or truncated to the declared size; a positive override replaces that size. Rust rejects sizes above the 80-byte payload capacity before advancing the sequence.

Middleware response handling compares transaction, class and command before interpreting status. Rust also rejects invalid body lengths, nonzero report-ID prefixes, oversized payloads and checksum corruption. These additional checks deliberately fail closed; they have not yet been compared with physical responses. The complete-body decoder accepts 90 bytes or 91 with report ID zero; the earlier classification-only API independently retains its 65-byte behavior.

## Naga operation contracts

| Operation | Header [size, class, command] | Payload |
| --- | --- | --- |
| Firmware query | [2, 0, 0x81] | Zero-filled request; two-byte major/minor response |
| Active DPI query | [7, 4, 0x85] | Class ID, then zero-filled request |
| Active DPI set | [7, 4, 5] | Class ID, big-endian X/Y/Z words; Naga setter supplies Z=0 |
| Profile polling query | [2, 0, 0x8e] | Profile ID, zero |
| Profile polling set | [2, 0, 14] | Profile ID, polling period code |
| Wired lighting-region list | [80, 0x0f, 0x80] | Zero-filled request, five-byte descriptors in response |
| Wired slot 1 brightness | [3, 0x0f, 0x84] | Slot 1, reported region ID, zero. Response echoes the selectors and returns a raw brightness byte. |

[Wired lighting evidence](naga-lighting.md) records the verified context,
descriptor fields and recovered percentage conversion.

DPI responses contain class ID and big-endian X/Y/Z. Profile polling responses contain profile ID and period code. The Naga-specific Rust API admits its declared UI choices 125/500/1000 Hz, encoded as 8/2/1. The generic middleware also recognizes other rates; its unknown-code fallback to 100 Hz is deliberately not copied into a successful Naga observation. Unknown/unsupported codes produce an error.

The model's declared DPI range/step (100–20000 in steps of 50) gates setting-frame construction. Set acknowledgements are distinct from independent readback. Raw class/profile selectors are explicit; the service's complete software/onboard state machine remains pending.

Linux uses hidapi 2.6.7 with its native Rust/basic-udev backend. Feature transfers have a leading report ID zero, yielding 91-byte buffers. The diagnostic sends one query request, allows ten busy-response reads with 30 ms wireless spacing, and aborts on other failures instead of blindly resending OUT. Timing constants and ten IN attempts come from middleware module 68560. The operating system controls each ioctl's duration; a bounded retry count is not an overall cancellation deadline.

At initial host verification, `hid-devices` selected `1532:0090`, `/dev/hidraw1`, interface 0. Opening it returned Linux error 13, Permission denied. No Rust query reached the device at that point. A packaged uaccess rule is prepared separately; physical comparison remains pending.

## Initial Linux physical observations

After the reviewed uaccess rule was installed through local administrator authentication, `naga-status` completed query exchanges on `1532:0090`, `/dev/hidraw1`, control interface 0. The installed rule matched the reviewed source and the device ACL granted UID1000 read/write access. The mouse remained on Linux throughout.

Observed responses: firmware major/minor 2.1; device mode 3, parameter0; DPI class0 X=1800,Y=1800,Z=0; global polling500Hz; polling profile1 500Hz. The Windows middleware/UI logs independently retained `FWVersion` 2.1.0.0. Only its major/minor portion is compared by the current firmware query. The successful exchanges exercised actual feature transfers, checksums and transaction correlation. Raw packets were not retained by this diagnostic run.

The Windows UI displayed a profile with1600DPI and1000Hz. Its stored/displayed intent and these raw class/profile observations are different evidence, not proof of equivalent profile application. Full selector/mode transitions and setting/readback comparison remain pending. No setting, mode, pairing or firmware write was issued by the Rust diagnostic.

## Normal DPI-stage banks

The pure `naga_pro::stages` codec adds normal class1 stage-bank queries, write
construction and readback comparison. Current source connects its class1 getter to the isolated diagnostic worker.
The stage write constructor remains disconnected from physical Apply and the GUI. The earlier class0 DPI observation is a raw
selector observation; selected middleware callers use class0 for temporary
sensitivity clutch, while ordinary stage configuration uses class1.

These facts reuse middleware REA evidence `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`
and Naga UI evidence `ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c`.
The middleware hashes are listed above; selected UI main has SHA-256
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
Private inert projections retain Babel UTF-16 ranges, not byte offsets:

| Source | Selected range | Contract |
| --- | --- | --- |
| Middleware87969 `getDPIStages` | [2007042,2007387) | Header[80,4,0x86], class in first byte, remaining request payload zero |
| Middleware87969 `setDPIStages` | [2007387,2008122) | Header[80,4,6], actual size override3+7×count |
| Middleware87969 decoder | [1939299,1939591) | Class, active rank, count; then raw ID and big-endian X/Y/Z words |
| Middleware85191 conversion | [1510803,1511205) | Visible rows in order, zero-based sent IDs, selected visible rank+1, Z=0 |
| Middleware85191 normal runner | [1522567,1524096) | Class1; readback expects returned ID=sent ID+1 |
| UI76482 | [4409094,4409458) | Enabled stage-count choices2/3/4/5 |

The first three payload bytes are class, one-based active rank and count. Each
seven-byte row is ID, X high/low, Y high/low and Z high/low. One/two/five stages
declare10/17/38 payload bytes, with unused frame bytes zero. Disabled stage
mode supplies the selected stage alone; it does not overwrite the saved active
array index. Rust's write constructor accepts1..5 already selected levels and
validates both axes against100..20000 in steps of50 before encoding.

The reference decoder iterates by response size instead of advertised count,
so an80-byte reply can include padding as extra decoded rows. Rust parses
exactly the advertised count, bounded by the structural capacity of11 rows,
preserves raw IDs including0 and preserves raw axis values. It requires a
complete bank, class1, active rank1..count and zero trailing padding. These
extra checks are deliberate validation policy, not established firmware laws;
unsupported layouts produce explicit errors. The model's five-stage setting
limit is separate from the decoder's wire-capacity bound.

The reference's normal readback loop can accept an empty or matching partial
prefix because it stops at ID0 and omits active/count checks. Rust requires the
entire expected bank, active selection, axes/Z and expected returned IDs. Its
ID expectation follows the vendor comparison; **physical ID renumbering remains
unverified**. This may conservatively reject a device until captures establish
its behavior. Onboard profile creation prepares IDs differently and remains a
separate unmapped path.

Nine software tests cover literal headers/payloads, byte order, bounds, malformed
counts/rows/selectors/statuses/padding, raw IDs and full-bank readback failures.
At that implementation checkpoint there were no captured stage-bank responses
or physical stage writes; the subsequent measurement is documented below.
The native send/get boundary is documented separately in
[native control and mapping boundaries](native-control-boundaries.md).

## Measured Linux class1 stage query — 2026-12-09

After the user reported reconnecting by USB cable, actual Linux sysfs exposed
`1532:0090`, control interface0 and four other HID interfaces. Keep the reported
cable connection and observed PID separate; this observation does not identify a
receiver child or establish cross-transport identity.

The existing isolated getter diagnostic succeeded on the pinned control
generation: firmware prefix2.1, mode0/parameter0, class0 X/Y1800/Z0, global
polling500Hz and profile1 polling500Hz. No setting or mode write was sent.

A separate bounded, getter-only measurement then sent exactly one recovered
class1 stage request. Linux ioctl values came from the installed UAPI headers;
the probe respected the application's existing advisory lock and checked node
and sysfs generation before and after the exchange. Its first response was91
bytes including report ID0, status success, correlated command/transaction and
valid checksum. It declared80 payload bytes, class1, active rank3, count5:

| Raw ID | X/Y DPI | Z |
| --- | --- | --- |
| 1 | 400 | 0 |
| 2 | 800 | 0 |
| 3 | 1600 | 0 |
| 4 | 3200 | 0 |
| 5 | 6400 | 0 |

The remaining42 payload bytes were zero. Retained raw91-byte record SHA-256:
request `af58150cff738c477f9ec959ce89ec94464a254e176d4ff584d4a21d0264e3fe`;
response `c59edf050bcd23b000f56e86069ac27a0b05e158a5addd56f114ca73452f1c2f`.
This was an agent-authored Linux probe from the recovered contract, **not traffic
captured from the vendor application**. Raw reports and process/generation
metadata remain in private analysis.

This establishes that this getter/layout worked on the observed generation
without an intervening mode change. Returned IDs1..5 are measured; a setter
causing ID renumbering remains unverified because no stage write was performed.
The active class1 value1600 and class0 value1800 describe different queried
state. The recorded Windows profile display is not proof of their application
or of any particular onboard slot. Direct reference runtime/driver comparison,
writes, independent readback and persistence still require acceptance.


## Expanded read-only Naga observations

Current source extends the isolated `naga-status` worker with serial, edition,
sideplate, active onboard profile, profile count/list and normal class1 stage
queries. These use the pinned REA middleware above and direct Linux firmware2.1
measurements obtained before implementing the extension. The mode remained0
before and after the independent capture; no mode or setting write was issued.

The reported serial preserves22 raw bytes; its printable-ASCII display does not
establish stable identity. Edition and sideplate fields remain raw values. The
profile-list reply reported total5 while returning only ID1, whereas the separate
profile-count reply was1. Rust preserves both observations and labels the short
list incomplete. It does not invent missing IDs or a software/onboard association.
[Read-state measurements and limits](naga-read-state.md)
