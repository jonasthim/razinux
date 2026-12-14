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

This wired observation covered firmware 2.1 and a manually requested read.

## Receiver link diagnostic

The receiver `1532:0090` on USB interface 0 reported an inactive link while
the mouse was connected by cable. The read-only request `00:b8` returned a
one-byte payload `00` and success. Linux reported the same endpoint generation
before and after the observation. The hexadecimal USB release field was
`0100`. It is a descriptor value.

REA 6.7.0 inspected the pinned product 143 middleware build `2611161215`
with receiver ID 144. Chunk 7846 SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`
contains the link method in module 87969 at [2004234,2004333), the command
builder and raw result decoder in module 12844 at [126006,126130), and
the `[1, 0, 184]` header in module 14397 at [169403,169430). The REA
analysis evidence is
`ev_723115e26d5098a418a2cb1e254fb25be1cd9fb6a288c5636bd4e307402b1848`.

The isolated Chromium harness ran the pinned command builder and decoder
at product ID 144. Its outbound report matched the captured Linux request,
and feeding the unchanged physical reply produced `connected: 0`.
Capture SHA-256
`67cf031434b893a10a9eddb11b1e63f826037f835ea65af87ea4bd4201281087`.
Vendor replay SHA-256
`23653003aa6cb1941cb847d693c6a634489584425a04301ae695428a3d505b9c`.

`razinux naga-receiver-status [--device PATH]` uses an isolated getter
worker, admits only receiver product `0090`, and preserves unrecognised raw
values. The physical receiver also reported raw `01` on an active link. The
existing Linux metadata scanner identifies the control endpoint; the driver
backend opens the checked hidraw node without enumerating live driver
attributes. This followed an observed discovery stall before the first
getter. The open verifies the node generation and USB parent again before
using the transport.

## Battery through the receiver

A physical ordinary-user Linux capture on the same endpoint measured firmware
2.1, mode `0/0`, active link `01`, charging payload `00 00`, and level payload
`00 ff`. The link and mode stayed the same in the final replies. The capture
`physical-receiver-active-context.json` has SHA-256
`90adc60ef3925b1c74997846d231c88953ff104ade2842f8ccfd12cb7c20d61b`.
The pinned Synapse middleware replay accepted the original replies and reported
raw charging code `0` and 100% battery. Independent replay receipt SHA-256
`c417e21b5c93f7ddf3cf9e2d979db221c91de069c2c6b0047eecb68480b6a00b`.

Razinux checks the receiver link before firmware or battery queries. An
inactive receiver answered the standalone link getter while its firmware
query timed out. The same link code must still be active after the battery
getters, and the final operating mode must still match. These checks are
Razinux validation policy. The compiled Linux diagnostic later reported 100%
and raw charging code `1` on an active receiver, as well as over USB, using
ordinary-user device access. Receiver output SHA-256
`aefb5c0ff8c0e76e756702bf2c89abbaaf13ffee472f9d7fcccf7c31c2b6a7c0`.

The Linux hidraw emulation guest replayed the measured active replies and
served synthetic inactive and changed-link cases. The CLI returned 100% on
the active link, issued only the link getter when inactive, and discarded
battery samples when the final link became inactive. Active, inactive and
changed-link guest log SHA-256 values follow.

- `531c2b2416f1a35c3781579b0b19d3135786be52cef58f7a5a0dc730ac482`
- `610d58f9c84c616dfb89fe3172b742786984ac00c1b07505ade5b9ccba946ec0`
- `5e9a5c2bc8196f5c17533177b18420b15c647efddaed630f9a4423df447a3d21`

The 1280 × 800 Linux desktop replay used the actual GUI and ordinary-user
resident. The receiver's Device page offered **Read battery** and showed
**Wireless dongle · 100 %** after the explicit read. Opening the page and
returning to it both left the battery blank until requested. The on-board
slot control was absent and the seven recorded exchanges were getters. The
desktop log SHA-256 is
`6e04834c1deccccfb1f55df56400fce3f9ab92172757ded2d87c5e30667d9807`.

The battery reading is scoped to the current receiver connection. Pairing,
child identity, automatic refresh, other firmware and power-setting edits
remain open.

## Mouse firmware on the Device page

The pinned middleware build 2611161215 decodes the mouse firmware major and
minor bytes from the `00:81` reply. Chunk 7846 has SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
REA 6.7.0 evidence
`ev_d66343eef7e27dbe65178df9a52f9ac1a6de1c754fb8d4e53fc3c075bc5229ed`
records the base `getFirmwareVersion` wrapper [1992479,1992563), helper and
reply decoder [123159,123295), and two-byte command header [167312,167362).
The wired and active-receiver battery captures above both measured 2.1.

**Read battery** and **Read on-board slots** now carry their existing mouse
firmware reply through the resident and show it under **Device → Firmware**.
The ordinary-user Linux desktop on physical cable `1532:008f` showed 2.1
following either read. Leaving and reopening Device cleared the earlier
reading. These are the existing getter batches. The USB descriptor and the
mouse firmware reply provide no independent dongle firmware reading.
[Independent inactive-dongle firmware diagnostic](naga-receiver-firmware.md)

The private wired desktop receipt in `naga-firmware-device-info-current` has
SHA-256 `2fcfe6242aa06865b0205d6171768c05f8746d2d9877bab31384ca21b2972069`.
