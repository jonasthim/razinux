# Wired Naga Pro lighting readback

The development desktop's **Gear → Razer Naga Pro → Configure → Lighting**
can read stored brightness for each reported zone in onboard slot 1. The
read uses the wired `1532:008f` control interface 0, firmware 2.1, mode
and parameter 0/0, and sideplate status 4. Razinux 0.1.4 adds the scoped
[wheel effect control](naga-effects.md#traced-repeat-on-wired-firmware-2100).
Physical brightness editing and general lighting preview remain open.

## Recovered reference path

REA 6.7.0 analysed the pinned product 143 middleware build 2611161215.
Its evidence ID is
`ev_0a2ae4722b8e17de1a305c83d18a23d380227c576324169116a8961a10c7b61a`.
The selected chunk `7846.f61ac09d901526264e32.js` has SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The pinned loader, other selected artifacts and model context are listed
with the original acquisition. [Reference acquisition](naga-pro-reference.md)

| Function in chunk 7846 | UTF-16 range | Recovered behaviour |
| --- | --- | --- |
| Class method `getBrightness` | [2072611,2072884) | For all regions, requests the Chroma region list and uses its first returned ID. For an explicit region, reads that ID. |
| Module 65430 `_Q` | [1154077,1155410) includes its module prologue and decoder | Iterates five-byte region descriptors comprising ID, update value, data type, array X and array Y. |
| Module 65430 `mR` and brightness decoder | [1159011,1159465) | Sends profile and region selectors. Reads the echoed profile and region and converts the third byte with `ceil(raw / 255 × 100)`. |
| Module 87771 | [1887679,1889125) includes the command headers | Region list uses `[80, 0x0f, 0x80]`. Brightness uses `[3, 0x0f, 0x84]`. |

The offline replay executed the pinned getter, decoder and 90-byte frame
builder in sandboxed Chromium 158.0.8127.107. Its bridge matched each complete
request against the physical capture and supplied the captured replies. An
all-regions request resolved to the scroll-wheel region. Separate explicit
requests addressed the logo and backlight. Installed Synapse loading and any
write or lighting output were outside this observation.

## Direct Linux observation

The ordinary-user Linux collector pinned the USB parent and interface
generation and used the same advisory lock as the Rust worker. It recorded
five lighting exchanges with correlated success and checksums. The region list
matched before and after the brightness reads, and mode, active slot and
sideplate matched afterward.

| Region | ID | Update value | Data type | Array X/Y | Stored brightness byte |
| --- | --- | --- | --- | --- | --- |
| Scroll wheel | 1 | 25 | 3 | 2/2 | 0 |
| Logo | 4 | 25 | 3 | 11/11 | 0 |
| Backlight | 5 | 25 | 3 | 11/11 | 0 |

All three percentages were 0%. The descriptor array fields remain raw. This
capture establishes neither the physical LED count nor the currently emitted
light. Rust reads each reported zone explicitly, preserves unknown IDs and
rejects partial, repeated or zero-ID descriptors and mismatched selector
echoes. It discards the observation if the region list or operating context
changes during the read. The exact physical lighting frames are fixture input
for pure codec tests. The command `razinux naga-lighting-status` matched all
three observations through the isolated ordinary-user worker.

Private evidence `naga-wired-lighting-readback-current` includes the capture
(SHA-256 `32baaf12b904603a9eeea2aeebe33913015122367dfd02441400ce1517d46d00`)
and pinned renderer replay
(SHA-256 `79859e673fa7a0fb70a4f0d1d338ad8e871b5a9a3860737bc8244a5ddd320c3b`).

## Desktop acceptance

The source-built desktop and resident ran under X11 as the ordinary user
with private session and workspace directories. **Read brightness** showed
Scroll wheel, Logo and Backlight, each at 0%. Leaving Lighting and returning
cleared the read. The page reported that editing is unmapped and displayed
no Apply action. [Desktop screenshot](../images/development/wired-naga-lighting.png)

Private evidence `desktop-acceptance.json` binds the screenshots and binaries
to commit `fd47afc`. SHA-256 `0425bea233422ba264081d4af04a1c0579cfe3d7a09fa76ea3598fc0297a9717`.

## Brightness setter in an offline renderer

A separate run executed the pinned class `setBrightness` wrapper
[2072884,2073007) and module 65430 setter [1159454,1159825) against a synthetic
bridge. For slot 1 and region 1, the setter used `[3, 0x0f, 0x04]` and
encoded 25% as raw 63. The wrapper completed after the SET acknowledgement.
A separately invoked GET read 25% when the fixture returned raw 63 and 0%
when the fixture returned its original value after the same acknowledgement.
A fixture restoring 0% encoded raw zero.

These cases exercise the pinned encoding and the distinction between an
acknowledgement and an independent readback. A physical Synapse edit,
observable output, Linux readback and restoration remain outstanding.
Private `synthetic-brightness-setter.json` has SHA-256
`b095dfcec4dbee4069ea78fa5bdbd590dc7951a99ba3f18a440c2f2e5bb9429c`.

## Candidate Apply in the Linux USB lab

Commit `f90ee0a` adds a lab-only platform transaction for slot 1 brightness.
It requires the pinned wired Naga identity under Linux `dummy_hcd.0`.
The transaction retains one HID session and advisory lock, checks the full
baseline and measured operating context, sends one SET, and then reads
every zone and the context independently. The edit plan can restore the
original raw brightness byte even when the percentage input cannot encode
it exactly. A failed or uncertain transaction requires a new session and
observation before another edit.

The acceptance guest used QEMU, Linux 6.18.67, `dummy_hcd`, USB Raw Gadget,
`usbhid`, and the shipping hidapi adapter as UID 1000. The HID report
descriptor was the 94-byte descriptor observed on the wired Naga interface,
SHA-256 `7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
Lighting getter inputs replayed the measured capture. SET acknowledgements,
changed values and faults were synthetic. The guest used no physical USB
passthrough.

| Guest case | Result |
| --- | --- |
| Apply 25%, then restore 0% | Exactly two writes. The Apply readback showed wheel raw 63 and both other zones at zero. Restoration and a fresh session confirmed zero. A Busy reply during Apply produced one extra IN and no new SET. |
| Stale starting value | Rejected before SET. |
| Successful acknowledgement with unchanged brightness | Unconfirmed after reading all three zones. Exactly one SET. |
| Successful acknowledgement with an extra changed zone | Unconfirmed after reading all three zones. Exactly one SET. |
| Slot changed after SET | Unconfirmed before reading another slot. Exactly one SET. |
| USB removed after SET | Unconfirmed. Exactly one SET and no correlated reply. |
| Wrong parent generation or wireless receiver | Rejected before SET. The receiver case emitted no feature requests. |

The trace validator compared the two normal SET reports with the pinned
offline renderer's bytes after aligning the transaction counter. All eight
guests reaped the gadget and removed its HID node on exit. Private evidence
`naga-wired-lighting-apply-lab-current/acceptance.json` has SHA-256
`30ae17efb55366a8d6a161480990be70e43394ffc462db279ba5f227ca46443b`.
The default workspace feature graph excludes this writer. Physical Synapse
edit and restoration and confirmation of actual emitted light remain open.

## Candidate Apply through the resident

Commit `1c42c44` routes brightness Apply and exact restoration through the
private Unix session and its isolated hardware worker. The
`naga-lighting-write-lab` feature is disabled by default. In a lab build the
resident exposes Apply only for the simulated wired Naga. The worker and
platform check the pinned USB parent separately. Apply and reads share the
same per-connection worker slot and device lock.

The ordinary-user resident and client ran in ten disposable Linux USB
guests with the same measured descriptor and getter bytes. The socket
accepted a brightness draft or restoration of its original raw byte.
The trace checked these results.

| Guest case | Resident result |
| --- | --- |
| 0% → 25% → 0% | Verified both requests and confirmed the original values in a new read. A Busy reply produced one extra IN. |
| Synthetic original raw byte 1 → 25% → raw byte 1 | Verified exact restoration of the original byte, which the integer percentage setter cannot represent. |
| Stale baseline | Returned baseline changed before sending a SET. |
| Unchanged value, changed second zone, or changed slot after SET | Reported unconfirmed after one SET. |
| USB removal immediately after SET | Reported unconfirmed without retrying. |
| Receiver | Capability disabled and Apply rejected before feature I/O. |
| Deadline while a SET acknowledgement was pending | Reported unconfirmed. The retiring worker held the slot and lock until the delayed USB reply completed. A fresh read then observed the change. |
| Client dropped its peer while a SET acknowledgement was pending | Cancelled the job while retaining the device lock and worker slot. A competing Apply sent no report. A fresh read after the acknowledgement confirmed the simulated value. |

The resident validates a provider's claimed readback against the whole
draft before returning success. A software regression test simulates a
provider claiming success with stale brightness and checks the physical
connection gate. The guest receipt is
`naga-wired-lighting-resident-apply-current/acceptance.json`, SHA-256
`9c8fe2b12dc47116023e9779a22c4e4a7d7a554e95d858d921de3e2cdf1900aa`.
The physical mouse was outside these write tests.

## Desktop brightness editor in the lab

Commit `f6c3af0` adds a zone selector and brightness draft to Lighting
when the lab resident advertises Apply for the selected connection.
**Read brightness** supplies the baseline. **Discard** clears the draft.
**Apply to device** sends one draft through the existing resident socket.
After verified readback, **Restore brightness** offers to restore the
previous raw value. A stale baseline or unconfirmed write clears the
observation and requires another read.

The ordinary-user X11 desktop exercised the production IPC server with an
inert provider. The simulated wheel started at raw 1. Discard produced no
Apply, a 25% draft verified raw 63, and the original raw 1 was restored
after leaving Lighting, returning and reading again. An unconfirmed 75%
edit hid Apply and Restore until a fresh read showed the new observation.
Workspace state was unchanged. The default build and the lab build with a
physical-path fixture each displayed readback, with the editor absent.

The [desktop screenshot](../images/development/wired-naga-lighting-lab.png)
shows the verified 25% result from the simulated fixture. This test
exercised the GUI and socket. It sent no physical USB reports. The Linux
USB lab above provides separate worker and transport evidence. Physical
Apply, restoration and emitted light still need verification.

Private evidence `naga-wired-lighting-desktop-apply-current/acceptance.json`
has SHA-256 `693d331d1c0c6bd04f93055dcae7978ff4e359338e94ac45c29309323dbff431`.

## Brightness with the wired twelve-button plate

Two ordinary-user Linux captures on `1532:008f` verified firmware 2.1, mode
0/0, slot 1 and raw sideplate status 3. The USB generation and region list
matched across each batch. The three regions were the same as those observed
with the six-button plate. In the first batch, the wheel and logo returned
raw 191 (75%) and the backlight returned raw zero. The same pinned Synapse
getter, decoder and 90-byte frame builder reproduced those requests and the
parsed values in isolated Chromium. The follow-up batch returned zero for
all three regions. The Rust CLI matched the follow-up byte values and the
1280 × 800 X11 desktop showed the corresponding readout. Leaving Lighting
cleared that observation. No settings were changed during either batch.

The native brightness path now checks the reported plate before and after the
read and accepts both measured statuses, 3 and 4. A plate change during the
read discards the entire result. A pure Rust test replays the first physical
byte sequence and a separate simulated change at the last context check.
Editing, emitted light and effects on the twelve-button plate remain open.

- First physical capture SHA-256 `660897dd3bf43878290141e7de6c3816c22afa68ec8b014c5a9053d93fbba3b0`
- Pinned Synapse replay SHA-256 `d122766b66f31ded20e3185f76487cbf8ee2e13b34fa7231037fe6a0e6ac8d1e`
- Follow-up physical capture SHA-256 `6d46912d21583cc9e85735954accb2db20126d3ba64531402391fc348b6a9229`
- Desktop receipt SHA-256 `060ec92af8aaddd257e65fa2707fb550a261bb6948d58985d6720e1b24180a76`

## Brightness through the USB receiver

The same pinned build 2611161215 and chunk 7846 getter and decoder described
above reproduced the region and brightness requests in an offline renderer
configured for receiver product 144. REA 6.7.0 recorded the capability scope
in `ev_1c165f5d8c5e1fb8a2beed52c03ea69edaca262e0c164ed4b860d4b1309b2e32`.

An ordinary-user Linux capture measured `1532:0090` interface 0 with an
active radio link, mouse firmware 2.1, mode 0/0, slot 1 and sideplate status
3. The link, generation, context and region list agreed throughout the
batch. The mouse reported raw 191 (75%) for the wheel and logo and raw zero
for the backlight. The Rust read path replays the measured frames in tests
and discards the result if the link changes. A desktop test checks that the
linked receiver exposes the Lighting tab and routes an explicit brightness
read through the resident.

On a later physical receiver reading, the source-built Rust CLI and a
1280 × 800 X11 desktop both reported 75% for the scroll wheel, logo and
backlight. The backlight value differed from the first capture. Each run
read the live stored values with no settings changes.

These physical reads cover stored mouse brightness with the twelve-button
plate. Hardware brightness editing, colour, effects, preview and visible
light output through the receiver still need physical validation.

- Physical capture SHA-256 `60d7a3fb0d0423b03af09b7f7c7590d2cd7bebd785857f19b9389ac24175b871`
- Pinned Synapse replay SHA-256 `5de874cbfbced5818dca836cc88751d872e64c8ee53310f6e8fcd698a77e19f1`
- Physical Rust diagnostic SHA-256 `a2c63ca981d07f6d575d20cdb3fd4bbd0f59544b0f70606db1fcb8a61fbde181`
- Physical desktop receipt SHA-256 `38e1cf117edaa8652bd6a3138e7dbadec4ae55362a9502724d92a59ff2f05d0b`

### Receiver brightness Apply in the USB lab

A lab build offers the existing brightness editor after a successful read
from the simulated `1532:0090` receiver. The transaction uses control
interface 00 and the measured twelve-button sideplate, firmware 2.1, mode
0/0 and on-board slot 1. It checks the receiver link before querying the
mouse, at the beginning and end of both brightness reads, and immediately
before the SET through the final baseline check.

REA 6.7.0 recorded the product declaration, slider task, regional setter
and report builder for build `2611161215` in
`ev_009a0dcb42ef939098fc94c4fdb056664486b2f6c12bb4e49c938383b93b2e7d`.
The pinned main `main.bee4eb8d6801f212d751.js`, SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`,
declares `dongleId:144` and control interface 00. Chunk 7846 uses the
setter wrapper [2072884,2073007), regional encoding [1159454,1159825)
and profile brightness task [556518,559318). The offsets are UTF-16 code
units with exclusive ends. The report builder and exact chunk hash are
recorded [above](#recovered-reference-path).

Two identical isolated Chromium runs used product 144 and interface 00.
For the wheel, the three-byte setter `0f:04` addressed slot 1, region 1.
A request for 25% encoded raw 63, and 75% encoded raw 191. One fixture
acknowledged raw 63 while a fresh getter still returned raw 191. The
acknowledgements and changed state came from the fixture.

The Rust worker checks the USB parent and interface generation, and
compares the receiver's interface 00 report descriptor with the measured
94-byte descriptor, SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
A fresh getter-only check on the connected receiver reproduced that
hash and reported link inactive. The earlier linked capture supplies
brightness, context and link-reply bytes for the guest fixture.

Twelve disposable Linux guests exercised the ordinary-user resident and
isolated USB worker through `dummy_hcd.0`. Both round trips matched 86
feature-report pairs and verified 75% → 25% → raw 191, including an
independent read after restoration. Ten further runs covered an inactive
link, a lost link after the write, an unchanged brightness after the
acknowledgement, a changed second zone and an altered HID descriptor.
The inactive link and alternate descriptor refused the edit before sending
a setter. The three post-write failures returned an unconfirmed outcome
after exactly one setter.

| Private receipt | SHA-256 |
| --- | --- |
| Receiver setter replay | `e9a7263380bbc328a274d01f1df0fa292dc71fa8aefd6c6a1f7ab946f8253f87` |
| Linux USB guest acceptance | `4827718c95b752946f0b30919ea5c93d66842e296ee8271e2459f1dbc14e6968` |

The lab path establishes reaction to fixture link state, brightness and
acknowledgements. A physical acceptance trial needs emitted light and
restoration measurements with the same linked mouse.

## Brightness in saved Synapse profiles

Importing an unassigned Naga Pro profile preserves the saved lighting switch
and brightness percentage. The preview shows the stored percentage even when
lighting is off. This setting is profile data. The per-zone device readings
above describe a separate observation of the connected mouse.

REA 6.7.0 analysis `ev_c900f6217094b7b1ede0702bf416d685d78f123b7f9161d22a19b74937f3ef18`
links the product 143 renderer `main.060d6222.js` from build 2610141010
(SHA-256 `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`)
to the product middleware and Profiles reader. Renderer ranges [5065811,5066305)
and [4651885,4652745) are the slider and toggle handlers and the brightness
reducer. Middleware chunk `7846.f61ac09d901526264e32.js` from build 2611161215
has the brightness value task [556518,559318), the enable task
[560228,563199) and the profile writer [621503,623175). Their offsets are in
UTF-16 code units. The chunk identity is recorded above.

Two runs in isolated Chromium executed those functions from the pinned
scripts, with device application disabled and a fixture profile store. The
writer emitted four records. The Profiles reader verified the same settings
in both runs.

| Lighting enabled | Saved percentage |
| --- | ---: |
| Yes | 33 |
| Yes | 25 |
| No | 25 |
| No | 0 |

Moving the slider to zero issued two state updates and ended with lighting
disabled. Turning the switch off at 25 retained that percentage. The saved
records contain these fields under `brightness`. The repeated runtime receipt
SHA-256 is `d793a91ea618cbc46df14aa0eaf258f08d42fdc20c057eb52b50bc3bb4eb0bf7`.
The Rust importer preserves all four records across workspace serialization.
Hardware output and applying this profile-level value to a connected device
still require validation.

The ordinary-user Linux desktop showed **Off · 25% saved**, imported the
profile and reopened the same workspace after restarting the resident. The
isolated run used `--devices off`. Its acceptance receipt SHA-256 is
`e1b5285116cb0451c3051cdef0022e82e63c48afd5923fd2fabc61ff321d37d1`.

## Edit saved brightness

Open **Profiles → ⋯ → Edit saved settings → Lighting** for a Naga Pro profile
with a saved brightness value. The switch keeps the percentage. Setting a
nonzero percentage turns brightness on and setting zero turns it off.
**Save to profile** keeps the draft. The stock preset supplies the lighting
value from the pinned export. Imported files with a missing brightness
field omit these controls.

Two offline replays of the original toggle and slider handlers produced
the same transitions. The Naga Pro source range and build are recorded
above. The shared replay receipt SHA-256 is `195f5d333a18043b5735470a03b66ac20713582548b3a828deefb3ab77ed76a4`.

The ordinary-user Linux desktop imported the disabled 25% record, saved
61% enabled and then saved 0% disabled. It reopened the saved workspace
after restarting the resident with devices disabled. The other profile
fields matched. Desktop receipt SHA-256 `ea588d8e7ab224c17ab01a7f25635d2b0ce2f551181e1388517c55ef9214e014`.
Physical lighting application remains open.

## What the brightness switch sends

The published alpha.60 editor saves the switch and percentage to the Razinux
profile. The connected-device Lighting page reads firmware settings. Turning
on the saved switch in alpha.60 leaves the device settings as they were.

### Reference code and replay

REA 6.7.0 analysed a projection of the product 143 middleware build
2611161215. Evidence ID
`ev_1560765ad14f82290594d91cdb2efb5e89b122b2e425c87fa312ad4a45c04539`.
The original UTF-16 ranges below are end-exclusive. The pinned inputs were
`main.bee4eb8d6801f212d751.js`, SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`, and
`7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.

| Input and range | Recovered behaviour |
| --- | --- |
| Loader [261474, 261539) | Configures `rzDevice25` with `isDualLinkDevice` enabled. |
| Chunk 7846 `lt` [560228, 563199) | Retains the saved percentage on toggle. With device application enabled, enqueues the saved percentage on enable and zero on disable. |
| Chunk 7846 `Ve` [1511205, 1513886) | In the normal Naga branch, reads brightness for slot 1 and the all-regions selector. When the getter returns a different region ID, it writes to the original selector. |
| Chunk 7846 `Mt` [1558235, 1558748) | Checks additional onboard slots associated with the active vendor profile and sets their brightness when it differs. |
| Chunk 7846 `getBrightness` [2072611, 2072884), `setBrightness` [2072884, 2073007) and encoding [1159454, 1159825) | Resolves an all-regions getter through the first reported region. The setter passes region zero through to the report. |

Two byte-identical sandboxed Chromium 159.0.8154.58 runs executed the
original switch task, brightness runner, device methods and report encoder.
The region list came from the earlier physical getter capture. The transport
provided synthetic brightness replies and SET acknowledgements. In all
hardware-enabled cases the getter resolved through region 1 before issuing a
region-0 SET.

| Toggle at a saved 25% | Brightness SET `0f:04` payload in hex |
| --- | --- |
| On, no additional associated onboard slots | `01 00 3f` |
| Off, no additional associated onboard slots | `01 00 00` |
| On, with a synthetic association to slot 2 | `01 00 3f`, then `02 00 3f` |
| On, device application disabled | No report |

The replay generated no effect report. Its task could report success from a
SET acknowledgement alone, before any fresh same-slot read. Razinux will
need independent per-zone reads and visible output to establish how region
zero affects this firmware. A current Windows capture must also confirm the
loaded artifacts and dispatch path.

### Connected wired mouse on alpha.60

On 2026-12-15 the installed alpha.60 CLI read firmware 2.1.0.0, onboard slot 1
and mode 0/0 on the wired `1532:008f` connection. The USB generation matched
before and after the brightness and effect getters. The separately attached
`1532:0090` receiver reported an inactive radio link. No setting was changed.

| Zone | Stored brightness | Effect reply for both selectors |
| --- | --- | --- |
| Scroll wheel (1) | 75%, raw 191 | Off |
| Logo (4) | 75%, raw 191 | Off |
| Backlight (5) | 0%, raw 0 | Spectrum |

These are firmware values. The test did not observe physical light. A
reversible device test needs to capture both brightness and effect state,
then verify light output separately. The baseline has different brightness
values by zone, so a second global SET cannot restore it exactly. Restoration
must preserve each original raw value and confirm the effect state.

Private evidence `naga-lighting-toggle.wEd61i0a` contains the repeatable
replay, REA session and Linux getter output.

| Receipt | SHA-256 |
| --- | --- |
| Chromium replay | `ae39f75e1f5fe21625ac01e2cf7ad695fa20c64c2d696a996492f07587a03f25` |
| Installed alpha.60 readback | `8daa142129d8220a23c097e872d9f05ed2488627b38cd29c754b4676ffb1faaf` |
| REA projection result | `85471fb7bcfe446c34a65f2a04b05abff78425d5dd56eb2147bcaee6e6797b03` |

### All-zone edit and restoration in the Linux lab

With the wired Naga Pro lab connection selected, open **Lighting → Read
brightness** and select **All zones**. The brightness field starts at the
first reported zone, as in the pinned Synapse getter. **Apply to device**
writes the draft to onboard slot 1 with region zero. **Discard** clears the
draft before any setting is sent.

The isolated worker checks firmware 2.1, mode, slot, sideplate and the
complete brightness baseline before the SET. It reads all region values
and both reported effect selectors before and after each write. An
acknowledgement with missing or different readback leaves the transaction
unconfirmed. **Restore brightness** writes only the zones that differ from
the original baseline, using the exact original bytes. It checks each write
before continuing, and stops on a mismatch. The same lock and pinned USB
generation cover the complete transaction.

The region-zero payload comes from the REA projection and offline replay
above. The region descriptors, mixed brightness values and effect replies
come from physical Linux getters. Application, effect preservation and
recovery in the simulated device exercise Rust and Linux behaviour. Physical
firmware application and visible light remain open.

The 1280 × 800 desktop ran with the production resident and worker in a
disposable QEMU USB Raw Gadget guest as UID 1000. Discard produced zero SETs.
The desktop applied 0% and 25% in separate cycles. Fresh reads confirmed
raw 0 and 63 respectively across all three zones. Both Restore actions
returned raw values 191, 191 and 0, and the workspace matched its starting
state. Across 337 feature requests, the trace contained seven brightness
SETs. Both region-zero reports matched the pinned Synapse replay after
aligning the transaction counter. Each write was followed by three
brightness getters and six effect getters. The guest receipt is
`naga-global-brightness.m6g3ETRY/desktop-usb-acceptance.json`, SHA-256
`7cb2d25ceb01db82ef10a3346476d79c0a3d8d08aad10e97a515445a50184247`.

## Live and slot brightness selectors

A fresh getter-only run on the wired six-button Naga Pro `1532:008f`
checked firmware `2.1.0.0`, mode `0/0`, active slot 1 and the same USB
generation before and after the batch. The three `0f:84` requests with
selector 0 returned the requested selector and bytes `191, 191, 0` for
wheel, logo and backlight. Selector 1 returned selector 1 and the same
values. In that run, the wheel and logo effect getters returned Off and
the backlight returned Spectrum. The dock status byte was zero. This
capture establishes the two accepted read selectors and equal values
at the sampled state.

REA 6.7.0 and Ghidra 12.1.4 analysed the newer wired updater image
`v2.03.02_r1`, wired image SHA-256
`49db55971a3967c85854bf06ce4761bf5925401856aba25d0b82f3c1ecf86917`.
The [Chroma handler and region lookup](naga-effects.md#profile-selectors-in-the-newer-wired-updater-image)
at `0x466cc` and `0x3b240` distinguish the live record selected by zero
from the numbered slot records. `0f:84` returns the requested selector
unchanged and reads the brightness byte from the selected record.
`0f:04` updates the live record when selector zero is used. It also
updates the live record when the selected numbered slot is active.
For an inactive slot it changes the slot record alone. These are
recovered properties of the updater image.

A separate sandboxed Chromium 159.0.8154.58 run called the same pinned
product 143 `setBrightness` and `getBrightness` functions for every
integer percentage from 0 to 100. For the wheel in slot 1, each SET
encoded the integer part of `percentage * 255 / 100`. An explicit
follow-up GET with the same synthetic byte decoded to the original
percentage in all 101 cases. For example, 25% sent 63, 50% sent 127,
and 100% sent 255. The isolated renderer supplied acknowledgement and
readback data without host HID access.

Two identical Unicorn 2.1.4 runs executed the original report dispatcher
and helpers with synthetic RAM. The fixture used the measured values for
the live record and slot 1. Slot 2 held distinct synthetic values. The
runs covered fifteen single-zone edits, one active-slot all-zone edit,
one live-only edit and one inactive-slot all-zone edit.

| Request | Observed result in the newer image replay |
| --- | --- |
| Slot 1, all zones, raw 63 | Both live and slot 1 returned `63, 63, 63`. Slot 2 retained its starting bytes. Three per-zone SETs restored `191, 191, 0` in the first two banks. |
| Selector 0, wheel, raw 63 | Only the live wheel changed. No deferred slot update was queued. |
| Slot 2, all zones, raw 0 | Slot 2 changed. Both slot 1 and the live record retained their original brightness. |
| Slot 1 GET with region 0 | The firmware returned status 3. The pinned Synapse getter instead resolves region 0 through the first reported zone. |

Both effect selectors and the inactive-slot effect replies matched their
baselines throughout. The runs checked queued slot updates in RAM.
Flash servicing, emitted light and physical brightness writes were
outside the replay. A physical acceptance trial can use one wheel
brightness change, confirm both brightness selectors and both effect
selectors for all three regions, then restore and verify the exact
original byte.

| Private evidence | SHA-256 |
| --- | --- |
| Original firmware instruction replay | `134bdd06c163d736e5c8ce5f3577b4343503573a207540e6dd096357cfdcb1d1` |
| Emulator harness | `da801bbbb470ffc5c87ac09ec940b1c09840f24d17e782099f081d86f6929814` |
| Physical wired brightness selector trace | `24d8fa81a919957d398d8b6622180ff283938270fb417dab7179a2ecc90460bb` |
| Synapse 101-percentage renderer replay | `2e5b1b20de11d922dda57e06b3ccf5cdc97c054ec3530300e3e0fab5f85f5924` |
| Renderer replay harness | `f00915fde0c7826352d976b8e41149f0485a6964ecfbdcd61968dde3d4537994` |

### Native Linux selector diagnostic

`razinux naga-brightness-selectors` checks wired Naga Pro firmware
`2.1.0.0`, mode `0/0`, slot 1 and the six-button plate. It reads both
brightness selectors for every reported region, then verifies region,
firmware, mode, slot and plate stability before printing either value.
Use `--device PATH` to select the measured interface when multiple wired
mice are present. The existing slot 1 brightness diagnostic still works
across its original wired, receiver and Viper Mini paths.

The Rust worker at `1711002e384e845f2b3a786294673a0e4e71a107` repeated the earlier physical result.
Both selectors returned raw `191, 191, 0` for scroll wheel, logo and
backlight. Seventeen HID query and reply pairs were captured, including
all six brightness replies. Independent checks before and after the
batch agreed on the USB generation, effect values and slot 1 brightness.
The worker issued no setting writes. An inert test also exercised two
different brightness bytes and verified that a plate change suppresses
the entire result. Write and restoration behaviour on this hardware
remain unverified.

| Private evidence | SHA-256 |
| --- | --- |
| Native Rust getter capture | `cb9e7053312aede3823d160b323ac4026cb4ac8b7c1c62151df9aa7b2f847dab` |
| Independent verification receipt | `9acc7ff5100fe4a8fbe7aeea1c007741390022828deb3bf28107f7113f19c754` |

### Check both banks during wired lab Apply and restoration

The lab writer at `7f23f323efed3cb9b6158c34441a458bdaf00ed4` checks selector 0 and slot 1 for every
region before a wired Apply and after every SET. A change to one
region may only proceed when its original live and stored values
agree. Restoration sends the original stored byte, so this policy
avoids replacing a separate live value it cannot restore. Unequal
values in untouched regions are preserved and checked independently.
The worker also compares the effect replies for every region before
and after an individual brightness edit. The wired lab requires
firmware `2.1.0.0` and verifies the measured profile context around
each read. All writes still require the admitted dummy USB device.

Two identical runs passed the Rust SET and brightness/effect GET
frames to the original `v2.03.02_r1` wired handler in Unicorn 2.1.4.
Firmware, mode, region and effect-list replies copied the physical
getter capture. The archived handler applied and restored both a
wheel change and an all-zones change in emulated RAM. A separate
live value on the untouched logo was preserved. A separate live
value on the selected wheel stopped the Rust transaction before SET.
A synthetic fault returning success with only slot 1 updated was
reported as unconfirmed after one SET. The renderer and firmware
provenance for these operations is recorded above.

Eight additional cases ran under QEMU Linux 6.18.67 using `dummy_hcd`,
USB Raw Gadget, `usbhid` and the normal diagnostic session as UID
1000. Their changed values and faults were synthetic. Apply at 25%
returned wheel raw 63 through both selectors. Restoration and an
independent session returned raw 191 through both. The Busy reply
resulted in a second IN for the same SET. Stale state, a wrong parent
and a receiver were rejected before a SET. A successful acknowledgement
with an unchanged live byte, an extra change to the live logo, a slot
change and a disconnected target each ended unconfirmed after one SET.
The eight guests reaped the gadget and removed its HID node.
Physical brightness writes, emitted light and persistence across
reconnect still require hardware acceptance.

| Private evidence | SHA-256 |
| --- | --- |
| Paired Rust transaction through the updater handler | `a8a8a2084364029d54245db1c3a709a2dda69de85202e5c53ac32712a52c2235` |
| Guest USB wire acceptance receipt | `1669cb60d33ed03d4bd7fe46b094bf6e891b50d5d9778c0ef44bf9e8fa6a6b7e` |

### Wired scroll-wheel brightness control

The `naga-wired-brightness-trial` feature connects the existing device
Lighting page to a bounded brightness operation. Version 0.1.6 enables
it in regular packages.
It uses the wire contract and firmware/context checks above. The
physical target must pass the same USB generation, wired product,
control descriptor and Linux host checks as the accepted static-wheel
trial. Use it only with the measured six-button plate and the observed
profile slot. The separate dummy-USB lighting features remain opt-in.

The only admitted edit starts with wheel and logo raw 191 and sideplate
raw 0 in slot 1. Its chosen value is 50% (raw 127) for the wheel. The
worker requires the original live wheel byte to agree and checks the
recorded Static wheel colour `#2468AC`, Off logo and Spectrum sideplate
effect. Reading and staging issue no SET. Apply checks both brightness
selectors and the effects again after the SET. Restore writes the
original raw 191 and verifies the same readback, retaining the exact
brightness and effect replies of the untouched regions.

The protocol tests cover rejection before SET for a different colour
and recovery when a successful reply changed only the stored wheel
value. In that case the first action reports an unconfirmed result.
After a fresh observation, Restore can recover the specifically observed
stored-127/live-191 pair. A live-only change and any other divergence
are outside this recovery path.

Two identical replays passed the opt-in Rust transaction through the archived
Razer dispatcher at `0x49534` from the pinned `v2.03.02_r1` updater image
identified above. The original handler applied raw 127 to both wheel banks and
restored raw 191. With an injected stored-only fault it reported the first
operation unconfirmed, then restored both raw 191 values on a separate Restore.
The wrong Static colour generated no brightness SET. The context and region
replies came from physical getters, and the fault and RAM state were fixtures.
The desktop and service tests also passed without hardware writes.

| Private evidence | SHA-256 |
| --- | --- |
| Archived wheel-brightness replay receipt | `98fdc85e12c4b0c56ba4e2c32c56bda245b15fb9d0bb8e97a057dccf4261d63a` |

### Check whether the renderer uses the stored brightness

The archived wired `v2.03.02_r1` image also separates returned brightness
from output scaling. In the byte-identical ARM ELF projection identified
above, REA 6.7.0 and Ghidra 12.1.4 recovered the render step at `0x379a0`
(`ev_e3c198aa2bb53046e6b3bd686259b71cee65edab82bcd43710878d61caf8cd8a`).
It reads the live region brightness at offset 5 and prepares three 16-bit
channel values for each pixel. When both state bytes at `0x200041da` and
`0x20003179` are zero, it multiplies the input channels by 255. Either
nonzero byte selects a multiplier based on live brightness and the current
phase ratio.

Two byte-identical Unicorn 2.1.4 runs covered 60 cases using synthetic
pixels, phase values and state bytes. At a phase ratio of one, the input
blue `#2468AC` produced channel words `6876, 19864, 32852` at raw 191 and
`4572, 13208, 21844` at raw 127 when either gate was on. With both gates off,
both settings produced `9180, 26520, 43860`. These are intermediate render
words in emulated RAM. The experiment exercised no LED output.

The pinned product 143 middleware chunk `7846.f61ac09d901526264e32.js`
declares `0f:90` as **Get Force Chroma Ctrl** in UTF-16 range
`[1888718,1888788)`. The wrapper and reply decoder at
`[1162230,1162436)` decode the first reply byte. The archived dispatcher at
`0x466cc` returned the first state byte through that getter. Its access
check rejected `0f:96` during emulation. The Linux capture used only the
reference-backed getter.

The physical wired Naga Pro on firmware `2.1.0.0` returned byte 1 from
`0f:90` before and after the wheel effect getters on the same connection.
This establishes the first flag in that read-only capture. The archived
renderer still cannot establish visible dimming on the connected firmware.
The trial verifies the wheel's visible change and restoration separately
from both brightness replies and all effect replies.

| Private evidence | SHA-256 |
| --- | --- |
| Archived render stage with getter replay | `febc749a5b0da6b4fb7fdb03adb4834e2daa7cef806a4b21f3ad37d905fe57a7` |
| Wired Force Chroma Control getter capture | `3e62ce589a0f3b9857c6d60d1bd50e097735d462f2d68b1fe0bb054862ea8fa7` |

### Physical brightness Apply and Restore on firmware 2.1.0.0

On 20 December 2026 the operator used the isolated desktop build from
`4c7bde4bdb5172d18f1a49f655a3e443ddaede54` to apply Static blue, then
change the wheel brightness from 75% to 50% and restore it to 75%.
Both selector bytes changed from 191 to 127 and returned to 191. The
operator confirmed that the wheel visibly dimmed and brightened. The
trace recorded one brightness SET per explicit action (`0f:04` with
`01017f` and `0101bf`), each acknowledged. Both effect selectors for all
three regions and both brightness selectors for the untouched regions
matched the baseline. The operator applied Off and confirmed darkness.
Independent final readback confirmed the original effects, all six
brightness values and host lighting override byte 1 on the same USB
generation. Neither persistence through reconnect nor physical output
at other brightness levels has been measured.

| Private evidence | SHA-256 |
| --- | --- |
| Physical brightness acceptance receipt | `35dacaec331d2a91c50eb3429d25b06c5d4988c49a4def924128e7e1d30d0a19` |
| Four-setting-write feature trace | `8fa3fb9d2ccea1424f220ca3e690812d185a54ea97b4781853fb59fc365bd55c` |
| Trial binary checksum manifest | `06e3a5f4877fb1c7cdd93402deae418744459aaeaf5260b1c86873ccdcce19c2` |

### Full wheel percentage range in validation

The next validation build uses the previously recovered 101-value Synapse
percentage conversion and preserves the actual observed raw brightness
byte for Restore. It admits Static RGB values supported by the wheel
control, while retaining the measured wired firmware, sideplate, slot,
mode and other-zone baseline. Every effect edit in this scope now requires
matching live and stored brightness across its readback. A brightness
change still checks both banks and all effect replies before and after the
individual SET.

Two identical runs passed the revised Rust plan through the pinned wired
`v2.03.02_r1` archived dispatcher at `0x49534` using Unicorn 2.1.4. The
103 cases covered all 101 integer percentages with a synthetic original
wheel byte of 189 and the independently read physical cyan RGB bytes.
Both banks returned each requested byte and Restore recovered raw 189.
That original byte cannot be represented by an integer percentage. A
stored-only fault produced an unconfirmed outcome and recovered the exact
original byte on Restore. An Off-wheel case rejected the edit before SET.
The operating context and region-list replies were retained physical
getters. These experiments exercised the archived handler in emulated RAM.
The new range still needs physical acceptance on firmware `2.1.0.0`.

| Private evidence | SHA-256 |
| --- | --- |
| Archived full-range replay | `02ac1a73876ca17540a3096e10bc168689221f4cce299f0ad21192bd6e67ba6c` |
| Source, fixtures, probe and byte-identical result manifest | `d3e72ce341b23a5b36ea9b49486fb76645ec9159825f805fe43c0f8184b24a02` |

A later read-only observation of the same wired model on 20 December 2026
returned raw zero for all three regions through both brightness selectors.
The wheel and logo effects were Off and the backlight effect remained
Spectrum. The wider control therefore preserves the actual observed
brightness of the other zones instead of requiring a particular set of
values. The physical observation has SHA-256
`63e2d5286458f019e8a0bce8dc7da157852ac48464a177d9a3cafc1d19f1dafb`.

Two identical further archived-dispatcher runs started with the observed
all-zero brightness values, applied wheel 25% and 100% in separate cases,
then restored raw zero. A third authored mixed baseline of `64, 87, 201`
verified an edit and exact restoration of the wheel while retaining both
other brightness banks. The exact source, fixtures and replay receipt
manifest has SHA-256
`e4740641fb196a6d94527f51d9cad2f01928b734e7609f20244f3b87e8a67050`.
The new writes remain emulated until the operator exercises them on the
physical mouse.
