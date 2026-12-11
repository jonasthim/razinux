# Wired Naga Pro power settings readback

The wired Naga Pro on USB `1532:008f` and firmware 2.1 reported a 60-second
on-battery idle timeout and a 5% critical battery threshold. The Linux HID
endpoint generation and mode `00 00` matched before and after the successful
read batch.

| Getter | Class and command | Request payload | Observed reply |
| --- | --- | --- | --- |
| On-battery idle timeout | `07:83` | `00 00` | `00 3c` |
| Critical battery threshold | `07:81` | `00` | `0d` |

A separate batch stopped when the auto-sleep mode getter `07:88`, selector 0,
returned status 5. The timeout readout establishes only the returned value.
The enabled state and actual transition timing stay unverified.

## Recovered behaviour and replay

REA 6.7.0 evidence
`ev_78e7eeefcb00f6d80e241af72ae8349d046c44b3dd6856df493090dd23020980`
uses the pinned product 143 Synapse middleware build 2611161215, chunk 7846
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Offsets below are half-open UTF-16 ranges.

| Module | Range and behaviour |
| --- | --- |
| 87969 | `getTimeToSleep` [2008551,2008632) and `getCriticalLevel` [2008207,2008290) call the shared power decoder. |
| 57413 | Timeout decoder [1015199,1015256) reads two bytes as seconds. Threshold decoder [1014208,1014270) floors the first byte as a percentage of 255. |
| 57938 | Timeout header [1023692,1023719) and threshold header [1023436,1023463) declare lengths of two and one. |
| 87887 | Sleep settings read [1900483,1900849) treats the enabled state and timeout as distinct values. |

The offline Chromium renderer ran the original request builders and decoders.
The complete requests matched the physical Linux capture. Its unmodified
replies produced 60 seconds and 5%. The private records in
`naga-wired-power-reference-current` are:

| Evidence | SHA-256 |
| --- | --- |
| Successful physical Linux read | `9de0a0d08e72ea1436e0dc90b68628c25c0b07bb5e63ad30f22835ae5e5940b2` |
| Renderer replay | `9ad6498a427d0dcd81a044892389a7eadd8ad43b17b6e88a95518ca040143739` |
| Earlier auto-sleep mode rejection | `fd627b5d991d4bdd19fa8a4f76304de6e752401326ef2ce37defbae69bc2591b` |

## Linux diagnostic

`razinux naga-power-status [--device PATH]` uses the ordinary-user isolated
worker. The command checks the measured firmware and mode, both reply lengths
and final mode before printing the two observations. The source-built Rust
diagnostic reproduced both values on the same wired mouse. The output has
SHA-256 `d747c9a728cc85db13a077ec74e047965543cba8724fddb8a02a8c50ee5c14bd`.
Wireless transports, automatic transitions and setting edits remain open.
