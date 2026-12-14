# DeathAdder V3 Pro saved performance profiles

Import a Synapse 4 product 182 export from **Profiles → Import**. The
preview shows the saved sensitivity and separate wired and wireless
polling rates. The imported profile remains unassigned. The CLI equivalent
is `razinux prepare-synapse4-deathadder-v3-pro SOURCE PROFILE_NUMBER`.
The HyperPolling product uses a separate product ID and remains outside
this acceptance.

## Reference evidence

The official DeathAdder V3 Pro middleware manifest version `1.0.0`, build
`2611250617`, was retrieved again and matched the retained manifest.
Its SHA-256 is `ef3b852499825863dc37a9afa33273e914ad36bf45667e36f98abf48ae3de40b`.
The factory declares 100–30,000 DPI in increments of 50,
independent X/Y values and 125, 500 and 1,000 Hz polling rates. The default
profile contains five stage slots and both polling-rate fields at 1,000 Hz.
The importer accepts up to five slots within this measured file scope.
[Product manifest](https://apps.razer.com/synapse/products/182/mw/manifest.json)

REA 6.7.0 recorded the original function projections in
`ev_f0a92bde31e25156daee62e74f2131c43fc88563a2e2b6c2193c9ac264f0ca50`.
The ranges below are UTF-16 code units with exclusive ends.

| Original artifact and SHA-256 | Function and range |
| --- | --- |
| `main.f35105612aee3c4b9258.js` · `d376c8a7338f9c0927a72360e746a76ecd6bebe4e855cc1d2e3309fcbdeed2a6` | Product factory 3298 [7141,16135) |
| `6259.ec5b9efcd6f165af8d73.js` · `f302e48d2bdcac2ee12b95f799992da231c19b8192bef86c84a80c9cc9dec0a6` | Async runner `He` [548488,548779), stage save `mt` [572624,574532), polling save `bt` [585443,587518) and export `nn` [622373,624045) |
| `6360.49064bb7.chunk.js` · `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Profiles checksum reader [180785,181823) |

Two isolated Chromium `159.0.8154.58` runs loaded the pinned middleware
product factory and executed the original stage save, polling save and
profile writer. The six records covered stock settings, changing only
wired polling, changing only wireless polling, independent X/Y DPI,
a hidden stage and a disabled stage bank. The reference reader verified
all six checksums and retained the settings written by the original
functions. The fixture supplied software storage and blocked all network
requests. No renderer UI or USB device participated in this replay.

The hidden-stage record retains all five slots and their values, with
four marked visible. Both fields describing the selected stage and the
separate saved DPI value survive export. Razinux retains the complete
stage list, visibility, enable flag, separate DPI value and both rates.
The preview displays the selected stage when stages are enabled and the
separate saved DPI while the stage bank is disabled. Firmware behaviour,
physical polling cadence and applying settings remain unverified. No
DeathAdder V3 Pro appeared in the Linux USB inventory for this task.

| Reference receipt or fixture | SHA-256 |
| --- | --- |
| Middleware save, export and reader replay | `f68d1e091572eec8bfaad49df485fe044c7a5b1a3b7459228d322222d40ba94e` |
| Synapse 4 profile fixture | `8f9341fd542791040146a0ff195d0887c5c275445f872c955b16416c1b52f36d` |

The native Linux desktop preview showed 1,600 DPI, 1,000 Hz wired and
125 Hz wireless at 1280 × 800. The ordinary-user desktop imported the
profile unassigned, and the same settings remained in the workspace after
restarting the resident with devices disabled. The desktop receipt SHA-256
is `89f1d7ae67c2ddbe492411ce34709f22c1c9de10fc1971809e6ce2995d201392`.
