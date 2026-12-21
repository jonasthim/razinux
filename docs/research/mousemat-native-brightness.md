# Mouse mat native brightness reference investigation

The pinned [mouse mat reference artifacts](mousemat-saved-lighting.md) were
inspected further to trace saved brightness changes to the native device
boundary. REA 6.7.0 used Ghidra 12.1.4 with its scoped provider readiness
confirmed. Doctor result SHA-256
`8666dbb8f1e56c1e234af6f942ab40214677198f6c330603986ffee20c4cd2ba`.

## Middleware device request

The original brightness task enters the following exported runner functions
in the exact writer chunks documented in the saved-lighting study. The source
ranges are end-exclusive. The original task was replayed twice per model with
device dispatch enabled and an inert queue capturing the original bound
runner arguments. The runner was not executed against hardware. The original
seven slider/toggle actions queued effective brightness percentages
25, 0, 0, 0, 100, 0 and 100. The stock old level was 66 or 100 according to
the original stock export. Every dispatch used the normal-skippable setting
queue, omitted the region, supplied no on-board slots and disabled the force
flag. The original saved toggle and percentage remained distinct.

| Product | Export | Runner | Source range |
| --- | --- | --- | --- |
| 3072 | `Vb7` | `xe` | `[1764763, 1767499]` |
| 3073 | `Vb7` | `xe` | `[1764773, 1767509]` |
| 3074 | `M1b` | `He` | `[1721468, 1724204]` |
| 3076 | `Vb7` | `xe` | `[1764769, 1767505]` |
| 3077 | `gom` | `He` | `[1593516, 1596197]` |
| 3078 | `Vb7` | `xe` | `[1764781, 1767517]` |
| 3080 | `Vb7` | `xe` | `[1764763, 1767499]` |

The runner's recovered normal branch reads slot 1 brightness and uses the
current runtime device-type brightness configuration when the region is
unspecified. It delegates to `rzDevice.getBrightness` and
`rzDevice.setBrightness`. Further branches use the Chroma brightness,
per-device managers or other configured device types. The product-specific startup branches below identify the configured protocol
class. Physical runtime class selection, device reports and effective
regions still require hardware verification.

- Native runner module projection SHA-256 `14a5d534448eb7f8e0dc73cd2172cbfc7db315ee384e889ad82a421020dc5cd2`.
- Native runner function ranges and hashes SHA-256 `93e0fd27644db891ee67db975d555a1e1321931c7e351e4531095a7aacdf03cc`.
- Original dispatch replay SHA-256 `81202a53a7e683b3ed81b08773eb05c7dd7d7fa32c5a5d94e8e2ada1ceac82f1`.

## Firefly Hard Edition Windows driver

The original pinned `RzDev_0C00.sys` SHA-256
`61b7f244fdf519a7c936e5b5d8120dd18c543ff4f2fb51f35572b18e2d0a1e3a`
was inspected with REA at the driver entry and WDF initialization routines.
The static evidence follows the entry through the WDF binding routine and the
driver object initialization with registered callbacks. The callback at
`0x14000c06c` releases the matching driver context. The recovered initialization
code establishes no mouse mat USB setting report format.

| Address | REA evidence |
| --- | --- |
| `0x140006af8` | `ev_5b725ebc81c36df8b8bfbcdd2c2b11b67d5303dc92da9bca58df5b49b4ccf1c4` |
| `0x140006b24` | `ev_6bce8a5190054db32e7693080665ccd6b40d1777c2edddf0412dba72b69c918d` |
| `0x14000d000` | `ev_3562cfe8f88cad0acc8ede5d5436c37e0234a6a707e67a40a1b262f2df4f68a0` |
| `0x14000c06c` | `ev_56841ac0ee9315d44eb73126262648d72d3caa5c0b7c134ae84d967050c4cd3e` |

Before implementing physical mouse mat settings, the configured device class
and its report encoding require independent validation
against a physical device or a recorded vendor transaction. The current Rust
editor therefore retains the measured saved profile behaviour only.


## Product startup protocol selection

