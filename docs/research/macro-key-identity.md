# Saved macro key identity

Development source after alpha.8 stores a key's namespace with its value:

| Namespace | Meaning |
| --- | --- |
| Linux evdev | Numeric EV_KEY code, validated against non-reserved KEY_MAX. Main Enter28 and keypad Enter96 remain distinct. |
| Desktop physical | A physical label actually supplied by the focused-window toolkit. It is not a Linux code and can omit native distinctions. |
| Desktop logical | The logical label supplied when a physical label is unavailable. It is not silently relabelled physical. |
| Desktop modifier | Aggregate Control, Shift, Alt or Meta state. Left/right identity was not observed. |

These are Rust intent types with explicit serialized namespace tags. Plain key
strings, positional arrays, enum-object modifier codes and unknown
namespaces/fields are rejected. Desktop labels remain bounded
and uninterpreted; no Linux, Windows scan/VK, recorder-flag or HID conversion is
inferred from a spelling. The recorder, held-input limits, stop releases and
player compare the entire identity. The step editor preserves the namespace and
lets the user select it explicitly instead of converting a label into a number.

The focused recorder still uses GUI frame timing and the toolkit's available
identity. The separate Linux reader preserves kernel code/timestamp fidelity;
its integration into global recording is unfinished. Absolute step times,
speed and delay options remain project behavior until reference-compared.
See the [measured reference distinctions](native-recorder-runtime.md) and
[Linux capture transport](linux-input-capture.md).

## Private format boundary and verification

This identity milestone introduced private workspace/document schema3.
Current source uses [schema4 for microsecond timing](macro-timing.md). Published alpha.8 uses
schema2. Unsupported files are reported and preserved without migration or
automatic reset. Use matching prereleases or separate development state; there
is no pre-1.0 compatibility adapter. Published alpha.8 downloads are unchanged.

Tests cover namespace serialization and strict rejection, separate Enter and
physical/logical ownership, recorder cleanup, focused-event provenance, step-form
roundtrips, actual repository schema refusal and exact saved intent. The existing
16MiB IPC regression still transfers a document of exactly that size; its fixture
now accounts for tagged key overhead instead of overflowing before transfer.

An ordinary-user private Xvfb experiment used the accepted alpha.8 portable
binaries to create a real schema2 workspace. The current service, with device
enumeration disabled, refused that schema explicitly and preserved the entire
database byte for byte. A separate fresh schema3 desktop saved tagged demo keys
and preserved the entire database through process termination/resident stop and
relaunch. This experiment used SIGTERM, not a window-close protocol; the existing
constructor/storage tests cover separate application lifecycle behavior.
No host input, package install or permission change occurred.

Private evidence `macro-key-identity/session-1796852827045` pins both old/new
binaries and the accepted old portable archive. `scope-verification.json`
clarifies the restart scope while retaining the original receipt. Controller
snapshots are explicitly captured after the run. The scripts differ only in
their explicit old/new binary paths. After one review/correction pass,
`macro-key-identity/session-1796853952261` repeated both actual binary scenarios
with strict diagnostic checks. Raw service/status output, whole database hashes
and final controller/source snapshots are retained; all535 workspace tests passed. Future versioned RPM acceptance must run
separately against the next versioned candidate; source-runtime refusal is not
a completed package-upgrade result.

Global recording, typed source selection, resident output conversion, native
admission/output and cancellation conformance remain mandatory in the
[compatibility ledger](../parity.md).
