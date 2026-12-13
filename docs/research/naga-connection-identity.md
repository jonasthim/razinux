# Naga Pro connection identity

The Synapse 4 dashboard groups device connections using the model's canonical
product ID and the device-reported serial. When the serial is unavailable,
the dashboard uses the Windows device container ID to keep the connections
separate. Razinux Gear currently groups Linux interfaces by USB parent.
Gear uses the Naga Pro receiver's measured link state to distinguish a
connected mouse from an idle USB receiver.

## Recovered device and dashboard paths

REA 6.7.0 inspected the pinned background manager and dashboard files below.
The dashboard build is 2610281118. The catalog identifies product 143 as
the wired Naga Pro, 144 as its receiver and 146 as its Bluetooth product.
The JavaScript ranges use half-open UTF-16 offsets.
[Reference acquisition](naga-pro-reference.md) · [Device catalog](device-catalog.md)

| Artifact and evidence | Source range and behavior |
| --- | --- |
| Background manager `index-42d42381.js`, SHA-256 `6bdad24882200cc2e778c8136681579737d1c6a5dbcd62615949a02b0f7a286b`, REA `ev_44e25ae99603279a52d3e32e67097c576c8191e20f4c49d4c4dddd95af0e5816` | `_checkUSBDetail` [407844,411596) uses catalog product and dongle IDs. The supported Windows path maps both 143 and 144 to canonical product 143 and retains the original ID and connection type. |
| Dashboard `App.2b77f3ac.chunk.js`, SHA-256 `01c3ea63593a89651268ee0684d57970dded28a5c961bc3e3531edf444fc1e5b`, REA `ev_771430fbc88e6f34e8447aafa93af47d5e1b7b7e62bcd7aa8d94a5e6fe38fdfe` | Module 65153 [178834,178954) excludes blank and unavailable serial values. `Ts` [139611,139794) uses the serial or container ID in combination with the canonical product. Startup [143554,144016) selects among matching records using their device and power state. `xs` [139795,142052) and `Ps` [142053,142801) manage the active connection and backups as records change or disappear. |

The offline replay executed the pinned background classifier using the retained
catalog and ran the dashboard grouping, update and removal paths. With the
same serial on both connections, a wired record and an off receiver produced
one wired card at initial load in either input order. The update path cached
the second connection and promoted it on a later update when the primary
was off. Removing the primary promoted the remaining cached connection.
Different, blank and unavailable serials kept the connections separate.
The startup visibility predicate [144889,145372) also kept a ready battery
receiver with an empty serial and an off power state on a separate card in
the replay. Container IDs and power state were fixture inputs. The harness
supplied the window-management callbacks and used an empty special-device list
for this model. A live Windows run with both paths present remains open.

## Linux observations

