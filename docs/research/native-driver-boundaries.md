# Installed Naga driver and control-driver boundaries

This records REA inspections of the installed Windows reference drivers on
2026-12-09 and 2026-12-12. The driver evidence comes from static inspection.
The later Linux check observed USB descriptors and assignment readback.
[Native application](native-control-boundaries.md) · [Storage runtime](native-storage-runtime.md)

## Artifact and installation observations

The reference VM reported these installed files and stopped, manual-start services:

| File | Version | Bytes | SHA-256 |
| --- | --- | --- | --- |
| RzCommon.sys | 1.0.0.76 | 64880 | `64b72ef9ce409bb17d31096c119b68c4a6a02ab35b7535d763157a4e1a587e59` |
| RzDev_008f.sys | 1.0.0.71 | 56136 | `6c88125e071a2964680efc333ee6d239951bd9e3cb64123941d5af7fcefccaa3` |

Windows reported valid signatures with Microsoft Windows Hardware Compatibility
Publisher as signer. Private copies matched the measured installed file sizes
and hashes. A signature observation identifies the inspected artifact; it does
not establish that every recovered path ran or that its semantics are reproduced
in Rust.

Actual installed INF files bind RzDev_008f to both Razer Naga Pro PIDs `008f`
and `0090`. The filename alone is insufficient to identify a connection mode.
The bindings include:

| INF role | Reported binding |
| --- | --- |
| Dkm | USB interface 01, lower filter, both PIDs |
| Mpos | USB interface 00, lower filter, both PIDs |
| Kbd | HID interface 02, upper filter, both PIDs |
| Mou | HID interface 00, upper filter, both PIDs |
| Kbd2 / Mou2 | PID0090 interface 01 collections 01 / 02, upper filters |
| VCon | Virtual interface 00 collection 03, both PIDs, consumer-control child using mshidkmdf |

RzCommon's INF binds the vendor-compatible ID `RAZER\DeviceContol` (spelling
preserved) and describes a Razer Control Device. These are installation bindings,
not observations of a connected device stack or a list of working Linux features.
The original guest INF hashes and separately hashed text projections are retained
privately; text projections are not labelled byte-identical copies.

## Recovered driver roles

REA 6.7.0 / Ghidra 12.1.4 independently inspected both pinned artifacts. The two
passes retained 42 complete canonical records, including 25 targeted native
function bodies. Bodies and vendor binaries remain excluded from public source
and packages. The REA overview is a composed-workflow record; direct native
function records identify the Ghidra provider.

