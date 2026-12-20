# Naga Pro lighting effect queries

The wired Naga Pro reported the same six effect IDs for its scroll wheel,
logo and backlight. Effect queries with profile selectors 0 and 1 returned
identical payloads with profile byte 0. The profile byte needs to travel
alongside the requested selector in any Razinux diagnostic.

## Recovered reference code

REA 6.7.0 analysed product 143 middleware version 1.0.0, build 2611161215,
using chunk `7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Evidence ID `ev_cd93de6c013ef5f8d8dcdd2e818a7aa0c8c16b10b599b6b349cdfdb35a728010`.
This is the pinned middleware from the [Naga acquisition](naga-pro-reference.md).

| Code | UTF-16 range | Recovered behaviour |
| --- | --- | --- |
| `getChromaEffectIDList` and module 65430 `Dd` | [2070746,2070844), [1155090,1155729) | Sends a region selector. The first reply byte gives the region followed by the effect IDs. |
| `getChromaEffect` and module 65430 `a6` | [2071224,2071352), [1157969,1158517) | Sends profile and region selectors. Preserves the returned profile, region, effect, flags, rate, colour count and remaining bytes. |
| Module 87771 | [1887679,1889490) | Declares `[80, 0x0f, 0x81]` for the effect list and `[80, 0x0f, 0x82]` for the effect query. |

REA and Ghidra 12.1.4 also decompiled `SetWriteFFICallback` at
`0x180002570` in the archived Windows `lighting_driver_v1.9.14.0.dll`,
SHA-256 `9b701a56c5ed0c1c30d26452fb5752ee328304a197f9a36cd3c51e0cd6a4de6b`.
Evidence ID `ev_ca362bb4739553174355495d326c135d152277ecc5e8212c44dfafef30876db8`.
The export registers a supplied callback when the driver object has no writer.
The relationship between this callback and the wired Naga effect queries remains
unverified. The middleware and Linux observations below are the query evidence.

## Measured Linux replies

The ordinary-user Linux collector took the existing device lock and verified
the wired `1532:008f` control interface 0, firmware 2.1, mode and parameter
0/0, active slot 1 and sideplate status 4. The same generation and context
remained present after the completed captures. The USB requests were getters.

| Zone | Reported IDs | Effect returned for both selectors |
| --- | --- | --- |
| Scroll wheel (1) | 0, 1, 2, 3, 5, 8 | Off (0) |
| Logo (4) | 0, 1, 2, 3, 5, 8 | Off (0) |
| Backlight (5) | 0, 1, 2, 3, 5, 8 | Spectrum (3) |

Each effect reply contained 12 bytes. The profile byte was 0, the region
matched, and flags, rate, colour count and all six trailing bytes were zero.
An initial capture stopped on the selector discrepancy. A second capture
preserved the returned byte and completed the sweep. A third captured the
same payload for selector 0 and selector 1, with onboard slot 1 active
throughout. The byte's relationship to persisted and live effects remains
unresolved. The measurements do not identify emitted light or supported
write behaviour.

The pinned renderer replay matched all six complete outgoing feature
reports for the profile-1 sweep before returning the measured replies.
Chromium 158.0.8127.107 executed the vendor getters and decoded IDs
0, 1, 2, 3, 5 and 8 as Off, Static, Breathing, Spectrum, Reactive and
CustomFrame. It preserved profile 0 when profile 1 was requested.
The installed Synapse route, effect application and observable output
still need runtime measurement.

## Razinux diagnostic

Commit `fbeb0b6` adds `razinux naga-effects-status [--device PATH]` for the
measured wired device context. The CLI queries each reported zone through
the isolated device worker, checks the region list and operating context
before and after the batch, and prints both profile selectors separately.
It preserves the returned effect ID and remaining reply bytes. The fixed
frame size and region correlation checks are Razinux validation policy.

The source-built CLI ran as the ordinary user and matched all nine effect
list and effect observations in the independent Linux selector sweep. The
Linux device generation stayed the same across the CLI read. Tests replay
the measured reports in memory and cover malformed lengths and mismatched
regions and request selectors. This commit exposed the read in the CLI.

## Desktop Lighting readback

The Lighting page offers **Read effects** for the measured wired connection.
It shows each reported zone's available effects and both requested selectors
with the returned profile byte. The read uses the diagnostic's existing
operating context checks and the resident service's isolated HID worker.
Brightness and effect observations have separate results and clear when the
connection changes. The linked receiver still exposes its measured brightness
route. Physical effect editing and wireless effect readback remain unverified.

The published alpha.29 CLI reproduced the table above on the wired device
without changing a setting. Its captured output has SHA-256
`80b29f2594b65f8024abfd83113be507cfc8d14b95a698345784c6559fd04f58`.
The desktop integration fixture exercises the wired action, returned profile
display, removal on connection changes and receiver capability boundary.

A separate Linux guest replay passed the measured reports through `hidraw`,
the isolated worker and a resident session client with no host USB attached.
The normal replay completed 18 report pairs. An injected mode change at the
final mode check stopped after 16 pairs and returned no observation. The
receiver request was rejected before sending a report.

| Linux guest serial log | SHA-256 |
| --- | --- |
| Normal | `81fcff640dd4bcb75e12fd18c8283bc88ebace807703127e92c4c0c0beecc632` |
| Mode changed | `c92ec378f53114ac39ecf46e57f605d2919b3a750a4123af6aec6f29b4384450` |
| Receiver rejected | `b6219137f8f61b0eadf6f889cdf56f07b7adf9f91412ddf05b78a78fbeaa4a72` |

The [Quick Effects trace](naga-quick-effects.md) follows the software
profile through the separate Lighting Engine and its native API boundary.

Private evidence in `naga-wired-effects-reference-current` includes the
following receipts.

| Capture | SHA-256 |
| --- | --- |
| Initial strict profile echo capture | `0ce0dce8946aab683dbebcc7f4407c6659451e5abb1777deeae909e2bae5a205` |
| Profile-1 sweep | `877239c1fd670971749d927495829ce6a7024d7c50f0a6aa1023fcc094f8fc43` |
| Selector 0/1 comparison | `36dadeb3cfa8ebc338f3dad0c46f857fe704e5930355f5792b91a17c539f4a68` |
| Pinned renderer replay | `e895669631d1bdd1f516316b05ef8fa915672985c7df1f2ab54cf1fca6322dec` |
| Source-built CLI binary | `7f72b0e70d1969d39cab8f25556c9c29daf791fc3ae14d94033e55e3ca1a4a15` |
| CLI output | `75ce36f8bf6c1a61efd776b694ed9caae3896c77fdb31d696f854c7550eff882` |

## Receiver effect query replay

The pinned product declaration in `main.bee4eb8d6801f212d751.js`
[13292,13556), SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`,
gives product 144 and control interface 00 for the receiver. Chunk 7846
passes the selected product and interface to the Electron HID bridge
through [1985234,1989764). REA 6.7.0 recorded the declaration, getter
wrappers and bridge command in
`ev_d2c82fea6eb705fa52292a516dd8b0bd5954bae2d025b19ad79b94b7865d3f49`.

