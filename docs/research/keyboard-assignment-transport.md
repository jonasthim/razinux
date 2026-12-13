# Wired keyboard assignment command path

The BlackWidow V4 and Huntsman V3 Pro middleware exposes the same protocol 2.5
commands for listing key assignments, reading them individually or in batches,
and writing a single assignment. This gives both models a shared candidate
transport for keyboard remapping. The delivered keyboard input and the path
from a stock Synapse UI edit to its device or software destination still need
to be measured.

## Recovered code

The [vendor catalog comparison](device-catalog.md#blackwidow-v4-and-huntsman-v3-pro)
pins the served product manifests and Windows drivers. Both products selected
the protocol 2.5 class and declared USB interface 03 in the earlier
[lighting transport investigation](keyboard-lighting-transport.md#recovered-route).
REA 6.7.0 parsed excerpts from the two command tables, the assignment methods
and their decoders in application graph
`ev_708b596108354f0c37be268c9069f3fcdf839c2dcb20a65baee7660ad3174117`.
The analysis view is
`ev_89b2c0deb064f8bfc0367c3c7828e30919524f127dbe90988b229759c7f04b12`.
The ranges below are UTF-16 offsets with an exclusive end.

| Product | Build | Protocol chunk SHA-256 | Single write, single read, list, batch read |
| --- | --- | --- | --- |
| BlackWidow V4, 647 | 2609301522 | `beac5bf0186d621f0a704a3d9f1162a33a56716ce1e07bddef899afe3b3f4e3e` | [174414,175087), [175087,175513), [175513,176077), [188448,188926) |
| Huntsman V3 Pro, 678 | 2610210956 | `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440` | [174718,175448), [175448,175893), [175893,176488), [189319,189816) |

| Product | Command table SHA-256 | Command table ranges | Single and batch decoder ranges in protocol chunk |
| --- | --- | --- | --- |
| 647 | `d3236edf29714d74bc58d359bc5cad253e9ae1ee94f226b33d25277f4ff6b428` | [6589,6850), [8342,8430) | [73461,73707), [75472,75881) |
| 678 | `d39a0c52bc9402a36f495e3e0a2fa7fb454b1ab87cdc77b9e692fdde2de62dac` | [3575,3836), [5328,5416) | [70015,70273), [72086,72507) |

All four commands use report command class `0x02`. The assignment class is a
separate payload byte.

| Method | Command | Payload at the observed boundary |
| --- | --- | --- |
| `getKeyAssignmentList` | `0x8f` | Three selector bytes. The decoder returns the reported class and mode followed by the list of key IDs. |
| `getSingleKeyAssignment` | `0x8d` | Assignment class, key ID and mode. The decoder returns those fields from the response, followed by function ID, data size and up to five data bytes. |
| `getMultiKeyAssignment` | `0x9e` | Assignment class plus one nine-byte row per key. A request row starts with key ID and mode. The report declares `1 + 9 × count` payload bytes and the method rejects more than eight keys. |
| `setSingleKeyAssignment` | `0x0d` | Assignment class, key ID, mode, function ID, data size and supplied bytes. The observed one-byte assignment used the same 80-byte declared payload length as the list and single read. |

The common bundles also queue an onboard mapping task conditionally after
`taskMakerSetKeyMapping`. The task enqueue ranges are [1616032,1616499) for
647 and [1599241,1599706) for 678, in the common bundles pinned in the lighting
investigation. This is a separate boundary from the protocol methods above.
It leaves open when a stock keyboard edit reaches those methods, a different
device command, or the App Engine.

## Measured in an isolated renderer

Chromium 159.0.8154.58 executed the pinned constructors with the previous
webpack loader harness. The harness intercepted every page request, supplied
verified local bytes, and gave the constructors an in-memory WebUSB endpoint
on interface 03. Both packages sent the same seven 90-byte request frames.
The endpoint supplied a key list, a single assignment and a two-key batch.
An oversized batch was rejected before transport. The single write changed
one fixture byte from 4 to 7, a separate read returned 7, and a second write and
read restored 4. In the batch, the harness deliberately returned mode 2 for a
key requested in mode 1. Both decoders preserved mode 2 in their output. Those
values describe fixture inputs and parser behaviour.

The private receipt SHA-256 is
`8391a86a87472a92d26422e3df23340462405349ccc078e97b58ec78ef6b7d3b`.
It records artifact digests, the bootstrap substitution, loaded chunks,
request and reply frames, and decoded results.

### Huntsman V3 Pro onboard task scheduling

REA 6.7.0 inspected the Huntsman V3 Pro middleware 2610210956 scheduling
path in common bundle `6737.f5d4ab06d453c701b8ee.js`, SHA-256
`7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451`.
Evidence `ev_0ff400e527dccaabeec26d4f53978e268ca42b8f0f9fe5e6b124865bf761b804`
covers the sync entry [1829912,1830025), slot selection [1559378,1559538),
assignment comparison [1553984,1554260), default assignment lookup
[1559538,1559857), queue call [1599928,1600363) and update planner
[1602577,1604123).

An isolated Chromium replay ran those same bodies with a recording task
scheduler, fixture profiles and mapping adapters. The fixture selected
the ordinary mapping branch with the extra analog adjustment path off.
An edit with the active profile in slots 3 and 5 scheduled the default
assignment followed by the new assignment for slots 3, 5 and 1. An
unchanged assignment scheduled the current row alone. An unbound profile
scheduled slot 1 alone. Removing a second-layer assignment scheduled the
default row on the second layer. The scheduler ran up to the assignment
runner boundary. No device write, delivered input or analogue behaviour
was measured. The private receipt in `huntsman-assignment-queue.KlM36qXG`
has SHA-256 `c371e7d04dbf9e88cb0cd2630215e67f4d768e496d6e5bd85967ac379d59156c`.

For a live capture, record slot 1 alongside any assigned slots before the
edit and during restoration. Record intermediate requests and the final
independent reads for each slot. This documents the tested Huntsman task
path. The BlackWidow scheduler and the Huntsman assignment runner still
need separate evidence.

## Rust verification

The [shared codec](../../crates/razinux-protocol/src/keyboard25.rs) matches
all seven request frames from each pinned renderer run and decodes each
paired reply. It uses the common protocol 2.5 checksum and transaction
checks. A single assignment preserves the reported data size and up to
five returned bytes. Batch readback preserves the returned class, key and
mode, including mode 2 when the reference fixture requested mode 1.

The request encoder bounds a batch to eight keys and a write to the space
available after its five header bytes. The decoder rejects a partial batch
row or failed status. These checks are Rust validation policy. A successful
setter reply describes the returned data. Physical confirmation still needs
an independent read and an input observation. The codec exposes no keyboard
control through the native backend.

## Physical acceptance

Neither keyboard was present in the Linux USB observation on 2026-12-12.
For each model and firmware version, record the installed Windows runtime's
loaded configuration when editing one key in each layer. Capture the reports,
delivered key input and restoration, with the selected onboard or software
profile recorded. On Linux, record the actual HID interfaces and access path
before building device fixtures. Independently validate input delivery,
readback, restoration and reconnect before admitting physical controls.
