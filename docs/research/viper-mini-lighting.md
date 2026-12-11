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
