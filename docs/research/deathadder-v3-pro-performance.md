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

## Edit saved button assignments

From the imported profile card, open **Edit saved settings → Buttons**.
The saved editor shows eight controls on both layers, including wheel up
and down, both side buttons and the sensitivity cycle button. It can save
mouse actions, keyboard chords, media, sensitivity cycling and supported
click repeat. A **Hold for second layer** assignment occupies the same
input on both layers. **Restore defaults** restores both stock rows.
**Save to profile** keeps edits on the unassigned profile.

The DeathAdder V3 Pro product 182 renderer version `1.0.0`, build
`2610141458`, identifies commit `9b2a33596e82a51320673f082e906a7284f0dfe0`.
REA 6.7.0 recorded the saved editor and writer projections in
`ev_3e729ab3005d238c37931a99981c5d0d21b6052c1d5de9b97dd3ffaa03e5a1db`.
The recorder checked the chunk filenames against the loaded webpack
runtime and registered the original lazy bundles in offline Chromium.
The run used the original layout and assignment authoring functions.
It supplied parent state in the harness. Host-action classification,
physical input and hardware assignment writes remain separate checks.
[Renderer manifest](https://apps.razer.com/synapse/products/182/ui/manifest.json)

| Original artifact and SHA-256 | Function and range |
| --- | --- |
| `main.529a6075.js` · `08b5e81640a361ddcbd80b64d8d3456512145a319d25ca0d415d32549962c7e1` | Product factory 1057 [105759,115037), layout 1368 [124810,128253), layer filter [5103728,5105205), table update [5106653,5108051) |
| `MapMouse.31b889d6.chunk.js` · `8c21eaa52fb6f52a5da6514f3a925c18c98cd60bb083c65e4f53fefd1a7cd6be` | Click data and save [4679,5252) |
| `MapDisable.8f547a8f.chunk.js` · `501ef3e78f5bd4c362f257b63dd4ef1e4de996a651e7dcbab4b028358943eec2` | Disabled save [726,899) |
| `MapKeyboard.667f8aea.chunk.js` · `e4156bd3a0f752140e12d2087637284af2f666a3705dcb4b78d02a91b19649ba` | Chord data [5235,6135) and save [6319,7012) |
| `MapHyper.adc375b1.chunk.js` · `6f7e4a43355d3cb535fc4c1b538f43f39bb517c093b11a32ff11e427ce52947b` | Hold save [745,1009) |
| `MapMedia.468d65e2.chunk.js` · `1cb50aafbdaf21bb39dd269a747275fdded450bdbbf506625c8334c07d2b224a` | Multimedia data and save [1893,2321) |
| `MapSensitivity.9fae269b.chunk.js` · `5c8181aa66f5298bed643ffb1803c485a5cdc393cfd08510fa2afdeb766bc3ed` | Sensitivity data and save [3741,4118) |
| Middleware `6259.ec5b9efcd6f165af8d73.js`, pinned above | Input alias `Bt` [594834,594924), mapping save `xt` [594924,599255) and writer `nn` [622373,624045) |

The renderer produced a Forward action on the Second-layer secondary
click, Disabled on Base-layer sensitivity cycle, Ctrl+C on Second-layer
side back, and matching Hold rows for side front. A separate profile
saved Volume Up with the original repeat flag, sensitivity cycle down,
and Forward with click repeat at 10 per second. The middleware save and
writer preserved the layer and action fields, and the original Profiles
reader verified all three exports. The stock export omitted assignments.
The repeated offline runs produced identical receipts and fixture bytes.

| Reference receipt or fixture | SHA-256 |
| --- | --- |
| Renderer and lazy editor replay | `08bde7160d170ef080662ef84f42132c9a83c104d03c1693e3e2397d646ebd3d` |
| Middleware save and reader replay | `ddc035ebdf1d6ebbaf3a492c05c33831bb68962f10d6dc75de5c61e70a81af06` |
| Synapse 4 profile fixture | `94e807340f0861865e28b5737e4da0eb0365ca8b09fca6ceeb840e7672ccde87` |

In the isolated Linux desktop, the original editor rows opened from the
unassigned imported profile at 1280 × 800. **Restore defaults** changed
Side front back to Forward on both layers, and **Save to profile** kept
the other 14 assignments. The resident reopened the same workspace after
restart with devices disabled. The native receipt SHA-256 is
`c3204ad445ea0c7edced1f8cf00a000f4395ea14bc4680ef97839c5f3ad1a9f8`.