Both entry paths bind the Windows Driver Framework and reach driver-specific
initialization. RzDev's recorded bind metadata specifies framework 1.15.
Indirect function-table calls were interpreted against the matching official
Microsoft headers pinned at commit `b6191d9543441329154da32f7ab9bdd97228dd3c`:
[function indices](https://github.com/microsoft/Windows-Driver-Frameworks/blob/b6191d9543441329154da32f7ab9bdd97228dd3c/src/publicinc/wdf/kmdf/1.15/wdffuncenum.h),
[queue configuration](https://github.com/microsoft/Windows-Driver-Frameworks/blob/b6191d9543441329154da32f7ab9bdd97228dd3c/src/publicinc/wdf/kmdf/1.15/wdfio.h),
and [query-interface definitions](https://github.com/microsoft/Windows-Driver-Frameworks/blob/b6191d9543441329154da32f7ab9bdd97228dd3c/src/publicinc/wdf/kmdf/1.15/wdfqueryinterface.h).
These interpretations use the x64 structure layout and function-table indices;
they are distinct from measured driver execution.

RzDev's device-add path calls the framework's filter initialization and creates
a typed device context. Initialization reads registry role keys for control,
mouse, keyboard, joystick, extended mouse and consumer-control roles, alongside
virtual child choices. Names and role bits do not establish device capabilities.
The registered internal-control queue callback retrieves its device/context,
dispatches through that object's table and handles selected requests or forwards
them to the lower I/O target, with completion handling. Selected input helpers
are traced below; remaining payload paths are unresolved. This is not a DPI
feature-report contract.

The control-role path allocates a child device, constructs a VID/PID/interface
identity, assigns the vendor-compatible control ID and descriptive text, and
registers a query interface before adding the child. The recovered query/provider
relationship matches across the independently inspected files:

| Boundary | Identifier / contract |
| --- | --- |
| RzCommon registered control-device interface | `{e3be005d-d130-4910-88ff-09ae02f680e9}` |
| RzCommon queried interface | `{14cc0596-cfa5-4379-a5ab-fa24e681d040}`, size0x28, version1 |
| RzDev control child provided interface | Same GUID, size and version |

RzCommon's central control dispatcher contains local state handling, routing
between registered device contexts and forwarding through a retained interface.
The matching identifier supports a structural cross-driver boundary. It does
not prove an actual live cross-driver call or a successful peripheral operation.

## Input callback follow-up

A further scoped REA/Ghidra pass retained eleven canonical records, including
ten additional native function bodies from the same RzDev artifact. Two helpers
use the named `Mou2Device` and `Kbd2Device` lookup results to choose ordinary or
second-role connection slots. They retain the incoming two-pointer connection
and replace its device/callback pair. This matches the shape of Microsoft's
[CONNECT_DATA](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/kbdmou/ns-kbdmou-_connect_data).
The installed callback wrappers recover the typed device context and dispatch
through separate mouse and keyboard methods. No callback was exercised here.

Those methods walk 24-byte mouse or 12-byte keyboard records. Each enabled
ordinary role writes zero to the first 16-bit field before forwarding; each
enabled second role writes `0xabcd`. The first field is consistent with `UnitId`
in Microsoft's [mouse input](https://learn.microsoft.com/en-us/windows/win32/api/ntddmou/ns-ntddmou-mouse_input_data)
and [keyboard input](https://learn.microsoft.com/en-us/windows/win32/api/ntddkbd/ns-ntddkbd-keyboard_input_data)
structures. The two role branches are independently conditional; exclusivity is
not established. This is a Windows host input marker, not evidence of a USB
packet field, a Linux event convention or successful remapping.

The selected `0xb000b` request branch can queue a request and start a framework
timer under role-state guards. The `0xb000f` branch stages supplied report bytes
in device context and completes the request. These recovered bodies do not
establish a physical setting transaction or acknowledgement. Runtime input
delivery, lookup semantics, peer-role routing and peripheral readback remain
separate work; none is inferred from a successful framework completion.

## Selected canonical evidence

| Observation | REA evidence |
| --- | --- |
| RzDev device initialization and roles | `ev_a387d97b9cf3e7344ed73adbdc75577a4aece510ebb8cbcede90174ffb15d326` |
| RzDev queue callback registration | `ev_dc089d24ed949f97798704b1919d8d506aa874e6fe684c87206c65201afd2ed6` |
| RzDev internal-control dispatcher | `ev_021b16e5c62591eff616e0d6fcd75df588d76c21ad0660c3bb598998f9526d76` |
| RzDev control child and interface registration | `ev_671bb474501e98a8c92f7301e2c303ecdda0667407638edfab87487b32181a1d`, `ev_6e73dc64f074846c7491d774063c9faa4b67c78ceec4ec08c47b163dfe8d46cb` |
| RzCommon registered interface bytes | `ev_bc288973c5afe8f7a51f32e201b06a856ab75b857d2cad52c81adac34d1bbf8f` |
| RzCommon query-interface boundary | `ev_7b1035842bba99d38ec6e82742979374bc3ac13d47b55cb19f1f2fe8176748b5` |
| RzCommon control dispatcher | `ev_f9e10bc51b3fe3fea0d26d8d3ccf86dcc5cba34f536a36fe51449c668b24676d` |
| Mouse / keyboard connection helpers | `ev_9ce964f716225579380faefd34b05ccf00c6699833bb46125ff1c3ccc6e9a3cf`, `ev_c347b0b133ee10187888fb28bb17ad2ffef86f06f71885276c01961f8e376051` |
| Mouse / keyboard event routers | `ev_b4bab0c9d5cb736aa57e7f4b4efb50ad9e8cdc426f31115505323a45c088e8b0`, `ev_b98751161a1373561926b1b6682513ea90f1e951b66451f6a07348cdf5d3b134` |
| Named second-role lookup arguments | `ev_af8c59e21c2f13e70e8f83040c641bbc4abf297bfe0dc11cc256ec6009069582` |
| Selected queued-read / staged-report branches | `ev_6af4500480a20bd0841b0e9dd633aa210cee72f0dcacaf09f43e6637e49a5b4a`, `ev_53549fe7274a8a59cfbaa4ee2227987afb1d389823cbd519fcfacfce65b1a93b` |

Private sessions `1796825048224`, `1796825051464` and `1796829205981` retain exact record hashes,
parameters, provider identity and complete evidence. Owned analysis clients and
Ghidra processes were closed and reaped. No product dependency or vendor protocol
implementation was added from this inspection.

## USB input reports and remapping capture

The pinned Naga lower-filter INF assigns `DkmKeyDevice` and
`DkmMouseDevice` to USB interface 01 of both `1532:008f` and `1532:0090`.
The matching driver, `RzDev_008f.sys` 1.0.0.71, enables separate
input branches for these roles. The raw INF from the retained driver
archive has SHA-256
`0979d122c668f889f892d8a79b62875f14646402b4f33082d6a0b5fc28b5bd85`.

The internal-control handler at `0x140002ed4` installs the completion
routine at `0x140003604` when forwarding a bulk or interrupt USB request.
On successful USB completion, the routine passes the transfer buffer
and length to the device context's input method. Its method-table entry
resolves to `0x1400037d0` in the pinned PE. Feature reports carry the
slot-assignment reads and writes.
[Windows bulk or interrupt request layout](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/usb/ns-usb-_urb_bulk_or_interrupt_transfer) · [Request completion API](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdfrequest/nc-wdfrequest-evt_wdf_request_completion_routine)

The input method takes two routes under the respective role flags.
For reports 4 and 8, it compares the key list after the report ID with
its stored list, calls the registered consumer for newly pressed and
released values, and replaces the stored list. For reports 5 and 9,
it forwards the notification bytes in a separate callback record.
The host record uses a different first field for report 9, consistent
with the earlier second-role marker. These are recovered Windows host
paths. Neither record ID identifies the physical button or proves which
assignment layer was active during a press.

The driver's callback registration also uses the Windows PnP container.
Initialisation reads `DevicePropertyContainerID`, and the peer-binding
routine compares the retained container bytes before it exchanges callback
records by role. This is a driver-level association among Windows
device contexts. The dashboard identifies connected products separately
using the canonical model and reported serial, with a container fallback.
[Windows device properties](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ne-wdm-device_registry_property) · [Dashboard connection identity](naga-connection-identity.md)

| Recovered boundary | REA evidence |
| --- | --- |
| Input completion routine | `ev_e0bc057134a75e7a5a49b50a7e357207e50685a19a31b5100115a38de82ce6dc` |
| Device input method and report paths | `ev_eedc2ca8d55bcf2f32329d006243472cd53c730a69320135483c18ca08a1c74a` |
| Collection walk and container comparison | `ev_02162dd317df724c7c64cf2a6ab5aef523774c8eefbb98f9097d7cd7641a55cf`, `ev_e2669e9d19f7d9e47edd3e6eb9c00d6ef82b17e2bb58ed22f51662e6568499b4` |

On Linux, both attached USB products exposed interrupt IN endpoint
`0x82` on interface 01. The kernel's HID descriptors declare sixteen-byte
numbered input reports 4 and 5 on both products, and 8 and 9 on the
receiver's interface 01. These are Linux descriptor observations.
No raw input from a physical press was collected. The published alpha.32
binary independently read the wired firmware 2.1, mode 0/0, slot 1 and
six-button plate. Its two requests for side button 6 again returned the
same report, including reported mode 1. The receiver reported no active link.
[Linux HID descriptor interface](https://docs.kernel.org/hid/hidintro.html#parsing-hid-report-descriptors)

In the next authorised remap trial, identify the endpoint in the Windows
enumeration for that USB generation. Keep the raw interrupt input for the
chosen press and release, the resulting focused application event, and
the paired hold state of any layer trigger. Record the setting change,
independent assignment readback and restoration separately. This can
show whether the input changed at the device or in Windows after the
transfer. The receiver and other plate layouts need their own observations.

| Private evidence in `naga-driver-input-boundary-current` | SHA-256 |
| --- | --- |
| Linux interface 01 endpoints | `6194547e47c25b08a1b9daf3b5f086a72d66f0c9978fbf7ae37807777379dfb6` |
| Linux HID descriptor report inventory | `97d577cbf84f53141c8743c8edb252f4f105fded594ebfd9fa6d075460ad6063` |
| Published alpha.32 wired assignment readback | `dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f` |

The [wired Naga Linux tap diagnostic](naga-side-button-linux-input.md)
attributes an expected evdev press and release to the specific USB interface
at the baseline, edit and restore checkpoints. It passed the isolated USB
replay on both measured input interfaces. The live comparison is pending.

## Huntsman V3 Pro adjustment notification capture

The pinned `RzDev_02a6.sys` version 25.0.1.0, SHA-256
`60034e6250365a9e572b3607601ac2f9424339df67ba35d157e4d2c50f856381`,
receives the transfer buffer and length in its input dispatcher at
`0x140003ee0`. Under the ordinary selector dispatch, the branch for
report ID `05` enters at `0x1400043f3`. When the notification flag and
callback are present, `0x14000441a` copies the first four transfer bytes
into the callback record. The same branch sets the record tag
`0x1000000000000000` and joins the callback path at `0x140003f72`.
REA 6.7.0 and Ghidra 12.1.4 reproduced the existing completion and
dispatcher evidence IDs
`ev_0cc1dbffc7acdb5364b94497ede9a7b2d97131a689bacc083f783df916c4231d`
and `ev_ce93fcde6b176b8bb2d395eac70f3a6e76c0f80973293b0093a969325f532eb7`.
Independent disassembly confirmed the copy and callback branch. The
private receipt SHA-256 is
`d94467b08beca478807a099a2eddea1971477e72770d764df7f19f5401681040`.

The pinned Synapse bridge parser separately interpreted `05 42` followed
by the actuation and Rapid Trigger flags in an isolated renderer. The
Windows filter analysis identifies a point to compare the four bytes.
The installed driver-to-bridge conversion and the physical Linux
interrupt endpoint still need measurement.
[Huntsman bridge replay](device-catalog.md#huntsman-v3-pro-adjustment-mode-notifications)

The first physical trial should record the stock firmware and a saved
baseline for the exact wired `1532:02a6` unit. On Windows, record the
loaded driver and Synapse parser identities, the USB configuration and
endpoint, and a timed pair of raw input and bridge records for each
transition. Capture idle, entry and exit for actuation and Rapid Trigger
separately. Razer documents **Fn+Tab** and **Fn+Caps** on this model and
saves adjustment values on exit. Use a disposable on-board profile,
leave the adjustment inputs alone, and compare the thresholds and
sensitivity before and after the capture.
[Huntsman V3 Pro master guide](https://dl.razerzone.com/master-guides/RazerSynapse3/HUNTSMANV3PRO-00000678-en.pdf#page=12)

On Linux, independently record that unit's USB interface numbers, input
endpoint and HID report descriptor. Match the timestamped hardware
actions to the raw Linux interrupt records and record how any report-ID
prefix is delivered to the reader. A Linux fixture or live control depends
on that measured boundary. Keep the replay data and the physical capture
linked to their distinct sources.

## Viper Mini USB input filter

The verified product 138 middleware manifest, build 2610140919, declares
`PID008aDrv_v0.1.2.0.exe` with SHA-256
`01c2e5bde571ab16acd92d5f8154054892c86e34eba166a5561a551bba53450a`.
The archive matched that checksum. Static extraction retained both x64
variants. The modern `RzDev_008a.sys` reports file version 1.0.0.71 and has
SHA-256 `64edb0596a9c58f579035a51961c2c2302ea80a943e9d4cee16bef7429d4e2cc`.
Its lower-filter INF has SHA-256
`ee3d67539d2fe1d24d056ef92a0728412f07f37ddb051dfacb7fa6822a149c43`
and binds `1532:008a` interface 01 with `DkmKeyDevice` and
`DkmMouseDevice` enabled. [Viper Mini manifest](https://apps.razer.com/synapse/products/138/mw/manifest.json)

REA 6.7.0 and Ghidra 12.1.4 resolved the modern binary's KMDF entry,
device context and input paths. At `0x140002510` the keyboard role sets bit
`0x10` and the mouse role sets bit `0x08` in the device context.
The internal control path establishes a completion routine for the
bulk or interrupt USB request. On successful completion it passes the
transfer buffer and byte count to the context's input method.

| Boundary | Address | REA evidence |
| --- | --- | --- |
| WDF bind and driver startup | `0x140006b24` | `ev_3e1b15cfe94159e4d251ff28054370b7614d7b0178a46621a9c511e7e5a4f1c3` |
| Device filter creation | `0x140004a08` | `ev_1a54390fab1b6cfe654ddb0f404bdfbaf86e31e15d04a737a31ed1ea73e580c9` |
| Input role configuration | `0x140002510` | `ev_4aa2d9f5c654bb95a2c6e94c597d8d8a97b88b7858af8c82ffec8c51325d0c49` |
| USB request handling | `0x140002ed4` | `ev_3a55b0efe692266b8a283f2ac4afad6d159b437c0fefa127a7429969214a0122` |
| USB completion | `0x140003604` | `ev_444ffe0ce798b58411659b1a156e040ac478a3af28f93efa4335ce0387ccc61b` |
| Input processing | `0x1400037d0` | `ev_f3a104e141642658c3b8cccdd2b7b38dde3b12561f3c8e4617ce0ee6ea93bf4c` |

The extracted bytes for the 168-byte completion routine and the 910-byte
input method match the corresponding [Naga Pro functions](#usb-input-reports-and-remapping-capture).
The Viper driver's input method offers a key-list route for report IDs 4
and 8 and a notification route for IDs 5 and 9 under the same role flags.
This identifies a shared Windows host path. The byte comparison receipt in
`viper-mini-driver-reference-current` has SHA-256
`29eca6a193fb6359ee8ccb3c182da0aceda41aa7ecc44ed7d07d1d38e9997db1`.

Earlier Linux metadata identified a hidraw endpoint on Viper Mini
interface 01. The [measured Viper control readback](viper-mini-dpi.md#physical-linux-readback)
used interface 00. An interface 01 report descriptor and raw press and release
capture are still needed to establish the physical Viper's input reports.
The installed Windows driver selection and the input seen by the focused
application need separate checks.

## Capture preparation and remaining work

The installed VirtualBox 7.2.22 command help advertises attachment with an
absolute `--capturefile` logging path. This may provide the next reference trace
without installing extra capture drivers in Windows. Its logging contents still
need actual validation. Windows capture utilities USBPcap/dumpcap are absent,
and the guest account is not an administrator.

Host VirtualBox USB enumeration currently returns an access warning and an empty
result. That means unavailable enumeration, not proof of no device. The previous
temporary access/transfer lease has expired. A fresh exact-device/generation
lease, reviewed capture/return handling and user approval are required before
transferring the mouse. No new access grant or transfer occurred here.

Windows filter roles, internal interfaces and virtual children do not define a
Linux backend. Linux evdev/uinput metadata and UAPI headers have separately been
inspected, but input processing, remapping, physical settings, stable identity,
reconnects and direct runtime/driver/firmware conformance remain unverified. The
full [compatibility ledger](../parity.md) remains open.
