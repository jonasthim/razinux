# Installed Naga driver and control-driver boundaries

This records a bounded REA inspection of installed Windows reference drivers on
2026-12-09. It complements the [native application](native-control-boundaries.md)
and [storage runtime](native-storage-runtime.md) observations. Neither driver
was started or exercised by these experiments. No kernel request, input capture
or physical setting operation was performed.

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
