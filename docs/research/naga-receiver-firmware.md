# Idle Naga Pro dongle firmware

`razinux naga-receiver-firmware-status [--device PATH]` reads the firmware
of a USB Naga Pro receiver (`1532:0090`) with no active mouse link. It
uses the dongle commands and requires the basic and extended versions to
agree. Use `razinux hid-devices` to choose a control interface if more than
one receiver is present. The [wired mouse firmware](naga-extended-firmware.md)
and [linked mouse readout](naga-battery.md#mouse-firmware-on-the-device-page)
use separate commands.

## Recovered reference behavior

The pinned Synapse 4 product 143 middleware build 2611161215 includes
`7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
REA 6.7.0 recorded the artifact as
`ev_5553b1f12063049e4fae8b1be6146b50dc27aeadf2d848eb32b799fba580e208`.
The end-exclusive UTF-16 ranges identify the request descriptors
`[168410,168618)`, basic getter `[125027,125194)`, extended getter
`[129013,129242)` and the firmware task's product and role checks
`[1921108,1923438)`. The basic getter decodes major and minor bytes.
The extended getter reads major, minor, internal and reserved values
from a successful, nonempty reply. The dashboard task has separate
storage fields for the mouse and dock versions.

An independent REA and Ghidra 12.1.4 pass decompiled `GetFWVersion` at
`0x10002a20` in the archived `FWUpdaterDLL.dll` from the official
`2.03.02_r1` updater. The DLL SHA-256 is
`c22de7a98718d4d16795e5b82f12a1b3278a604a0746d9aad34df3fa2c1bcd4a`.
Evidence `ev_ab9fa78e2a71bfba3833bd8bbe4b283988d727c5da297ffba76fdd3593cac2e9`
shows a separate command branch for selector 4 (`00:93`) and the other
firmware path (`00:87`). The updater requests eight bytes. Razinux uses
the four-byte Synapse middleware command and the measured Linux reply.

## Measured inactive receiver

Two ordinary-user Linux captures held the per-device lock and verified
receiver interface 00 on the same USB generation. The wired mouse
remained connected by cable. The receiver reported link state zero
before and after each four-getter exchange.

| Getter | Class and command | Returned bytes |
| --- | --- | --- |
| Receiver link | `00:b8` | `00` |
| Dock firmware | `00:91` | `02 01` |
| Extended dock firmware | `00:93` | `02 01 00 00` |

Both observations produced identical capture JSON, SHA-256
`c774c0ce0390d648449261b383a5a219a54f3780e89418e7b9deb8dff6ba7bf4`.
The pinned middleware replay fed the same captured bytes to both vendor
decoders and confirmed `2.1` and `2.1.0.0`. A separate replay of the
firmware task supplied a clearly distinct synthetic child version. It
kept the child and dongle values in separate fields. An injected child
query refusal caused that task to end before publishing its firmware
fields. Replay SHA-256
`9cf0fefc88a062325704fb0e9382b8173c44a1dba63a4881f1064804c7fc7ac7`.

The Linux diagnostic reports the independently confirmed receiver value
using this measured inactive context. A changed link, inconsistent
version or malformed response invalidates the batch. An active link
requires a separate hardware observation before exposing these values
on the connected mouse's Device page. No setting or firmware was written.

The source-built Rust CLI reported `2.1.0.0` with both automatic and
explicit interface selection on the same idle receiver. The native
worker trace recorded the two version getters and both link checks in
each run. Passing the wired mouse's control interface sent zero reports.
Private Linux acceptance receipt SHA-256
`9b189fdda51f084db93b171aed399ac2536b3eb737d160545fc93b559563ad5d`.

## Gear receiver details

Open **Gear → USB receivers** and choose **Read firmware** on the idle
Naga Pro dongle. The card displays **Dongle firmware** after the native
worker confirms both version replies and both link checks. The action
appears only for an observed inactive link. A rescan, removed connection or
changed link clears the earlier observation.

The source-built 1280 × 800 Linux desktop used the connected idle receiver
through its ordinary-user resident. Opening **USB receivers** sent only the
normal link queries. One **Read firmware** click sent one basic and one
extended version getter between two inactive link checks. The displayed
`2.1.0.0` matched the separate CLI read. The USB node generation stayed
the same. Private desktop receipt manifest SHA-256
`98b727898bbd075d0738464523cb389b65e21f06053d6e549cb9e8095c78802d`.
