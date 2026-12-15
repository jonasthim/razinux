# Viper Mini stored brightness

On the wired Viper Mini (`1532:008a`), firmware 1.3 and mode `0/0`,
interface 0 reported one lighting region. Its descriptor was `04 19 03 01 01`.
The slot 1 brightness getter returned `01 04 bf`. The pinned Synapse Viper
Mini middleware decoded the region as Logo and the raw byte `191` as 75%.

## Reference and physical evidence

REA 6.7.0 inspected the pinned product 138 middleware, build `2610140919`,
chunk `6120.86c7a03e55cb165f0b3e.js` SHA-256
`ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758`.
The REA evidence is
`ev_67627fb1c499539d6c0915c0756eb9581c0685b4b01ae120bb74f231a6d3d9f1`.
The half-open UTF-16 ranges are in that chunk.

| Method | Source | Observed request |
| --- | --- | --- |
| Region list | Module 7755 [909565,909653), module 13953 [709462,709850) | `0f:80`, no selector |
| Stored brightness | Module 7755 [911518,911791), module 13953 [713785,714212) | `0f:84`, slot 1 and reported region 4 |

Two ordinary-user Linux captures used the measured USB descriptor and
kept the HID node and USB parent generation fixed. The second capture repeated
the region and mode getters after reading brightness. The original captured
responses were replayed through the pinned Viper Mini device class and
brightness decoder in Chromium. The bridge sent no physical reports.

| Evidence | SHA-256 |
| --- | --- |
| Physical read with the final region and mode checks | `c58de7d13fb4fb1407dc4d6a9e1cce86fe58ded572498765a32bb62ab3c9ca7d` |
| Pinned middleware replay | `2f92fd6b0f05eae76fd266494eb254976a347b0aadfc43d2b040208b3f58a439` |
| Physical Rust CLI output | `cd67748d0d69b9786fd2bf10cf55d5c253f8a65cc6ad28af73424638ecf7b41b` |
| Linux desktop replay | `cd1f750772239d17f19dc76c3468bc5a4ecc5ccff7693084fb6c0098929a790f` |

## Razinux readout

Open **Gear → Configure → Lighting → Read brightness** or run
`razinux viper-mini-lighting-status`. The CLI and the ordinary-user resident
check firmware 1.3 and mode `0/0`, read slot 1 for the reported regions,
and repeat the zone and mode checks before displaying any sample. The guest
replayed all six physical responses on Linux hidraw. The desktop displayed
**Logo · 75%** after the click. Physical edits, effect controls and other
firmware versions still need verification.

## How Synapse writes brightness

The pinned Viper Mini UI build 2610141009 uses the brightness slider
[5118348,5118639) and the reducer [4592305,4593165) in
`main.b5ba5a24.js`, SHA-256
`74a895dc9932559259912bf1a3806bc1260f606cae35c6d03d1724ea9732b1a5`.
The middleware task in the pinned chunk 6120 [1555370,1558170) stores
the new brightness for the software profile and schedules application.
[1549593,1549755) selects the on-board IDs associated with that profile.
The runner [1758850,1761532) and its follow-up [1805891,1806404) call the
device wrapper [911791,911914), which uses the encoder [714213,714584)
and descriptor [720724,720750). REA 6.7.0 recorded the selected bodies
under `ev_521054a37f5f6930169f775d551c9f1c96894f98fcc1b105749dbfe33a37ee88`.

The offline Chromium replay ran the pinned slider, reducer, middleware
task and real Viper Mini protocol class. The product feature map selected
the standard wired class with no brightness override. The initial mode,
firmware, reported region and original raw value came from the Linux
capture above. Software profile selection, storage, scheduler, and SET
acknowledgements came from the harness.