The ordinary-user Linux captures independently received the same 22-byte
`00:82` serial payload on the wired USB product `1532:008f` and the active
receiver `1532:0090`. Both captures preserved the Linux connection generation.
The bytes remain private. A later host inspection found both USB parents
present at the same time and both USB descriptor serials set to twelve
zeroes. In that inspection the wired mouse answered and the receiver link
getter reported inactive. A separate serial query between two inactive-link
readings returned command status 4 (timeout) with the same USB generation.
Those returned bytes cannot establish the receiver's paired mouse identity.
[Original Linux getter captures](naga-read-state.md)
· [Receiver status](naga-battery.md#receiver-link-diagnostic)

This establishes a serial match for one Naga Pro across the two observed
paths. A unified Gear card still requires validating receiver identity
acquisition across link transitions, handling two physical mice of the same
model and revalidating the selected connection before an operation. The
Linux USB parent and interface generation remain the route for device I/O.

### Current wired and receiver serial comparison

`razinux naga-connection-status` compares a cabled Naga Pro with a USB
receiver. It selects a unique control interface for each transport. With
multiple devices, pass both paths from `razinux hid-devices` using
`--wired DEVICE --receiver DEVICE`.

The worker checks the receiver link before reading serials. While it observes
an active link, it reads the receiver's device serial, the wired device serial
and then the receiver serial and link again. The existing worker pins the USB
generation on every exchange. Razinux compares the complete raw 22-byte
reports after checking for printable serials with NUL padding. It treats
blank or zero-only values and the Synapse unavailable marker as inconclusive.
Changed links, changed receiver serials and failed reports cannot establish
a match. The command displays only the outcome.

On the current Linux host, the Naga Pro firmware 2.1 was cabled and its
receiver was plugged in with link state 0. Both automatic and explicit
interface selection reported an inactive receiver. The native worker's
ioctl trace recorded just the `00:b8` link query, with no serial request.
The earlier Linux captures from each active transport contained byte-for-byte
equal serial reports. The pinned middleware decoder at UTF-16
`[123296,123428)` accepted both retained replies. REA 6.7.0 application
evidence `ev_892ce488f589206472c9249631ad0ed9bb6d1d702a2cf506cb17ecd115020f5f`
rechecked the pinned middleware chunk from the [read-state study](naga-read-state.md).

The comparison describes one observation. Gear integration and live acceptance
with simultaneous active connections, link transitions and two matching-model
mice remain open. The controlled comparator tests cover changed links,
different or changed serials and unavailable values.

| Private evidence in `naga-connection-relation-current` | SHA-256 |
| --- | --- |
| Pinned serial decoder replay on earlier measured replies | `21c1836ce93dcff9fc7689bcf9702114cb41263cc75e787bbdeff55bb35e9314` |
| Current inactive receiver reply as reported by Razinux | `35fd80fe0a67322ea54f80622dbbe8e6e21408fc9269ef7738d918074dc0c007` |
| Live feature-report header trace | `f6d7c81f81d149903c60da126225b11b70d8564fd16ca705d076c8ef393c6c63` |

### Wired identity key

`razinux naga-identity` selects a unique cabled Naga Pro control interface.
Use `--device PATH` to select an interface explicitly when there is more
than one. The isolated worker checks the USB generation on each exchange.
The diagnostic requires two matching usable 22-byte `00:82` serial reports
between two matching `00:84` device-mode reports. It prints a SHA-256 key
derived from the complete serial report with a Razinux domain prefix.

The serial format follows the pinned middleware chunk
`7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`,
at the decoder range and REA evidence above. The repeated reads and stable
mode requirement are Razinux validation policy.

On Linux, two separate workers returned the same key from the cabled
`1532:008f` on firmware 2.1 using automatic and explicit selection.
Both header traces contained only two mode and two serial queries.
An absent explicit path failed before any feature report. The evidence
retains command headers and the comparison outcome. The current Linux HID
generation differs from the archived wired capture linked below. The live key
matched an independent SHA-256 calculation from that capture's 22 bytes.
This measures one mouse across two separately observed Linux generations.
Profile binding, controlled reconnects, multiple mice and transport changes
remain open.

| Private evidence in `naga-wired-identity.6kvu0e9y` | SHA-256 |
| --- | --- |
| Automatic and explicit request header traces | `45ea4e6f625f72608dd7fd7ad6c9a882ebb05428167e4968f32dcf5ead23428d` |
| Live comparison receipt | `a68ec919280896a0405e800c7920c003b169ef595da118fa47ad4e0bd9500b5d` |

| Private follow-up evidence | SHA-256 |
| --- | --- |
| Archived-versus-current generation receipt in `naga-wired-generation.b48b_4fi` | `979e22d92c041a8ccb300c4b35f69cfb9ef70b93631cd5e68422ed30b803372c` |

### Wired identity through the resident

A client starts a read for one wired Naga Pro connection from the current
inventory and polls on the same socket with its job ID. The isolated worker
rechecks the selected USB generation and runs the same queries as the CLI.
The resident discards the result if the selected connection changes or
disappears. The reply contains the digest. The identity read stores no profile
association and authorises no device writes.

On the cabled firmware 2.1 mouse, the native resident produced the same
digest as the direct CLI and rejected polling from a second socket. The
request trace contained only the two mode and two serial getters. A separate
IPC test changed the USB generation in a controlled inventory and verified
that the earlier job could no longer return its result. Session protocol
25 adds these requests and retains idle retirement for protocol 24.

| Private evidence in `naga-resident-identity.hHBIsgVK` | SHA-256 |
| --- | --- |
| Native resident comparison and second-client rejection | `a0dfad2cf85b68d89d88d79d8e83bc1e509f117ffc9cd0a5753ea27545af8098` |
| Native device worker request header trace | `45ea4e6f625f72608dd7fd7ad6c9a882ebb05428167e4968f32dcf5ead23428d` |

### Read-only comparison through the desktop resident

The Linux resident can run the same comparison for two observed USB connection
handles. It resolves both from one inventory observation. The initiating
client polls on the same connection using the pair and job ID. The isolated
worker rechecks each opened control interface against the selected Linux USB
generation. The resident rejects the result if a newer inventory observation
replaces either connection. The reply carries only the comparison outcome.
The USB connection generations remain the routes for device operations.

On the Linux host, the native resident resolved the cabled Naga Pro
`1532:008f` and the inactive USB receiver `1532:0090`. It returned
`receiver_inactive` to the initiating socket. The feature-report trace showed
one `00:b8` link query and its reply read. No serial query appeared in that
trace. The socket regression uses inert providers to verify successful
correlation, rejection from another client and invalidation when either USB
generation changes.

| Private evidence in `naga-resident-connections-current` | SHA-256 |
| --- | --- |
| Ordinary-user resident observation | `160412f27178b606a83fac8a67c63522cb5e87690f0a9d9564946499e6c71728` |
| Live feature-report header trace | `f6d7c81f81d149903c60da126225b11b70d8564fd16ca705d076c8ef393c6c63` |

Gear requests comparisons only for currently active receivers and observed
wired Naga Pro connections. A card can hold both paths when each has exactly
one fresh matching result among its eligible peers and the other comparisons
are conclusive. An inconclusive, expired or ambiguous comparison keeps the
connections separate. The cable supplies the card's Configure and Read
performance actions. Interface details includes both USB connections, and the
inventory header still reports the physical USB and HID counts.

An inert desktop and resident test at 1280 × 800 presented two wired
same-model mice and an active receiver. It retained one card for the matched
pair and one for the other mouse. The combined card exposed the receiver
interface and opened the wired Performance page. When the fixture returned
two matches for one receiver, Gear kept three configurable cards. The live
Linux trial above used an inactive receiver. A native desktop capture at
1280 × 800 showed the wired card and the collapsed receiver disclosure for
the two USB parents and nine HID interfaces. Its PNG SHA-256 is
`8aa2d02f9de7fa430e8b75a9810527278a72430d48b27e4837a7588f04dedb91`
in `naga-gear-grouping-current`. Simultaneous active connections and
physical link transitions still need live acceptance.

### Multi-device status with an inactive receiver

The inactive receiver on interface 0 answered the **Get Multiple Device
Wireless Connection Status V2** getter. It received a zero-filled 80-byte
payload at class `00`, command `bf`. The control endpoint's generation
matched across the capture. The link readback was `00` before and after the
query.

The pinned decoder produced two rows, both with status `00`. The first
product was `0090`, the receiver itself, and the second was `ffff`. All 73
bytes after those rows were zero. The dual-link mapping path excludes the
receiver's own product and `ffff` from its candidate peer list. This reply
leaves the inactive receiver's mouse identity unresolved.

For middleware build 2611161215, REA evidence
`ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`
pins the [middleware artifacts](naga-pro-reference.md). In chunk 7846,
module 14397 has the descriptor [169739,169823), module 12844 has the getter
and decoder [131964,132314), and module 87969 provides the device method
[2005661,2005770). Module 66825 applies the peer filter at [1235700,1235784). The
big-endian product ID reader is in main module 76912 [158159,158184). A
local replay executed the pinned getter and decoder against the measured
reply. It matched the request descriptor and confirmed the count, rows and
padding.

## Gear presentation

Gear asks the resident for the already validated `00:b8` link getter on the
currently observed `1532:0090` control interface. The resident and isolated
worker check the USB generation. Raw `00` moves the dongle under **USB
receivers** and hides its mouse actions. Raw `01` makes the linked mouse
available through that receiver. Unrecognised replies and missing observations
leave the link unknown. Gear groups inactive and unknown receivers under one
collapsed **USB receivers** disclosure. Expanding it shows the receiver's
status and interface details. Gear drops observations when the connection
disappears or inventory becomes unavailable. These presentation rules leave
the physical USB counts intact and require no setting changes.

An ordinary-user Linux run of the source-built desktop on X11 at 1280 × 800
observed both USB parents and all nine interfaces. Gear showed one configurable
cabled mouse, with **No active mouse link** on the receiver entry below it.
The screenshot SHA-256 in `naga-cross-transport-identity-current/gear-link-desktop`
is `7b605b8570d2c74d867f110afbc75377dd4abecdbfd2677fafff7bd1a30a9d67`.
The collapsed state and the transition from unknown to inactive to active
were checked through the native desktop and resident with a software
provider. Establishing shared identity between two simultaneously active
connections remains open. [REA source and receiver replay](naga-battery.md#receiver-link-diagnostic)

| Private evidence | SHA-256 |
| --- | --- |
| Wired Linux serial capture | `f91b2914c1210636cf78f0ac76d8058006599e82de4a0a4b7c31f8b44989e972` |
| Active receiver Linux serial capture | `adeee6b58005cff17efec1f8c2cb32355bef241ac09e715c7aa977b2d7475b30` |
| Inactive receiver serial query | `b94d1015ea4d95af883268ca75d5a16ae784116d92811a790c562da251147698` |
| Offline replay receipt in `naga-cross-transport-identity-current` | `1c3d12562007ff9dd9b9edf379d8989f0c3087f822974d5895c6a1b1fbb66e17` |
| Inactive receiver multi-device query | `37ec3a1f4a9ae941e7730bd08f00c0cb8d1cd1efbf54fb57d2814a74d4280a5e` |
| Multi-device decoder replay | `df19e20d82ea3481234c3986a4b1d1f221cd63833b77d3c64dcdd8fe122095f3` |
