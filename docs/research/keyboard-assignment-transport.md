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
path.

### Huntsman V3 Pro onboard assignment reports

The official product 678 middleware manifest still reports build
2610210956. The pinned main asset's feature registration
[223402,226974) and bundle 6737's engine selection [1196781,1197322)
select `obmEngineKeyboardCalMaxMem`. Chunk 7601, SHA-256
`5a4844128752db930452d0e13ab2d46e7c453a8e91bfcc109a4968bd3ccc26e7`,
extends the engine in chunk 396, SHA-256
`f4003c3faefea376970ebd82bfa5196b264dd2c6a88f098dcf60ec8a0fa37446`.
REA 6.7.0 recorded the selected bodies in
`ev_4d400adb32ee2a49beff2cf2fbde6adf659c478d55aa0afa1387e4ae4a9549a9`.
[Razer middleware manifest](https://apps.razer.com/synapse/products/678/mw/manifest.json)

The scheduler calls the per-slot runner in chunk 6737 [1840867,1841980).
The base engine converts the assignment and selects the setter in chunk 396
[98334,100835) and [100836,102857). The Huntsman feature enables
`analogKeyboardV3`. The setter tests the separate `analogKeyboard` flag,
so this configuration takes the ordinary single-assignment path. It passes
the onboard slot as the assignment class and overrides the declared payload
size to 10 bytes. The engine's single-assignment read path also uses 10 bytes.

Two isolated Chromium 159.0.8154.58 runs loaded the pinned loader, both
engine chunks and the pinned protocol class. The fixture supplied the
input-to-firmware key mapping, slot cache, and USB replies. On the first
pass, slots 3 and 1 accepted the assignment and slot 5 returned failure
for all 20 attempts. The runner still reported completion. Independent
reads returned `[7, 4, 7]`. A separate restore followed by independent
reads returned `[4, 4, 4]`. The fixture disabled hash storage, so this
measurement does not cover the separate profile-hash write. The matching
receipts in `huntsman-assignment-runner.CAYxdox5` have SHA-256
`c123e28f84134c7b06bff3dbf6d92bc37e35e572d3a0005ea7712c114816ad8f`.

### Huntsman V3 Pro onboard mapping hash

With profile caching enabled, the same engine can write the mapping hash
after the assignment writes. REA evidence
`ev_22c70035ef441c5306bffdfb97761751e8d8d8d25f7fb767824f267ab74d2712`
covers chunk 396's mapping normalisation [25079,26085), metadata read
[27858,29875) and metadata write [50214,53279), plus the pinned protocol
chunk's profile-name methods [168736,170005).

A separate replay enabled the cache callbacks and recorded the real
engine's traffic against an in-memory profile slot. It wrote the full
250-byte profile record in four blocks at offsets 0, 64, 128 and 192
using class `05`, command `08`. The separate reads used `05:88`. The
same mapping produced no device write on repetition. Changing one key
changed bytes 244–249, and restoring it restored all 250 bytes. The GUID,
name and owner matched at every read checkpoint. An independent MD5
calculation matched the six ASCII bytes for the three measured canonical
mapping documents. The repeated receipt in `huntsman-mapping-hash.PBWgowE3`
has SHA-256 `0360429eb37d3d6af13414b02df431349a46bb61157e476fbaeb407ba9f3003b`.

The physical capture needs the full profile record before the edit and
after restoration. A matching key assignment alone leaves profile
metadata unverified.

### Huntsman V3 Pro onboard assignment and metadata replay

REA evidence
`ev_a58a519b1d3377127264b6af591be2b09a34ab4e08fa7b2fbe749e0b00c6e744`
uses the same pinned build 2610210956, common bundle and engine chunks.
The stock A key definitions in bundle 6737 [814037,814206) and
[839445,839630) use selector 31. The mode enum [876679,876718) supplies
Normal mode 0 and Hypershift mode 1. The main asset feature registration
[223402,226974) leaves these A selectors in place. The per-slot runner is
in bundle 6737 [1840867,1841980).

Two isolated Chromium runs loaded those definitions, the pinned runner
and engine, and the profile cache and metadata code. The simulated HID
endpoint held three onboard slots with fixture assignments. A Normal edit
was refused by slot 5 for all 20 attempts. The runner reported completion.
Independent reads found the edited key and new mapping hash in slots 3
and 1, with slot 5 still matching the baseline. A subsequent Hypershift
edit changed all three slots. The Normal assignments continued to match
their baseline. Metadata writes followed the key writes. An explicit
restore after each edit returned both layers and all 250 metadata bytes
to the original fixture state in all three slots. Both runs produced the
same 346 raw frames. The private receipt SHA-256 is
`fe26df38d68baeee9b439d75ccb753fad1ecedd36d092786eb62eef2d8a9498d`.

### BlackWidow V4 onboard assignment and metadata replay

The official product 647 middleware manifest still reports build
2609301522, SHA-256
`9456ae30d71314be07210aeb6856e2e2ab3c2831279ec65caba9c466192fd08b`.
The pinned main asset registers `obmEngineKeyboardCalMaxMem` in
[192113,192295). The common bundle selects chunks 9126 and 3638 in
[1199630,1200134), and the layout helper [2348040,2348570) falls back to
the stock keyboard map when the registration supplies no overrides. The
stock A rows [804467,804636) and [829875,830060) both use selector 31.
The mode enum [867298,867337) gives Normal 0 and Hypershift 1.
[Razer middleware manifest](https://apps.razer.com/synapse/products/647/mw/manifest.json)

REA 6.7.0 recorded the selected bodies in
`ev_ee0b5aa068df36d461ebab2a9f9ee0ff3ffef545c3c62b2c02b04c718e074e60`.
The scheduler uses slot selection and default mapping [1574178,1574681),
queue [1617006,1617743), planner [1620404,1621137) and per-slot runner
[1869407,1870575) in the pinned common bundle.
Chunk 3638, SHA-256
`c941339840d528d2f3c9c8b694b9880502f8efd6412e508c16c0c704245909af`,
extends the engine in chunk 9126, SHA-256
`49551d578c86b1ddc4949a819bbed6966b9eced8b30451d32ead334810aa34bc`.
Chunk 9126 handles assignment reads and writes [93391,98037) and profile
record reads [28650,30657) and writes and hash updates [50847,53924).
The protocol class's profile record methods are in [168780,169961).

Two isolated Chromium planner replays used the pinned scheduler bodies
with fixture profiles and mapping adapters. An edit with the active
profile in slots 3 and 4 queued the default row followed by the new row
for slots 3, 4 and 1. An unchanged assignment queued the current row alone.
An unbound profile queued slot 1 alone. Removing an alternate assignment
queued that layer's default. The private planner receipt SHA-256 is
`827369ff8ded0cec49b6afe6e9417c7427d89390a36b97faf8eec2ea0bd6b2bb`.

The separate per-slot replay loaded the pinned protocol class and engine
chunks. Both layers used the ordinary 10-byte single-assignment path.
With simulated HID replies, slot 4 refused all 20 attempts at the Normal
edit. The runner reported completion. Independent key and metadata reads
found that only slots 3 and 1 changed. The Hypershift edit changed all
three slots without disturbing their Normal assignments. After each edit,
an explicit restore returned both layers and all 250 metadata bytes to
their fixture baselines. Both runs produced the same 346 frames. The
private receipt SHA-256 is
`662ccb69b21e26f8db3adb3d4926e2f0d71928fb7fc51bb0dd053b7013c47e05`.

## Rust verification

The [shared codec](../../crates/razinux-protocol/src/keyboard25.rs) matches
all seven request frames from each pinned renderer run and decodes each
paired reply. It uses the common protocol 2.5 checksum and transaction
checks. A single assignment preserves the reported data size and up to
five returned bytes. Batch readback preserves the returned class, key and
mode, including mode 2 when the reference fixture requested mode 1.

The single-assignment codec also matches each distinct request in the
10-byte onboard capture. It bounds data to the shorter payload and rejects
the failed slot's response. Later reads preserve the mixed result and
the restored result. The frame codec leaves transaction policy to the
lab edits below.

The request encoder bounds a batch to eight keys and a write to the space
available after its five header bytes. The decoder rejects a partial batch
row or failed status. These checks are Rust validation policy. A successful
setter reply describes the returned data. Physical confirmation still needs
an independent read and an input observation. The codec exposes no keyboard
control through the native backend.

The [single-slot lab edit](../../crates/razinux-protocol/src/keyboard25/onboard_edit.rs)
requires both key layers and the complete profile record to match their
baselines before writing. It sends one key write, reads both layers, and
verifies the whole record around the four metadata writes. It reads both
layers again before reporting success. These checks and the absence of an
automatic retry are Rust validation policy. The caller supplies the
complete mapping or a separately derived hash. The isolated tests
match the measured frames and cover a refused write, a layer mismatch and
metadata drift. Physical behaviour remains outside this lab edit.

Rust tests exercise the shared edit against captured pairs from both model
replays. The slot 3 frames match after allowing for the transaction byte;
the tests independently verify that a refusal in BlackWidow slot 4 or
Huntsman slot 5 stops without a metadata write. The feature remains
available to the protocol lab alone.

### Deriving the mapping hash

REA 6.7.0 recorded the normalization and cache update in
`ev_78bc10e0ca70428fc600fcc644b177c34a5930c8582b2f34bf28d71d428f2e43`.
The BlackWidow build 2609301522 uses chunk 9126 [25851,26865) and
[52971,53924). The Huntsman build 2610210956 uses chunk 396
[25079,26085) and [52330,53279). The chunk hashes appear above.

The engines collect the mappings for the supplied button list and mark
their layers from the assignment table. They rebuild keyboard groups in
key, modifiers and extended-key order, sort rows by the UTF-16 input
identifier with its layer suffix, then take the first six lowercase
hexadecimal characters of the MD5 digest of the JSON. Other group payloads
retain their normal JavaScript serialization order. An empty button list
produces six zero bytes. A non-empty list with no mappings hashes an
empty mapping array.

Isolated Chromium loads of both pinned engines produced identical JSON
and hashes in seven fixture cases. These covered layer changes, reordered
button lists, keyboard groups with optional fields, and non-keyboard
payloads that exercise UTF-16 ordering and JavaScript number formatting.
The fixture intercepted metadata writes in memory. Private receipts
have SHA-256 `43bba6d4b79e88d9b77584d9ed0d9bf595d201b9ddafe62824606f7e8e24c018`
for BlackWidow and `4c489f0cd7ce142b9dcbc8f26e213a96d0ff438294ce48cd8aac281de9955645`
for Huntsman.

The [Rust normalizer](../../crates/razinux-protocol/src/profiles25/mapping_hash.rs)
matches every recorded JSON document and hash. The plain-key planner uses
the supplied complete observed mapping to check the stored baseline hash
and derives the new hash after changing only the selected key's usage.
The Rust tests replay both models' captured requests and readbacks from
plans with derived hashes. An observed mapping with a conflicting hash
fails before transport. Eight runs through the isolated native
Linux HID session used the derived plans, rejected stale mapping data
before transport and matched the earlier BlackWidow fixture traces.
The private receipt SHA-256 is
`8818f123cb03b90bc4a9957fb65b1fece92433df55c7f9087fdbf15863cc776e`.
Collecting the complete mapping from a live keyboard remains open.
Matching a six-byte hash alone proves neither slot identity nor that
the caller supplied a complete snapshot.

### Reading a complete set of assignments

REA 6.7.0 recorded the initialization, selector builder, layer reads and
row conversion in
`ev_1d3f1a8bf975e29343288de1c3eb2522f6e89323767571805cdbf5ed1f9d7acc`.
BlackWidow 2609301522 uses chunk 9126 [72543,78431) and [92477,96980).
Huntsman 2610210956 uses chunk 396 [71990,77872) and [91922,96411).
The reader takes its button list from the loaded product layout and
the firmware IDs in the keyboard map. It applies the layer-specific
exclusions before reading. This route does not call the protocol's
key-list getter.

The isolated renderer ran both pinned initializers against the stock
product button lists. Edition detection and the Huntsman analogue
follow-up were recorded as fixture callbacks. BlackWidow used 222
individual 10-byte reads for 111 selectors across both layers. Huntsman
used 24 batch reads for 186 assignments across 96 selectors. Its
Hypershift exclusions were selectors 75, 80, 85, 76, 81 and 86. Those
counts apply to the pinned product configuration and fixture layout.
The test returned a Hypershift row to the first Normal request in each
engine. Both continued collecting. BlackWidow interpreted the row under
the requested layer, and Huntsman retained its reported layer flag
inside the Normal result. The repeats produced identical receipts.
Their SHA-256 digests are
`b2ec2812487a187f7de5a0f9ef573cca5b94fca37d715b1c50c3eb18ae499518`
for BlackWidow and
`df51bd46f13b440b3ff94becd24a341b16d380387f228007cfcae6a63de3e1fc`
for Huntsman.

The Rust [slot reader](../../crates/razinux-protocol/src/keyboard25/onboard_edit/snapshot.rs)
uses the corresponding single or batch strategy for an explicitly
supplied model and layout list. It keeps both layers and the raw
assignment fields. It requires the complete requested selector set
and rechecks the full metadata record after the reads. It rejects the
aliased reply and reports partial or incompatible replies as errors.
These checks are Rust policy. The tests match the full captured wire
sequences after transaction normalization. Snapshot acceptance still
needs physical equipment and conversion of all observed assignment
types before the snapshot can drive a hash-verified edit.

### Selecting the slot layout from the edition report

The middleware manifests for BlackWidow V4 build 2609301522 and
Huntsman V3 Pro build 2610210956 matched the pinned copies when checked
again. REA 6.7.0 recorded the edition request, runtime layout selection
and button-list branches in
`ev_f661190af21c276ab3c81c26ddea72d2616232f21ccfbb6715016c5e7c4ee6ed`.
The code ranges below use UTF-16 offsets.
[BlackWidow manifest](https://apps.razer.com/synapse/products/647/mw/manifest.json) ·
[Huntsman manifest](https://apps.razer.com/synapse/products/678/mw/manifest.json)

| Model | Pinned common bundle SHA-256 and ranges | Pinned device bundle SHA-256 and ranges |
| --- | --- | --- |
| BlackWidow | `99bdfcd2b40c068a7440dc4b79a92029a64ea0c4b8cccd312e43b4546a835b88`. Runtime selection [2308840,2309643), layout helpers [2348040,2348832), request header [873048,873160). | `beac5bf0186d621f0a704a3d9f1162a33a56716ce1e07bddef899afe3b3f4e3e`. Edition wrapper [125575,125786), reader and decoder [3129,3349). |
| Huntsman | `7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451`. Runtime selection [2266367,2267133), layout helpers [2303507,2304239), request header [880753,880865). | `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440`. Edition wrapper [124167,124376), reader and decoder [2365,2583). |

The replay loaded each pinned product's exported layout tables and ran
the actual protocol 2.5 edition getter with simulated HID replies.
The three payload bytes are keyboard layout, edition and firmware ID.
Synapse validates the layout against the product's advertised layouts
before choosing a button list. An unavailable value retained the fixture's
runtime layout 1. The onboard engine independently retained the raw
layout value from its own edition read.

BlackWidow used its stock 111 selectors for all 16 advertised values.
Huntsman used its 103-selector UK table for advertised values 3, 4, 6, 7
and 10. Its other four advertised values, including Japanese layout 12,
used the 96-selector stock table. The UK table removes selector 29 and
adds 42, 45, 119–123 and 126. Both Huntsman tables kept the same six
Hypershift exclusions. The repeated reference receipts have SHA-256
`8bad57d421b2a356a0eaa9dc25f1f5a3b6d3345b1f3997224dfcad1a4acb0582`
for BlackWidow and
`95c03bbb3c5091a7dd14d92487e9a77ab8d305bcb3defeacd3d079d391c9bafb`
for Huntsman.

The [Rust selector](../../crates/razinux-protocol/src/keyboard25/layout.rs)
uses the captured selector order and the matching single or batch reader.
The native lab checks the full edition report on both sides of the
snapshot. An unknown layout stops before assignment collection. A change
during collection discards the snapshot and requires a fresh session.
These checks are Razinux validation policy.

The isolated Linux HID guest used the measured USB descriptor carrier
with simulated keyboard replies. It read 222 BlackWidow assignments,
186 stock Huntsman assignments and 200 UK Huntsman assignments. The
unknown and changed layout cases produced no slot result. All five
cases ran twice with matching wire traces and zero setting writes. The
acceptance receipt SHA-256 is
`7394aff29e60a54092dc61221a3a25bf7141c00d159a95b25e479231a8078e38`.
Physical edition reads, automatic desktop layout selection and firmware
validation remain open.

### Rebuilding a slot mapping from the raw rows

REA 6.7.0 recorded the branch dispatch, key conversion and modifier
ordering in `ev_655c4191cac009a5b5b3e4dcec8e289a289fa432b0520b571731690eefb6271a`.
BlackWidow 2609301522 uses chunk 9126 [962,6306), [13832,14669) and
[98038,98896). Huntsman 2610210956 uses chunk 396 [772,6016),
[13508,14009) and [97467,98333). The engine chunk hashes appear above.

Both pinned engines collected a full stock layout using 24 explicit
fixture assignments alongside the remaining plain key rows. The
fixtures exercised modifier ordering, a standalone modifier, disabled
keys, mouse buttons and double click, profile navigation, media and
Hypershift. The same raw examples produced the same mapping groups on
both models. The fixture then changed one plain key in each complete
mapping and recovered the original hash after restoration. The repeated
receipts have SHA-256
`078ad93378ba7f0b8ff455b6331445274ee30e820763b3c06d3e1b4d92c43807`
for BlackWidow and
`caa4a5441f2d7ee52fe2a526e5cd4a586337e6ea825bf38155cc9267bd5d5f9e`
for Huntsman. The renderer used simulated HID replies and recorded the
hash update in memory.

The [Rust conversion](../../crates/razinux-protocol/src/keyboard25/onboard_edit/snapshot/mapping.rs)
reproduces the measured groups using the selected layout's input IDs and
HID templates. The planner checks that the target has a corresponding
plain key template and that the observed mapping matches the stored
hash. Both models' full fixture hashes match before and after the edit.
The planner rejects an unsupported row anywhere in the slot. Macro,
analogue and other unverified assignment conversions remain open, along
with selecting these layouts and reading the complete mapping on hardware.

An isolated QEMU 11.1.4 guest on Linux 6.18.67 ran the Rust edit through
`hidapi` and `hidraw` as UID 1000. It used the measured wired Naga Pro
report descriptor as a carrier for each model's replay. Its `dummy_hcd`
gadget kept both key layers and all 250 metadata bytes in memory and
answered reads from that state. Each layer's edit and restore took
46 exchanges on both replays. A layer alias stopped after two reads before
any write. A refused key write stopped after one attempt with zero
metadata writes. Two runs of each case produced identical wire traces
for each model. The guest removed the HID node after each run.

The Huntsman receipt SHA-256 is
`1683413834ca3c270452b6ebc5d605188292503b47201468d9584716a9c932e7`.
The BlackWidow receipt SHA-256 is
`3e3ce71b0d1eb11191297ea614a148a528cca164f293bd38460bae109d2b1052`.
This verifies the Linux feature-report transport and the Rust transaction
against simulated device state. Enumeration, emitted input, reconnect
and firmware restoration still require both physical keyboards.

### Coordinating onboard slots

The [batch lab](../../crates/razinux-protocol/src/keyboard25/onboard_edit/batch.rs)
accepts explicitly selected slots for one key and layer. It uses each
slot's own baseline and expected profile hash. The queue retains the
caller's slot order, and each metadata write follows verification of
that slot's edited key and unchanged other layer.

The batch continues past a key-write refusal only when the raw status
and echoed slot, key and layer match the request, and independent reads
confirm both original layers and all 250 original metadata bytes.
An uncertain operation stops further writes and reports the slots it
skipped. A completed queue re-reads both layers and the whole record in
every slot after the last write. If final verification stops early,
successful outcomes describe their last independent read. An explicit
restore can use each confirmed slot's separate original assignment.
This verification and the single attempt per write are Rust policy.

The test inputs use the measured checkpoints in both isolated Synapse
replay receipts above. The Normal cases produce the sequence applied,
refused and unchanged, applied for slots 3, 4 and 1 on BlackWidow and
3, 5 and 1 on Huntsman. Both cases write metadata only to slots 3 and 1.
The Hypershift cases confirm all three edits. The tests restore both
cases and compare every metadata byte and both key layers against the
baseline. Additional fault tests inject a mismatched status or selector,
state drift and transport loss.

An isolated Linux USB guest also ran the batch against the BlackWidow
checkpoints using the same measured descriptor carrier. The client
passed raw HID replies to the Rust codec so it could check the exact
refusal status byte and echoed selectors. The mixed Normal edit and
restore took 135 exchanges. The complete Hypershift edit and restore took
174. An unknown status stopped before the third slot, and a late change
to the first slot was detected in final readback. Two runs of each case
produced identical traces. The private receipt SHA-256 is
`00662c4a4ae07315eb1c52117fc522cd5b98df20217e687f04e65b636915a944`.

The [native lab session](../../crates/razinux-platform/src/hid/keyboard_onboard.rs)
reused the pinned HID handle and exclusive lock on the isolated USB
fixture. It validated the observed USB parent before and after each
exchange and passed the correlated raw reply to the batch. In the repeated
BlackWidow guest cases, a second session and a mismatched parent were
rejected before any report. A busy reply caused one extra read with no
extra write. With that read accounted for, the four traces matched the
earlier guest receipt byte for byte. An unknown status or final readback
drift closed the session to further operations. The native session
receipt SHA-256 is
`b7ea11500aa5ef3d6ba9ce6167e686b200a68fa33b76a74e37b9df2dd9ebe97f`.
Live slot admission, delivered input and physical persistence remain open.

### Reading, editing and restoring through the native lab session

The same feature-gated session can now read a complete slot through the
pinned HID handle. It checks the observed USB parent before and after each
exchange and returns the raw rows and verified metadata for the planner.
The caller supplies the model, layout and slot. An invalid layout fails
before the first exchange. A failed observation after exchanges begin
requires a fresh session.

An unprivileged client ran both mixed assignment fixtures through Linux
6.18.67 `hidraw` in the isolated QEMU guest. Each case read both layers,
derived the mapping hash, changed one Normal key, reread the entire slot,
restored the key and reread the entire slot again. The final snapshot
matched the baseline. BlackWidow used 748 exchanges with single
assignment reads and Huntsman used 154 with batched reads. Each sent
two key and eight metadata writes, including restoration. An unsupported
assignment and a changed metadata record each stopped after 32 reads
with zero writes. Every case ran twice with matching wire traces. The
acceptance receipt SHA-256 is
`dd6a69ea508bff03470b2d792e6b0dff4a09dabf55fafcf26e095d04fe9aa150`.

The guest replayed the pinned Synapse observations using a simulated USB
device. Physical keyboard readback, delivered input, reconnect and
desktop Apply remain open.

### Verifying a staged edit against the whole slot

The [staged transaction](../../crates/razinux-protocol/src/keyboard25/onboard_edit/snapshot/transaction.rs)
keeps the original assignments and metadata. Apply rereads both layers
and the full record before sending a write. After the key and hash
transaction, it reads the whole slot again and checks that only the
requested assignment and expected hash changed. A correlated refusal
requires an unchanged full readback before Razinux reports it as such.
The checks are Razinux validation policy.

The Linux HID guest ran the same two simulated keyboard fixtures with
this transaction. It verified edit and explicit restoration in 1,196
BlackWidow exchanges and 206 Huntsman exchanges. An unrelated assignment
change with unchanged metadata stopped before any write. The same change
after a successful key and metadata write made the result unconfirmed.
The refusal case attempted one key write, sent zero metadata writes and
confirmed that the complete slot was unchanged. Each case ran twice with
matching wire traces. The acceptance receipt SHA-256 is
`c2525a9afb619e3a1a2de14b62cf71fdb85fe51cf0f7abacf1a3d60f6cd032fe`.

### Carrying a keyboard slot edit across the worker boundary

The [private device worker](../../crates/razinux/src/device_worker/keyboard.rs)
returns the slot's raw assignment rows and a digest over the assignments,
complete metadata, layout selectors and Linux USB and HID generations.
Apply opens a new worker, reacquires the lock, reads the slot and verifies
that digest before it stages the edit. The guarded native transaction
checks the slot again before the first write. The worker must exit cleanly
before the caller accepts an outcome. A lost worker reply or failed final
readback leaves the edit unconfirmed. Assignment rows use a compact
encoding so both stock layout reads fit an unchanged 4 KiB worker frame.

The ordinary-user Linux USB guest launched the compiled Rust CLI and its
actual private workers. The BlackWidow fixture completed the read, edit
and explicit restoration in 1,656 requests. The Huntsman fixture used
270. The baseline drift case sent no writes, and the final-readback drift
case returned unconfirmed after its write. A correlated refusal attempted
one key write, sent zero metadata writes and returned the unchanged slot.
Both keyboard models and the three fault cases used simulated replies.
Each ran twice with matching wire traces. The acceptance receipt SHA-256
is `e706bd8d280fbb4dbada12be827c0cd27ab3efdd135946077d22f302c72d0bd2`.
The option is available to feature-gated acceptance builds.

### Keyboard slot jobs through the per-user service

The [resident](../../crates/razinux-service/src/session/dpi/keyboard_slot.rs)
resolves the selected connection from its current inventory. The start
request contains a connection handle and the layout and edit data. The
resident and worker resolve the corresponding HID path and generation.
A read and an explicit Apply use the same job interface. Only the peer
that started the operation can poll its result. A job that loses its USB
connection during Apply is reported as unconfirmed.

An ordinary-user Linux guest ran the compiled resident in native-device
mode and sent requests through its Unix socket. It discovered the
simulated interfaces through the regular inventory worker. Both
keyboard fixtures completed an edit and explicit restoration. A stale
draft sent zero writes, a final-readback mismatch returned unconfirmed
and a correlated refusal returned its unchanged slot. The service test
also rejects an ineligible USB connection, a malformed layout, a
different peer and an unrelated Apply result. Each guest case ran twice
with matching wire traces. The acceptance receipt SHA-256 is
`70d77a78c664ee81d07fcd2c57240a337ce5a39cc8e93f218178a1b89327dc51`.
Physical keyboard validation remains open.

### Reading an edition-selected slot through the service

The feature-gated job can take a known model and slot in place of
caller-supplied selectors. The private worker reads the edition on both
sides of the snapshot using the [native reader](#selecting-the-slot-layout-from-the-edition-report).
It returns the layout, edition and firmware fields with the slot rows.
The snapshot digest covers that full report, the selected model and slot,
the Linux USB and HID generation, the metadata and the assignments. Both
IPC boundaries check the ordered rows against the table for the reported
layout. Unknown layouts or edition changes produce a read error.

The model is an explicit input to the isolated fixture. The edition
response provides layout information for that model.

The ordinary-user Linux 6.18.67 guest ran the compiled native service,
private worker and client over the actual Unix socket. It reported 222
BlackWidow, 186 Huntsman stock and 200 Huntsman UK rows from the
simulated HID replies. The unknown layout stopped after one edition
request. The edition change discarded the 186 collected rows. Each
case ran twice with matching wire traces and zero setting writes. The
read acceptance receipt SHA-256 is
`5ccf82d8e6c1d837effb163b3995aea93fcb4bae6ac9a2a5d5e391727b556467`.

### Applying an edition-selected keyboard edit in the lab

An explicit Apply carries the complete edition observed with the draft.
The worker repeats the slot read and compares both the edition and the
digest before staging the edit. The original assignment and metadata
checks still precede the first key write. On the same pinned HID handle,
the worker queries the edition after those checks, after the metadata
baseline read and before the first metadata fragment, and after the
complete slot readback. The worker compares all three edition fields at
each checkpoint. A mismatch before the key write returns a stale draft.
A mismatch before the first metadata fragment skips the metadata writes
and leaves the earlier key write unconfirmed. A mismatch at final
verification also leaves Apply unconfirmed. The edition checkpoints
are Razinux validation policy around the existing measured requests.

The ordinary-user Linux 6.18.67 guest ran the compiled service against
both stock keyboard layouts with simulated HID replies on the pinned
USB descriptor carrier. The client verified edit and explicit
restoration on BlackWidow V4 and Huntsman V3 Pro. A firmware-field change between
draft and Apply and a layout change at the first key write checkpoint
both sent zero setting writes. A layout change at the metadata checkpoint
sent one key write and zero metadata writes, then returned unconfirmed.
A change at final verification returned unconfirmed after one key write
and four metadata writes. A correlated refusal returned its unchanged
state after one key write attempt and zero metadata writes. The seven cases
ran twice with matching wire traces. The acceptance receipt SHA-256 is
`e1fd06156d25683cc65becc012c708e2f7da60b2a38fdbf21f0d0a0a26036513`.
Physical keyboard and firmware testing remain open.

### Built-in lab mapping catalogue

REA 6.7.0 recorded the initialization and assignment collection bodies
in `ev_d55d2c42e5c58784de43dd2b60ca7d3fde1e0ec31538770f4588e880c8a96000`.
These are the pinned BlackWidow V4 build 2609301522, engine SHA-256
`49551d578c86b1ddc4949a819bbed6966b9eced8b30451d32ead334810aa34bc`,
at UTF-16 ranges [72543,77708) and [92477,96980), and Huntsman V3 Pro
build 2610210956, engine SHA-256
`f4003c3faefea376970ebd82bfa5196b264dd2c6a88f098dcf60ec8a0fa37446`,
at ranges [71990,77153) and [91922,96411). The initialization builds
the firmware selector and HID usage tables. The assignment collector
uses those tables to project the returned rows.

The repeated Chromium runs loaded verified local middleware bytes
and exercised all 25 advertised model and layout combinations.
They found one BlackWidow table and two Huntsman tables. For the
three representative layouts, the collector replayed the full set of
126 keyboard usages in both layers, including the Normal-mode fallback
when a usage is absent in Hypershift. The Rust catalogue constructs
that mapping from the measured input IDs, usage ranges and extended
key values. The stock tables reproduced both reference hashes per
model. Across its two UK-layout passes, the reference requested the
Hypershift batch containing selectors 121–126 and omitted those six
rows from the profile mapping. A follow-up isolated replay identified
which UK-table assignments can use the built-in Apply catalogue.

The repeated browser receipt SHA-256 values are
`aedcbb713f5057019604feee486a19319b32918dab1390796315ca48f35ed05b`
for BlackWidow and
`833e610b453c2968d477a3932fd27371c6019023f8ece6ff17cdbc0d7b8d5a4f`
for Huntsman. The collector consumed simulated HID getter replies.
The engine's mapping hash setter was captured in memory.

An edition-selected lab client can omit the Apply mapping templates.
The worker resolves the stock catalogue from the model and the fresh
edition and verifies the reconstructed hash before staging the edit.
Explicit template requests remain available for the desktop lab.

The Linux 6.18.67 guest ran the native service and private worker with
simulated replies on the pinned USB descriptor carrier. A client
omitted the templates for both stock models. Each completed an edit and
explicit restoration twice. Both models produced the same wire traces
as the earlier explicit-template runs. An initial concurrent BlackWidow
TCG run reached the worker deadline before its first setting write.
The two completed BlackWidow runs used KVM. The native receipt SHA-256
is `2b5ba7c36dd5517d43671acaa4f64c31eca133b9a3feb2ff08d0f8c21d81ff18`.
Physical model and firmware validation remain open.

### Huntsman UK-table slot hashes

REA 6.7.0 recorded the collector at UTF-16 range [91922,96411) and the
mapping projection at [97467,98333), record
`ev_8cc5c077a0fb24d83321e885632db437414f928f2073748ca87b1a0569f174f5`.
The pinned build 2610210956 chunk `obmEngineKeyboard.a4a4a8700046736d0f2c.js`
has SHA-256 `f4003c3faefea376970ebd82bfa5196b264dd2c6a88f098dcf60ec8a0fa37446`.
The collector stores the first Hypershift row of the affected batch
(selector 120) before the missing default template aborts the remaining
rows in that batch. The next batch still runs.

Two runs of the pinned middleware with simulated USB replies produced
identical receipts. Each of the five UK-table editions (3, 4, 6, 7 and 10)
returned 200 assignment rows. Changing only Hypershift selectors 121–126
left the projected hash at `70abfe`. Changing selector 120 changed it to
`99de7d`. Changing the A key to HID usage 7 in Normal or Hypershift produced
`550442` or `3e01fc`, respectively. The replay receipt SHA-256 is
`d24e6ac2b42a6921d3f72eec5c260c0e13da0ab67e2b7145f6c12551a7162fa0`.

The Rust worker uses that projection only for the built-in catalogue
selected by the fresh edition report. It requires the complete raw
observation, compares all 200 rows before and after the edit, and refuses
a catalogue-backed edit to selectors 121–126 in either layer. External
mapping templates cannot opt into the projection.

The native Linux 6.18.67 QEMU guest ran the service and private worker
with a simulated HID device and the measured descriptor carrier. Two runs
per case verified the Normal and Hypershift A edits and restoration with
full readback. Two further cases verified zero setting writes when a raw
row omitted from the projected hash had changed or an unrepresented key
was staged. The guest receipt SHA-256 is
`24dfb195aaa864f39824676fc498747ca6006be31ab36c6604e76af668203e34`.
These checks cover the isolated worker. The desktop uses this projection
for its bundled UK-English editor. Physical keyboard validation remains open.

### Keyboard Keys desktop lab

The feature-gated desktop opens the handoff's **Keys** screen for the
isolated USB connection when it has a local lab layout file. In
edition-selected mode, the file supplies a display name, a selection
containing the pinned model and slot, and a list of layout variants.
Each variant contains the reported `keyboard_layout` value, mapping
templates and display geometry. The service chooses the assignment
selectors and the desktop chooses the matching variant from its
readback. A missing variant leaves the read available and editing
disabled. The draft carries the complete observed edition and digest
into the guarded Apply path.

Set `RAZINUX_KEYBOARD_LAB_LAYOUT` to the local JSON file in a
feature-gated build. A Huntsman configuration uses
`"selection": {"model": "huntsman_v3_pro", "slot": 3}` and lists the
available variants under `layouts`. Each variant has
`keyboard_layout`, `mapping` and `geometry`. The BlackWidow model value
is `black_widow_v4`. Geometry and mapping templates are supplied local
acceptance data. Explicit lab layouts can also supply their own
selector list.

**Read assignments** obtains both layers from the service. Only plain
tap assignments with compatible templates and both observed layer rows
can be staged. Unsupported controls use the existing unmapped state.
The dock applies one staged edit or discards it.

The 1280 × 800 desktop regression used the measured USB interface
shape and pinned Huntsman mapping templates with a simulated service
provider. It switched assignment layers, staged and discarded an edit
without sending any Apply request, then applied the change and restored
the original key through two explicit dock actions. The desktop
confirmed each result from the corresponding returned slot. The
1280 × 800 demonstration window was compared with the supplied Keyboard
Keys render. Its screenshot SHA-256 is
`fdf416ebf70e6ff28992d9bcd0c199bc8816b1656e5089be844e3cae1886e34c`.
An edition-selected 1280 × 800 desktop regression rejected editing
for a reported UK layout with no local variant. A fresh read selected
the configured stock layout and restored a Normal-layer edit using the
edition returned with the observation. In the isolated Linux 6.18.67
guest, the desktop rendered and drove the same screen offscreen against
the compiled native service and private worker. It switched layers,
discarded a draft and confirmed an edit and explicit restoration on the
simulated Huntsman stock fixture. Both runs matched the previously
verified 282-request wire trace. The verifier observed zero writes
before the two dock Apply actions. The desktop acceptance receipt
SHA-256 is `b4716b365516e5f80d3ac37513b8c916d5b1ff25bfacdd7637e8aa69a9a9de3e`.

### Bundled UK-English desktop layout

The Huntsman V3 Pro desktop uses the UK-English diagram when the firmware
report returns layout 6. The pinned build 2610210956 chunk
`6737.f5d4ab06d453c701b8ee.js` (SHA-256
`7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451`)
contains `PC_English_United_Kingdom = 6` at UTF-16 range [885130,885855).
The [UK-table middleware replay](#huntsman-uk-table-slot-hashes) selected
that edition, queried all 200 rows and used the same selector table as
the other four editions in its UK-table group.

The original keycap drawing uses the stepped Enter and three-row ISO
position changes from Razer's keycap guide (PDF page 6, SHA-256
`c3028f016d62a4e20d4685a2b173d0b62258db3beb42b8fc195f52e074a96876`).
The ANSI backslash position drops out. The UK `#`, Enter and backslash
join to the observed selectors 42, 43 and 45, respectively. Selectors
121–126 remain selectable for readback, with the tap editor disabled
in either layer. [Razer UK model](https://www.razer.com/gb-en/gaming-keyboards/Razer-Huntsman-V3-Pro/RZ03-04970300-R3W1) ·
[UK ISO SKU specification](https://www.scan.co.uk/products/razer-huntsman-v3-pro-wired-mechanical-gaming-keyboard-full-size-black-rgb-analog-optical-gen2-switc) ·
[Razer keycap guide](https://dl.razerzone.com/master-guides/RazerPBTKeycaps/RazerPBTKeycapUpgradeSet-en.pdf#page=6)

The 1280 × 800 offscreen desktop ran against the native resident in an
isolated Linux 6.18.67 guest with a simulated HID device. The test activated
Enter by clicking its upper extension and verified that F12 stayed read-only
in both layers. It discarded a draft and confirmed an A-key edit and
restoration in each layer, with two matching runs per layer. Each run
matched the 296-request service trace adjusted for edition 6. No setting
writes occurred until the explicit dock Apply actions. The desktop receipt
SHA-256 is `e67a9afd03f7887c3a725501e74e7cd0b05ec3c99b65451eb55cc6411245fccf`.

### Bundled US desktop layout

The feature-gated desktop can draw the built-in US-English layout for
the two stock models. The same pinned edition replay decoded value 1 as
PC English (United States) in both products. The locale enumeration is
at UTF-16 ranges [877629,878354) for BlackWidow and [885130,885855) for
Huntsman in their pinned common bundles. The shared excerpt SHA-256 is
`e0475f7dfde4e1b4f4b752e6e803c19813acffe372058713bbee17a18ed5bf26`.
See [Selecting the slot layout](#selecting-the-slot-layout-from-the-edition-report)
for the REA record and runtime receipts.

The core typing area, navigation cluster and number pad use original
Razinux keycap drawing code. The physical key placement follows the US
hardware diagrams on printed page 3 of the official product guides.
The guide SHA-256 values are
`58a8c3a82ca39c9d0c54430bf0641be9c22bf495c2ec5b9d02009f587bf78542`
for BlackWidow and
`04588699d9c48f40f3dc71e29fa5cc6f80b55cd85815239521eab85a9fd8d6e8`
for Huntsman. [BlackWidow V4 guide](https://dl.razerzone.com/master-guides/RazerSynapse3/BLACKWIDOWV4-00000647-en.pdf#page=4) ·
[Huntsman V3 Pro guide](https://dl.razerzone.com/master-guides/RazerSynapse3/HUNTSMANV3PRO-00000678-en.pdf#page=4)

The desktop joins those positions to the measured USB usages in the
catalogue and keeps keys without observed selectors visible for
orientation. Selecting such a key leaves assignment editing disabled.
The retained layout covers the conventional key clusters. The dedicated
buttons and the Fn key require separate selector evidence. The US diagram
requires edition value 1. The Huntsman UK-English diagram uses value 6.
The other Huntsman ISO editions use the labels described below.

Set `RAZINUX_KEYBOARD_LAB_MODEL` to `black_widow_v4` or
`huntsman_v3_pro` in a feature-gated desktop build. The built-in
fixture requests slot 3 and sends the edition and snapshot digest to
the service on Apply. Omission of assignment templates selects the
worker's catalogue. When supplied, `RAZINUX_KEYBOARD_LAB_LAYOUT`
selects the local fixture configuration first.

The desktop test ran at 1280 × 800 against the native resident and
private worker in an isolated Linux 6.18.67 guest with simulated
HID replies. Both stock US models completed read, layer selection,
discard, edit and explicit restoration twice. Both runs for each
model produced the same wire trace. The BlackWidow trace also matched
the prior catalogue replay after the German edition reply and its
checksum were changed to the US value. The Huntsman trace matched
without adjustment. The wire verifier recorded zero writes before the
two explicit dock actions. The desktop receipt SHA-256 is
`9c52e8e1c27e14a60132b97b2aa291bcbc291bde4104c9215126497b4bcb0bcf`.
The geometry regression checks that both diagrams fit the stage and
that the taller keypad caps leave the neighbouring keys unobstructed.

Physical USB admission, automatic physical model identification and
saving keyboard assignments to a profile remain open.

### Bundled German, French, Nordic and Turkish desktop layouts

The Huntsman V3 Pro Keys lab selects German (3), French (4), Nordic (7)
or Turkish (10) from the edition report. The four can use the existing
ISO key positions and onboard selector table. BlackWidow V4 keeps its
separately recovered US layout. [Razer Huntsman V3 Pro layout options](https://www.razer.com/eu-en/gaming-keyboards/Razer-Huntsman-V3-Pro/RZ03-04970400-R3G1) ·
[Full-size Nordic SKU](https://www.inet.se/produkt/6602902/razer-huntsman-v3-pro)

REA 6.7.0 recorded the renderer layout selection as
`ev_e0d32815e1d1d901625588a94b7481aa57c8e169f4d663dab6b607970b5c47dc`.
The pinned product 678 renderer `main.3b17f2db.js`, SHA-256
`67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0`,
loads the layout enum at `[721075,721325)` and selects the matching key
list at `[491828,492230)`. The French, German, Nordic and Turkish lists
are at `[207385,278560)`, `[278563,350000)`, `[350003,420929)` and
`[420932,491825)`. The isolated Chromium replay matched all 104 HID
keyboard-page entries and their drawing anchors against the UK list
for each edition. Replay receipt SHA-256
`8dcd253532caf56edc7b430580605a3a6929724c11940f479e95785f53a8a80d`.

Razinux labels the character positions with the observed glyphs and uses
its existing English names for navigation and modifier controls. The
Nordic drawing shows both Ö/Ø and Ä/Æ on their shared positions. Turkish
Ğ and İ use their conventional printed forms. These display changes
preserve all underlying USB usages, selector IDs and layer rules.

The 1280 × 800 desktop ran against the compiled resident and private
worker in the isolated Linux 6.18.67 USB guest. All four editions passed a
read, discard, edit and explicit restoration in each layer. Before the
explicit Apply there were no setting requests. Each run matched all 296
exchanges in the existing fixture after substituting its edition reply
and checksum. Physical layout and input still need verification. Guest
receipt SHA-256
`8afdabb95fc42c3cc172a3970c046d72b8594e854010677a95f1763a92de884b`.

## Physical acceptance

Neither keyboard was present in the Linux USB observation on 2026-12-12.
For each model and firmware version, record the installed Windows runtime's
loaded configuration when editing one key in each layer. Capture the reports,
delivered key input and restoration, with the selected onboard or software
profile recorded. On Linux, record the actual HID interfaces and access path
before building device fixtures. Independently validate input delivery,
readback, restoration and reconnect before admitting physical controls.