The pinned middleware main callbacks were retrieved from the original
per-product bootstraps and executed twice each in isolated Chromium with an
inert feature-registration boundary and inert application startup. REA
6.7.0 recorded the original callback projections as
`ev_5f9e0134de7a68c47d51ba2dc2aad75d15035ba607874fdbda1572d078bd998b`.
The original middleware version and build for each product are recorded in
[the saved-lighting study](mousemat-saved-lighting.md#original-pinned-artifacts).
The declarations distinguish the Firefly Hard Edition's legacy protocol
class and explicit brightness region 5 from the other six mats.

| Product | Middleware main SHA-256 | Callback range | Configured class and region |
| --- | --- | --- | --- |
| 3072 | `2bfc2a9965fd7405c4f4c0ff1d98d2ca3bef82ca820ba7a9eb4ad74399e2f091` | `[150541, 150871]` | `rzDevice25Legacy`, 5 |
| 3073 | `9b3209d3d46e5611791b13fd9d999da793b1d4ccf2b6107dd59172a0fa787a55` | `[151022, 151320]` | `rzDevice25`, unspecified |
| 3074 | `d5c6cda0544bf990bc3f222860b09f54153b84da7de97b7659c83f35f0a42996` | `[158404, 158702]` | `rzDevice25`, unspecified |
| 3076 | `9f75473d6e72b3ee0f395d67ea13255e44d65b86ab44a73b245bca52fdf396e5` | `[150478, 150776]` | `rzDevice25`, unspecified |
| 3077 | `ac2aa8c63525ba21ee888a553e1aa30c01260d43575260bc0cae79dd7fb619a9` | `[160159, 160427]` | `rzDevice25`, unspecified |
| 3078 | `73fa7c3882431aefa68e9e69c516507d0623c1a3043b9ec41e76b42d2bf2a6c1` | `[150761, 151059]` | `rzDevice25`, unspecified |
| 3080 | `6e3b9f0e22e4126ea84986fa504853ed46cf5fed81f657c370d58e5142a5270d` | `[151075, 151373]` | `rzDevice25`, unspecified |

For product 3072, the pinned core writer chunk maps
`rzDevice25Legacy` to lazy chunk 5934 and factory 9943 at source range
`[2348158, 2348209)`. The original main filename resolver declares
`rzDevice25Legacy.8572ec0b4ffb3d16a497.js`. Acquiring that exact chunk
from the product's official middleware origin produced SHA-256
`e317f5f5529ad06c48623bbd645996cc20e238743b3ccc52624734a4abef6f2a`.
The base protocol class is already present in the pinned core chunk.
The recovered base `getBrightness` method resolves a zero region through
its region-list query. The legacy subclass also handles missing or invalid
region input and uses its own region-list and brightness functions. Exact original function and packet
replays are the next evidence requirement.

The original startup callback replay receipt SHA-256 is
`b73a6178581d80d43e70001a32cd37c2bb3d38b361c46a24f838e6dbc2bb40bd`.
These observations establish the original configuration declarations with
the application and USB boundaries inert. The actual Windows device
runtime, firmware report exchange and physical Linux route remain
unverified.

## Original brightness packet methods

The original injector and product startup callback were executed a second
time, with the original feature accessor and route-predicate module admitted
in isolated Chromium. Their four alternate route predicates returned false
for all seven products. The explicit region is 5 for Firefly Hard Edition.
The other six products have an empty protocol feature configuration and the
original main module supplies AllRegion = 0. No actual application start or
USB operation was performed.

REA 6.7.0 recorded the original packet method and helper projections as
`ev_b296c04e25c75828bb121e6a5adab7c90cfa00c9c221b086040908e21f3e3577`.
The core chunk SHA-256 per product is listed in the
[saved-lighting reference](mousemat-saved-lighting.md#original-pinned-artifacts).
The legacy override uses the separately pinned Firefly chunk identified
above. All source ranges are end-exclusive.

| Product | Native getter / setter source ranges | Helper factory module and range | Frame encoder / transfer / reply method ranges |
| --- | --- | --- | --- |
| 3072 | `[1129, 1410]` / `[1411, 1531]` | `93254` `[682974, 701900]` | `[819379, 819673]` / `[823951, 828481]` / `[820908, 823951]` |
| 3073 | `[911338, 911611]` / `[911611, 911734]` | `13953` `[708283, 719061]` | `[819389, 819683]` / `[823961, 828491]` / `[820918, 823961]` |
| 3074 | `[878286, 878559]` / `[878559, 878682]` | `36356` `[679612, 690009]` | `[786336, 786630]` / `[790908, 795438]` / `[787865, 790908]` |
| 3076 | `[911334, 911607]` / `[911607, 911730]` | `13953` `[708279, 719057]` | `[819385, 819679]` / `[823957, 828487]` / `[820914, 823957]` |
| 3077 | `[2155964, 2156237]` / `[2156237, 2156360]` | `65430` `[1155327, 1165726]` | `[2064016, 2064310]` / `[2068587, 2073117]` / `[2065545, 2068587]` |
| 3078 | `[911346, 911619]` / `[911619, 911742]` | `13953` `[708291, 719069]` | `[819397, 819691]` / `[823969, 828499]` / `[820926, 823969]` |
| 3080 | `[911328, 911601]` / `[911601, 911724]` | `13953` `[708273, 719051]` | `[819379, 819673]` / `[823951, 828481]` / `[820908, 823951]` |

The base encoder and the reply parser were run with the original brightness
helper factories under an inert Electron bridge. The replay drove both
mutex-enabled and non-mutex send branches, which emitted identical report
bodies. The reported interface parameter was 0, the logical report ID was
0, and the bridge declares length 91 while passing a 90-byte body and the
report ID separately. The encoder advances the transaction counter 0–30
and uses the shared XOR checksum.

| Protocol | Region-list header size/class/command | Get brightness | Set brightness | Write / read scaling |
| --- | --- | --- | --- | --- |
| Firefly Hard Edition, legacy LED | `50 03 89` | `03 03 83` | `03 03 03` | ceil(percent × 255 / 100) / floor(raw × 100 / 255) |
| The other six mats, Chroma | `50 0F 80` | `03 0F 84` | `03 0F 04` | floor(percent × 255 / 100) / ceil(raw × 100 / 255) |

The getter payload and reply begin with profile selector 1 and region.
Get requests zero-fill the third byte. Write requests contain the raw
brightness in the third byte. The original legacy parser calls these
selectors LED class ID and LED ID. The legacy region-list reply begins
with a count followed by IDs. Chroma parses one five-byte record per
region: ID, update rate, data type, array X and array Y.

In the inert replay, the seven original saved brightness dispatches entered
the original hardware-execution function with the actual recovered feature
configuration. Firefly read and wrote the configured region 5. Each Chroma
mat requested the region list, read the first synthetic reported region
and wrote region 0. The synthetic list used IDs 5 and 9 solely to exercise
discovery. The result establishes the selected commands and arithmetic,
while the physical region IDs and geometry remain unknown.

The original getter was exercised for all 256 raw levels and the setter
for all 101 percentages on each product. The replay also exercised explicit
region selection, zero-region discovery, busy status followed by success,
terminal unsupported status, and transaction wrap. Every report matched
across the two mutex branches. The original packet fixture consolidates
identical Chroma vectors and retains the seven model-specific runner
sequences.

The Rust codec reuses the established protocol 2.5 framing and checks
report ID, size, checksum, transaction and command correlation. It
rejects malformed region-list structure, out-of-range percentages, and
inconsistent reply selectors. A zero-region request permits the reported
region to differ, following the original all-region semantics. An
acknowledgement records the returned value only. A later independent read
is needed to establish applied state.

- Original feature injector and route replay SHA-256 `8a5658dedd14386dd17f0ba0a45f347338c2658ceb73e6c0e8e5e7b0c0321841`.
- Original packet and native runner replay SHA-256 `8c27c403f032e1d7ea55ea91b2dd98ce983397874ec03f245e93ac4436f141f3`.
- REA packet method evidence SHA-256 `14becfd411c2ffa557e4c80712cbed9308def135852673ddacc470fa70895a91`.
- Rust fixture SHA-256 `616cd7791edca32424c689f88460cebe0034c006b41e256e2d66d1b6a5160969`.


The packet replays used synthetic replies and no hardware access. Physical
mouse mat firmware capabilities, Linux interface and report delivery,
actual region readback and lighting effect remain unverified. The
protocol crate exposes the codec and has no active device route.

The Rust workspace passed formatting, Clippy with its declared Rust 1.85
minimum, and every workspace test. No physical setting was written.
