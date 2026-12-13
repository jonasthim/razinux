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
