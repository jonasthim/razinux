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
