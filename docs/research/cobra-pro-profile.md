# Cobra Pro saved profiles

**Profiles → Import** reads a Cobra Pro Synapse 4 export and previews the
selected sensitivity, wired and wireless polling rates, brightness and
dimming level. The saved profile retains the complete stage bank, including
hidden stages and the disabled state. It remains unassigned. The CLI
`razinux prepare-synapse4-cobra-pro SOURCE PROFILE_NUMBER` emits the same draft
using a one-based record number.

## Pinned reference

The middleware is product 175, category `MOUSE`, version 1.0.0 build
2611250617. The manifest SHA-256 is
`44a221dd5fc468b72a2dbbadf36889b113a24f556ccc2bcc3e4e30b2bd623119`.
The renderer is version 1.0.0 build 2611040953, commit
`7beee783610bdb2d0c43c3c216707ab676288563`. Its manifest SHA-256 is
`6e9541508ade4132dc72d16f1d9b3dbb384d2cfb96b2f8bbacafe2e78b476a3a`.

| Artifact | SHA-256 | Recovered location, UTF-16 offsets with exclusive end |
| --- | --- | --- |
| Middleware `main.003971601ae543fabe32.js` | `d16cac2b2a6f293224c4e00c1357c1248e61718901745efac18c47ac57701ba4` | Product factory 3298 [144560, 155317) |
| Middleware `6259.186f1added26d01c782a.js` | `f252d0224b8c94ae96631739dc378a401a496423b0e690a7a1af24a2bd9874c3` | Stage save `mt` [1531620, 1533528), polling save `bt` [1544439, 1546514), brightness save `at` [1516384, 1519184), brightness toggle `lt` [1520094, 1523065), dimming save `Oo` [1656035, 1656792), export `nn` [1581369, 1583041) |
| Renderer `main.e30be3b2.js` | `b8982f6e6ba4f55ec10ab6b46c7239f2ffe685562a9792fc8f2fa35dfc4eeec2` | Product factory 1057 [101109, 111661), shared limit [5254847, 5255020), rate list [5256910, 5257889), 8 kHz check [5257890, 5258238), click dispatch [5258239, 5258531) |
| Profiles `6360.49064bb7.chunk.js` | `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Reader [180785, 181823) |

REA 6.7.0 audited and analysed bounded JavaScript projections of the exact
sources. The stored analysis is
`ev_7d781114368140cbcbb6d370c7632ee5e5866a06ca1aca6db229acc343d96904`
and its projected view is
`ev_43766506d25096a3a4dcdb0063d1f5ddaced94fe42a6691eeb42a3780df41e84`.
Both files parsed. The view records unresolved semantic edges. Browser
replay used the original pinned webpack factories and functions along the
tested save and read paths. The original renderer's packaging and installed
Windows application were outside this test.

## Measured software behaviour

An offline Chromium replay of the renderer produced the following choices
using fixture connection and firmware state. The original click handler
returned the selected value and the wired or wireless save route.

| Fixture connection | Choices in Hz |
| --- | --- |
| Wired, or ordinary USB receiver | 125, 500, 1000 |
| Single compatible dock at 2.0.1.9 | 125, 500, 1000, 2000, 4000 |
| Single compatible dock at 2.0.2.0 | 125, 500, 1000, 2000, 4000, 8000 |
| Shared compatible dock with paired keyboard at 3.0.1 | 125, 500, 1000 |
| Same shared-dock fixture at 3.0.2 | 125, 500, 1000, 2000 |

The original middleware saved both rates independently and exported the
profile. The original Profiles reader accepted the resulting records.
The writer produced five profiles spanning stock settings, independent axes,
hidden and disabled stages, wired 500 Hz, wireless 125, 4000 and 8000 Hz,
brightness saved at 61 percent even when switched off, and dimming saved at
0, 25 and 50 percent with its own enable flag. The saved top-level DPI stayed
at 800 × 800 when the enabled stage changed to 30,000 × 29,950. Two runs
produced byte-identical receipts and fixture files. The retained writer
fixture is [cobra-pro.synapse4](../../crates/razinux/tests/fixtures/cobra-pro.synapse4),
SHA-256 `e7e5907f95b22108e9acbe9d7320490b4a4f479c99465ffdf2b39a6789a00219`.

## Start from Cobra Pro defaults

In **Profiles → New profile**, choose **Cobra Pro defaults** under **Start from**.
The saved Buttons page opens with ten stock assignments on each layer. The
unassigned preset preserves both 1,000 Hz polling fields, the saved DPI bank
and separate DPI value, 33% enabled brightness and 25% enabled dimming.
The Rust regression compares the preset to the first export from the pinned
factory and writer above. Physical settings and dock behaviour still require
device verification.

The isolated Linux desktop created the preset at 1280 × 800 and reopened
its saved settings after a resident restart with devices disabled. Desktop receipt SHA-256
`e471bfb7d2f41a86ca773f890138b5518a6f023e09e54d5b7de80860daaacb66`.

## Editing saved Cobra Pro performance

**Edit saved settings → Performance** edits the wired and wireless polling
rates independently. When stages are enabled, the editor shows the visible
stages and keeps the hidden slots in the saved bank. A disabled bank shows
its standalone DPI. Saving preserves stage visibility, the enable flag and
standalone DPI alongside the separate settings for brightness and dimming.
The saved wireless choices match the exported profile range. Physical rates
still depend on the receiver, dock and firmware.

The isolated Linux desktop selected 500 Hz wired and 4,000 Hz wireless on the
exported hidden-stage profile, saved it and reopened it after restarting the
resident with devices disabled. The hidden stage and standalone DPI matched
the imported record. Desktop receipt SHA-256
`40eb924b3f4c6c84729728f6de9b0de00f3b171f57b3afd6ddade70a4bc1ab70`.

## Razinux validation and scope

The importer checks the product and category, the recovered 100–30,000 DPI
range in increments of 50, up to five stages, and consistency of the active
stage and visibility flags. It accepts the observed wider wireless rate set
in a saved profile and constrains dimming to the recovered 0, 25 and 50
percent choices. These are file validation rules. Supported physical
configurations and measured polling cadence remain open.

Rust tests check the original exporter fixture, validation of unsupported
inputs, and serialisation of the resulting workspace. An isolated 1280 × 800 Linux
desktop test loaded both the 8 kHz dock export and the export with both light
levels off. The preview showed the values, and the saved workspace agreed
after restarting the resident. No hardware was accessible in that test.

Cobra Pro application
to hardware, onboard settings, wireless pairing and effects remain open.

## Saved button assignments

After import, open **Profiles → ⋯ → Edit saved settings → Buttons**. The
editor shows both layers for ten controls, including front and back side
buttons, separate sensitivity buttons, and the profile button. Saving
persists the selected assignments in the local profile.

The same pinned renderer's module 1368 [122867, 127254) supplies the button
layout and initial labels. Product module 1057 supplies the stock action
definitions, including the 800 DPI records for sensitivity up and down and
the default forward profile cycle. The stock software export starts with
an empty assignment list, so the importer fills controls from the recovered
defaults wherever the saved file supplies no assignment for that input
and layer.

| Lazy component | SHA-256 | Executed functions, UTF-16 offsets with exclusive end |
| --- | --- | --- |
| `MapMouse.b5a0d807.chunk.js` | `3f8f7ed2ee1fe8f413054f05b1af8fb74ab3966e3b8219c8f0e07c77689b8b4d` | Mouse action [4594, 5167) |
| `MapHyper.39ac775e.chunk.js` | `96b4eb2f677ee2c27dbeb4ea380d1698f339b08c27e57c875623f3ce6faee7e9` | Layer hold [660, 924) |
| `MapSwitchProfile.857f82f3.chunk.js` | `a8412a06f78e3b4d17ca53b70b4d71bb7697da2dcd168545e11349f5bc6c53a5` | Profile navigation [3343, 3912) |

The offline browser verified each chunk name through the pinned webpack
loader, registered the original chunk and executed its original handler.
The Side front hold produced paired records, one per layer. Separate
replays produced the same format for both sensitivity buttons and the
profile button. The renderer's main bundle removed the hold records with
`getMappingIndex` [5359983, 5360140) and `assignDefaultMapping`
[5365508, 5365661). The middleware in the table above saved the result
using `xt` [1553920, 1558251) and exported it using `nn`. The original
Profiles reader loaded all four records. The repeated byte-identical
[writer fixture](../../crates/razinux/tests/fixtures/cobra-pro-buttons.synapse4)
has SHA-256 `e2f8ea7295668568eb19aa82128a75797003f0c00c91acbba9992f01ff6339a3`.

REA 6.7.0 analysed the two bounded projections. Evidence
`ev_0837c44b3c6831325289e52467379b3cf40666fdcd4e0c1c6ccb4426fb91b5a7`
and view
`ev_16670543ff57aad53566606596acd4ac4785af24ec2adcb6e5fd9c025eecae6a`
record the matched source and unresolved semantic edges. Browser replay used
fixture state, with scheduling of device writes disabled.

The Rust test verifies both layers, the side-button edit, forward and
backward profile cycling, and hold restoration for the three model-specific
buttons. An isolated 1280 × 800 Linux desktop run imported the original
hold record, restored the profile button from the Buttons screen and saved
the result. Both layers regained their stock forward profile cycle after
the resident restarted. The other fourteen assignments and remaining two
holds were preserved. Applying assignments to a Cobra Pro, the emitted
input and firmware behaviour remain open.

## Editing saved lighting

Open **Profiles → ⋯ → Edit saved settings → Lighting** to change the saved
brightness and smart dimming independently. The dimming level offers 0%,
25% and 50%. Both controls retain their percentage when switched off. The
editor shows whichever light fields are present in the profile and uses
**Save to profile** to commit the changes. Physical lighting and effects
remain open.

The pinned brightness saver, switch and dimming saver in the artifact table
above supply the record fields. The original exporter in the Chromium
replay kept 61% brightness and 50% dimming when both settings were off.
Rust tests compare those values to the original export and check that saving
leaves the remaining profile intact. The GUI test opens the saved Lighting
page and confirms that edits stay in the draft until Save.

The 1280 × 800 Linux desktop test changed brightness to 61% and dimming to
50%, switched both off, and saved. The values and the rest of the profile
matched after restarting the resident with devices disabled. Desktop receipt
SHA-256 `a369974eadf1e1731aeedd072464a5436e5966b048ab0dd410bea8e617e2e49c`.

## Linked macros

**Profiles → Import** saves direct Cobra Pro button-to-macro assignments
when the selected export includes the referenced standard macros. In the
saved Buttons editor, you can retarget an assignment or assign an existing
macro to a button in either layer. Retargeting keeps the saved playback
option. A newly assigned macro defaults to one play. Use
`razinux prepare-synapse4-cobra-pro SOURCE PROFILE_NUMBER --with-macros` to
include the same links in a CLI draft.

The pinned renderer's webpack loader resolved chunk 8997 to
`MapMacro.a40ab4ac.chunk.js`, SHA-256
`29eeb39aa402363a450858fb4862827d3e9e8d881d6b12fa48420deb21f292fc`.
Module 2508 chose the playback options at UTF-16 offsets [1459, 2350),
constructed the macro group at [4185, 4433), and authored the assignment
at [4434, 4640). The offline browser ran those original functions using
the actual Cobra Pro layout and the previously captured
[standard keyboard macro](../../crates/razinux/tests/fixtures/recorded-keys.synapse4),
SHA-256 `61407fa493e32e101309388a381fbae42d1704f024f082ebad13df33b3852e9e`.

| Input and layer | Saved playback |
| --- | --- |
| Wheel click, Base | Once |
| Side front, Second | Four repeats |
| Sensitivity up, Base | While held |
| Profile button, Second | Toggle |
| Side back, Base | Queue |

The original middleware applied the assignments to the fixture store with
`xt` [1553920, 1558251) and exported with `nn` [1581369, 1583041).
Selecting the shared macro for each of two profiles produced two
byte-identical macro records. Clearing the macro selection preserved
both profile records and omitted the macro payload. The original reader
accepted the export with both identical records. REA 6.7.0 captured
evidence
`ev_b0c1c0b91274c7827a9a234bd928512c73e191cc98341cb5303d5f0a6ed5925f`
and view
`ev_7d35724ade43ebae1770652f7fd6acebdb6b3ffbad4804418003db18864c3f1f`.
Two offline runs produced matching renderer and writer receipts.

Razinux coalesces identical copies by source GUID and reports missing or
conflicting payloads. If a link cannot be imported, the desktop offers
the remaining settings and shows **Macro assignments · Skipped** before
confirmation. The explicit CLI macro import returns an error. The Rust
tests use the original
[linked export](../../crates/razinux/tests/fixtures/cobra-pro-linked-macros.synapse4)
and [excluded-macro export](../../crates/razinux/tests/fixtures/cobra-pro-excluded-macro.synapse4),
with SHA-256
`09072f79a1e4db29155047df5f31ceafe63efb487d7851fe15643c9b63b9f82d`
and `24a0c213c3007ef36359b25359c0d27653d440a5855114d0b52a7f369c51f922`
respectively. Separate 1280 × 800 Linux desktop tests imported both
exports. With the macro included, the import and one new assignment
survived a resident restart. With the macro excluded, the remaining
settings survived restart with the missing links skipped. On-device
or triggered playback of these Cobra Pro assignments remains open.
