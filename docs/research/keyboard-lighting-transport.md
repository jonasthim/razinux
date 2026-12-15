# Wired keyboard Chroma command paths

The BlackWidow V4 and Huntsman V3 Pro share the stored-brightness wire
format. Their pinned middleware selects the same device class and claims
interface 03 for USB. This is a shared codec result. Device admission, actual
region capabilities and physical control on Linux still need verification.

## Recovered route

The [vendor catalog comparison](device-catalog.md) pins the two served
manifests and Windows driver bindings. REA 6.7.0 inspected the selected product
configurations, loaders and brightness callers in
`ev_c82381dc541949b673f18a10232c87766459149bfe25b46b33b4f7fc99f7a176`.
Offsets are UTF-16 code units with an exclusive end.

| Product | Build and main SHA-256 | Product settings and device class registration |
| --- | --- | --- |
| BlackWidow V4, 647 | 2609301522 · `5d92f0afc43445c2d90c0d37d1a6dba1692be953ed8814c38490cb6a859765c5` | [147568,148139), [191919,191968) |
| Huntsman V3 Pro, 678 | 2610210956 · `894ffd603f853376ca37adfed67f996684990fe5135002a6d84de3d7a213b26f` | [144641,145662), [223125,223188) |

| Product | Common bundle SHA-256 | Loader, device selection and brightness caller |
| --- | --- | --- |
| 647 | `99bdfcd2b40c068a7440dc4b79a92029a64ea0c4b8cccd312e43b4546a835b88` | [2300524,2300605), [2302252,2304877), [2315582,2316163) |
| 678 | `7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451` | [2258127,2258208), [2259823,2262629), [2272792,2273361) |

The product configs declare four and five on-board slots respectively.
Both register `rzDevice25`. The chosen branches use the interface number from
`DeviceInfo`. They retain a separate interface override for the Blade LED
matrix classes. The brightness caller uses profile 1 when no profile is
supplied and asks the selected class to resolve the all-region selector.

## Isolated renderer measurement

Sandboxed Chromium 158.0.8127.107 executed the pinned webpack loader locally.
The harness replaced the startup entry invocation with a loader export,
replayed the exact registration and selection ranges, and returned synthetic
WebUSB replies. A request interceptor fulfilled script loads with verified
bytes from disk. For BlackWidow V4 the selected class loaded chunks 6525,
7447 and 6913. For Huntsman V3 Pro it loaded 3159, 3689 and 1694. No requests
left the renderer. The original boot flow and a real Synapse session were
outside this measurement.

The actual selected constructors ran both models' brightness calls on
interface 03. Each completed three reads. The default profile and the highest
declared slot discovered regions first, then selected the first returned
fixture region. A direct read of another reported region addressed it
explicitly. Both models produced identical 90-byte frames for the default
profile case. In the later brightness requests only the profile selector
and its resulting checksum differed between the models. Both decoded the
fixture byte 128 as 51%. The complete browser receipt SHA-256 is
`08b3f403cbd401c443b03ecb942dcbe75f2f6accb9b0246aaa6a4aa10c9bc281`.

## Rust verification

The shared [stored-brightness codec](../../crates/razinux-protocol/src/lighting25.rs)
encodes an explicit profile and region. It verifies successful status, exact
payload length, and the echoed profile and region before returning the raw
level. The existing Naga slot-one command now delegates to the same codec.
The keyboard fixture checks all ten request frames and parses the paired
replies. Tests also cover failed status, truncated payloads and mismatched
profiles or regions. The physically captured Naga lighting tests continue to
verify the existing hardware codec.

The keyboard USB product IDs remain outside native lighting admission. Native
support requires direct Linux enumeration of the control interface and
firmware-specific readbacks, including returned regions and profile
selection. Editing and actual LED output have separate acceptance.

The same selected class exposes a [shared assignment command path](keyboard-assignment-transport.md).

## Chroma frame commands

The same BlackWidow V4 and Huntsman V3 Pro protocol chunks expose two
frame methods. REA 6.7.0 recorded the selected encoder and descriptor
source in `ev_9ae9934a47f9c99826d3a9f4f313a7176870a39cba6fa2d2a4b865988e956e76`.
The projection is partial at unresolved minified targets. Offsets below
are UTF-16 code units with an exclusive end.

| Model and middleware build | Protocol chunk SHA-256 | Frame wrapper, encoder and command descriptors |
| --- | --- | --- |
| BlackWidow V4 · 2609301522 | `beac5bf0186d621f0a704a3d9f1162a33a56716ce1e07bddef899afe3b3f4e3e` | [199626,199744), [201525,202016), [85390,85832), [42345,42370), [42569,42594) |
| Huntsman V3 Pro · 2610210956 | `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440` | [200593,200709), [202562,203072), [82459,82922), [40560,40585), [40784,40809) |

The `newChroma_setChromaFrame` method sends class `0f`, command `03`.
It writes five header bytes followed by the supplied colour bytes and
declares their combined length. The `newChroma_setNewChromaFrame`
method sends class `0f`, command `07`. It writes two header bytes
followed by the caller's payload. In the replay the second header
byte changed from `05` to `85` when the caller supplied string
`"1"` instead of `"0"` for its flag.

Both product loaders selected the pinned protocol class in isolated
Chromium 159.0.8154.58. The four request and reply pairs matched byte for
byte between the two models' interface 03 fixtures. The two command `03` requests
declared 11 and 80 payload bytes. Both command `07` requests declared
eight bytes. An independent verifier checked the original source ranges,
request ordering, interface, declared lengths, arguments, padding and
checksums. Its SHA-256 is
`c627e05a8e3d469938a38630422f3381cf68e09db4a3bb91c933606d8906a8b3`
in private evidence `keyboard-chroma-frames-JwYk4L`.

The fixtures supplied all header values and colour bytes. They establish
which bytes the two classes send for those arguments. The installed
Chroma caller, real per-key mapping, Linux HID endpoints, firmware
behaviour, preview cancellation and physical light output still require
observation.

### Shared Rust row encoding

The shared Rust lighting codec encodes command `03` as a profile, region,
row, first column and inclusive last column followed by RGB triples. The
caller supplies the row address. A non-empty row can carry at most 25 RGB
triples in the 80-byte payload. The codec rejects an overflowing last
column before assigning a transaction number. These bounds are Razinux
validation policy.

The Rust test uses both pinned browser replays and compares the complete
reports for a two-colour row starting at column 4 and a full row starting
at column 0. It also checks the correlated fixture acknowledgements.
Both offline loader runs reproduced the original browser receipt byte for
byte. REA 6.7.0 recorded the repeated projection under
`ev_27d373ff75398290a5d25735c7e32aba934e62e5fd492e7125e272c73e2facfb`.
The [matrix fixture](../../crates/razinux-protocol/tests/fixtures/keyboard-chroma-matrix.json)
has SHA-256 `f485da302fa79cdcab1720d5a0c7cd2fa1a3f9e8078d189d6179f39f1768a9d7`.
The existing Naga lighting renderer uses the same encoder for its
previously measured volatile rows. Keyboard key coordinates and native
preview require evidence from the keyboard's Chroma caller and Linux
interfaces.
