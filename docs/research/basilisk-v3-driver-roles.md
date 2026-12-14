# Basilisk V3 Windows driver roles

The pinned Basilisk V3 Synapse 4 middleware build `2610140936` declares
control interface 03 in factory 20783, UTF-16 range [219607,233523) of
`main.13212a9fcf9f63d3e397.js`, SHA-256
`bd9378b78754c01c45d0065baa7a7c99e671bfeddafdfdb54f49c70930df00b3`.
The original factory returned the same value in two isolated Chromium
runs. The bridge was inert and issued no USB operations.
[Razer's product manifest](https://apps.razer.com/synapse/products/153/mw/manifest.json)

## Windows installation declarations

The reference installer `PID0099Drv_v0.1.5.0.exe` has SHA-256
`5c25ba25453f5f73175e0aa1f5812c3ea0e77ec3c5550f1301a77edbf93685cf`.
It packages byte-identical copies of `RzDev_0099.sys` in its x64 HID,
Lower, MPos, keyboard and virtual-consumer subpackages. The driver SHA-256
is `88749670a107bb61860020aa428eed6fd0ac8081d8316eee05332f430c7a24d2`.
The modern INFs configure different roles for that image.

| INF and SHA-256 | Windows binding | Registry flags supplied by the INF |
| --- | --- | --- |
| `RzDevU_0099_Hid.inf` · `12996a7643ce64233eb784c8d4286062bd65bf51c40132487ab3ba796a93b74c` | `HID` interface 03 | `ControlDevice=1` |
| `RzDevU_0099_Dkm.inf` · `458352e06643d2e369a304daeb86ef516fe1491c3ad47634cfb6f06f4debe86e` | `USB` interface 01 | `DkmMouseDevice=1`, `DkmKeyDevice=1`, `Virtual_Con=1` |
| `RzDevU_0099_MPos.inf` · `a4c4de2307992ecc5f2c54055f4e789f1a7674ccb06b67608ed0fc8d3322bfc1` | `USB` interface 00 | `MouseExDevice=1` |

## Native role selection

REA 6.7.0 and Ghidra 12.1.4 recovered the driver initialiser at
`0x140002734`. It opens the device registry key and reads separate DWORD
flags. A successful lookup with a nonzero value sets the role bit.
The control bit leads to a child-device creation path that formats the
ID pattern `RZCONTROL\VID_%04X&PID_%04X&MI_%02X`. The input bits lead to a
separate routine that registers context entries by input type.
`Virtual_Con` takes a separate path that passes type 8 to the virtual-device
helper when the registry value is present and nonzero.

| Recovered boundary | Address | REA evidence |
| --- | --- | --- |
| Driver role initialiser | `0x140002734` | `ev_83585f83d0edcc43a3faf3118d6777d5b6e4b4caaaf4767ec420b5dcc01bde11` |
| Registry open and DWORD query helpers | `0x140005a4c`, `0x140005ab8` | `ev_27b4cd8015eb7f150d6e279036c99f14b848c9ea6e21509a6575def6895d50f3`, `ev_605df22f4944cd5a44ad24747cf02a2ad3a3f3c9a73972d6c7c8b621c9086480` |
| Control child creation | `0x140004134` | `ev_92ce66156672b4a4ef18f520430d5f20fd2de718ec83dc60bec7a70f836e729a` |
| Input role context entries | `0x1400022e4` | `ev_b3b76cab3a901ad53f6051a9ef1748b629e035e84540d2a890b383dc59a77ad7` |

Two isolated x86-64 Linux runs executed the original role branch
`[0x140002a66,0x140002b89)` and its registry-query helper. The harness
supplied the stack, context and WDF query results. The HID fixture set
`0x01`, the Dkm fixture set `0x18`, and the MPos fixture set `0x80`.
Each case queried the same six registry names. Zero values and missing
values left the corresponding bits clear, including a failed lookup
following an earlier nonzero result. Both runs produced byte-identical
receipts. The replay stopped before child creation and the separate
`Virtual_Con` path. It sent no device traffic.

Private replay SHA-256
`7e338cbd3b51d79f72185734358d140f760106c0d8761b4664434098a1a84ef7`.
The private receipt of the original byte ranges has SHA-256
`a5acde6292879bfd9ca10091de7008a353b19d53145086fd85cd7c1870877d90`.

The first physical capture should record the complete `1532:0099` USB
parent and HID descriptors on Linux, then verify the interface and
firmware with a read-only request. The installed Windows driver and child
instance IDs, actual Linux routing, setting readbacks and delivered input
still need physical observations.