Moving the enabled slider from 75% to 25% sent `0f:04` with
`01 00 3f`. The middle byte was the **all-regions** selector. The
getter selected the reported Logo region 4 and returned 25% when its
simulated raw byte changed to 63. Returning to 75% sent `01 00 bf`.
Both the associated slot 1 and the unassociated software profile
fixtures used the same first GET and SET pair. A linked-slot fixture
with stale value replies issued a second SET and still reported the
runner's success. The separate GET reported the original 75%.
The two runs produced identical receipts with SHA-256
`03846937d2c52df56d628456f08086448fe249b2ed07fa5d052eebda45b3fc7f`
in private evidence `viper-mini-brightness-setter.cn3qgV1h`.
[Reference artifact versions](viper-mini-dpi.md#pinned-reference-assets)

## Saved brightness in Synapse profiles

REA 6.7.0 recorded the original Viper Mini brightness control, state reducer,
middleware storage tasks and export writer/reader under
`ev_fd0ba99505dab88e8355630d8d4f63b5441733a31d70aedf2014a8ca9d807185`.
The pinned UI and middleware builds are 2610141009 and 2610140919, with the
hashes listed in the [Viper Mini artifact inventory](viper-mini-dpi.md#pinned-reference-assets).
In the original UI [5118145,5118639) and [4592305,4593165), the switch retains
the percentage and the slider at zero turns brightness off. The middleware
chunk [1335903,1336140) handles the brightness value event, and
[1336603,1336849) handles the enable event. The tasks store the profile's
`brightness` in [1555370,1558170) and [1559080,1562054) respectively.
The middleware writer [1620392,1622067) serializes the saved profile.
The profile frontend reader in `6360.49064bb7.chunk.js` [180785,181823),
SHA-256 `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1`,
decodes and checks it. The original ranges and hashes are retained in the
receipt.

Two isolated Chromium runs routed the pinned slider and switch through the
original reducer and both storage tasks, then used the pinned Synapse writer
and reader. The exports were byte-identical across runs. They preserved
100% enabled, 25% enabled, 25% disabled and 0% disabled. The older `ledBrightness`
properties stayed at 100% enabled in all four records. The recorded software
state came from the `brightness` property that both tasks updated. The
experiment used synthetic profile storage and issued no hardware commands.
The private receipt SHA-256 is
`099fd04a2f824e8b95dd269af80166d26d8bf05e3d54df0bb3a481d73a3e4656`.
[Exported regression fixture](../../crates/razinux/tests/fixtures/viper-mini-brightness.synapse4)

**Profiles → Import** shows the saved Viper Mini brightness in the preview.
It preserves the enabled flag and percentage independently in the local
profile and portable exports. Files without a brightness record still
import the supported DPI, polling and button settings. The profile keeps
brightness as saved intent. Device application remains a separate capability.

A native 1280 × 800 Linux desktop run imported the disabled 25% profile with
USB access absent. The preview showed the saved percentage and disabled state.
The profile retained that setting through an unrelated button edit and a
resident restart. The desktop receipt SHA-256 is
`4efc49a6f6ef852d93da70e451aea9f44ac4a9a1666f588d7b6dd68535c65320`.

## Edit saved brightness

Open **Profiles → ⋯ → Edit saved settings → Lighting** for a Viper Mini profile
with a saved brightness value. The switch keeps the percentage. Setting a
nonzero percentage turns brightness on and setting zero turns it off.
**Save to profile** keeps the draft. The stock preset supplies the lighting
value from the pinned export. Imported files with a missing brightness
field omit these controls.

Two offline replays of the original toggle and slider handlers produced
the same transitions. The Viper Mini source range and build are recorded
above. The shared replay receipt SHA-256 is `195f5d333a18043b5735470a03b66ac20713582548b3a828deefb3ab77ed76a4`.

The ordinary-user Linux desktop imported the disabled 25% record, saved
61% enabled and then saved 0% disabled. It reopened the saved workspace
after restarting the resident with devices disabled. The other profile
fields matched. Desktop receipt SHA-256 `200eb3345324160a570b288a9bb601be4894838871fc46c98c1f72df7f658ee9`.
Physical lighting application remains open.

## Viper Mini brightness in the isolated Linux USB lab

The optional `viper-lighting-write-lab` transaction pins the wired Viper
Mini interface and descriptor on `dummy_hcd.0`. It checks firmware 1.3,
mode 0/0 and the complete measured one-region baseline. It sends one
slot 1 SET to selector 0, then independently reads region 4 and brackets
the read with context and region-list checks. The restore plan keeps the
original raw byte and the same model admission.

Five disposable Linux guests exercised the Rust example through
`hidraw`. The round trip applied raw 63 and restored raw 191 with two
writes. A stale baseline and a changed HID descriptor stopped before
SET. Unchanged brightness after a successful acknowledgement and a
changed region descriptor each returned unconfirmed after one SET.
The guest receipt SHA-256 is
`214bc4bbb3ced35269d14496ed46a31614fc0e72e5ab892ee523c1be43288fee`.
The measured getter frames and recovered request encoding were replayed
with fixture write replies. The installed Synapse route, physical SET
behaviour, emitted brightness and restoration still need acceptance.


## Desktop Apply and Restore in the isolated lab

With the Viper lighting lab enabled in both binaries, the Lighting page
uses the shared brightness editor for the simulated wired Viper Mini.
The resident resolves the selected USB generation and checks the measured
Logo region before accepting the draft. The worker pins interface 00 to
the captured 94-byte report descriptor, SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
It waits for the previous worker to exit before returning a completed
read or write, so an immediate Apply or Restore can claim the device.

In a disposable Linux USB guest, the native resident used the descriptor
and replayed exchanges described above. Two runs each verified raw 191
at baseline, raw 63 after Apply, and raw 191 after Restore and a fresh
read. All 36 exchanges matched per run, including exactly two brightness
SETs. Two acknowledgement-only runs matched all 18 exchanges per run,
issued one SET each and returned an unconfirmed result.
Resident receipt SHA-256
`d66c0d1397bacb1b547c8e2e8d96548cf35b9fec6895e033fd760e2d6bf03659`.

At 1280 × 800, the native desktop used a separate inert IPC provider.
Discard produced no Apply, the confirmed edit and Restore returned the
expected raw values, and an unconfirmed result required a fresh read.
The default build and the lab build with a physical-shaped inventory
entry both offered readback only. Desktop receipt SHA-256
`c8feb93d05138285a5269b78deeb042e7fafbf1ae859ed243a09717fcb0f2a03`.
Both receipts are in private evidence
`viper-mini-brightness-desktop-lab.cTV1bjVV`. Physical brightness output
and restoration still require acceptance.
