# Native control and mapping boundaries

Synapse App Engine 4.0.896 delegates device reports and software assignments to
different native components. REA 6.7.0 with Ghidra 12.1.4 has decompiled the
supplied `HID.node` and `mapping_engine.dll` bytes. The contracts below are
recovered static observations. A later
[reference runtime check](native-storage-runtime.md) observed matching loaded
module paths/file hashes and exercised isolated native storage exports; physical
settings and the remaining native execution paths are still unverified.

## Artifact identity and limits

| Artifact | Observed SHA-256 |
| --- | --- |
| App Engine ASAR | `e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec` |
| HID.node | `5f185c3c865fb37a8cfb85d52a61704555543d70ea954bead84bbadda66fcfac` |
| mapping_engine.dll | `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9` |

REA found mismatches between declared ASAR integrity metadata and supplied
unpacked native modules. The observations below bind to the actual hashes above;
a later loaded-path/file-hash snapshot is recorded separately in the runtime
check. Neither observation repairs the original ASAR integrity disagreement.
Ghidra names
and types are incomplete, and its pseudocode is not original source. Indirect
calls need their own data-flow evidence; a list of resolved callers alone cannot
establish every possible caller. Vendor binaries and decompiler output remain
in ignored private analysis, outside source and release packages.

The installed [RzCommon and Naga driver inspection](native-driver-boundaries.md)
adds an independently matched control/query-interface relationship and measured
INF bindings for both Naga PIDs. Those drivers were inspected statically while
stopped; physical and software-input conformance remain open.

## Device reports

The selected Naga middleware builds protocol 2.5 reports and calls the preload
`doRzDeviceAction` method. IPC `rzDeviceAction` reaches `UsbRzDeviceAction`, which
opens a path through `node-rz-hid`. That package loads `HID.node` and binds its
native prototype methods. The JavaScript boundary is recorded by
`ev_b377d323795f8b4002b61d18211a20233aedaf13737ecc278a6290fec302f55f`,
`ev_ec44dda412617e6d3561dca63649dcea694524e0f8358ee30935ec407fa0e718`
and `ev_3db640012d5df607243014ea4fc85373deb917a92cccb486ee0cab692aa2dfa9`.
Some selected wrapper semantic scopes were interrupted; the retained exact
source ranges and loader selection qualify those records.

Native registration at `0x18000cc90` connects `sendFeatureReport` to
`0x180007f40` and `getFeatureReport` to `0x180007340`. Both create queued
operations; the worker at `0x1800050e0` consumes them through `0x180004800`.
The send and get operation tags are respectively zero and one.

| Native observation | REA evidence |
| --- | --- |
| Method registration | `ev_30548b3aa797cb9e0cb9258970f69bdf4d6587e21ecd8988a4ffcec6a3e96318` |
| Send handler, including report ID in the supplied bytes | `ev_50ca9dbf97d74698f2f880efcefb253d4046ab06a0f43afe11f1cac969870aed` |
| Get handler, nonzero length and report ID in byte zero | `ev_be23f6c2c18993cfbeca3d25f3a3a24d29a3d0777a458354e73c9971ffffcf19` |
| Queue consumer | `ev_08e194603ff0684dc8691990d074e93f825ccaad9b2cf2e777e478135e8c084b` |
| Operation dispatch | `ev_c19a9273eaab3031fb74b0c6ae9a44e82bb9fb2e847dd57cce97fb50c37dec5d` |

The send path reaches `hid_send_feature_report` at `0x180017a10`.
Its dynamically resolved API slot is bound to `HidD_SetFeature` by native
initialisation. Success returns the supplied length; failure returns minus one.
The get path reaches `hid_get_feature_report` at `0x180017ac0`, which uses
`DeviceIoControl` and waits for `GetOverlappedResult`; success returns the
reported count plus one. These are Windows transport conventions, not a Linux
byte-count rule or a device-level setting acknowledgement.

Evidence:
`ev_2ec7887d63914ea99513120cffcbd8869e266286672c2656ebff734b10b1dc1e`,
`ev_db10944c2f54d88f06914684cfd13f92a1e17dc3d96a0008f1282fa43e0f6697`
and `ev_c0b72c9ae502a84b1f14d5b25105cb2ff800d4a690e08874843f02dc18012ee4`.

The JavaScript USB wrapper normally strips the leading report ID before the
middleware decodes the 90-byte body; `noSlice` preserves it. Rust's Linux
transport must retain its own report-ID and length contract, correlate the
protocol response, and obtain independent readback after an explicit apply.
A completed transport call cannot become an observed DPI or polling value.

### Independent Windows readback preparation

A private Rust getter probe reuses Razinux's protocol encoder, response
correlation and decoder for the wired Naga Pro. The x86-64 executable ran in
the isolated Windows lab at build 26300. Its fixture replay preserved the
measured layer alias and its HID metadata command found zero matching
collections. No physical Razer device was present. The installed App Engine
4.0.896.29 executable matched the pinned file SHA-256
`a66a5e3755f4d2520f03e1a63753796cc57f07bacd129e5bec3bec261ae2e447`.
That hash identifies the on-disk executable. Loaded middleware, actual
Windows getter replies and the edit and restore cycle remain open.

Private evidence `naga-windows-getters-vm-current/cold-guest` retains the
native receipt with SHA-256
`3f3498d0e59f54a2c4d62adf64fe85e155c02645ddb4c9d799e710edde76a3a1`.
The guest shut down normally. A fresh host inventory matched the USB
device list taken before boot.

