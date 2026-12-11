# Wired Naga Pro battery readback

The measured wired Naga Pro, USB `1532:008f` on firmware 2.1, returned raw
battery level 255 and charging status 1 for battery selector 0. The pinned
Synapse decoders reported **100%** and **Charging**. Mode/parameter `00 00`
and the Linux HID endpoint generation matched before and after the batch.

| Getter | Class and command | Request payload | Observed reply |
| --- | --- | --- | --- |
| Charging status | `07:84` | `00 00` | `00 01` |
| Battery level | `07:80` | `00 00` | `00 ff` |

## Recovered behaviour

REA 6.7.0 evidence
`ev_a9df9ac09e3b410475dd628d373c0dbd1b4677a66e02866f1669cefa9bc1dd34`
covers the pinned product 143 middleware build 2611161215, chunk 7846
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Source offsets below use half-open UTF-16 ranges.

| Module | Range and behaviour |
| --- | --- |
| 87969 | `getBatteryLevel` [2008122,2008207) and `getChargingStatus` [2008716,2008803) call the shared power decoder. |
| 57413 | Battery [1013863,1014207) reads byte 1 and floors its percentage. Charging [1015675,1016041) reads byte 1 as a status enum. Both return byte 0 as the battery ID. |
| 57938 | The battery header [1023386,1023413) and charging header [1023832,1023859) declare two-byte payloads. |
| 48328 | The charging enum [873489,873619) maps value 1 to Charging. |
| 87887 | Selector choice [1893789,1894120) and battery read [1902328,1903941) use selector 0 for the base device class and read charging before level. |

An offline Chromium renderer ran the original request builders and decoders.
Both complete requests matched the physical Linux capture. The unmodified
replies produced the values above. Synthetic raw levels 0, 1, 127, 128, 254
and 255 separately confirmed flooring to 0, 0, 49, 50, 99 and 100 percent.
Those synthetic values do not measure other physical charge levels.

Private evidence lives in `naga-wired-battery-reference-current`. The
Linux exchange SHA-256 is
`5a1f6fa431eb22bd39710a54af898212ae2a2dad55af17a7bf2f8f7639a91400`.
The renderer replay SHA-256 is
`9962d429ec51f666eb8089469325a27d7ddc4c8657b187546b7e36c1fd58d52b`.

## Linux diagnostic

`razinux naga-battery-status [--device PATH]` uses the ordinary-user isolated
worker. It requires the measured wired firmware and mode, checks both reply
lengths and the echoed selector, then rechecks mode before showing either
sample. The display keeps each raw byte and labels the measured charging code.
The source-built Rust command reproduced the two values on the same wired
mouse. The diagnostic output has SHA-256
`a289132741fdd4ec3c8b7ca0ee21a6446e79bf26f2ac6ac32598aaa860ac39bc`.

The resident reuses the same observation on explicit requests for the wired
connection. It checks the current connection generation and returns the raw
samples only to the client that started the read. The capture replayed through
the ordinary-user resident and actual Linux hidraw in a QEMU guest. A changed
mode in the fifth reply discarded the result, and the receiver was refused
before any report. The resident replay receipt in
`naga-wired-battery-resident-current` has SHA-256
`0513669c648f2bfbe1fc0c625233ff6d3e0f8fee3c121de7438bc670dd4abd3e`.

The wired Naga Device tab offers **Read battery**. The Linux desktop replay at
1280 × 800 showed **100%** in the connection status and **Partial** for battery
support. Reopening the tab cleared the prior reading. The wired desktop
issued exactly five getter exchanges, and the receiver issued zero. The
desktop receipt in `naga-wired-battery-desktop-current` has SHA-256
`68fd9264513ed53ebabb3303998c50953cea40c231a07aec51d74427662cc9a0`.

Wireless, other firmware, automatic battery updates and power-setting edits
remain open.
