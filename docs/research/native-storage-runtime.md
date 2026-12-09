# Native mapping storage: measured reference behaviour

On 2026-12-09, the Windows 11 reference VM ran the installed Razer App Engine
4.0.896 and separate, bounded reference processes using its mapping DLL 1.3.17.2.
The observations below supplement REA decompilation. They do not establish
physical controls, profile application or complete Synapse compatibility.

## Identity and isolation

The installed `mapping_engine.dll` SHA-256 was
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
App Engine process 11408 listed that module path, the USB detection module and
`HID.node`. Hashing the files at those loaded paths matched the supplied bytes
used for static analysis:

| Loaded module | SHA-256 of file at its loaded path |
| --- | --- |
| mapping_engine.dll | `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9` |
| HID.node | `5f185c3c865fb37a8cfb85d52a61704555543d70ea954bead84bbadda66fcfac` |
| USB detection.node | `4ad56ab79f039f5146f6193e5020ee0aea080469212b8d3f8e3d2f67b2e5ca5c` |

This records loaded paths and contemporaneous file hashes, rather than a complete
memory-image comparison. Original ASAR/native integrity metadata disagreements
remain documented in [native control boundaries](native-control-boundaries.md).
Loading a module does not prove execution of every recovered function.

The VM had no USB filters, attached physical USB devices or Razer PnP devices.
Its virtual xHCI controller was enabled; that alone does not mean a physical
mouse was attached. No transfer lease was used. The existing Synapse installation
was launched without replacing its files or altering its profiles.

Own reference harnesses loaded the pinned DLL into separate processes. They
called only version, initialization, local-storage set/get/delete and shutdown
exports, using fresh `razinux-reference:` keys and ASCII sample strings. They
registered no device or input callback and generated no input or device setting
operation. Vendor initialization itself created an OS-hooking pseudo-device;
its log reported `connectFilterDriver=false` and `connectHid=false`. No input data
was captured. Each child had an external deadline; the supervisor targeted only
its own child PID. Vendor binaries, decompiler output, captures and
analysis harnesses remain private and excluded from packages.

## Recovered ABI before execution

REA 6.7.0 with Ghidra 12.1.4 resolved these exports and their callback adapters
against the exact DLL hash above:

| Operation | Recovered boundary | REA evidence |
| --- | --- | --- |
| getVersion | Returns the version string `1.3.17.2` | `ev_ad3e4e2b4a826e503ee8f0ed3449422072ac257821d9a940676653a8976650b3` |
| mappingEngineInitialize | Asynchronous completion callback without arguments | `ev_a6d9b84c07f31aed3399c74eb6f280a1d08b8750dce80f620f9d880e69a9e3de` |
| mappingEngineShutdown | Separate completion callback without arguments | `ev_25bbbfadfe5002246b4055098369265c35eba7e2faf8117a36f69b3128dbade8` |
| localStorageGetItem | Key argument and callback; adapter supplies success, reason, key and value | `ev_1a279709dbffefcb2ccd660ca7571592f6e44ebfa1dd83cf0999178e58f005a1`, `ev_793efb45bfb76beef46b1f06c7bad7beca7f37a3a55b9b96d3aa4bbceecd367f` |
| localStorageDeleteItem | Key argument and success/reason callback | `ev_ba9d744550ca4dac8056760665ee576e87d24856845f0de09d563503dcd31f97` |

The previously recovered set-item callback supplies success and reason. A getter
callback cannot be inferred by copying that setter callback shape: it carries
two additional string pointers. No internal C++ object method was called by an
assumed memory layout.

## Measured storage observations

In one isolated process, after the initialization callback:

| Action | Observed callback |
| --- | --- |
| Read a fresh own key | Failure, reason `not found`, echoed key, empty value |
| Set a JSON-object string | Success, empty reason |
| Read it back | Success, echoed key and the exact supplied string, including spaces |
| Replace it with an array string | Success, empty reason |
| Read replacement | Success, exact supplied `[2,1]` string |
| Delete that own key | Success, empty reason |
| Read after deletion | Failure, reason `not found`, echoed key, empty value |
| Shutdown | Completion callback observed |

These are opaque storage API observations for the tested ASCII values. No
profile schema, mapping validity, firmware application or physical readback was
involved. The first supervisor observed process completion but did not retain an
exit code; a subsequent process query confirmed that child was absent.

A different experiment used two sequential, independently initialized processes
and a new shared own key. The writer set and read a string, shut down and exited
with code 0. The fresh reader reported `not found`; deleting that absent key
also returned failure with `not found`. It shut down and exited with code 0.
Both child PIDs were subsequently absent. The own capture supervisor retained its
process handle before waiting so both exit codes were measured.

That experiment establishes lack of cross-process visibility for this key and
lifecycle. It does not establish that the full application never persists data:
browser storage, cloud storage, key-specific observers, logging and onboard
storage are separate paths. No disk-I/O absence claim is made. The measured
Windows PowerShell version was 5.1.26100.10248 with CLR 4.0.30319.42000. Callback
timings from this small VM sample are not a latency guarantee.

## Implementation consequences and remaining acceptance

Saved workspace intent, native storage completion, mapping observer application
and verified physical state must remain distinct. The reference observations
support that separation; the Rust service already owns its durable SQLite
workspace. A successful vendor storage callback is insufficient evidence to
mark a hardware setting applied.

Profile selection, default mappings, content hashes, input/output variant parsing,
execution/cancellation and real device report/readback still require their own
runtime observations. Neither the unknown test keys nor an App Engine loaded-path
snapshot validates those paths. Unicode, embedded-NUL handling, value-size limits,
malformed descriptors and shutdown races were outside these experiments.

Private provenance is retained in native-decompilation sessions
`1796822658816` (loaded paths, static profile/action follow-up and actual Linux
interface observations) and `1796824238713` (six complete canonical ABI records,
raw VM captures, owned-harness/capture hashes and process-exit observations).