## Software mapping state

The inspected Naga profile save first writes browser local storage. Its
post-save hook may forward the prepared JSON state through
`mappingEngineAction` to the FFI `localStorageSetItem` export, using a key based
on the backing product ID and container ID. Onboard profile reports use the
HID path above. These are separate operations and completion boundaries.

The DLL export at `0x180020920` dispatches through the singleton's vtable.
Constructor and vtable observations resolve the relevant implementation to
`0x180002fa0`; it queues work on the mapping thread. That work calls the local
storage service, which queues another operation at `0x1800d4b80`.

The recovered operation looks up the key in an object-owned container. A missing
entry is inserted and emits a key-added notification. A changed value replaces
the previous value and emits a key-changed notification with old and new values.
An identical value bypasses those notifications. The operation then schedules
a successful completion. This establishes an in-memory update and observer
boundary in the inspected path. It does **not** establish durable native
storage, successful observer application, or hardware persistence.

| Native observation | REA evidence |
| --- | --- |
| Export and callback dispatch | `ev_94ff13fe79f510f83193ec67f0bd659714693b115507bf95d7f8a98508f8951c` |
| Singleton constructor | `ev_e2d178397aa80303ce00e2cc0673e725acda018555f5c83e1de14bf3259d3551` |
| Vtable bytes | `ev_b45a3e786fdd86d24d2eae9a1f8e2efce9d270eb6fd484b79df60c791016c8c9` |
| Mapping-thread dispatch | `ev_b02f8f33604d75499949246d3b017bd619aa61c575abc230f3dfd7c43a0cf017` |
| Storage-service dispatch | `ev_6bee33af1b4499d263fe4499553b6fd6bfbb501ea1a0ad33f0d7883537a7af96` |
| Storage update and completion scheduling | `ev_4d036add8008149f4d7c9c85cf99f02e6193b511fd68f1385185b8207fcd8468` |
| Change and insertion notifications | `ev_c13e0c67d494256f91cdce808c4c0a7dfa56d04bda800792f36e1c82d85e1250`, `ev_16a8f8a2ec71c81eb930509d34cffcd3e058e74795f5d3fd52bd73bb4da9bc9f` |

Follow-up decompilation corroborates the container operations: lookup hashes the
string key, and insertion allocates a node with its key/value pair. Evidence:
`ev_0edcd3ae7ae106babdae5945af6f7f46b4846378ccbe350067e39a522815c2c5`
and `ev_5daf1fe086d6cb74efb33b855f74aeb6b5667a26f044f519a4ed16e752c2c182`.

## Native device registration and mapping observers

The native device-info parser reads a `guid`, vendor/product IDs, edition,
manufacturer/product names, serial number and container ID. USB registration
requires a nonempty GUID and nonzero vendor/product IDs. The device manager
uses the GUID as its lookup key, rejects duplicates, and creates a USB-specific
device object. Registering an input callback looks up that existing object and
requires the input-device interface; failure reports a missing device. These
are native registration identities, not a proof of stable physical identity
across Linux reconnects or receiver children.

Evidence:
`ev_57aa758050310f036c13d6b8b2e0196c431b7f3451bb274e2c1d7ba49c6f1863`,
`ev_26200f49b159e1d824135585fb869ea3b3433f26c8262d6c35b23ecdf0551491`,
`ev_f90e186f9e5260a22aeec2ffbac4a3b914db8c6f9bbf925d9216377275d1997f`,
`ev_7f21385f47aceca9c8533abf88b855367c42255b20012ae8ef491d828139f9e9`
and `ev_4489cc0f5829e8f8c33afc2d996f6f6a74da302cda7169f4c7374cea80c43c7d`.
Constructor assembly and vtable-slot reads bind these indirect calls to their
implementations; they were not matched by similar function names.

The device initialisation path constructs and observes several storage keys
from product ID, edition, optional serial and optional container ID. Its storage
observer invokes `DeviceData::SetData`. Parser failure is reported through a
separate diagnostic path; the earlier storage update completion does not report
that result. `DeviceData` parses profile and mapping state, with delegated
parsers for report IDs, analog data, default mappings and profiles. Their full
schemas and execution semantics remain to be recovered.

Evidence:
`ev_ca73ca93021f39363c0dc235506fbc2dfab47593926f866016a118b77fa4b28a`,
`ev_5eef60a2b3c5c746d59e98b236ef46dfa1f400a5dbd625179411bf2a713d4ebf`,
`ev_a1d39394431ef2db7eb62bc83550959e53f68f0cb8ebd75137e422f55598ebf6`
and `ev_5cd7373f23cba57433f64133b3c8304d323b56b5b1b1f5d9b74e5d40cbed8172`.

## Reconstruction work still required

- Follow mapping observers into profile selection, assignment parsing and input
  execution; recover their failures and transition rules.
- Recover native enumeration and receiver-child identity from the separate
  detection addon. A Windows container identifier is not automatically a stable
  Linux device identity.
- Complete each model's selector, mode, stage and onboard-slot contracts.
- Compare complete apply/readback paths with the reference and exact physical
  model/firmware/transport. Static decompilation is not physical acceptance.

The [compatibility ledger](../parity.md) remains authoritative for implemented
and verified support. This analysis does not change alpha.6 device coverage.
