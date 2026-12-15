# DeathAdder V3 Pro saved performance profiles

Import a Synapse 4 product 182 export from **Profiles → Import**. The
preview shows the saved sensitivity and separate wired and wireless
polling rates. The imported profile remains unassigned. The CLI equivalent
is `razinux prepare-synapse4-deathadder-v3-pro SOURCE PROFILE_NUMBER`.
The HyperPolling edition uses a separate product ID and has its own
reference capture.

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

## DeathAdder V3 Pro HyperPolling Technology profiles

Product 194 uses the same desktop import and CLI command. The importer
keeps the original Hyperpolling model name, separate wired and wireless
polling rates, full DPI stage list, and supported button assignments and
paired holds. The profile remains unassigned. Device hardware capability
depends on the physical mouse, receiver, connection and firmware.

REA 6.7.0 recorded the original renderer and writer functions in
`ev_f1aace9be94154e05541aedd96b36e16dfd9b0890507e9ee1156eca2002f5cab`.
The product 194 renderer is version `1.0.0`, build `2610141041`, commit
`bc1ea3e50e834becfec75716a18d9955cdf93be3`. The middleware is version
`1.0.0`, build `2611250617`, commit
`ae4819da089b9fe4123b4d80991458601fbaf99a`. Their SHA-256 manifest digests
are `2f8dd76652d866d70a59bf2c6d6a77aa86fd74fa3e786ae5ed014a8dd5250ad9`
and `c485daeef80a2720b8fc29c6301f11bd14de2b067feb55649391dd34d5dc10a2`,
respectively. [Renderer manifest](https://apps.razer.com/synapse/products/194/ui/manifest.json) · [Middleware manifest](https://apps.razer.com/synapse/products/194/mw/manifest.json)

| Original artifact and SHA-256 | Function and UTF-16 range |
| --- | --- |
| Renderer `main.3923a0a5.js` · `1a382736f24c9909a0a6fdf1c19cf0aa180b60aabeeeea5195a59512e17dd537` | Product factory 1057 [97880,107268), layout 1368 [117041,120503), transport choice [5168525,5169170), rate list update [5171424,5172386), firmware comparison [5172387,5172735), click handler [5172736,5173028) |
| `MapMouse.a563db80.chunk.js` · `48efe3bab5ae8011a70921322a5130fc5e9576e561ddd0dcdf046e24b5e2d927` | Mouse assignment data [4727,5000) and save [5001,5300) |
| `MapHyper.e6939173.chunk.js` · `8a77bf37500bbda677bd3939ad9cd12ee390bdfdadb426650e13a72b0c3093f0` | Paired hold save [793,1057) |
| Middleware `main.e3ba87715fcb4b8a28f0.js` · `8a640657ec17f098c345b510deee9f312fe1be2e875694add41fcc0f88deefd3` | Product factory 20783 [143474,152501) |
| Middleware `6120.c0a0640966519641706e.js` · `dfb90ea22708fb1326852adcb6e2840742858cc110dd709bf3ed081fa30dfa0d` | DPI stage save `mt` [1536473,1538400), polling save `Nt` [1549381,1551475), mapping setter `Ht` [1558975,1563333), profile writer `nn` [1586630,1588311) |

Two isolated Chromium runs executed the original renderer factory,
firmware comparison, rate-list update and click handler. The harness
supplied simulated device context with no DualLink pairing. The final
wired list contained 125, 500 and 1,000 Hz. The final wireless list added
2,000 and 4,000 Hz with missing firmware metadata or version `1.9.9.9`.
The replay with version `2.0.0.0` added 8,000 Hz. Each selected rate used
the matching transport callback. Both original lazy assignment editors
loaded in the same renderer, and produced a Second-layer Forward action
and a paired side-front hold.

The renderer factory preset carries 2,000 Hz wireless. The middleware
factory emitted the stock profile with 1,000 Hz wireless. The importer
keeps the value from the exported record.

The original middleware save and writer functions emitted five records.
They covered stock, 500 Hz wired with 2,000 Hz wireless, 125 Hz wired with
4,000 Hz wireless, 1,000 Hz wired with 8,000 Hz wireless, and disabled
stages. The high-rate profile also saved a hidden stage, independent
30,000 × 29,950 DPI and the captured assignment edits. The original
Profiles reader checked every record and returned the stored values.
The replay used local software state and no USB operations. The importer
accepts 8,000 Hz as saved wireless intent. Physical polling cadence,
settings readback and attached DualLink routing remain open.

| Reference receipt or fixture | SHA-256 |
| --- | --- |
| Renderer rate choices and assignment replay | `40572318bddaf832ebf814082e70db70d775854dfd27a17bb925571ada3baea8` |
| Middleware save, writer and reader replay | `87f61b38ca5bca3a68990286584d493342fc920a72ddb882d8af426e1b1ce799` |
| Synapse 4 profile fixture | `8e99afadab03d1b6dbba0415df51e193412ee5d3988387f7e357c8bcdf85bf8b` |

### Start from DeathAdder V3 Pro defaults

**Profiles → New profile → Start from** offers distinct presets for the standard
and HyperPolling editions. Each starts unassigned and opens the saved Buttons
page with eight stock assignments on each layer. Both retain the complete five
DPI stages, independent 1,000 Hz polling fields and the separately saved DPI.
The HyperPolling preset uses the middleware's exported 1,000 Hz wireless value.
A Rust regression compares both presets to the first stock export for their
product. Live settings and measured polling cadence still require hardware.

The isolated Linux desktop created both presets and reopened their settings
after a resident restart. At 1056 × 726, hovering over the HyperPolling name
showed the full model label. Desktop receipt SHA-256
`e471bfb7d2f41a86ca773f890138b5518a6f023e09e54d5b7de80860daaacb66`.

### Edit saved DPI and polling rates

**Edit saved settings → Performance** shows both transport rates. Standard
DeathAdder V3 Pro profiles offer 125, 500 and 1,000 Hz for each transport.
The HyperPolling edition adds the verified 2,000, 4,000 and 8,000 Hz values
for saved wireless settings. An enabled stage bank allows edits to its
visible stages. Saving preserves hidden slots, bank enable state and the
standalone DPI reported for a disabled bank.

Rust tests compare the edited rates to each edition's original exported
records. Physical device application and receiver-dependent polling cadence
still require separate verification.

The native Linux desktop preview showed 30,000 × 29,950 DPI, 1,000 Hz
wired and 8,000 Hz wireless. It imported an unassigned HyperPolling
profile and kept both rates, the hidden stage and the paired hold after
restarting the resident with devices disabled. The native receipt
SHA-256 is `dc97ef7c5a2577c067c751926243f3338e70c3130dd85a39d5c743c61363a48a`.

## Import saved macro assignments

Both product editions accept direct macro assignments on the eight saved
controls in each layer. The import preview reports skipped assignments
when the source omits the linked macro or the playback mode falls outside
the measured scope. **Edit saved settings → Buttons** shows playback modes
and can assign an existing workspace macro. The adjacent paired hold and
the saved performance settings are preserved.

The official product 182 renderer and middleware manifests matched the
retained builds `2610141458` and `2611250617`. Their SHA-256 digests are
`906dca9f691e571ee8cca5f5ebe44176014cf635ac1eb9be78fa4c75d1be2fd2` and
`ef3b852499825863dc37a9afa33273e914ad36bf45667e36f98abf48ae3de40b`.
Product 194 matched the renderer build `2610141041` and middleware build
`2611250617` pinned above. Both original webpack runtimes resolved and
loaded macro editor chunk 8997 in isolated Chromium. REA 6.7.0 recorded the
author and writer projections for product 182 in
`ev_b03b61174476016f23c2886db6227e472345d7ecb37e9bc0cfbcc00477072909`
and product 194 in
`ev_0f7f6228f45ce3accab96da02b1395e370f48ee7f0bb822f6528c6ccb7d413e9`.

| Product | Macro editor artifact and SHA-256 | Function and UTF-16 range |
| --- | --- | --- |
| 182 | `MapMacro.048c7869.chunk.js` · `7d9c8754177920287abbc621e99f305e10fd9b9e3eb93d25da176d99a0653610` | `getPlayBackSet` [1544,2435), `changeTimes` [3955,4269), `saveMapping` [4519,4725) |
| 194 | `MapMacro.2f6fc6e2.chunk.js` · `e3e7ab6530a1e3933cb11bc839db214f7dde9a51cae608992115fc12c177b072` | `getPlayBackSet` [1592,2483), `changeTimes` [4003,4317), `saveMapping` [4567,4773) |

The product 182 middleware `6259.ec5b9efcd6f165af8d73.js`
(`f302e48d2bdcac2ee12b95f799992da231c19b8192bef86c84a80c9cc9dec0a6`)
used its assignment save `xt` [594924,599255) and profile writer `nn`
[622373,624045). Product 194 used the `Ht` and `nn` ranges of the pinned
`6120.c0a0640966519641706e.js` above.

Both renderers offered Once, Repeat and Queue for Wheel up and Wheel down.
Click and side buttons also offered While held and Toggle. The sensitivity
button on product 182 offered Toggle alongside Once, Repeat and Queue.
Product 194 also offered While held on that button. The renderer replays
wrote the corresponding sensitivity assignment and a repeat count stored
as the string `"4"`. The repeat control specifies 1–99.

With parent storage and save-dialog stubs, the original middleware writer
and Profiles reader preserved five authored links and both rows of the
Side front hold. Excluding the macro kept all seven explicit assignment
rows and omitted the macro record. Both trials repeated byte for byte
for each edition. The four reference exports are kept in the CLI test
fixtures.

| Product | Export with macro SHA-256 | Export with macro omitted SHA-256 |
| --- | --- | --- |
| 182 | `524f62bb17cdc8327c2a59a48067d9f94d7789ee265f662a37600806e2aafa5f` | `1e15fd4cc614790ca0ee1c4cf15df0715e2aba83de52475364a84fdfa5abb816` |
| 194 | `0757e9730ca58740213e000184cf9447bfb2fff59fd9010619b98aee5037eb81` | `cd1d51802ee5435e3b9ea1c676ddf97eef18d0dc629fefe6559feaf5845715c9` |

The isolated Linux desktop kept the hold on both layers, displayed the
imported repeat and queue modes, and saved an existing macro on Wheel up.
Both editions preserved the edit after a resident restart. The excluded
profiles displayed five skipped assignments and preserved the hold.
Desktop receipt SHA-256 values for linked and excluded exports are
`e4598485670fdf1e4544b24630ed227d362fbe60d829b5c24d24281c803b5a26` and
`c8c56f02cc74b7dac4d236a0af9e8fcca2a8470a3bf12055a7c7e66ab57bc846` for product 182, and
`e0e49a428be293ce8fd9b11aad73e0417bb69ff44e706fe80d9b851462de704d` and
`836996fae469697bbb3b8bf6dcfe4d4c42e677e48f787cae55d99efb3318d917` for product 194.

Installed Synapse playback, physical assignment writes and emitted input
remain open.
