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

No physical packet was sent. No protocol framing/checksum/transaction correlation or device support is established by this module. Those belong to separately recovered transport contracts and hardware verification.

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

DPI responses contain class ID and big-endian X/Y/Z. Profile polling responses contain profile ID and period code. The Naga-specific Rust API admits its declared UI choices 125/500/1000 Hz, encoded as 8/2/1. The generic middleware also recognizes other rates; its unknown-code fallback to 100 Hz is deliberately not copied into a successful Naga observation. Unknown/unsupported codes produce an error.

The model's declared DPI range/step (100–20000 in steps of 50) gates setting-frame construction. Set acknowledgements are distinct from independent readback. Raw class/profile selectors are explicit; the service's complete software/onboard state machine remains pending.

Linux uses hidapi 2.6.7 with its native Rust/basic-udev backend. Feature transfers have a leading report ID zero, yielding 91-byte buffers. The diagnostic sends one query request, allows ten busy-response reads with 30 ms wireless spacing, and aborts on other failures instead of blindly resending OUT. Timing constants and ten IN attempts come from middleware module 68560. The operating system controls each ioctl's duration; a bounded retry count is not an overall cancellation deadline.

At initial host verification, `hid-devices` selected `1532:0090`, `/dev/hidraw1`, interface 0. Opening it returned Linux error 13, Permission denied. No Rust query reached the device at that point. A packaged uaccess rule is prepared separately; physical comparison remains pending.