An isolated Chromium replay ran the pinned getters and bridge encoder for
products 143 and 144. The bridge received the selected product and
interface 00 on each run. All ten outgoing reports matched across the
products after accounting for the transaction ID. These were the region
list, the three effect lists and an effect query for each region with
each profile selector. The receiver region list used its earlier
[measured reply](naga-lighting.md#brightness-through-the-usb-receiver).
The nine receiver effect exchanges used wired replies as synthetic
inputs. Profile selector 1 and returned profile 0 stayed distinct in
those replays.

A fresh ordinary-user read from the cabled Naga reproduced the nine
effect observations above with no generation change. The receiver's
control interface was absent during this check. The prepared capture
tool matches the measured receiver descriptor, firmware 2.1, mode 0/0,
slot 1 and a stable sideplate observation. It checks the radio link, USB generation
and linked mouse identity before and after the batch. Its offline checks
matched the ten replayed getter requests and refused write or invalid
selector frames. The subsequent [physical receiver getter batch](#physical-receiver-effect-getters-on-firmware-21) completed the acceptance step for exposing the read in Gear.
The [receiver frame replay](naga-lighting-frames.md#naga-pro-usb-receiver)
checks the separate software-lighting report path.

| Private evidence | SHA-256 |
| --- | --- |
| Paired product replay | `34b270c2e0d83c1c20f2670263c293d55c094823b769cb790094a6d83c4fe95d` |
| Capture tool request checks | `00c697e6667ff4aa78de00e9bff10889e607a4a8ed36f899b1f25669dd288cd5` |
| Fresh wired output | `80b29f2594b65f8024abfd83113be507cfc8d14b95a698345784c6559fd04f58` |

## Firmware effect edit and restoration in the wired USB lab

REA 6.7.0 recorded the firmware task in pinned product 143 middleware
1.0.0, build 2611161215. The loader
`main.bee4eb8d6801f212d751.js` has SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.
The middleware chunk `7846.f61ac09d901526264e32.js` has SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The scoped analysis is
`ev_9519855aedb30b9c9acc435073f8fbffbaeb410857076667d8bc94ef7805a0e3`.

| Code | UTF-16 range | Recovered behaviour |
| --- | --- | --- |
| Loader module 55680, `I` | [104434,105970) | Converts a selected hardware effect into an ID, flags, rate and colour data. |
| Middleware module 85191, `Ze` | [1521613,1522063) | Targets a region with profile 1 by default and calls the firmware effect setter. |
| `setChromaEffect` and `setChromaEffectCommon` | [2071486,2071998), [2071998,2072371) | Forward the region and hardware effect with the supplied colour data. |
| Encoder `S` and `getChromaEffect` | [1158517,1159023), [2071224,2071352) | The SET carries profile, region, effect, flags, rate, colour count and RGB bytes. The GET retrieves one region with a profile selector. |

Two offline Chromium runs executed the pinned task, converter and report
encoder. The 90-byte SET has class and command `0f:02`. Its payload is
six bytes for Off and the captured zero-rate Spectrum, or nine for Static
with one colour. The runs exercised all three regions, with synthetic
acknowledgement, readback and refusal replies. The normal
[Quick Effects path](naga-quick-effects.md) uses the host renderer. This
firmware task still needs observation in the installed app on physical USB.

Two getter-only runs of the released 0.1.0 CLI found the same settings on
the wired six-button mouse with firmware 2.1, mode `0/0` and active slot 1.
The wheel and logo each reported raw brightness 191 (75%) with effect Off.
The backlight reported raw brightness 0 (0%) with effect Spectrum. Both
selectors returned profile byte 0 for each effect. These are stored
readbacks. The runs issued only getters and left visible output unverified.

The Rust lab uses the measured wired interface descriptor and checks the
USB generation, context and fresh baseline. Each trial changes one region.
It can restore Off, zero-rate Spectrum or a single-colour Static reply of
the observed shape. It confirms both profile selectors, all other effects
and every brightness readback before reporting success. These checks and the
absence of an automatic retry are Razinux validation policy.

The ordinary-user Linux client ran through `hidraw` against a simulated
mouse on `dummy_hcd.0` in an isolated guest. Wheel and backlight trials
completed 117 report pairs apiece. The two SETs in each trial matched the
reference frames after aligning the transaction byte, and a fresh snapshot
matched the original settings after restoration. An acknowledged but ignored
SET returned unconfirmed after 70 report pairs. An explicit refusal ended
at 47 pairs. Both fault cases sent one SET. The simulated receiver was
rejected before any exchange. Physical edit, visible light and persistence
remain open.

| Private evidence | SHA-256 |
| --- | --- |
| REA scoped projection | `dc2c8a5dc399432c11b617939284b73116aaa363b86d2de4aaba5446ba9417f7` |
| Pinned renderer effect trial | `8fb444c0f9133e0ab8095d72565dcd5a91a521f05eb52432a0616455c3959cf1` |
| Physical brightness and effects manifest | `071c033531a169933446434cd859c2e4d26be3f2624593b56123ba48d1fb5ed4` |
| Linux USB lab acceptance | `ab260086aa128cf937f8df7c69322c3173664aac084b8e3c28fb09e0b3cf7202` |

## Admission for the wired wheel acceptance test

The 0.1.2 AppImage independently read the wired mouse on Linux with
extended firmware `2.1.0.0`, mode `0/0`, onboard slot 1 and the
six-button plate. The wheel and logo still reported Off at raw brightness
191. The backlight still reported Spectrum at raw brightness zero. Both
effect selectors returned the same profile-0 replies. This was a
getter-only check.

The `naga-wired-wheel-lighting-trial` feature prepares an Off ↔ Static
`#2468AC` test of the scroll wheel on that measured configuration.
It reuses the firmware transaction from the Linux USB lab and the
existing pinned physical USB interface and descriptor checks. Before the
write and after readback it verifies the extended firmware, USB context,
brightness and both effect selectors. An acknowledgement cannot confirm
a different region, brightness byte or effect. Selectors, colour and
report bytes come from the pinned firmware task and replay above. The
requirement that the complete three-zone bank match the observed starting
or edited state is Razinux trial policy.

Codec tests replayed the measured getters and matched the two pinned
Synapse SET reports. Refusal before SET on a changed starting state and
an unconfirmed result after a firmware change were exercised with
simulated replies. A read-only native probe also passed the full HID
admission and recognised the Off starting state. On an opt-in trial build,
open **Gear → Configure → Lighting → Read wheel effect**, choose
**Static**, then use **Apply to device**. To restore the starting state,
choose **Off** and apply again after the device confirms Static. The
first test build required a separately enabled feature. Version 0.1.4
enables the same scoped control by default.

## Physical wheel trial on Linux

The opt-in build at `99a18bbd8c97b43d1bc1039ed3c9ce287b14e8fd`
opened a separate native desktop and resident on the same wired device.
Before Apply, the trial resident and an independent 0.1.3 CLI each read
the Off baseline. The operator applied Static from the Lighting page
and reported that the scroll wheel lit up.

The independent CLI still read Off from both wheel effect selectors
after the report of visible light. A second getter-only check matched
the original six effect replies and all three brightness values. Both
checks used the same USB device, HID interface generation and boot.
The independent CLI used SHA-256
`7abeedc358fb17413d95acad9a52edc4625ff56766fc721852e888ab670a07eb`.

This run establishes a visible response reported by the operator and a
stored readback that stayed at the original baseline. The selected
Static colour, persistence and the relationship between the visible
output and the stored replies remain unverified. Keep the trial opt-in.
A follow-up capture needs the physical SET acknowledgement and
immediate getter replies, with the wheel visible through Apply and
cleanup. A separate GDB run captured the six physical `0f:82` query
pairs from the getter-only native probe and found no `0f:02` report.
It reads the kernel's feature ioctl arguments for the pinned HID node.
This checks the capture method on a read path. It does not record the
trial Apply, or verify capture under the resident's worker deadline.
The installed Synapse route still needs its own capture.

| Private evidence | SHA-256 |
| --- | --- |
| Trial daemon and desktop binary manifest | `16eba35587450df0f0a0e70b495089f98398b7347282e7f0367a9051b9cc090e` |
| Trial resident baseline | `29914d15df64738bcb70e7b251152fc723baf093c0a86fadf91cf13a0adf0b72` |
| Independent physical baseline | `9ef661f3ba2564e8820ba676137aa928dd898f5bf88e14822f3f9f8537d99e64` |
| Independent physical readback after Apply | `3df40017e194fa66a75253a12d1d4be8e0c991d482d34585f1739b27525a0765` |
| Physical read-only feature ioctl trace | `92684d2004405581425518e77413f1f6522e4be5d0a007c688bd452359ac980a` |

## Profile selectors in the newer wired updater image

The official Naga Pro updater `v2.03.02_r1` contains a separate wired
image at flash address `0x27000`. Its SHA-256 is
`49db55971a3967c85854bf06ce4761bf5925401856aba25d0b82f3c1ecf86917`.
REA 6.7.0 and Ghidra 12.1.4 analysed the byte-identical ARM ELF projection
SHA-256 `256af90b6387747e03820c6db4e4ca742f7a11cd1da5dfeecb6e9ee0461f759d`.
The physical trial used firmware `2.1.0.0`.
[Updater version boundary](naga-extended-firmware.md#updater-version-boundary)

| Function | REA evidence | Recovered behaviour in the updater image |
| --- | --- | --- |
| Chroma dispatcher `0x466cc` | `ev_1630199a36ac678f819a26e70c281b30f23a15ffe087673414ad9e111152058c` | `0f:82` selects a region by the requested profile but always writes zero into the returned profile byte. `0f:02` can return early before applying an effect. |
| Profile and region lookup `0x3b240` | `ev_7ade7f3d687176b8f6200dd44236e4db958b51b093b1ec90b2e36e80622d23b5` | For the known regions, selector zero reads a render record in RAM. A numbered selector reads a record in that on-board slot. The two records have separate addresses. |
| Effect field writer `0x4bd48` | `ev_01a082a3125d0f165e0a49e4d69f2b0b109764d8ede5521a04db68a2a28628af` | Copies the SET effect, flags, rate, colour count and colour bytes to fields that the getter reads. |
| On-board profile handler `0x4998c` | `ev_393e71476e2927cbe1cb7e1109536afdee786ba5fd95661cfe302c97394f8beb` | `05:84` reads the same active profile ID that the Chroma dispatcher uses to decide whether to update the live render record. |
| Render-stage update `0x33808` | `ev_beea348ba4d25e5137ca50046e81566e6cdee0ac8fca33676e5636ad7707a78c` | A numbered active-slot update copies the slot record to the render record. Static also copies its colour to the render buffer. |
| Deferred update scheduler `0x4c4f4` | `ev_1b16e7716c26da34d66137294c6da0e7ddd08f00f6703c02beae6044867c4b07` | A numbered-slot edit marks the slot in a pending-update mask and sets a delay. |

Two Unicorn 2.1.4 runs executed the original report dispatcher, lookup,
field writer and render update with no substituted firmware functions.
Each run seeded slot 1 as active, the three measured region IDs and
one synthetic pixel per output. In all cases the initial getters matched
the physical wheel's Off reply. A Static request used region 1 and
colour `#2468AC`.

| Static request | Acknowledgement | Getter 0 | Getter 1 | Synthetic render pixel after SET |
| --- | --- | --- | --- | --- |
| Active slot 1 | Success | Static | Static | `24 68 AC FF` |
| Profile 0 | Success | Static | Off | `24 68 AC FF` |
| Slot 1 with the early-return condition seeded | Success | Off | Off | `00 00 00 00` |

Both selectors returned profile byte zero in every case. The Off request
in each run restored the original effect getter replies. Only the
active-slot edit queued the slot for a deferred update. The emulator
ran the report handler and its calls. Flash servicing and emitted
light were outside the run.

One early-return branch combines mode zero with a dock-status byte
equal to one. In the archived image, the class 0 dispatcher at
`0x47084–0x47088` routes command `bb` to `0x475d6–0x475dc`,
which returns the same byte. REA located references to that byte in
`ev_bacae269172511ca86e780ed1a9f5e56cfab1ac1630540992217fdfd3a2333f6`.
The pinned middleware command declaration at [169563,169625) and
getter at [123918,124067) identify `00:bb` as Get Device On Dock
Charging Status and decode its first reply byte. The physical
wired `2.1.0.0` mouse returned zero for that getter both before
and after a fresh lighting read. Both wheel selectors still
reported Off on the same USB generation. This getter-only run
was separate from the first Apply. Whether the early-return
branch ran during that Apply remains unresolved.

| Private evidence | SHA-256 |
| --- | --- |
| ARM replay source | `0b09dde75aec8276e0b311283009ab0ac2a3e68744198cc2f3e0ef2b322cd71d` |
| Repeated ARM replay output | `9a8fe33f3428e3e79364a15a717c7832595bf52e8868f4c46df8a5ea632cedba` |
| Native worker feature-ioctl baseline | `c81d8028a641db439d9e868940f2b5165886315fac623af5290f0bf0e496031f` |
| Independent packaged baseline | `e224a2dac20be75d66d9279cf20781a7a370309d66de73393b97d1a682036896` |
| Physical dock and wheel getter capture | `f784d6644aed46b3488ac79d9280eae39faed48be5986d8aff0ff897086d067f` |

## Traced repeat on wired firmware 2.1.0.0

The operator confirmed the wheel was dark before opening the trace build.
One explicit Apply in the desktop sent the profile 1 wheel Static request.
The raw feature report acknowledgement returned success. The same worker
then read Static from both selectors, with RGB bytes `24 68 AC`.
The operator described the wheel as blue. A separate 0.1.3 CLI read on
the same USB generation found the same Static replies. All three raw
brightness bytes and the logo and backlight replies matched the starting
snapshot.

The operator chose **Off** and pressed **Apply to device** again. The
mouse acknowledged the Off report, both wheel selectors returned Off,
and the operator confirmed the wheel went dark. The independent CLI
matched all six original effect replies and all three original raw
brightness values on the same connection. The complete worker trace
contains exactly one Static SET and one Off SET. Validation covers
this effect pair and configuration, including visible restoration.

| Private evidence | SHA-256 |
| --- | --- |
| Static Apply worker report transcript | `7c6963bd0bf9b89e5ee7cfe7986aad1ee1de088e3e6f22f38cc50dbb07a47fb5` |
| Independent Static read | `e1e4d8851548706cfb7cfcdf72423f860435c306901a1f210b37c77c8b5139d9` |
| Complete traced Apply and Off cycle | `67af851972ec03182598bdce4f741d4d78f7ea11f8f181dfe2fc9469d12c0d40` |
| Independent restored baseline | `b09c5016bd073823cea53bc525ab147a9d6b305538482365199f08e73bd94d1d` |

## Variable Static colour trial

The pinned product 143 middleware task, colour converter, wrapper and
encoder identified in the [wired USB lab](#firmware-effect-edit-and-restoration-in-the-wired-usb-lab)
were replayed twice in isolated Chromium 159.0.8154.58. The eleven inputs
covered every swatch in the Mouse Lighting handoff, the previously
verified blue, black, white and an asymmetric RGB value. Each SET used
profile 1 and region 1 with one colour. Its RGB bytes matched the input
in the same order. Synthetic replies verified the unchanged getter shape
and restoration to Off. No physical USB traffic was sent by Chromium.

The same inputs ran twice through the original 2.03.02 updater firmware
handler in emulated RAM. Both wheel selectors and the synthetic render
pixel matched each requested value. A separate case started from Static
blue, applied pink, and restored the original blue in both selectors.
The emulated updater and the physical 2.1.0.0 device remain separate
evidence. The physical Apply and restore check is recorded below.

The desktop draft uses the existing Colour swatches and Hex field.
It sends no command while choosing a colour, typing in the field or
discarding the draft. Invalid or incomplete hex disables Apply. The
worker requires the same device, original settings, and both matching
effect replies after a write. Version 0.1.6 enables the RGB editor
on that measured configuration.

| Private evidence | SHA-256 |
| --- | --- |
| Pinned Synapse function ranges | `be533c43c6a5bd629360ccb5b3c16c99d9b101b63151dc2313729049b5d5ada4` |
| Synapse multi-colour replay | `5f4f3d634103923104666ddf49bfd5c46aaeef7e71ce44af556e5762f6c9fec5` |
| Repeated ARM replay output | `3feb3969d85ec50ce472b1891f8b27a9cd6233282c1d4a0bb91228e2ffa46976` |

### Physical custom-colour Apply and Off on firmware 2.1.0.0

On 20 December 2026 the operator exercised the RGB draft in an isolated
build from `d67989a9e0b09f2c56ae12bb305001714adc37ee`. The captured four
explicit wheel SETs were Static blue `2468ac`, pink `d24c9a`, cyan
`5ce1e6` and Off. All received success acknowledgements. Independent
reads returned the pink and cyan RGB bytes in both wheel selectors.
The final same-generation observation matched the Off baseline, the
logo and sideplate effects and their stored brightness values. The
operator confirmed the wheel went dark. The response about the exact
cyan appearance was ambiguous. These observations establish the
requested RGB values in the device and restoration of Off. Colour
accuracy and reconnect persistence remain unmeasured.

| Private evidence | SHA-256 |
| --- | --- |
| Physical colour acceptance receipt | `6a8d9aa17ab5e33138318d7f50c4f98ce656a8174f191a583ea92b379ded2c8b` |
| Four-setting-write feature trace | `787bc8ea4b91282a5b4fa792dcddab4e3b28c1a03311117c7a883eda970bcfa0` |
| Same-generation cyan observation | `7d240c10c427d123a64d5545199b9ef806561194cd6db16b393839dc86e7580b` |
| Restored baseline | `b8a66b6ec10d1cb6af3d9abb5a688bc5f1d31d683b51e92591dbd6291fb3721b` |

## Physical receiver effect getters on firmware 2.1

On 20 December 2026, the ordinary-user capture ran on the linked USB receiver `1532:0090`, control interface 00. The exact measured descriptor SHA-256 was `7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`. The receiver reported firmware 2.1, mode 0/0, active onboard slot 1 and six-button sideplate status 4. The link was active and the getter-reported serial had the same raw value before and after the batch. The USB generation remained stable. Serial bytes are omitted from the published fixture.

The repeated region list was `01190302020419030b0b0519030b0b`. Each region (1, 4 and 5) returned effect IDs `[0, 1, 2, 3, 5, 8]`. Both selectors returned profile byte zero for each region. Regions 1 and 4 returned effect 0 (Off), and region 5 returned effect 3 (Spectrum). All six reports contained zero flags, rate, colour count and trailing bytes. All getter exchanges succeeded. No settings were changed.

The physical capture SHA-256 is `8955e52c2b397fcda0cc9a18183335ace07a82d62d69415c18e0db3808b7c033`. The read-only collector SHA-256 is `c42f8a20e9bc276e462b84aafe1a402b103efb450149a5d35506e0cf19afad28`. This completes the direct runtime evidence for the pinned receiver projection and replay documented above. The Rust receiver reader verifies the active link and valid, stable reported serial around the slot-one read, uses the existing generation admission, preserves both requested selectors, and restricts the sideplate to the observed status 4. The same candidate continues to restrict physical lighting write admission to wired hardware.

The receiver's current effect is a readback observation. Wireless effect application and stable cross-transport physical identity require separate evidence.

The independent Rust command and desktop tests passed. The former decoded the retained physical getter payloads and rejected synthetic link, reported-serial and sideplate changes. The desktop session test read the receiver and wired effect pages independently and verified navigation invalidation. The built Rust CLI also rejected the real receiver while the mouse was connected by cable, with exit code 1. Inactive-receiver receipt SHA-256 `ef6d606c909224036fef1919515e1eacf197d0fa597c15542f744615598ff023`. Positive active-link Rust hardware readback is still pending.
