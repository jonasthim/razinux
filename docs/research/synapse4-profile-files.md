# Synapse 4 profile files

`razinux inspect-synapse4 PATH` reads a `.synapse4` file and prints its product,
category, profiles and macros as JSON. It reports the checksum result per
record and retains duplicate macro records. The command leaves the workspace
and devices untouched.

## Inspect Huntsman V3 Pro actuation

Run `razinux inspect-synapse4 PATH --huntsman-actuation` to get an actuation
report from a Huntsman V3 Pro export for Synapse product 678. The report
keeps the original profile numbers and reports rejected profiles individually.
`profile_actuation` shows the saved profile-level pair.
`key_actuation` shows the raw thresholds from the primary mapping entry
for each analog key, with the key name, Normal or Hypershift layer, and
one-based mapping row. The profile-level values do not supply a unit for
the raw per-key values.

The report lists malformed analog rows by number. The plain inspector
shows the original decoded payload, including other mapping entries.
The command reads the file without applying device settings.
[Huntsman V3 Pro profile evidence](device-catalog.md#huntsman-v3-pro-actuation-in-exported-profiles)

## Import Huntsman V3 Pro actuation

Open a Huntsman V3 Pro `.synapse4` file in **Profiles → Import** and select
a profile. The preview shows the profile-level actuation and release values
and the number of keys with saved thresholds. The saved keyboard remains
unassigned. Export the Razinux profile to edit its `imported_keyboards`
JSON and re-import it. The command below can prepare the same file directly,
using the one-based profile number from `inspect-synapse4`.

```sh
razinux prepare-synapse4-huntsman-v3-pro SOURCE PROFILE_NUMBER > profile.json
```

The two saved profile values remain separate JSON numbers.
The per-key values are raw unsigned 16-bit words. The import preserves the
key ID, layer and mapping entry order. An entry without a threshold pair
keeps its position as JSON `null`. The workspace rejects malformed threshold
pairs and duplicate key/layer identities. It bounds stored rows and entries
as a Razinux document-validation rule. Physical assignment, on-device
actuation editing and application remain open.

### Import saved Rapid Trigger

Product 678 imports the profile's Continuous Rapid Trigger switch and the
per-key press and release sensitivity values on both layers. The preview
shows the switch and the number of affected keys. The saved profile keeps
each layer's mapping and the existing actuation thresholds. Its sensitivity
values use the original tenths-of-a-millimetre representation. The same
`prepare-synapse4-huntsman-v3-pro` command preserves the values in portable
JSON.

The current renderer and middleware manifests match the pinned builds
and digests below. The official HTML points to `main.3b17f2db.js`. An
offline Chromium replay loaded its webpack registry [524,5141307) and
read the product's 1.0 mm slider endpoint from module 9937. The UI step
converter [5891861,5891913) and `setValues` [5892861,5893850) produced
the per-key sensitivity data. The separate continuous switch handler
[5925435,5925641) passed its Boolean to the middleware.
[Renderer manifest](https://apps.razer.com/synapse/products/678/ui/manifest.json) · [Middleware manifest](https://apps.razer.com/synapse/products/678/mw/manifest.json)

REA 6.7.0 recorded the renderer, `QA` mapper, `Zd` continuous-setting
store [1765875,1766572), and `Tu` writer in
`ev_231e48b3f83cc4b643bcb8ab70a3a3b63d5a6dd077d4a0c798fdc43677266`.
The original middleware wrote Continuous Rapid Trigger on, recorded
split press/release sensitivity on A, and kept matching press and release
sensitivity on B. Disabling Rapid Trigger on C removed the override.
All four remaining rows stored Rapid Trigger in their first mapping entry.
The stock profile exported the switch off. The two replays produced
byte-identical data with the original profile checksums.

The edited export SHA-256 is
`8aac92535e85d6f5ce2773190cf367c4d7cb74fd2bb21dc902bfb3ee413017d7`.
The replay receipt SHA-256 is
`6f94e4d582fb8489dea7736fe429c1573320186ceb2d458d067191b217912f3e`.
Razinux validates the sensitivities against the measured slider range
and preserves any supplied per-key switch fields. The isolated Linux
desktop preview showed Continuous Rapid Trigger and two affected keys.
The four layer rows and eight threshold pairs survived a resident
restart. Desktop receipt SHA-256
`cb29572b927be40d301c3c1a748af1d5f7a7670814e7c0d767bf968af0487514`.

Device application, installed Synapse behaviour and physical key delivery
remain open.

### Edit saved Continuous Rapid Trigger

In **Profiles → Edit saved settings → Keys** for an imported Huntsman V3
Pro, **Continuous Rapid Trigger** changes the profile's switch. It takes
effect in the saved workspace after **Save to profile**. An import that
omits the switch shows the stock off setting. Flipping it on and then off
in the same draft preserves the omitted value.

REA 6.7.0 recorded the renderer handler and middleware writer for product
678 builds `2610220325` and `2610210956` in
`ev_918d0961a207d6c9c95faeb2dcdebbbb2ff78ed2cea3f444bc76ef31dca564b7`.
The renderer handler in `main.3b17f2db.js` at [5925435, 5925641) sends the
Boolean to `Zd` in `6737.f5d4ab06d453c701b8ee.js` at [1765875, 1766572).
The pinned artifact hashes appear below. Two offline Chromium replays ran the
handler, writer and exporter through on, off and on. They produced identical
receipts with SHA-256
`661e77a4c8530eb1ef27f4f03ff368ecf998fee46888eb87e048a84e17c27201`.
All three exports had valid vendor checksums. Every other field matched
across the exports, including the per-key sensitivity and mappings,
profile-level actuation points and Snap Tap setting.

Razinux saves the switch and any staged assignments in one workspace edit.
If the saved switch or a targeted key changes while the draft is open, the
save rejects the conflicting edit without writing part of the draft.
An isolated 1280 × 800 Linux desktop run verified Tab and Space, discard,
save, resident restart and restoration of the saved switch. All other
workspace fields matched before and after the edit. The desktop receipt
SHA-256 is `2f0f3fafe4f1bbb5b4c61b6e77d6840b267945fbf557e6300212fb5ecf7dcbb8`.
Keyboard firmware application and physical key delivery still require
separate validation.

### Edit saved Rapid Trigger for a key

Select a key in the saved Huntsman V3 Pro **Keys** editor and open its
**Rapid Trigger** panel. **Press sensitivity** and **Release sensitivity**
use 0.1 to 1.0 mm in 0.1 mm steps. Turning **Separate release** off copies
the press value to the release value. Select **Save to profile** to keep
these edits with the rest of the draft.

REA recorded the product 678 renderer build `2610220325` and middleware
build `2610210956` in
`ev_dad116312b0c4c073991be82e70210469302cfff5ad955876ce0091dd9b4511c`.
The renderer selection guard is at [5919252,5920344) and [736690,737345).
The switch and sensitivity callbacks are at [5892531,5892733) and
[5892861,5894420). The reducer uses the shared compiler at
[733752,736427) before middleware `QA` and `Tu` save and export the rows.
The artifact hashes appear in the pinned reference table below.

Two isolated Chromium replays produced identical receipts with SHA-256
`fcda163575d07305ac7b464b79330eb3cd58bcf9661ac3235a10c9ec8060d2bc`.
Editing a key with existing mappings updated those rows only. Enabling a
stock key created a row in both layers, and disabling it removed the two
stock overrides. The first stored row determines selection eligibility.
A disabled primary or a mapped deeper key or macro blocked selection in
the tested cases. The loaded hardware configuration excludes preset keys
such as Insert and Page Up. Razinux also limits editing to rows with the
two threshold positions it can preserve.

The reference could remove an unrelated Fn-layer deeper assignment during
an edit. Razinux preserves unrelated rows and retains any stored assignment
when removing a key's Rapid Trigger override. The editor also shows an
existing Fn-only override when there is no Base value. Synapse displayed it
as off when reopening the editor in the replay recorded by
`ev_e6b84ba2de6109a0ea2391e49de5c6f344d3082d92bfc19958794ecdc6b1de47`.

The reference's **Sync selected** wrote Base overrides and **Sync all**
updated eligible existing rows or created both layers. The sampled sync
replay is recorded by
`ev_5139134a8eca13ef2ef2d8a9666751b143abf55832c58096edecdd6ccf5d32cf`.
An isolated 1280 × 800 Linux desktop run discarded a stock-key edit, saved
0.4 mm press and 0.2 mm release for a paired key, checked a blocked selection,
and reopened the same values after a resident restart. The unrelated deeper
assignment survived. The desktop receipt SHA-256 is
`0942130f9cbebc2f0cf0dddebc5a291ea941a82a3db958c309597a7ec601547b`.
See [saved Rapid Trigger sync](#sync-saved-rapid-trigger) for copying these settings.

### Sync saved Rapid Trigger

Open **Rapid Trigger** for a key with saved sensitivity settings. Ctrl+click
other keys to add or remove targets. **Sync selected** copies to the selected
keys' Base layer, creating a Base row if needed. **Sync all** copies to eligible
keys in the saved US layout. It updates existing layers and creates both
layers for a stock key. Use **Save to profile** to keep the draft.

The product 678 renderer build `2610220325` loads the US group list at
[604301,674683) through the layout selector at [491828,492230). Its sync
control [5894421,5895351) reaches different paths for selected keys and all
keys at [5235801,5237433). REA 6.7.0 recorded the renderer, product layout
and middleware `2610210956` in
`ev_3292245ef1bf1bf1dcb6d75a512dd50cc2e0e8258e3d2a1551b73c2a7a70cb11`.
The pinned artifact hashes appear in the reference table below.

Two isolated Chromium runs loaded all 114 controls from US edition 1.
The original sync filter admitted 96 stock keys and 88 keys in the edited
profile. **Sync selected** wrote Base overrides, including for a stock key.
**Sync all** updated an existing Fn-only row and both existing rows of a
paired key, and created both rows for a stock key. Both exports and their
linked macro records passed the vendor checksum. The paired receipts have
SHA-256 `c182e906523f06504a1b1e461ec046822501c247c6804bef9ca0b37600ee905a`.

Razinux preserves the unrelated Fn-layer assignment dropped by the
reference's Sync all row filter. The sync is atomic if the source, a target,
or the eligible key set changes during the draft. The isolated Linux desktop
verified Ctrl+click selection, Save to profile, Discard and restart at
1280 × 800 and at the 1056 × 726 minimum window size. The desktop receipt
SHA-256 values are
`e3265bc27e8345314edfdad7040fc3e52893ddf95401439fe39bc52c1e08a443` and
`96793ff9c2c67683921cbd20b95d5be977eac299f6bbf6dc59de0055d860c7fe`.
Saved layouts other than the US layout, preset profile defaults and physical
application require separate validation.

### Import saved Snap Tap

The product 678 import preview shows Snap Tap and its two keys. Razinux
stores the switch, ordered key IDs, pair ID and explicit priority in the
unassigned keyboard profile. The stock record omits the priority, and
Razinux preserves that omission in portable exports. Files that omit the
entire setting also import through the usual actuation and Rapid Trigger
path. The same data is available through
`prepare-synapse4-huntsman-v3-pro`.

The current manifests match the pinned renderer build `2610220325` and
middleware build `2610210956` described below. REA 6.7.0 recorded the
reducer, pair capture handlers, middleware dispatch, save and writer in
`ev_fd9d761afb3f3cab77d86ff2dc2abf877adf4a662d95ba85d27d5ea2c9c10607`.
The static projection has unresolved dynamic calls and property targets.

| Pinned artifact | UTF-16 ranges, exclusive end |
| --- | --- |
| Renderer `main.3b17f2db.js` | [5238660,5238753) declares the UI default, [5245266,5246990) dispatches the changes, and [5715625,5715697), [5718882,5719203), [5926951,5927238) handle capture and toggle. |
| Middleware `main.1dc89cb3c102102723c4.js` | [151219,151600) defines the stock profile with an ordered A/D pair and no explicit priority. |
| Middleware `6737.f5d4ab06d453c701b8ee.js` | [1132427,1132663) selects the saved fields, [1587200,1587763) stores them, and [1654810,1656414) writes the export. |

Two identical isolated Chromium runs loaded the pinned module registry,
exercised the original action creators, reducer and handlers, and ran the
middleware store and writer against fixture storage. The UI rejected a
repeated key and left GUI key during capture. Enabling the feature and
replacing the pair with C/B retained `LAST_INPUT`. Turning the edited
setting off kept the pair. The stock export retained disabled A/D with no
priority field. The exports passed the pinned checksum function. The
export SHA-256 is `bf599945196763c8cb2d0efc8c87669fb57cae3945579cfd87d7ae673a7a9850`.
The replay receipt SHA-256 is
`3b684fc8c1e1747969975e964e215f78958af93464c71ef1b7f8815cf1779ad7`.

The supported saved record contains one distinct pair with a positive ID
and either the observed `LAST_INPUT` priority or no priority field. These
checks scope the Razinux importer to the observed product configuration.
Separate physical checks are needed for simultaneous key behaviour,
application and on-device persistence.
[Physical and lab coverage](device-catalog.md#huntsman-v3-pro-single-pair-snap-tap-in-the-rust-lab)

### Edit a saved Snap Tap pair

Open **Edit saved settings → Keys → Key priority** on an imported Huntsman V3
Pro profile. Enable key priority to choose the first and second keys, then use
**Save to profile**. Disabling Snap Tap preserves the pair. Razinux uses
key pickers for the saved US layout. The reference captures two key presses.
The editor preserves the pair ID and explicit priority, including an omitted
priority. A profile that omits Snap Tap starts with the reference renderer's
disabled A/D pair. Enabling it saves the explicit Last input wins priority.

REA 6.7.0 recorded the same pinned renderer and middleware listed above
under `ev_4c694915ca648260c9eb20c690e167eadcd7ac0a41409e17bcc1a0b7db740bfb`.
Renderer `main.3b17f2db.js` SHA-256
`67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0`
uses [5719373,5719542) to start capture only when enabled. The reserved
key set at [5715471,5715508) and predicate at [5715625,5715697)
exclude Left Windows, Application and a duplicate member. Middleware
`6737.f5d4ab06d453c701b8ee.js` SHA-256
`7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451`
stores the setting at [1587200,1587763).

Two identical isolated Chromium runs exercised those reducers, capture
handlers and the original export writer. Starting with a saved disabled
A/D pair and an omitted priority, enabling and editing to C/B kept the
priority omitted. Disabling, reopening and re-enabling kept C/B.
Starting with no Snap Tap setting produced A/D with explicit
`LAST_INPUT`. Both variants preserved the other profile fields and
two linked macro records. All exports passed the pinned checksums.
Replay receipt SHA-256
`a7d037ded5265a9b51221d5ea6cadf7514733eab9618b1705a5d558e47c4e8ed`.
Saving to the workspace has separate Rust coverage. Physical key delivery,
device application and additional saved layouts remain open.

### Start from Huntsman V3 Pro defaults

In **Profiles → New profile**, choose **Huntsman V3 Pro defaults** under
**Start from** and provide a profile name. The saved Keys page opens once
the profile is committed. The US-layout preset starts with profile actuation
and release at 1.2 mm, Continuous Rapid Trigger off and the disabled A/D
key pair with no explicit priority. The reference profile has an empty
mapping list. Razinux creates a separate, unassigned workspace entry for
each preset. An existing active profile stays selected.

REA 6.7.0 recorded the original product 678 initial-cache function and
stock constructor in `ev_eefcabd269b785e2a6593db544409a4c4258e2040b4eaae334f1fcb47bdbc293`.
The pinned middleware is build `2610210956`. In
`main.1dc89cb3c102102723c4.js`, SHA-256
`894ffd603f853376ca37adfed67f996684990fe5135002a6d84de3d7a213b26f`,
[144524,144596) creates the initial cache, [151219,151600) defines the
stock fields and [151601,152083) selects and copies the edition template
before giving it a name and a GUID. The [profile writer](#import-saved-snap-tap)
at [1654810,1656414) in chunk `6737.f5d4ab06d453c701b8ee.js` exported
both records.

Two identical isolated Chromium runs supplied edition 0, the product name,
distinct GUIDs and fixture storage to the pinned functions. Both stock records
had identical settings and independent GUIDs. Editing a third profile's
threshold and pair left a newly created fourth profile at the defaults.
Both exported records passed the vendor checksum function. The replay receipt
SHA-256 is `fd12142a11226a7ccb34909c1321c7c0d651bec9e8e449e7414fdc4b74aedc43`.
The Rust preset matches the supported fields of both vendor records. Lighting,
Game mode, other layout editions and application to a keyboard require
separate coverage.

### Import saved Huntsman V3 Pro Game mode

The import preview shows **Game mode** and the saved shortcuts it disables
while active. Razinux keeps Off, On and Only in games, the game-focus
preference, and the Super, Alt+Tab and Alt+F4 choices in the unassigned
workspace profile. Turning the reference feature off keeps the Alt+Tab
and Alt+F4 choices for later. The stock record omits the game-focus
preference. Razinux retains that absence. Other Game mode fields,
game detection and enforcement on Linux require separate validation.

REA 6.7.0 recorded the product 678 controller, reducer, middleware task
and profile writer in
`ev_d5a8783ac993ce0a760f99d0d4e0f5d36920fb4def8c6124c5933910fc21d042`.
Renderer build `2610220325`, SHA-256
`67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0`,
handles the toggle and shortcut controls at [5728287,5733076) and
the state transitions at [5242435,5244341). Middleware build
`2610210956` chunk `6737.f5d4ab06d453c701b8ee.js`, SHA-256
`7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451`,
persists settings in `Xu` at [1701880,1705705) and exports them in
`Tu` at [1654810,1656414). The product enumeration in middleware
`main.1dc89cb3c102102723c4.js`, SHA-256
`894ffd603f853376ca37adfed67f996684990fe5135002a6d84de3d7a213b26f`,
uses [59241,59278) for the three saved states.

Two identical isolated Chromium runs used the pinned control callbacks,
reducer, persistence task and writer. The harness supplied the device
context, scheduled work, storage and report sink. It produced checksummed
exports for stock Off, On with both shortcut options enabled, Only in games
with those options, and Off after switching from Only in games. The original
profile thresholds and key pair were retained. No keyboard or operating
system shortcut suppression was observed. Replay receipt SHA-256
`4fffef04f5fecc5e1cfc190a025ae7933dc286d45fe786bdee3db0225d41f96b`.

### Edit saved Huntsman V3 Pro Game mode

Open **Edit saved settings** for a Huntsman V3 Pro profile with mapped
Game mode settings, then choose **Overview**. The **Game mode** switch
controls the saved mode. While enabled, **Only in games**, **Disable Alt+Tab**
and **Disable Alt+F4** adjust the saved choices. The existing dock saves
or discards these edits from either Overview or Keys. Re-enabling Game mode
restores the saved game-focus and shortcut choices. The Super key preference
follows the mode switch.

REA 6.7.0 recorded the same pinned product 678 controller, reducer,
middleware task and writer under
`ev_fec7a815c9b98914b3d08152ca87f0cf90f5264d97040041eb86dbf9b29c9f95`.
Two identical Chromium runs extended the earlier isolated
[import replay](#import-saved-huntsman-v3-pro-game-mode) through
disable, re-enable and return to always on. Re-enabling a disabled profile
with the game-focus preference kept state 2, restored Super key suppression
and retained both shortcut flags. Clearing **Only in games** then switched
to state 1 with the same shortcut flags. The six records passed the vendor
checksum function. Replay receipt SHA-256 `01f02a583d843ade73402f6b1cc92c31a3b2bbf816245831fe55fd57c2115e7b`.

The Rust transaction checks the original saved setting and replays the
draft changes in order before committing. Separate checks cover shortcut
choices while the draft is off, stale saves, discard, and persistence across
a resident restart. Applying these settings to a connected keyboard and
Linux game detection remain unverified.

### Import saved key assignments by actuation stage

The Huntsman V3 Pro import preview counts saved keyboard and Disabled
outputs across both layers. An analog key can carry a primary action and
an action at a deeper actuation stage on the same layer. Razinux keeps
these positions alongside the raw threshold pairs and any stored Rapid
Trigger settings. Each output preserves its keyboard usage, the order
and side of modifiers, and the saved repeat rate. The same fields are
available in portable exports and through
`prepare-synapse4-huntsman-v3-pro`.

The pinned product 678 renderer build `2610220325` loads the two-stage
editor for an analog input. REA 6.7.0 recorded the renderer, loader,
assignment editors and middleware store/writer projection in
`ev_17948caea263ab8bb8444beed93bcc0b269b0f8a331c2846d4b4b254c3f80b19`.
The static projection has unresolved dynamic calls and property targets.

| Pinned artifact and SHA-256 | UTF-16 ranges, exclusive end |
| --- | --- |
| Renderer `main.3b17f2db.js`, hash in the table below | [5863966,5864210) selects the analog editor and its lazy chunks. |
| `2383.e5d68266.chunk.js` · `45c71a71ed83e62394a82a35c7120c4fcd20620d400d5266d04e5b64f4b75d45` | [20926,21847) loads the selected actions. [44834,48708) merges the stage rows and propagates the shared first threshold across layers. |
| `TwoTapKeyMapping.1c10a90b.chunk.js` · `2151597f15674c589e9a169dae2f877c364b5a1fe1f27349b4a7f1be1d4f39e1` | [3653,5064) assembles the ordered stage entries. [5196,6757) changes their actuation thresholds. |
| `MapKeyboard.28b4105b.chunk.js` · `bb9caa2be6842d0811b40a049085c35332e5322876e0aa9815df9844e9533c18` | [14480,15380) selects the output key, ordered modifiers and optional repeat. [15564,16257) builds the assignment and [24919,25140) specifies 1–20 presses per second. |
| `MapDisable.edc29ea4.chunk.js` · `859d5a69170fe64a5a018ca85f6573a725803c26535eba2582a1d1b66d1c7ee2` | [732,905) creates the Disabled assignment. |
| Shared middleware `6737.f5d4ab06d453c701b8ee.js`, hash below | `QA` [1589409,1599922) stores the layer-specific mapping and `Tu` [1654810,1656414) exports it. |

Two isolated Chromium runs resolved the chunks through the pinned webpack
registry and executed the original save handlers against fixture storage.
On Base, A exported Right Control + Left Shift + B with repeat at 13 per
second. On Second, A exported Disabled. Base B exported Home followed by
Right Alt + F1 at a deeper threshold. The middleware kept the distinct
threshold pairs and stored Rapid Trigger where the reference retained it.
The empty keyboard group on Second B carried threshold and Rapid Trigger
metadata. It contributed no explicit assignment. The product 678 renderer
agreed with all 109 named page 7 usages used by the shared output decoder.
The original checksum function verified the exported records. The export
SHA-256 is `e3975800ab10d21b12dadeda259cf5fb80e01e9be65d0831862e6782c74e65ec`.
The replay receipt SHA-256 is
`76a31be6b77955c79c589ef6fc3862bc948d53096de5e24d3e182f4d62be4ac9`.

The importer supports standard keyboard outputs and Disabled. The profile
remains unassigned. Combined keyboard and mouse actions and physical
delivery still need separate coverage.

### Import saved macros by actuation stage

The Huntsman V3 Pro import preview counts included and missing macro
assignments. Each link keeps its input, layer, actuation stage and playback
mode. The saved macros panel lists the input, layer and stage under
**Assigned to**. Profiles retain the other actions and thresholds when a
linked macro is missing. The same import is available through
`prepare-synapse4-huntsman-v3-pro`.

Product 678 renderer build `2610220325` resolves macro chunk 8997 to
`MapMacro.eee1c9e3.chunk.js`, SHA-256
`fcbfcdafd89324d2570e465765ba50ef0a8d6f9f3aa136e84348519f1651d3b4`.
The pinned panel chunk `2383.e5d68266.chunk.js` selects module 2508 for
that action. REA 6.7.0 recorded the renderer and middleware projections
under `ev_860d33fcfd094b1030dfe81465cb9662ded44c9b2dad1909e17fe8a5ec8ef096`.
The projection leaves dynamic property and call targets unresolved.

| Pinned artifact | UTF-16 ranges, exclusive end |
| --- | --- |
| Macro editor `MapMacro.eee1c9e3.chunk.js` | [1550,2441) contains the playback selection, [3961,4275) records the repeat count, [4276,4731) builds the macro output and [10600,10796) contains the repeat control. |
| `2383.e5d68266.chunk.js` and `TwoTapKeyMapping.1c10a90b.chunk.js`, pinned above | [21322,21363) selects the editor. [44834,48708) merges the stage rows. [3653,5064) in the two-stage editor assembles the mapping. |
| Middleware `6737.f5d4ab06d453c701b8ee.js`, pinned below | `QA` [1589409,1599922) stores the mapping and `Tu` [1654810,1656414) exports the selected macro records independently of the profile. |

Two identical isolated Chromium runs resolved the macro editor through the
pinned registry and ran the original save functions with fixture storage.
They saved two separate macro outputs on Base A, Queue on Second A,
While held on Second B and Toggle on Base C. The deeper Base A action kept
Repeat 4. Base B retained both keyboard actions and their thresholds.
The original writer produced the same profile with two, one or zero
included macro records. Each record passed the pinned checksum function.
The private replay SHA-256 is
`d93a17ffcf2dbeb4f236ddc4073070faf87656cc7c98366b1d731c1c96d1767f`.
The linked export SHA-256 is
`33bd146a1eaaa6f2a7f20d7a6c0066bafc4c2f2ffc8c99b9afc0c1f9e8aeca65`.

Razinux supports the five measured standard modes in saved profiles.
Workspace import remaps conflicting macro IDs, and deleting a used macro
requires unassigning its links. Phased macros, sequences and physical
playback from this keyboard require separate coverage.

### Edit saved assignments by actuation stage

Open **Profiles → Edit saved settings → Keys**, choose a layer and select a
key with a saved assignment. **Stage 1** and **Stage 2** control the outputs
at the first and deeper actuation points. The editor can replace an existing
key or macro output with a named keyboard key or disable that stage.
**Save to profile** keeps the thresholds and other assignments. Razinux
keeps the modifier order and repeat rate when changing a saved keyboard
output. Applying edits to the keyboard requires separate validation.

REA 6.7.0 recorded the relevant ranges in renderer build `2610220325`
and middleware build `2610210956` under
`ev_0434ac7f1bd6a64795c2c6c075c369b6455252a0e2da1b6d79332343df7cacb1`.
The pinned panel chunk `2383.e5d68266.chunk.js` uses [20926,21847) to
read the existing actions and [44834,48708) to merge the edited stages.
`TwoTapKeyMapping.1c10a90b.chunk.js` [3653,5064) assembles the mapping.
`MapKeyboard.28b4105b.chunk.js` [15564,16257) builds the key action,
and `MapDisable.edc29ea4.chunk.js` [732,905) builds Disabled. The artifact
hashes appear in the stage assignment table above and the reference table
below.

Two identical isolated Chromium runs resolved those chunks and ran the
original save and export paths against fixture storage. The replay changed
Base A's first stage from a Once macro to C while its deeper stage kept
its Repeat 4 macro. It then changed the deeper output to D and disabled
Second A's first stage. Both Base thresholds, the other keys, Continuous
Rapid Trigger and Snap Tap matched the starting profile. The replay receipt
SHA-256 is `4622edf489c8d9c2ce5690d7f027acc7973a10074d46d65e580a1050497634f5`.
The linked export SHA-256 is
`b94c7b9132214af3762691c82cd3c22d8eac5d8756b272970f9f96f517b44470`.
The Rust regression test compares edited workspace settings against that
export. The Chromium replay and Rust comparison both use saved files.

### Remove a saved deeper assignment

The trash button in **Remapped keys** removes Stage 2 from a supported
saved row. When Stage 1 has an explicit output, the editor keeps that
action and threshold and restores the default deeper slot. An implicit
first stage with a custom actuation threshold keeps a threshold-only row.
With stock actuation and no Rapid Trigger, the reset removes that row.
**Disabled** is still an explicit deeper assignment. **Discard** cancels
the draft and **Save to profile** stores it.

REA 6.7.0 recorded the renderer build `2610220325` and middleware
build `2610210956` projections under
`ev_eff4282376a8922ed0a5e9fdefe8ce30bfc76a297d2702f666770389a7cc7238`.
The pinned panel chunk `2383.e5d68266.chunk.js` [54711,55246) closes the
secondary editor and [49001,52117) saves through the two-stage compiler.
`TwoTapKeyMapping.1c10a90b.chunk.js` [3435,3518) closes the draft secondary
editor. Its ranges [3653,5064) and [5065,5195) emit a `defaultGroup` row
when the second stage is closed. Artifact hashes appear in the stage
assignment table above. The profile storage and writer pins appear below.

Two identical isolated Chromium runs removed a saved macro from Base A,
a keyboard action from Base B and a keyboard action from Second A. The
Second A starting fixture paired the existing first action with a deeper
output from the earlier renderer exercise and passed through the original
store and exporter. In all three rows pressing the remove control staged
the change. Saving retained the first action and first threshold and
restored the deeper raw pair `19656 / 18018`. Other assignments, Snap Tap
and Continuous Rapid Trigger survived the scenario. The replay receipt
SHA-256 is `4752531f9323c26a73b614229741f8c1e229b0a235713d9a176afa5387454674`.
The before and after exports have SHA-256
`7163ba0eee1619ef88cb7c1359844e045599d97cec3aa2bdde9be1eedeb5d5a7` and
`6f321df1a75141e9e76240a5100ca8becf2ab5b530a0a5747fc8b260074fcb09`.
The Rust workspace regression compares the edited profile against the
vendor export and checks that a stale deeper threshold cancels the batch.
The replay and the Rust comparison operate on saved files.

### Restore a saved key's standard action

Choose **Default** under **Type** to restore the stock output for a saved
Huntsman V3 Pro key. It clears the deeper action on the reset layer.
For a disabled Base key, **Default (both layers)** also restores the Fn
assignment. The draft stays editable until **Save to profile**.

REA 6.7.0 recorded the renderer build `2610220325` and middleware build
`2610210956` projections under
`ev_2b1b95af6d56e8b40d0208091900f55da0ff1ff1ec8558895aba38ae0a0fc6ac`.
Renderer `MapDefault.0c82c40b.chunk.js`, SHA-256
`034e6a2a0ab9d3a36c7937bf8b85d0bc862d4e50ca0a922e61bcc582f040c0e0`,
creates the default assignment in [5298,5732). The pinned panel
`2383.e5d68266.chunk.js` [57636,58844) changes type and closes the secondary
editor. Its ranges [44834,48708) and [49001,52117) select the layer rows,
share the first threshold and dispatch the save. The pinned TwoTap compiler
[3653,5195) keeps an empty keyboard output when custom first actuation or
Rapid Trigger still needs a row. Its stock deeper slot uses `19656 / 18018`.
The artifact hashes appear in the earlier stage table and below.

The original selection, save and export paths ran twice per scenario in
isolated Chromium and produced identical receipts. The first scenario reset
A on both layers, Fn B, and stock-threshold Base C. It retained the custom
first thresholds and saved Rapid Trigger, cleared deeper actions, and
removed the redundant stock C row. The second started with a disabled
Base B, a custom D with no Fn row, and an E pair with differing first
thresholds. Resetting Base B also reset Fn B and kept its Rapid Trigger.
Resetting D created the matching threshold-only Fn row. Resetting Base E
updated Fn E's shared first threshold and kept its previous output and
Rapid Trigger. The added D and E rows were fixture inputs to the original
store. The tests used saved files and exercised no device input.

The first and second receipts have SHA-256
`9ce9a28c2842a8504a71bcbb7d7f7eef0b58a7a178a49999cdf248d616a9ebbb` and
`b78530810f4973b27b8bb97c69831418dd40915e5817287ad27ae3173750c6cd`.
The corresponding final exports have SHA-256
`b540a9e8c687915c6b2be121c3c64761fdd9078349c642383b2a34bfb73cfe4f` and
`e04dd06ad3e4cfcd4097ee82181ee9fabe9c030391bbe651eac53b7dc8dc717a`.
Rust compares both results with the vendor exports and keeps a stale
reset from committing any part of its batch.

### Create a first saved assignment

Open **Edit saved settings → Keys** on an imported Huntsman V3 Pro profile.
Select an unassigned key on Base or Fn and choose a key or **Disabled** in
**Stage 1**. The editor uses the saved first threshold when one exists and
the stock pair otherwise. The first threshold is shared with the other
layer. **Save to profile** commits the draft. This also works for an
imported profile that only contains saved actuation settings.

REA 6.7.0 recorded the renderer build `2610220325` and middleware build
`2610210956` projections under
`ev_040107eafaa12330aea3c89f53af68a3f54cb8562bd3a9becf5615d73170849b`.
The pinned `TwoTapKeyMapping.1c10a90b.chunk.js` [818,1319) loads a layer's
own saved row or initialises an empty mapping. The compiler [3653,5195)
uses the stock pair when that layer has no saved first threshold.
`2383.e5d68266.chunk.js` [42781,43224) gates saving on explicit key
selection and [44834,48708) shares the first threshold with the other layer.
`MapKeyboard.28b4105b.chunk.js` [15564,16257) constructs the key output,
and `MapDisable.edc29ea4.chunk.js` [732,905) constructs Disabled. Their
hashes appear in the earlier assignment table.

Two identical isolated Chromium runs assigned stock Base H to J and
stock Fn F to G. They assigned threshold-only Base A to K and retained
its custom first pair. Assigning Fn D to X created its first row and
shared the stock first pair with Base D. Base D's existing actions and
deeper threshold survived that update. Fn E gained a Disabled output.
The fixture seeded Base D from an earlier vendor export and ran it
through the original store. Trying to save the key output before an
explicit selection left the stored mappings unchanged. The replay and
Rust comparison used saved files.

The replay receipt SHA-256 is
`435e3d6e0926f9ab1681e0b6544a4bc07d5f67d43a378920069ac9f72e5353a7`.
The before and after exports have SHA-256
`a76fe7df641051fa4864c938a69a31c61275d273c6261e9bcb294918d5608aeb` and
`5b9e318d2e6b114e4604c3ee7b8bcc54cf9615da1e5543be5ed69032b01c3f53`.
The Rust regression compares the created assignments and thresholds with
the export. It also checks that a changed paired row rejects the entire
save batch.

### Add a saved deeper assignment

Choose a key or **Disabled** in **Stage 2** to add a deeper output. This
uses the standard Huntsman V3 Pro actuation slider default and stores the
edit in the profile. The picker is available for a saved first assignment
or a saved first stage with custom actuation or Rapid Trigger. The standard
reference disables it when the first threshold is above 3.0 mm. Adding a
deeper assignment clears Rapid Trigger on that layer. With custom first
actuation and a missing other layer, it also creates the same Stage 2
assignment on the other layer.

REA 6.7.0 recorded the renderer build `2610220325` and middleware build
`2610210956` projections under
`ev_dabe4192bd48dfd588daf643b518553c0f1d7d72edcd1f9a19e8cf7977d9fed3`.
The pinned panel `2383.e5d68266.chunk.js` [12194,13270) initialises the
standard secondary slider, [54011,54186) checks whether it is available,
and [64775,65185) switches the secondary output. The pinned TwoTap chunk
[3228,3434) opens the editor and [3653,5064) assembles the mapping. The
panel [44834,48708) merges the stage rows and shares the first threshold.
The pinned middleware `6737.f5d4ab06d453c701b8ee.js` [1595304,1595503)
normalises the stored release to one step below the make point, bounded
by the minimum. Artifact hashes appear in the earlier assignment table.

Two identical isolated Chromium runs added deeper keyboard and Disabled
outputs over existing key, macro, Disabled and implicit first actions.
The first actuation stayed fixed in the default-add cases. The editor
sent the new deeper pair `58968 / 19656` and the exporter stored
`58968 / 57330`. A custom-threshold macro with a missing Fn row produced
an Fn row carrying the same deeper action and no explicit first action.
A stock first stage with Rapid Trigger also retained its displayed stock
output when its deeper action was added and Rapid Trigger cleared. A
3.1 mm first threshold disabled the secondary editor. The original save
path discarded a deeper-only edit on a stock, unassigned key.

Removal trials retained a custom threshold-only row, dropped a redundant
stock row, and kept the Base deeper output when removing its Fn copy.
The replay receipt SHA-256 is
`c814b0564167f6d7fc8ec3c4d97a9de4fd744e8181af08e1081588c7510213a2`.
The before, added, and removed exports have SHA-256
`482161ac39fd9d8d33fc3aef5dd1cb09d5ae41dd43d2585bc33b82deb812359a`,
`5650f738699fdbe5e66db5692c565b94d9ac8ae336f524214293bf1bff37b130`,
and `9a5cb7cebb08b50574d521441fac9baf57b587ce9f29715411dde1d48292660a`.
The Rust workspace regression compares both edit sequences with the
vendor exports and checks that stale paired rows cancel the batch.

A separate explicit-slider trial, receipt SHA-256
`3ec869c246d29127a7d4821d33de63c1d9980cf4ab22ec0325d937091a4e9d3a`,
changed the deeper make point to 2.4 mm and observed Synapse move the
first make point back to 1.4 mm before sharing it with the other layer.
The desktop editor creates Stage 2 at the default point. The saved
**Actuation** fields can then change its make point.

### Edit saved actuation points

The **Actuation** fields on the saved Huntsman V3 Pro Keys page set make
points in 0.1 mm steps. The first point spans 0.1 to 4.0 mm. The deeper
point spans 1.1 to 4.0 mm while an assigned second stage is available.
The picker identifies choices that clear an implicit Stage 2 assignment.
Edits stay in the draft until **Save to profile**.

REA 6.7.0 recorded the renderer build `2610220325` and middleware build
`2610210956` projections under
`ev_10febcf8530e337af71ecefc8eb0622ea3bebad38b51b7943824d390d64f695e`.
The pinned panel `2383.e5d68266.chunk.js` [12116,12193) clamps the minimum
secondary step. The make slider is at [14368,14735) and the release slider
is at [14736,15024).
`TwoTapKeyMapping.1c10a90b.chunk.js` [5196,6757) moves the sibling stage
when the gap is less than 1.0 mm. The panel [44834,48708) dispatches the
shared first stage and replaces a redundant default row. Middleware
`6737.f5d4ab06d453c701b8ee.js` [1595304,1595503) normalises the stored
release to one step below the make point, bounded by the device minimum.
The artifact hashes appear in the earlier assignment table.

Paired runtime trials used the original slider callbacks, mapping editor,
store and exporter. Moving a deeper point to 2.4 mm reduced the shared first
point to 1.4 mm. A request at the lower end clamped to 1.1 mm and moved the
first point to 0.1 mm. Moving the first point to 2.9 mm advanced an existing
second point to 3.9 mm. A later first edit at 3.8 mm capped that second point
at 4.0 mm. The renderer kept the other layer's existing deeper point.
The terminal files also preserve named keys, Disabled and linked macros
while changing their actuation points.

Follow-up runs created threshold-only rows on a stock key and measured the
implicit reset case. A first point that returns to the stock 1.2 mm without
an explicit first output or Rapid Trigger removes that layer's redundant
row, including its deeper output, and shares 1.2 mm with the other layer.
A first stage above 3.0 mm blocks editing its deeper threshold. The paired
receipt SHA-256 is `f8a960ed55923edd40a067673dbcc635f069f40dc5b94819c83be269df8771f1`.
The extended receipt SHA-256 is
`ad93b1659f080046c5306bf57dec33fbe140e6e92aa808b7ca20da9654d86d6b`.
The before and after exports have SHA-256
`2ae3726845923bd81f631ae3eb4335ea31d644754654a2e3d1e4f79730439dca` and
`cbd5fa78ce8aa6030c4c9a94d18d47f353effe6a1e99b1382561cfd73ab2dc5a`.
The Rust workspace regression compares the ordered edits with the exporter
and verifies atomic rejection when the paired row changes. Physical
actuation and delivery require separate measurements.

### Pinned reference and replay

Synapse product 678 renderer build `2610220325` and middleware build
`2610210956` both identify themselves as `1.0.0`. The current manifest hashes
are `5938d8622e215c3104b9711749889f01967d54edc7a9c8ca905b6008e2f2d120`
and `24d2f94e9668daa771fbb11ee0dce1563425e40689d75cef3d71bd1b5702076a`,
respectively. Ranges below use UTF-16 offsets with an exclusive end.

| Artifact and SHA-256 | Recovered behaviour |
| --- | --- |
| Renderer `main.3b17f2db.js` · `67735d39e03eb7a27b187886157ce6e6f45d38912a33447008b5bbe1eedfe0f0` | `[733752, 736427)` compiles the edited analog key mappings and keeps the selected layer. |
| Middleware `main.1dc89cb3c102102723c4.js` · `894ffd603f853376ca37adfed67f996684990fe5135002a6d84de3d7a213b26f` | `[151219, 151600)` creates the stock profile and its separate profile-level pair. |
| Middleware `6737.f5d4ab06d453c701b8ee.js` · `7ac99606a955e67846947101936ac8b43491c211cbe1468eeafc0e2dd987e451` | `QA [1589409, 1599922)` stores the analog mapping. `[1595304, 1595503)` sets the release word on each entry in this path. `Tu [1654810, 1656414)` writes the profile envelope. |
| Middleware `432.9dd0afaa68cca8eab55d.js` · `d8d75b059035d566a876a7a374b9aa3bfe2fdcc280c7008ab2eff4ccc6d6404b` | Checksum dependencies `11936 [36590, 38489)` and `51625 [47672, 48862)` run with the pinned writer. |

REA 6.7.0 recorded the inspected ranges under
`ev_bb0946acf6feac2f7d6f80a981711795dc47e50f65d56ca690329fa8a74347a3`.
An isolated Chromium replay ran the pinned renderer compiler, mapping writer
and export function twice with identical output. The original exporter
produced `huntsman-saved-actuation.synapse4`, SHA-256
`90d9c8e6f690c4ecd3459be047dc786adcfb7f73b9641c3b77136397df88fd14`.
Both profiles exported the profile pair `1.2 / 1.2`. The edited profile
exported `KEY_A` as `32760 / 31122` and `KEY_B` as `65520 / 63882`,
each with two identical mapping entries on both Normal and Hypershift.
The stock profile exported an empty mapping list. The Rust import checks
the stored profile and key values on a portable file and workspace round
trip. The Chromium replay exercised the pinned functions in isolation.
The current running Synapse UI and physical keyboard were outside this test.

## Import BlackWidow V4 key assignments

Open a BlackWidow V4 `.synapse4` file through **Profiles → Import** and select
a profile. The preview counts key remaps, including disabled keys, separately
from macro assignments across both layers. It also reports skipped assignments. Import saves the keyboard
as unassigned. Use its exported Razinux profile to inspect the input
names, HID usages and actions, or prepare the same file with the CLI.

```sh
razinux prepare-synapse4-blackwidow-v4 SOURCE PROFILE_NUMBER > profile.json
```

Razinux imports named digital keys from the captured renderer table and
explicit HID keyboard-page rows. It retains modifier usages in their saved
order and preserves repeat rates from 1 to 20 presses per second. It also
imports disabled digital keys. Its validation rejects conflicting names and
usage IDs and duplicate assignments on one layer. An empty mapping list
imports with zero remaps. Special controls, combined keyboard and mouse
actions, settings beyond these assignments and physical application remain
open.

### Import BlackWidow V4 macro links

The product 647 renderer build `2610141026` resolved lazy chunk 8997 to
`MapMacro.38bdeb99.chunk.js` through its actual webpack registry. The chunk
SHA-256 is `5efc0b4d19ddc54bfdb1b484b55c517861be0b4c8c54f4cfe08e9a1f81bd40c2`.
The main renderer hash and middleware build are pinned below. REA 6.7.0
recorded the renderer and middleware exports in
`ev_2e648572cf11551ffe5488d8890a7dc499d001c24cf4c06ef46e6286b05b19e8`.

The macro editor's playback choices at `[1584, 2455)`, `changeTimes` at
`[3992, 4289)`, `getMappingData` at `[4310, 4538)` and `saveMapping` at
`[4556, 4745)` wrote the macro GUID, mode and count. The repeat control
at `[10700, 10722)` specifies a range of 1 through 99. The original
registry `[524, 5584898)` in `main.f4099df8.js` resolved and loaded the
macro chunk in offline Chromium 159.0.8154.58. Module 27779's layout
selector `[1162652, 1163154)` returned macro-enabled rows for all 109
imported digital key names across its 15 regional layouts. This includes
seven regional inputs absent from the United States layout. The layout
receipt SHA-256 is `b36b7904048b76a1526fc86f9f17c46ed9bdfeece0b142c87e1d3f4ac1e8dfd3`.
The original number field
passed the in-progress text value `"4"`. Its edit produced one Base layer
and one Fn layer assignment to A, plus Base E and D and Fn C. The table
below records the resulting profile, including the independent B to Home
mapping from the keyboard authoring replay.

| Key and layer | Saved action |
| --- | --- |
| A · Base | Once |
| A · Fn | Repeat four times |
| E · Base | While held |
| C · Fn | Toggle |
| D · Base | Queue |
| B · Base | Home |

The pinned middleware `yc` and `rA` functions ran twice per case with
identical results. Including the macro wrote one standard input macro
record for the five links. Excluding the macro kept all six assignments
and wrote an empty macro list. Chromium executed the original chunk
registry, mapping and export routines with isolated storage, callbacks and
a save dialog stub. Physical input delivery and the installed Synapse UI
remain outside this replay.

The Rust importer preserves each supported link and its mode, sharing one
local macro for a common source GUID. A missing, conflicting or unreadable
macro record skips only its references. Standard inputs that cannot be
converted to a Razinux macro and unsupported playback values also count
as skipped. **Macros → Assigned to** opens the linked profile key and layer.
The portable export includes the referenced macro. Importing
that export remaps its references if the macro ID is already in use.
Deleting the macro and unassigning its links removes the saved overrides
from their original layers. These are saved settings. Physical playback,
phased macros and special controls still need verification.

| Export fixture | SHA-256 |
| --- | --- |
| `blackwidow-linked-macros.synapse4` | `ab31f50a4f08e16c54010431f9e14cb43cc9232809da951a54b5ac5628c5163a` |
| `blackwidow-excluded-macros.synapse4` | `11831f29e160134ab94c2b0a45b4b3e555439b177258537a3067e71618eda5b0` |

A source-built 1280 × 800 X11 trial confirmed the included file saved
one macro and five links and the excluded file reported five skipped
assignments and saved B to Home. Selecting the Fn layer link from Macros
opened the saved A key. Resetting Base A left the Fn link, other keys and
macro unchanged. Both saves survived a resident restart with devices off.
The included and excluded desktop receipts have SHA-256 values
`9d410d5376311e75a03f9dc51afabc49e9a0fe3bde879d2dff3c79d302d47fca` and
`e7dda53dc261a70de1f13e64e280105cfecfbf75ac97bdcc2a80486c3a7fe451`.

### Edit a saved BlackWidow profile

Open the profile card menu and choose **Edit saved settings**. The **Keys**
page shows a US English layout preview for the unassigned BlackWidow V4.
Choose **Base layer** or **Fn layer**, select a supported key and choose its
output under **When tapped**. Existing shortcuts keep their modifiers and
repeat rate when the primary output changes. **Off** disables the key.
Imported macro links show their saved name and playback mode. The reset
button removes the selected override from that layer. **Save to profile**
stores the draft in the selected workspace profile. **Discard** restores
the last saved assignments. This editor leaves the keyboard unassigned.

### Edit saved BlackWidow V4 Game mode

Importing a mapped BlackWidow V4 profile retains its Game mode and shortcut
choices. Open **Edit saved settings**, then **Overview** to edit **Game mode**,
**Only in games**, **Disable Alt+Tab** and **Disable Alt+F4**. Save or discard
the draft from Overview or Keys. Turning the mode off retains the game-focus
and shortcut preferences for the next time it is enabled. Razinux preserves
an absent preference in the stock profile and leaves the keyboard unassigned.

REA 6.7.0 recorded the product 647 controls, reducer, persistence task and
writer under `ev_15cbd53651c85f70352c4b3b0324ae1f56631e17aa3a1b3c7453a7fcd4deb17e`.
Renderer build `2610141026`, SHA-256
`23973e389472cbdeec3565053ce1a76cd4f958b342a2a75403c46a671f24f3d6`,
contains controls `Ln` at [5774113,5778892) and the reducer at
[5667402,5669294). Middleware build `2609301522` chunk
`2592.58a9838daca0b5a78f88.js`, SHA-256
`99bdfcd2b40c068a7440dc4b79a92029a64ea0c4b8cccd312e43b4546a835b88`,
saves the settings in `MA` at [1720792,1724356) and exports them in
`rA` at [1673119,1674762). Middleware main, SHA-256
`5d92f0afc43445c2d90c0d37d1a6dba1692be953ed8814c38490cb6a859765c5`,
defines the three stored modes at [61951,61988) and the stock state at
[151469,151833).

Two identical isolated Chromium runs exercised those functions through stock
Off, On, Only in games, Off, re-enable to Only in games, and back to On.
Re-enabling restored both selected shortcut flags and set the Super flag.
The middleware emitted six checksummed profiles. Replay receipt SHA-256
`ea9421f4ec176ba311647880c9ec08673a5c1a2cff6961a212bd7371cc142ff4`.
The Rust regression checks import, ordered edits, workspace persistence and
stale-save rejection against the corresponding records. The native desktop
test imported the stock record, discarded a draft from Keys, saved from
both pages and restored the selections after a resident restart. It ran at
1280 × 800 with devices disabled. Desktop receipt SHA-256
`51e7a4e156a0da844a6cdbe07e136c129a150215e3248fe9054c6e3147fbc89b`.
Shortcut delivery, game detection and connected keyboard application require
independent acceptance on Linux.

### Current BlackWidow keyboard editor

The current renderer routes the Keyboard Function panel through
`5107.38768a80.chunk.js` `[17602, 17746)` to
`MapKeyboard.18a3f6c2.chunk.js`. Their SHA-256 values are
`c6b2221a246ab24d21063218091182c158f29edbcfcb692aaf35af00315a8045`
and `5081e1bc9c4b36347981202a11d99548a54a3cbe6f0c0c22fd77f632df7adc4f`.
The panel `getMappingData [22921, 23801)` collects the selection,
modifiers and repeat. `saveMapping [24002, 24678)` writes the input and
output as names and normalises modifier entries to key names.
`changeTurboSpeed [25310, 25417)` preserves the value passed by the
number field. The pinned main renderer's key table is at
`[5240885, 5260177)`. Its number field at `[1280587, 1281109)`
passes text while typing. The blur handler at `[1281539, 1282274)`
passes a clamped number. REA indexed these ranges under
`ev_488e56b169d9fd401cccabee1e5a8516bafdf6d3558838e99bdd844d8936ea9e`.

The pinned panel also exposes the click handlers at `[26998,27296)` and
`[27315,27934)`, the modifier switch at `[26380,26588)` and the repeat
switch at `[24703,24796)`. REA 6.7.0 recorded the extended projection as
`ev_215d5e7a9a33fafeba0d928ac5156678d9d0bb3e948037eb210ffcb1253e06a1`.
Two identical isolated Chromium runs clicked the pinned manual modifier
callbacks. The editor emitted Shift, Control, Alt and Super in that order
even when clicked in a different order. Selecting the opposite side
replaced the previous side, and toggling a selected side cleared it.
Turning modifiers off cleared the choices. Repeat was clamped from 25 to
20 and from 0 to 1, and its toggle retained the previously chosen rate.
Replay SHA-256 `e477134ff9495716896192ecf076e823a2d7aa00c8c1b763d29faae02a5979c2`.

The original writer exported the four-modifier chord using
`KEY_LEFT_GUI`, which the pinned renderer identifies as usage 227.
The packaged alpha.63 CLI skipped that row. The Rust importer now maps
Left Super in the ordered modifier list and keeps the neighbouring repeat
assignment. Running the old and fixed CLI against the same file confirmed
that only the dropped assignment was added. CLI comparison SHA-256
`3ffde478d944ac0f05abc2ae33aca40d7e4bd7a0dc314dae809fb4dcdd3650e5`.
The [checksummed writer fixture](../../crates/razinux/tests/fixtures/blackwidow-chord-controls.synapse4)
has SHA-256 `391e0a942bbfee42d2f52fb3c3ac3eead47e96fcc288ee5f5619d7b0f7b067d5`.

In two identical offline Chromium replays, the original editor saved
Normal A as B with right Control then left Shift and a text repeat rate of
13. It saved Hypershift A as F1 with right Alt and a numeric rate of 20.
The original editor also saved B as Home with repeat disabled. The
records contained the source and output names without an explicit
`keyInput` usage object. The same pinned middleware saved and exported
the three assignments and a separate stock profile.
`blackwidow-saved-shortcuts.synapse4` has SHA-256
`a9363116ab150e97c14195dda452375a4ce81a6a22c675e5dfcd43eabff023e9`.
Razinux uses only the captured keyboard-page name and usage facts from the
reference table. The replay used isolated browser controls and storage.
Physical key delivery, connected-device capabilities and the installed
Synapse interface were outside the replay.

### Edit saved BlackWidow V4 modifiers and repeat

Select a key on the saved **Keys** page. Under **When tapped**, choose
**Modifiers and repeat…**. The editor keeps the selected output key. It
changes the sided modifiers and repeat setting for the selected layer.
**Done** stages the edit. **Save to profile** keeps it, and **Discard**
returns to the saved settings.

The manual modifier controls follow the measured Shift, Control, Alt and
Super order and allow one side per modifier group. Changing only repeat
keeps the existing modifier sequence. The repeat field accepts 1 through
20, starts at seven for a new selection, and remembers the entered rate
when toggled off and back on while editing. The default comes from
`assignDefaultValues` [20594,21716) in the pinned product 647 renderer
panel above. The original handler replay supplies the order, side switching
and repeat behavior. A native 1280 × 800 X11 trial discarded a draft, saved a
Base-layer chord with Left Super and 15 repetitions per second, and cleared
the Fn-layer modifiers and repeat. Both changes survived a resident restart
with devices disabled. Desktop receipt SHA-256
`e903106dc77f55c907b8ff138d9cb375c4445de3bae376f71cf99779265834b3`. Connected
keyboard application and physical key delivery require separate validation.

### Edit saved BlackWidow V4 macro assignments

Select a key on the saved **Keys** page, then choose **Macro**. For a key
that already uses a macro, choose **Edit macro…** under **When tapped**.
Choose a workspace macro and its playback mode. **Repeat** accepts
1 through 99 repetitions and starts at two for a new selection.
**Done** prepares the selected key and layer's
assignment. **Save to profile** stores it and **Discard** restores the last
saved assignment.

The five choices and the repeat bound come from the pinned product 647
renderer and checked profile records above. The offline renderer and
middleware export were run again. The recorded assignments and generated
profile file matched the earlier run. REA 6.7.0 recorded the repeated
projection under
`ev_9c8ce36510a598848b3ed0f78611e7a384ec1b5cc54ed36570dc8117bf2ecb08`.
The edit uses the saved keyboard transaction and the existing macro-reference
validation. A native 1280 × 800 X11 trial discarded a playback edit, saved a
new Fn-layer repeat count, linked another workspace macro on the Base layer
and checked both saved assignments after restarting the resident with devices
disabled. Desktop receipt SHA-256
`190f98a7448cdf027bbe482445cbc448ed5cd37f162d1661c623081181a22aba`. Connected
keyboard application and input delivery require separate validation.

### Pinned BlackWidow reference and replay

Product 647 uses renderer build `2610141026` and middleware build
`2609301522`, both version `1.0.0`. The current renderer and middleware
manifest SHA-256 values were
`4fd37b4e4e25fc1877a23674c5a3b3d9c2ccfbdedec523d028aecab91c04b983`
and `9456ae30d71314be07210aeb6856e2e2ab3c2831279ec65caba9c466192fd08b`.
The ranges below use UTF-16 offsets with an exclusive end.

| Artifact and SHA-256 | Recovered behaviour |
| --- | --- |
| Renderer `main.f4099df8.js` · `23973e389472cbdeec3565053ce1a76cd4f958b342a2a75403c46a671f24f3d6` | `[73014, 74356)` converts digital rows with a separate layer field. The pinned key template for `KEY_A` is at `[5450054, 5450210)`. |
| Middleware `main.c0ddf19defcc02406216.js` · `5d92f0afc43445c2d90c0d37d1a6dba1692be953ed8814c38490cb6a859765c5` | The stock profile at `[151469, 151833)` starts with an empty mapping list. |
| Middleware `2592.58a9838daca0b5a78f88.js` · `99bdfcd2b40c068a7440dc4b79a92029a64ea0c4b8cccd312e43b4546a835b88` | `yc [1605972, 1616665)` saves the changed mappings and `rA [1673119, 1674762)` exports the stored profiles using checksum module 97564. |
| Middleware `517.05c70bbb4dd57333f11c.js` · `6461eca9d9b7826dbc9794a6d4c5768048e7fe658a0f003186ac6131bafbf3b1` | Supplies dependencies used by the original checksum module. |

REA 6.7.0 recorded the writers and renderer converter in
`ev_1e3475fca0c42d154bbcd1d8233b407af131b8458bf3cc885e394b5859f766d7`.
Two identical offline Chromium replays ran the original save and export
functions. They saved the renderer's A input to B in Normal and F1 in
Hypershift, and saved B as disabled in Normal. The separate stock profile
kept its empty mapping list. Rust verified both record checksums in
`blackwidow-saved-keys.synapse4`, SHA-256
`f5c849d4e555b2ac6061242459751190b89647b87c9ce103b305914dcbfee63a`.
The replay used isolated storage and notification boundaries. The running
Synapse interface and physical device were outside the replay.

## Recovered file contract

REA 6.7.0 inspected the pinned Naga Pro product 143 middleware build
2611161215 and the Profiles frontend build 2610141116. Ranges below use
UTF-16 offsets with an exclusive end.

| Artifact and SHA-256 | Function and evidence |
| --- | --- |
| Naga middleware chunk `7846.f61ac09d901526264e32.js`, `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | Module 30525 export task [621503,623175) and checksum helper [294653,294761). Evidence `ev_c7f9567fc5694e01a869281d4c42a3cd4ada81d4f5a4ab4c0229500da66e8e75`. |
| Profiles chunk `6360.49064bb7.chunk.js`, `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Module 16906 file reader and per-record decoder [180785,181823). Evidence `ev_a5db4af29ec865561e4a857959601cb642b92ec89928c0be781f13ac88f448a8`. |
| Profiles `main.bceb4af9.js`, `decf7f8cd89446aab51c80fefb5c3053ae056285a0673692c58bc459a4027837` | Module 31867 exports its checksum helper [734114,734213). The same Profiles evidence covers this asset. |

The writer submits UTF-8 JSON with a product ID, device name, category and
arrays of profile and macro records to the save dialog. Each record contains
a display name, a Base64-encoded JSON payload and an MD5 checksum. The
checksum uses sorted object keys, ECMAScript number formatting and the
original array order. It excludes top-level `hash` and `gamemode` from the
payload. The displayed name outside the payload can change independently of
the checksum. Naga's writer also escapes the less-than character in the
checksum input. The pinned Profiles importer uses the plain form.

## Reference replay and Linux validation

Isolated Chromium 159.0.8154.58 ran the selected writer, importer and hash
factories. The harness supplied two synthetic Naga profile records, a shared
macro, a UTF-8 Base64 bridge at the writer's Buffer boundary and a recording
save dialog. It loaded the emitted file with the importer. The writer left
out the derived `appEngine` field and emitted two identical macro records.
The importer decoded the ordinary Unicode profile and its two macro records.
It rejected the profile containing `<` with a checksum warning. Changing
the display name in the envelope worked, while replacing the payload lost
the checksum match. The importer admitted a same-category device with a
different product ID and raised a warning. A different category and product
admitted no profiles in the tested case.

The Rust CLI decoded both measured checksum forms in the writer's output and
kept the duplicate macro records. Tests include non-ASCII object keys,
numeric property names, fractional and exponent values, a changed payload,
and a malformed macro record. The 16 MiB file limit, regular-file check and
per-record rejection labels are Razinux validation policy. MD5 here identifies
the vendor file checksum. The parser uses RustCrypto `md-5`, `ryu-js` for
ECMAScript number formatting, and the workspace's existing `base64` package
to decode the payload.

| Evidence | SHA-256 |
| --- | --- |
| Private renderer receipt in `vendor-profile-file-reference.NYbCFp` | `cbd7b03f0fbef098695504627bff7c97566c88934c2a2ea464345a4ce353cb6e` |
| [Fixture with authored input records](../../crates/razinux/tests/fixtures/naga-profile-reference.synapse4) | `36a8d07cd0a38692d71e1e7ae5016f8d179c812cf8de54e1d131c83045068fe3` |
| Source-build CLI JSON output in the private evidence directory | `fc7b5b5447d6f4f0c3bfa0d56b4999271fbf1d29e3c40c3a6025e7f1295265a7` |

The isolated replay used the retained assets and did not verify which
chunks the installed Synapse UI loads. The live save dialog, typed settings
migration beyond the wired Naga performance settings below and other Synapse
file formats remain open.
[Razer Synapse 3 and 4 profile FAQ](https://mysupport.razer.com/app/answers/detail/a_id/13814/)

## Prepare a wired Naga Pro draft

The command takes a Synapse 4 file and the source profile's one-based
position. It writes a new Razinux profile file to standard output. Review
it and use **Profiles → Import** to add it to the workspace.

```sh
razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER > draft.json
```

The draft stores the eligible DPI bank, active position and wired polling
rate as an unassigned Naga Pro entry. Supply a Razinux profile export and
its Naga Pro entry's UUID after the profile number to use it as a template
and carry over its other settings. Acceptance covers enabled, visible rows
within the Naga Pro range with a uniform X/Y coupling mode. Disabled banks,
hidden rows and mixed coupling modes remain inspectable in the source file.
Razinux assigns a fresh profile ID and keeps the Synapse record's name. The
conversion reads the supplied files locally and sends no device command.

Add `--with-macros` to include supported direct mouse macro links and their
macro records. [Naga Pro profile macro links](naga-profile-macro-links.md)

REA 6.7.0 recorded the same pinned middleware build 2611161215 in
`ev_eb508c3acc6a9daf465be6a2ce32d6b5b2933a9c24322081f6fd16e79380a8fb`.
The default profile is in `main.bee4eb8d6801f212d751.js`, SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`,
at [12726,13291). The DPI store task [571754,573662) computes `count`
from visible rows and stores a one-based `active` position. The polling
store task [584573,586648) uses separate wired and wireless fields.
Both store tasks are in the pinned chunk 7846 listed above.

The isolated Chromium replay ran the actual default profile expression,
store tasks, export and file reader. A fixture captured 12 software writes
across four profiles. The authored cases used coupled axes, independent axes,
a hidden row and a disabled bank. Each file record had position 3, 500 Hz
wired and 1000 Hz wireless. The private evidence receipt in
`vendor-naga-profile-performance.pAdoyF` has SHA-256
`2f60e6557526ba5e28e27266ac85eb7186c4671d049ab93a1b210b1bc9db6509`.
The [writer's fixture](../../crates/razinux/tests/fixtures/naga-performance-export.synapse4)
has SHA-256 `0e4b0ee71a4ed528ef9ed10fd6f8cb585b32bc1a493776c2b1762519b217831d`.
The Rust test sends it through the native profile decoder and workspace
import transaction. It checks that 1600/1650 remains the third active row,
500 Hz becomes the wired rate and the template's other settings stay intact.
The same test suite rejects the hidden and disabled cases.

## Start a local sideplate profile

`prepare-naga-sideplate-profile NAME` creates an unassigned local draft with
20 sideplate actions per layer. The two-button plate starts with Forward and
Back. The six-button plate starts with the number-row keys 1–6. The
twelve-button plate starts with 1–9, 0, hyphen and equals. Wired performance
starts at 1600 DPI on the third of five coupled stages and 1000 Hz. The draft
holds the sideplate assignments and wired performance values. Main buttons,
lighting, power and physical assignment application have separate paths.

The pinned product 143 middleware build `2611161215` supplies the empty
profile at `[12726,13291)` and the stock mapping table at `[15602,25435)`
of `main.bee4eb8d6801f212d751.js`. Its SHA-256 is
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.
The mapping task `[593964,598385)` and writer `[621503,623175)` in chunk
7846 from the same build have parent SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
REA 6.7.0 recorded the stock table and the task projection as
`ev_2e5e3ca886ba4f1e9a912476c293294ac631c9467ce293518271259cda12d722`.

An isolated Chromium replay ran the pinned reducer, middleware mapping task,
writer and Profiles reader. It exported the empty default profile and a
second profile populated by saving the stock rows. The first file record
kept empty assignment arrays. The second retained four, twelve and
twenty-four sideplate rows, covering both layers, and twenty main rows.
The private replay SHA-256 is
`fe9f2bf16e17a4915f5d68f528107a36d3e4dd943c50a7a373b55d264c8727ea`.
The Linux read of the wired firmware `2.1.0.0` mouse in slot 1 and mode `0/0`
confirmed both six-button and twelve-button key banks and the two stored
Forward and Back selectors. This is a settings readback. Button presses and
assignment changes still require a physical trial.
[Linux bank observation](naga-button-banks.md#physical-linux-observation)

The Rust starter matched all 40 sideplate rows from the pinned export and
all 40 corresponding rows from the wired firmware read. The exact packaged
alpha.51 desktop imported the starter and opened its Buttons editor in an
isolated X11 session. The Rust test changed one row on every plate in each
layer and round-tripped the saved workspace. The private comparison and
packaged-desktop receipts have SHA-256
`8780829ca5701af5ed5fdaa08cbcd2373245679a1f021383ec37fe07dd9c74f8`
and `ab66d1e2531afbca6401e04ed21235ccf05541dbcc2464df4f2682fb52348132`.

### Start a profile with the mouse defaults

In **Profiles → New profile**, choose **Naga Pro defaults** or **Viper Mini
defaults** under **Start from**, then select **Save profile**. The first
profile is also available through **Save current settings as a profile**.
The saved profile opens in Buttons with both layers ready to edit, even
when the mouse is disconnected. Creating a preset leaves an existing
active profile selected and keeps the new mouse entry unassigned.

The Naga Pro preset includes all 40 sideplate assignments and the 20 main
assignments from the same reference export. It preserves the wheel tilt
repeat setting and the profile cycle. The Viper Mini preset combines the
third 1,600 DPI stage at 1,000 Hz from its pinned writer/reader export with
both layers of the renderer's 16 button defaults. The default stage is
independent of the setting currently reported by a connected device.
[Viper Mini performance evidence](viper-mini-dpi.md#import-saved-viper-mini-performance) ·
[Viper Mini button evidence](viper-mini-button-assignment.md#saved-button-assignments-in-synapse-profiles)

An isolated Linux desktop created both presets and matched all 76 saved
assignments against the imported reference records. It edited Viper Mini
Side back on the Second layer and reopened both profiles after restarting
the resident. Desktop receipt SHA-256
`f2f1f9de123643bc514387e53c38cf3a8c58813aa0bfbe47c01daaf8dd299faf`.

## Preserve direct Naga Pro key assignments

Profile preparation preserves supported plain keyboard assignments from the
main button list and each two-, six- and twelve-button sideplate. The saved
entry keeps its input position, Base or Second layer, and USB keyboard usage.
Both the CLI and desktop support this data without requiring a mouse to be
connected. **Key assignments** in the import preview counts the saved rows.
The supported primary keys are A–Z, the top-row digits, hyphen and equals.
Supported named-key chords preserve modifier order and left/right identity.
The saved assignments are available for profile export. Device application
remains in development.

REA 6.7.0 recorded the selected stock entries, mapping task and formatter
under `ev_283044d6bceed2913a339515cfb1e9b60ed264640350fc4e382f67bb77a16ff8`.
The build is 2611161215. The stock entries are at [15602,25435) in the pinned
middleware main file (SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`).
The assignment task [593964,598385) and export task [621503,623175) are in
chunk 7846 pinned above. The lookup and encoder are at [80394,80583) and
[83980,84541) in chunk 432 (SHA-256
`98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`).

Two isolated Chromium runs of the pinned mapping task and formatter preserved
both layers across the three plates. The formatter resolved the 38 selected
key names to press and release records. The stock key rows also provided the
structured page 7 form. The pinned writer and Profiles reader retained the
sideplate rows through export and decode. The replay used authored edits
and simulated storage. It did not trigger a device write or install a driver.

| Evidence | SHA-256 |
| --- | --- |
| Mapping and formatter replay | `05680102c696e25e3509ad29140d864c59065e5ce5e4d65bb1d440e2dc81264d` |
| Pinned export and reader replay | `5e140c7d0562d2e10d0e709715a8772da1fbaa50ecea7b024cbfd7baf176cdc4` |
| [Authored writer fixture](../../crates/razinux/tests/fixtures/naga-key-assignments.synapse4) | `cc92a18cef2302ea6e9dfd31d9d0d3a4e405f5eb42494482d13f9fc63bf17171` |

The Rust regression checks nine plain assignments, including both encodings,
through CLI preparation, workspace persistence and export. The fixture also
contains an aggregate modifier label outside the supported subset.

### Preserve main-control assignments

The saved Naga Pro Buttons page now includes main clicks, scroll and tilt,
sensitivity buttons and the profile switch when a Synapse export supplies
those rows. The editor lists them before the sideplate assignments on each
layer. Import keeps the explicit wheel repeat rate. Stock sensitivity steps
carry only the direction in Synapse. Razinux uses its existing editor
placeholder for the DPI axes of those stage-step actions.

The product 143 renderer build `2610141010` uses `[4635984,4636387)` for the
assignment commit at view index 0. `main.060d6222.js` has SHA-256
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
The product middleware build `2611161215` fills the main mapping list from
`[15602,25435)` of `main.bee4eb8d6801f212d751.js`, SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.
Its chunk `7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`,
stores the list in `[593964,598385)` and exports it in `[621503,623175)`.
REA 6.7.0 recorded the renderer commit and middleware path as
`ev_166990a48834451478701cd74e99c1969cbc6a949ce55bb4ee00878b11dd0918`.

The pinned row builder, reducer and middleware ran 75 main-control edit
cases in a private replay. Each case changed its selected assignment and
preserved the other main rows. The pinned writer and Profiles reader
retained ten main inputs per layer for two populated exports. The edited
export set the Second-layer secondary button to Forward and the Base-layer
wheel click to Right click. The replay SHA-256 is
`0c68fde683f6b2a4126f195ba767a24ce9a0c9a216b7aff0aaa53019c69f72b1`.
The Rust importer matched all 40 main rows in the two populated records
and kept 40 sideplate rows in each profile. The comparison SHA-256 is
`b50253fba9e2fa91325488ae16485285d23bad839393ee3b74fc9463426fb3d8`.
The [wired bank observation](naga-button-banks.md#physical-linux-observation)
independently covers the stored stock actions. Saved edits do not change the
hardware. The physical edit, output and restoration checks remain open.

Razinux protects the last shared left-click button on each layer. A shared
left-click button remains available when a sideplate changes. A replacement
on the same sideplate can also preserve that plate's left click. A wheel
rotation does not qualify as a replacement button. The workspace validates
an edit batch before publishing it, so a transfer between two main buttons
can be saved together.

### Preserve named modifier chords

REA 6.7.0 recorded the output formatter in
`ev_3bb3688d57777ee441c158c5c870ab27c99a334e8e49a7bc94d53a5cdc065a69`.
The pinned Naga Pro middleware is build 2611161215. In chunk 432 (SHA-256
`98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`),
the keyboard-group handler is [26113,32868), the chord event helper is
[25137,26055), and the key lookup is [80394,80583).

Two byte-identical isolated Chromium runs resolved seven named sided
modifiers. Left Control plus Right Shift produced the modifiers in source
order before the primary key. Reversing the input list reversed their order
in the output. The pinned software formatter produced no chord for the
named Right Meta key or the aggregate Shift spellings. The tested structured
modifier records produced Escape in the formatter, so Razinux leaves those
records in the decoded source. Razinux also rejects repeated modifiers as
profile validation policy. The pinned export and reader preserved the
authored chord rows with both orders.

| Evidence | SHA-256 |
| --- | --- |
| Formatter replay | `8c68f8fe03b39fdbf5ee95c1a88fd5230e18397fe9256ff2e19a46d8b6eacd2d` |
| [Authored writer fixture](../../crates/razinux/tests/fixtures/naga-modifier-chords.synapse4) | `9462b12fa478f62cb3711e246885027e05b9fa44a5d2092fb01245f87cbe1500` |

The CLI and desktop use the same decoder. The tests verify ten accepted
bindings, including two chords, and that exporting the reopened workspace
preserves the original side, order and layer of each chord. The trial
replayed pinned software with authored rows. Physical delivery and firmware
application remain open.

### Preserve second-layer triggers

The development CLI and desktop preserve a Base-layer hold assignment for a
supported button on any of the three Naga Pro sideplates. Razinux saves
the sideplate and position in `mouse_layer_triggers`. Saving a copy or exporting
the profile carries the trigger along with its other assignments. Importing
a trigger replaces a template assignment on that button's Base layer and
preserves its Second-layer assignment. The matching live device operation
remains in development.

The [pinned formatter, onboard replay and export evidence](naga-button-assignment.md#where-the-second-layer-trigger-is-assigned)
cover the tested file shapes. The importer accepts the recorded
`hyperShiftGroup` row with either an omitted or empty group, and requires a
mapped sideplate input. It leaves unsupported rows in the source file for
inspection. It rejects a collision between supported assignments on the
same button and layer. The [writer fixture](../../crates/razinux/tests/fixtures/naga-layer-triggers.synapse4)
has SHA-256 `f324749a599083996a2ed66fabd943c8ab184d6fe5490f3b00f832e2a30b92d8`.
The pinned writer and Profiles reader kept one authored trigger on each
plate. The private export receipt SHA-256 is
`0acb99faab9a861f7b8dba74d233587fa13580d5b83ca5e0ef76c20478f461b5`.

### Changing saved layer holds

In **Profiles → Edit saved settings → Buttons**, the development editor
shows stored holds on the Base layer. Choose **Hold for second layer**
on an existing saved Naga Pro sideplate key, or choose a specific key to replace
a stored hold. Save applies both changes to the profile in one workspace
transaction. The selected sideplate and input stay associated with the
edited row. The edit is available with the mouse disconnected.

The test imports one hold on each plate, changes two Base-layer inputs on
the six-button plate and exports the updated profile. The other plates
and the existing Second-layer key stay intact. The Second layer itself
offers key choices. Physical hold, release and delivered input still
need acceptance.

A source-built 1280 × 800 X11 trial replaced the six-button plate's
Base-layer Side 5 hold with Key B and set its Base-layer Side 1 to hold.
It verified both changes after restarting the resident. Discard left
the workspace revision intact, and every other key and hold kept its
original value. The trial used private storage without physical input.
Receipt SHA-256 `9d2d0583d82d82f22446bc84522fd57cb97b45fe47584e8f6c08477678ef1f97`.

## Click and Disabled assignments in Naga Pro profiles

REA 6.7.0 recorded the sideplate mapping reducer, middleware save task,
file writer and Profiles reader in
`ev_90bee8f189ecfe57f9e585fec9017b6d92eb77038124cd2b39f142c6faba1e44`.
The pinned product 143 UI build 2610141010 uses module 61350's reducer
at [4635984,4636387). Middleware build 2611161215 uses chunk 7846
[593964,598385) to save the selected plate and [621503,623175) to export
the profile. Profiles build 2610141116 uses chunk 6360 [180785,181823)
to read it back. The
[UI and middleware artifact hashes](naga-button-assignment.md#recovered-path)
and the [Profiles hashes](#recovered-file-contract) pin those ranges.

Two identical isolated Chromium runs changed four rows on each of the
two-, six- and twelve-button plates, then ran the pinned reducer, save
task, writer and reader. Each plate kept two Base-layer and two
Second-layer rows. The harness supplied the edited rows, active plate,
storage callback, save dialog and file. The two-button rows used
`MouseInput`. The six- and twelve-button rows used `KeyInput`.

| Assignment | Stored `outputType` | Stored `mouseGroup.mouseAssignment` |
| --- | --- | --- |
| Left click | `mouseGroup` | `Click` |
| Right click | `mouseGroup` | `Menu` |
| Middle click | `mouseGroup` | `ScrollButton` |
| Disabled | `disableGroup` | Field absent |

The measured click group contains only the assignment. The Disabled rows
have no `disableGroup` object. The exported profile preserves each input
and layer field. The alpha.44 local package candidate's raw inspector
decoded all twelve rows. Its typed profile preparation retained the
fixture's 28 keyboard rows and omitted the click and Disabled assignments.
These results cover the retained offline components. The installed UI,
physical device writes and delivered input still need validation.
[Separate onboard click replay](naga-button-assignment.md#click-and-disabled-assignments-in-the-wired-lab)

The private runtime receipt in `naga-click-profile.IVsko2zy` has SHA-256
`4e149f1a3fab7412b63bb6227ae91a37f69da634a4dc9bfd51b658e56025afaa`.
The authored export has SHA-256
`7c9ac062b5d94b81b69e4cf6e16a9c1650c6691df4cb2730724a29545fb3113e`.

### Saved turbo settings

The same pinned save and file routines preserved the optional
`mouseGroup.turboMode` object across all three plates. Two repeated
runs preserved an enabled flag with no `keysPerSecond` field, an
enabled flag with rate 9, and a disabled flag with rate 5. The missing
field remained absent after import. A disabled flag retained the saved
rate alongside it. The private file receipt in `naga-turbo-click.DCXypnHL`
has SHA-256
`5897ea2611326f160272c63188be6115689c6b9ff8789c74448dcacf165957eb`.
The separate [onboard replay](naga-button-assignment.md#turbo-clicks-in-the-wired-reference-replay)
records how the encoder treats the optional rate.

#### Numeric text from the turbo rate field

REA 6.7.0 analysed the retained product 143 UI build 2610141010 in
`ev_14a6a678f38a96ade5948652452befbc2609a791714896c282de1540fc833ec2`.
The mouse editor factory is module 59119 [552,8924) in
`MapMouse.af16e199.chunk.js`, SHA-256
`cfcd6cb38929c9951da69f73c348856514b77f9d8bd9fde59c91b6db1c622cdc`.
The stepper and slider are modules 44230 [232381,238802) and
70130 [4369315,4376713) in the [pinned UI main](naga-pro-reference.md#frontend-and-middleware-are-separate-artifacts).
Ranges count UTF-16 code units.

The pinned factories ran against a fixture renderer and callbacks. The
editor offered whole rates from 1 through 20, and enabling turbo on a
row without prior settings used 7. While the stepper had uncommitted text
`"99"`, the editor supplied that string as the rate. Blur converted it to
the number 20. Separate replay through the pinned profile writer and
reader preserved both representations when supplied by the harness. The
on-board encoder accepted the string in a simulated exchange and produced
a 10 ms delay. These replays establish the file and encoder behaviour.
The installed lazy chunk, actual Save interaction and physical click
timing remain unverified.

The Rust importer keeps the click when a saved rate is a positive decimal
integer string and stores its numeric value in the workspace. It keeps
the original value outside the editor's range when present in the file.
The regression reproduced a lost right-click row before the fix. In
private evidence `naga-click-turbo-editor.AWItmApO`, the runtime and
artifact checksums are bound by SHA-256
`1fe25f637a40a1fb3548f5bcd418bb91040e3a8d1672ac0e2fd3a3fa022a30b1`.

#### Editing saved click repeat

Open **Turbo…** on an existing click, Forward or Back row in the saved
Buttons editor. **Repeat while held** enables the setting. The rate
selector offers 1–20 clicks per second, with 7 for a row that had no
stored setting. **Done** stages the assignment. **Save to profile**
commits it for the original button, plate and layer. Disabling an
enabled setting removes it from the saved row. Imported missing or
out-of-range rates remain in the draft until the user picks a rate.
An untouched imported disabled setting keeps its saved fields. Switching a
draft to Disabled and back to a click keeps the staged repeat choice.
Saving Disabled clears the click repeat setting for that row.

The editor also offers Turbo on the last saved left click in a plate
and layer. The assignment menu keeps that action selected. This is a
Razinux editing rule. The pinned editor replay above reproduced the
range, initial rate and removal of the disabled group. The replay
receipt SHA-256 is
`65a3e623c0e74c391ca078ed6f6881b5588590c0bc52c3218df1c80051a11de8`.
A source-built 1280 × 800 X11 trial changed six-button Base Side 2
from 9 to 4 clicks per second, saved it and reopened the rate after
restarting the resident. Cancel and staging preserved the workspace
revision. The rest of the profile and the pre-existing workspace macro
matched the original. Desktop receipt SHA-256
`0e51101c5c6bcbc22dfbaab38e2acb72643160841ac9e6f2cff2a5975b82cfc3`.
Physical delivery and timing still require separate acceptance.

### Import into a Razinux profile

The development converter keeps these click and Disabled assignments by
sideplate, input and layer. It keeps the saved turbo flag and optional
rate as profile data. The import preview lists them as **Button
assignments**. A template import replaces an assignment at the same
input and layer and preserves other entries. Razinux rejects overlapping
supported rows in one source profile.

The CLI and desktop tests use the authored
[turbo settings fixture](../../crates/razinux/tests/fixtures/naga-button-actions.synapse4)
from the pinned writer. They verify all 12 rows, workspace reload,
profile export, the import preview, and saving a profile copy.
An isolated 1280 × 800 X11 trial confirmed that preview and cancel left
the workspace revision intact. Confirming wrote all 12 button rows and
28 key rows, and restarting the resident recovered every row. The
receipt SHA-256 is
`3d524fac4fbaac16740d9d1360f35f815a6c1d8b4ef40a742739de24260c248b`.
Device application still needs separate verification.

### Editing saved clicks and Disabled assignments

The saved **Buttons** page can switch an existing click or Disabled row
between **Left click**, **Right click**, **Middle click** and **Disabled**.
The edit stays attached to the saved sideplate, button and layer. Changing
from one click to another keeps the saved turbo fields. Saving Disabled
clears those fields on that row.

For plates and layers with an explicit saved left click, the editor
protects the last one. Assign left click to another row on the same
plate and layer before replacing the old left click. Razinux checks the
whole edit when saving the profile. The imported profile can be inactive
or unassigned. Physical remapping and turbo timing still need acceptance.

An isolated 1280 × 800 X11 trial edited the six-button plate in a saved
profile. The Base layer moved left click from Side 1 to Side 2 and
preserved Side 2's rate of nine. The Second layer let a newly staged
left click be changed to middle click. Discard left the workspace
revision intact, and a resident restart restored the saved edits.
Receipt SHA-256 `3f5e05f6c7cdc0e2052302317faddace38a3bd36a2fabae9fcddffc57a07ae5d`.

### Forward and Back assignments

REA 6.7.0 recorded the navigation assignments in middleware build
2611161215 in
`ev_ae26f5d06e298d46d49db0977e79eeaf65a3d445874b31e4590ef24a68414992`.
The pinned chunk 7846 [67214,67662) stores mouse button 4 as `Previous`
and button 5 as `Next`. Its selector and report functions are at
[28042,28570) and [28573,30025). The paired App Engine formatter in
chunk 432 [79259,80359) uses the same aliases for software mouse presses.
The [pinned artifact hashes](naga-button-assignment.md#recovered-path)
identify those ranges.

An isolated Chromium replay ran the pinned reducer, middleware save task,
writer and reader with both actions on both layers of each of the three
sideplates. It recovered all 12 saved rows. A separate replay exercised 288
edit and restore operations on the 18 wired six- and twelve-button
selectors. With simulated replies, Back and Forward used mouse button
selectors 4 and 5 for ordinary and turbo assignments. The physical
firmware and delivered events still need verification.

Razinux imports these rows with their sideplate, layer and turbo metadata.
Existing saved mouse-button rows offer **Forward** and **Back** in their
assignment dropdown. Save to profile commits the draft under the existing
left-click rule. The private evidence receipt in
`naga-navigation-buttons.DF3lwVXB` has SHA-256
`3db6e35382080ada6dde04d19a15aa43c58bdd782fa6cfb669be71dc5c503bd3`.

An isolated 1280 × 800 X11 trial saved Forward on Base-layer Side 2 and
Back on Second-layer Side 1 of the six-button plate. Both rows kept their
turbo metadata. Discard left the workspace revision intact and the saved
assignments survived a resident restart. The desktop receipt SHA-256 is
`8830a2ab59a470ee334e9f7e6f7c587ab06ddbcc80d5f2a2be7283e867607f7b`.

### Changing a saved sideplate key to a mouse action

REA 6.7.0 recorded the saved-row builder and mouse editor from UI build
2610141010 in
`ev_69493f0b8330229b124c168fedaf6acec8d9cb2c47b02ba61f5e6722da364734`.
The shared row builder is module 57128 [4307297,4307380) in the
[pinned UI main](naga-pro-reference.md#frontend-and-middleware-are-separate-artifacts).
The mouse editor's save routine is [4960,5259) in
`MapMouse.af16e199.chunk.js`, SHA-256
`cfcd6cb38929c9951da69f73c348856514b77f9d8bd9fde59c91b6db1c622cdc`.
The Disable save routine is [720,893) in
`MapDisable.1472f93f.chunk.js`, SHA-256
`f1aba616b9507ea53d5d9cf2821163a25755e108bcdaec03dec675f62e43592b`.
The latter is covered by
`ev_e1b869119082595458a89329de1c4516cf0a23137847baea1952bc57486ecd66`.
The ranges count UTF-16 code units.

The pinned save routines preserve the input type, ID and layer while
producing a row with the replacement action. An isolated Chromium replay
sent those rows through the pinned reducer and middleware save task.
All 36 key replacements preserved the other rows across the three plates
and both layers. The harness supplied editor state and profile storage.
The installed Synapse interaction and physical events still need verification.
The private receipt in `naga-saved-assignment-transition.pgvGIG9a` has
SHA-256 `bab02695703f961bd580fd2dadd2bcab5f62ef4e2c51c01c5697f91812c83539`.

The saved Buttons page offers click, Forward, Back and Disabled
choices for an existing Naga Pro sideplate key on either layer.
**Save to profile** replaces the old key or chord with the selected
mouse action on the same sideplate and layer. A conflicting edit leaves
the whole workspace unchanged. A staged left click can take over from
the last known left click on the same sideplate and layer in one save.

An isolated 1280 × 800 X11 trial changed six-button Side 3 from a saved
key to Right click on Base and Left click on Second. Discard left the
workspace revision intact. After saving, the workspace kept the other
assignments and recovered both changes on resident restart. The desktop
receipt SHA-256 is
`9be1be83bec0c963e43ed710fb39171a331dc0153a8c9ee537343fe75db5d6ba`.

### Changing a saved mouse action to a key

REA 6.7.0 recorded the keyboard editor's mapping data and save routine in
`ev_f745807fc2e634979d963377151cfea876ba846f628de2da6f9b77bee1b84733`.
The pinned product 143 UI build 2610141010 uses module 96223
[13625,14525) and [14709,15402) in `MapKeyboard.02e1f553.chunk.js`,
SHA-256 `fb8aeacc2cee3e229048a766aaaee5a21aa417111a4c72e29e78b9cf915ebba3`.
It calls the same row builder in module 57128.

The pinned functions built replacement rows for an existing click,
Disabled assignment or turbo click on both layers of all three
sideplates. They kept the input and layer and saved modifier flags in
their selected order while replacing the previous output group. The
save returned no assignment with an empty key selection. An isolated
Chromium replay sent all 36 authored keyboard rows through the pinned
reducer and middleware save task and verified every untouched row.
The installed Synapse interaction and physical key behaviour still
need verification. The private evidence receipt in
`naga-saved-action-to-key.9866vbfg` has SHA-256
`585fb42bea094bdb121a3e1dee5850b1a546debcd9290512cc086cdfb88134c7`.

The saved Buttons page offers **Keyboard key…** on Naga Pro mouse-action
rows. **Choose key** becomes available after a key is selected. Saving
stores the key and its ordered sided modifiers on the original sideplate
and layer. An edit that removes the last saved left click requires a
replacement left click on that sideplate and layer.

An isolated 1280 × 800 X11 trial changed six-button Side 2 from a saved
turbo right click to Left Control + Right Shift + B on Base and from
Disabled to Key A on Second. Cancel and Discard preserved the workspace.
Saving kept the other ten mouse actions and recovered both new keys on
resident restart with devices off. The desktop receipt SHA-256 is
`0bec3d04eeaf85fe6519eda68e9792a49cf5148b62e3e9fe457eeda1bac6a9ac`.

## Media assignments in Naga Pro profiles

The pinned product 143 UI build 2610141010 resolves lazy chunk 157 to
`MapMedia.cb929453.chunk.js` at [4549842,4549856) and [4550741,4550755)
in `main.060d6222.js`. The lazy chunk SHA-256 is
`d6d97df4cde269d296c64b4ca44d7e93f4199c17b766a971aba6f3ee59d77ce2`.
Module 27068 [1889,2317) constructs and saves the media row. UI module
57128 resolves the action name at [4311919,4312516) and builds the base
row at [4307297,4307380). REA 6.7.0 recorded these sections under
`ev_c02ddea82cf3f8c8a6967393f7bc28814894ade83c2e87eaf3fc09e90f73e6e5`.
[Pinned main artifact](naga-button-assignment.md#recovered-path)

The offline editor loaded the exact lazy chunk and replayed all ten media
choices on the two-, six- and twelve-button plates, on both layers, and
over three prior assignment kinds. All 180 emissions used
`outputType: "multimediaGroup"` and kept the input and layer. The group
held `multimediaAssignment` and set `useTurbo: true` only for Volume up
and Volume down. React state, Redux connection and device flags came from
the harness. Two separate Chromium runs fed the emissions to the pinned
UI reducer [4635984,4636387) and middleware build 2611161215 save task in
chunk 7846 [593964,598385). They kept each assigned row and every other
row on the selected plate.

The pinned Synapse writer (chunk 7846 [621503,623175)) and Profiles
reader (build 2610141116, chunk 6360 [180785,181823)) preserved all ten
action names and the optional flag in two file round trips per action.
Each file carried the action on all three plates and both layers.
REA recorded the save and file routines under
`ev_ba6f420ccde4e3adb31a964828466b1fe8b6ab323705113e20620dcbc17a7abc`.
The private directory `naga-saved-media-assignment.6oRkPnaH` retains
the persistence receipt with SHA-256
`b76284de69f6a3f100af2c0c8bdda2ba586a1c4d889271b6d647e3f5ab82d714`
and the export manifest with SHA-256
`0ea3774713cf686efe09a072fe21fd9aa20ce50a7a6dda362641afb32527385d`.
[Middleware hashes](naga-button-assignment.md#recovered-path) ·
[Profiles reader hashes](#recovered-file-contract)

The Razinux importer keeps the observed actions by sideplate, button and
layer, including the optional media repeat flag. The Rust CLI prepared all
ten writer-produced files and matched all 60 media bindings to their source
rows. The import receipt SHA-256 is
`174b838f7d5551a5e5bcae1aad1849d5ee53c893ccf7cf90145fff2a102510a3`.

The saved Buttons editor
offers these choices for existing Naga Pro sideplate key and mouse-action
rows. A new Volume up or Volume down assignment uses the observed repeat
default. Switching from a mouse action clears its click turbo. Save uses
the existing transaction that protects the last saved left click on each
plate and layer.

The isolated 1280 × 800 X11 desktop started with a workspace seeded by
the packaged alpha.46 resident. It changed six-button Base Side 2 from
a turbo click to **Media: Play / pause** and Second Side 3 from a key to
**Media: Volume up**. Discard left the stored revision unchanged. Both
values reopened after restarting the resident and desktop. The receipt
SHA-256 is
`dda6d034c17a0a1687b09526edeb9abc8d87ce959a6364a6a77254c509fe9476`.
The installed Synapse route, physical remapping, and actual mouse or
audio output still require validation.

## Windows shortcut assignments in Naga Pro profiles

In the pinned product 143 renderer build `2610141010`, `main.060d6222.js`
resolves chunk 978 to `MapWindows.6bbfcd7a.chunk.js` at UTF-16 offsets
`[4550554,4550570)` and `[4551266,4551280)`. The chunk SHA-256 is
`aaacba7e1e02109b1a61f8796352905f10c4a3041ade51f22cee05bbcc7f5256`.
Its module 97569 `[552,3041)` uses the product menu table in the main
bundle at `[4314504,4315624)`. It emits a `win8ShortcutsGroup` with a
`windowsShortcutAssignment` identifier. REA 6.7.0 recorded the factory,
menu and row builder in
`ev_3da0c2b525cd6349a300eb1aab420ce7069f0cc674eefc001d6de36397a425d9`.
[Pinned main artifact](naga-button-assignment.md#recovered-path)

The exact editor factory ran in offline Chromium with the pinned product
menu and a simulated React and Redux connection. Its 26 options emitted
156 rows across the two-, six- and twelve-button plates and both layers.
The pinned middleware writer and Profiles reader round-tripped 26 files
with six assignments each, preserving the identifiers and each row's
input and layer. The renderer receipt SHA-256 is
`fe28c33c7e560d6b688f6b6acfa21a06293d4c9fdecaa492530557eb2c310a92`.
The export receipt SHA-256 is
`9784358bdafa3fde3849a6510e4f432591682a62700ae845a5ade62835dd1342`.

The generic onboard codec in middleware build `2611161215` encodes at
`[31540,31912)` and decodes at `[24671,24748)` in chunk `7846`. A replay
with the pinned code tables found that only `CycleApps` among the 26
editor options encoded as function 21, with payload byte 101. The other
options followed the encoder's `Off` case. This replay measures the
generic codec boundary. Installed routing and firmware handling still
need verification. REA recorded the projections in
`ev_fbb0c3a649a782990e8fc41f8a61a46c5077f2099d66fffb1b85d79a6720ee33`.
[Middleware artifact hash](naga-button-assignment.md#recovered-path)

Razinux imports the observed identifiers and offers **Windows shortcut…**
in the saved Buttons editor. The saved assignment stays on its original
sideplate, input and layer. The Rust importer matched all 156 assignments
to the pinned exports. Its receipt SHA-256 is
`7c0aee0ec398f45185750fdcd58eb0a787557665b00ffc3829cb752273770074`.
In an isolated 1280 × 800 Linux desktop, changing the six-button plate's
Second-layer side button 1 from Copy to Paste preserved the other five
assignments. Discard left the saved workspace unchanged. The saved edit
reopened after restarting the resident and desktop. The receipt SHA-256
is `9789e5c7b2f755c6d224922ac34fffbc4c0c741ffb90fb7ce477edd31df32a8b`.
Applying these assignments and reproducing their desktop actions on Linux
still require separate validation.

## Profile switching in Naga Pro button assignments

The product 143 renderer build `2610141010` resolves chunk 986 to
`MapSwitchProfile.c2cfdd72.chunk.js`. The chunk SHA-256 is
`8c364e9547917e43fe689f068a3a3bfb897c799ec5359707f86da430d385fe8a`.
Its module 58361 builds `profileNavigationGroup`. The option table is
at UTF-16 offsets `[4316887,4317111)` in `main.060d6222.js`. REA 6.7.0
recorded the renderer, product capability table and row builder in
`ev_589dc2137c850be513720e79da83c92dbe95cfe8e09a960dcc3623326d845c4d`.
[Pinned main artifact](naga-button-assignment.md#recovered-path)

The pinned editor ran in offline Chromium with fixture profiles and lighting
effects. It emitted next, previous, both cycle directions, and a specific
target with and without a linked lighting effect. Only the specific target
was marked as requiring Synapse by the tested renderer. That saved row
held a target `guid` and an optional `lightpacId`. The pinned profile
writer and reader round-tripped 36 rows across three sideplates and both
layers. Renderer receipt SHA-256
`68b96f504ccacf950a7b1edb14d210760fb32900003426b0a3662c57ba1a4801`.
Profile file receipt SHA-256
`074a44e96e2a9d08ee14ce32ebf33df41b903c462a088d16da11c4e3b69ca715`.

The generic codec in middleware build `2611161215` encodes at
`[31915,32413)` and decodes at `[23782,24162)` in chunk `7846`. The
isolated replay encoded function 7 with selector bytes 1, 2, 4 and 5 for
the four relative actions. Its specific action used selector 3 with a
fixture onboard slot number. The same decoder reported CycleUp in both
retained selector 14 rows from the physical wired six-button Naga Pro on
firmware `2.1.0.0`. No profile switch was triggered during that read.
REA evidence `ev_880e76143cdb2e2d48b547016918b0b6e87b1239d1463dd0e6eda2a58300f861`.
[Middleware artifact hash](naga-button-assignment.md#recovered-path) ·
[Physical bank scope](naga-button-banks.md#physical-linux-observation)

Razinux matched all 36 rows to the pinned exports. **Switch profile…**
in the saved Buttons editor offers the four relative actions and local
saved profiles. An imported specific action keeps the original Synapse
profile reference and lighting ID until an edit replaces it. The importer
receipt SHA-256 is
`3ee5c5eefe2ea9e9a73493121481f6cdb1f288286d82d41bc19637ba5c6116d5`.
An isolated 1280 × 800 Linux desktop replaced one imported target with a
local saved profile. Discard left the workspace intact. Saving changed
only the six-button plate's second-layer side button 1, and its local
profile reference reopened after restart. The desktop receipt SHA-256 is
`bee358c458a37cddc6477eb2e84cbe6306a80c56a19b6a10bae3f8c323240d6d`.
Live profile switching still needs routing and emitted-input validation.

## Saved text assignments

The Naga Pro product 143 renderer build `2610141010` resolves chunk 470
to `MapText.ed817768.chunk.js`, SHA-256
`a8018e67aba250bdc3bdbe3a1248d0d7257f85acc982bf145b7ed3dbc26278cc`.
The editor at UTF-16 offsets `[67264,73818)` writes a
`textBlockGroup.text` string through the shared row builder at
`[4307300,4307380)` in the pinned main bundle.
[Pinned main artifact](naga-button-assignment.md#recovered-path)

REA 6.7.0 recorded the renderer and middleware slices in
`ev_720f73dd4b5813b5201b2177dc394b1da4775427e8f1dfaff32d952b0a489f47`.
The middleware build `2611161215` chunk 7846, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`,
converts the saved row at `[327707,327821)` to a clipboard operation
on press and a disabled operation on release. The offline Chromium
replay ran that converter and the pinned editor with a real textarea.
The editor counted UTF-16 code units, limited entry to 250, and saved
whitespace and pasted line breaks. It blocked the Enter key and disabled
saving an empty string. The 30 assignments covered all three sideplates
and both layers. The pinned writer and Profiles reader round-tripped
all five generated files.

The replay receipt SHA-256 is
`60218d349f22e112504e315ec9c48383f4edcbbdab3de045195daf76a9eb9aa4`.
The profile-file receipt SHA-256 is
`9a01b5343b60e3dcb28af887feae2612edee7c41ad9b94584c6d0f1e312561bf`.

The published alpha.50 binary dropped all 30 rows during profile preparation.
The source-built Rust comparator preserved each row's text, input, sideplate
and layer. Its receipt SHA-256 is
`d7cb46e462b9e301655f611a75c27eb7f1429d1f55dd7e40f101b3d4f92500bb`.

Razinux imports these rows and opens an existing saved sideplate assignment
with **Text function…**. **Done** stages a nonempty string within the
250-unit limit, and **Save to profile** commits it. The draft keeps Unicode,
whitespace and pasted line breaks on the original sideplate and layer.

An isolated 1280 × 800 Linux desktop imported the reference file and
edited Second-layer side button 1 on the six-button plate. Discard left the
workspace unchanged. Saving changed only that binding, and reopening the
editor after a resident restart showed the edited text. The desktop receipt
SHA-256 is `9b801efa2c0ce0392b01de42ec6cf60cb492b9363cb688b00f2e047d3ea56ea7`.
A [separate native writer replay](naga-text-clipboard.md) verified the clipboard
text under Wine and in an isolated X11 client. Paste delivery, restoration and
physical activation still require independent validation.

## Import from the desktop

Open **Profiles → Import → Choose file** and choose the `.synapse4` export.
If the active Razinux profile contains one named Naga Pro mouse entry,
Razinux uses it as the template. Otherwise the preview shows the imported
Naga Pro entry as **Not assigned**. When the source file contains several
records, **Profile name** selects which record to preview. **Import** commits
the preview to the workspace using the selected name conflict policy.

The desktop tests select a hidden-row record and confirm that it cannot be
imported. They then select the independent-axis record from the same file,
check that the preview has made no workspace changes, and confirm the import
with the expected values. A fresh-workspace case verifies the unassigned
entry and the sensitivity and polling values displayed on its profile card.

The source-built desktop also ran at 1280 × 800 under isolated X11 with
demo inventory, a Naga Pro profile template and a Rust resident with devices
disabled. The workspace stayed at generation 1 with three profiles during
preview. Confirming the second record saved a fourth profile, "Independent
axes", at generation 2 and preserved the original active profile. Separate
resident readback reported active stage 3, 1600/1650 DPI and 500 Hz wired.
The private receipt in `desktop-synapse-import.VXeCn2` has SHA-256
`90db97ae20b4addd3858cfb3bd15b0db3e35658bd6e04ce68f6ca754af53012b`.

## Macro links in Naga Pro profiles

REA 6.7.0 recorded the product 143 middleware import task
`on` in module 30525 at [623175,627758) and the Profiles frontend in
`ev_89fd77aca1bd1612e7e6fc8c6118c7753e427d3b697746f66780ccff47896bc8`.
The two artifacts and build numbers are listed above. The duplicate-name
helper at [95505,95969) is in module 11936 of the same middleware build's
`432.49ac3b674c20fff352d7.js`, SHA-256
`98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`.
The static import task handles ordinary mappings and each named sideplate
group separately.

Isolated Chromium 159.0.8154.58 executed the recovered task and
duplicate-name helper with authored profiles. The harness supplied
in-memory storage, a deterministic UUID generator and stubbed application
engine compilation. It checked the saved profile and macro records.

| Selection and starting workspace | Main assignment and sideplate assignments |
| --- | --- |
| Selected macro with a new GUID | Main and all three sideplate groups kept the GUID and took the imported macro's name. |
| Selected macro with an existing GUID and name | The incoming macro got a new GUID and a ` (1)` suffix. The original stayed in storage. Main and all three sideplate groups pointed to the new GUID. |
| Deselected macro absent from the workspace | The main assignment was removed. All three sideplate groups retained links to the missing GUID. |
| Deselected macro already in the workspace | All four assignments kept the GUID and took the workspace macro's name. |

The stored assignments kept their individual playback options. The test
used an ordinary direct mapping and separate `2ButtonSide`, `6ButtonSide`
and `12ButtonSide` groups. The private receipt in
`synapse-macro-links.cO6XdT` has SHA-256
`ac8118d9ab989f7f6caaae4847ab571d86cbe6b779348e33bc9a6f0cb3d58c5f`.
This replay covers selected direct links and saved profile records. The
installed import UI, nested mappings and physical input remain unverified.

Razinux's wired performance importer takes button settings from the
template. Importing vendor assignments needs separate storage for named
sideplate groups and a policy for missing macro records. Physical assignment
editing has its own [readback and input validation](naga-button-assignment.md).
## Saved sensitivity assignments

The pinned Naga Pro renderer build `2610141010` binds lazy chunk 400 to
the sensitivity editor at UTF-16 range `[4549974,4549994)` in
`main.060d6222.js`, SHA-256
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
Module 36903 of `MapSensitivity.485781ac.chunk.js`, SHA-256
`5001dc608739e6025c47ffd64f6f517980ac3c9bbb8f8ed361a5d66c756315e3`,
provides the available actions and builds the saved row. REA 6.7.0 recorded
those functions in
`ev_6cb5b0781c9a22513411f8223a3136ba529cfca6a2ec1abec85e0099ae3c8518`.

The isolated Chromium replay exercised 99 default editor saves and
12 custom hold-sensitivity saves. The ordinary side-button editor offered
six actions on the Base layer and excluded on-the-fly adjustment from the
Second layer. Each row preserved its input type, ID and layer. The
`sensitivityGroup` carried `sensitivityAssignment`, `x`, `y` and
`independent`. The default axes were both 800 DPI. Setting separate axes
preserved the two values. Turning separate axes off made Y follow X.

The exporter and Profiles reader round-tripped six profile files, one per
action, with rows for all three sideplates. The hold-sensitivity profile
preserved a coupled 1250 DPI Base row and an independent 1250/2350 DPI
Second row on each plate. The on-the-fly profile contained Base rows only.
The pinned exporter ran at `[621503,623175)` in
middleware build `2611161215` chunk `7846.f61ac09d901526264e32.js`,
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The Profiles build `2610141116` reader ran at `[180785,181823)` in
`6360.49064bb7.chunk.js`, SHA-256
`3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1`.

The DPI constraints for new edits are 100–20,000 in steps of 50. Both the
renderer main bundle at `[4535820,4535868)` and the middleware main bundle
`main.bee4eb8d6801f212d751.js` at `[13557,13605)` declare this range
and support separate axes. The middleware main SHA-256 is
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`.
REA recorded both metadata ranges in
`ev_13e02b31082ba6a06fa405c63189b6903d927ca868e26965985910f1cc8a19bc`.
Razinux keeps imported axis values in the saved profile and uses the
declared step when the user changes a value.

In Razinux, **Edit saved settings → Buttons → Sensitivity…** stages an
assignment for an existing saved sideplate binding. **Save to profile**
commits the chosen layer and sideplate to the workspace. A source-built
`prepare-synapse4-naga` comparison matched all 33 assignments in the six
generated files, including both axis values and the separate-axis flag.
The desktop test confirmed that staging, discarding and saving the
assignment leave the device settings intact.

The replay used pinned assets in an isolated renderer. Their exact
identities on the installed Synapse route, physical application and
emitted input still need verification.

## Import inter-device assignments

Razinux preserves the inter-device action, target product ID and target
name in the saved Naga Pro button assignment. It keeps the original
sideplate and layer. A specific-profile action carries its saved profile
name, GUID and optional lighting effect. Sensitivity retains both DPI
axes. The pinned nested editor sometimes omitted the separate-axis flag
from a coupled sensitivity assignment, so the importer uses coupled axes
when that flag is absent from an inter-device record.

The saved Buttons page shows the action category and target name. A user
can replace the imported row with a supported saved action. A missing
target name shows the product ID. Exporting the profile from Razinux
preserves the unresolved destination and its action.

The offline renderer and file replay provided 15 reference profiles
containing 16 inter-device rows. The source-built Rust comparator matched
the action, sideplate, layer, target product and name for all 16 rows.
The receipt SHA-256 is
`d118c5ab316e5a3bb85a5ccd64984898660bec871e2f137e2613e2bb1cd444c7`.
Physical application requires independent device identity and a paired-device
trace.

## Saved wheel and double-click assignments

The Naga Pro renderer build `2610141010` supplies the Mouse Function
editor in module 59119 of `MapMouse.af16e199.chunk.js`, SHA-256
`cfcd6cb38929c9951da69f73c348856514b77f9d8bd9fde59c91b6db1c622cdc`,
at UTF-16 range `[552,8924)`. The shared option tables and the product's
repeat-scroll configuration come from the pinned
`main.060d6222.js` at `[4307384,4308193)` and `[4536125,4536214)`.
REA recorded these ranges and the middleware comparisons in
`ev_2be053d7e3aa10cd9dbef1d880a4142943dd362de8b85a1c3dacebe999b78a74`.

The isolated Chromium editor replay saved 108 cases across three sideplates
and both layers. The four ordinary scroll directions and double click
retained a configurable turbo flag and rate when enabled. The four fixed
repeat-scroll actions removed that override. The pinned writer and Profiles
reader round-tripped all nine variants in separate files with six rows each.
The profile receipt SHA-256 is
`3b68c906eec1de0f072c6608d8f167586dd53cba64f64d40733efed378e7213b`.

The projected middleware encoder in chunk `7846.f61ac09d901526264e32.js`
at `[28042,30025)` used a 142 ms interval for fixed repeat and 111 ms for
an ordinary turbo scroll saved at nine steps per second. The renderer
classified plain horizontal directions and turbo double click as requiring
Synapse in the authored side-button cases. Those classifications limit
what can be inferred from the encoder alone.

The accepted alpha.50 wired firmware `2.1.0.0` bank capture reported a
20 ms interval on the two vertical scroll rows in both banks. Replaying
those bytes through the pinned decoder with the direction lookup fixture
returned 50 steps per second. The capture measured stored assignments.
Physical input delivery and timing still require separate acceptance.
[Onboard bank scope](naga-button-banks.md)

Razinux imports the nine actions as saved Naga Pro sideplate assignments
and keeps their layer and repeat settings through profile export. **Edit
saved settings → Buttons** can stage these actions for **Save to profile**.
The saved turbo editor presents a scroll rate for ordinary scroll. Fixed
repeat has its own assignment choice.

The source-built Rust CLI matched all 54 assignments from the nine
reference exports. The comparison receipt SHA-256 is
`94356ca3ec188ab483b751f92a5fe85f2eb7895b848851e4ceb6ad591d09a99a`.

## Edit stock Naga Pro profiles after import

An unassigned Naga Pro Synapse import opens in the saved Buttons editor with
stock actions for omitted slots. Each layer has ten main controls and
20 sideplate positions across the two-, six- and twelve-button plates.
Stored assignments take precedence in their own layer and plate. A stored
action outside Razinux's editor support keeps its slot reserved. An explicit
Synapse reset restores the stock choice for that slot.

REA 6.7.0 analysis `ev_e197d6f5fb99b04d23091520c26c74da9fd22a445a8f3a7c791382536fa3cee3`
pins the product 143 renderer from build 2610141010. Its `main.060d6222.js`
SHA-256 is `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
The geometry module 21368 starts at 69815, product module 99171 at 4517189,
and view lookup is at [135016,135272). Layer filtering [5007879,5009356),
the attached-mouse update [5012203,5013844) and default initialization
[5016221,5017265) resolve assignments for an empty export. These are UTF-16
offsets. The main and sideplate actions are also covered by the pinned
middleware export replays above.

Two isolated Chromium runs loaded those modules and ran the renderer's
available views on a profile emitted by the original writer with empty main
and sideplate arrays. Each layer returned 10, 2, 6 and 12 stock rows. A
stored top-view Disable changed only that row. A Second-layer Disable on the
two-button plate changed that slot. For the six- and twelve-button cases,
layer filtering selected the stored HPAD and SPAD IDs while the replayed
layout-0 geometry used KEY IDs. The displayed rows in that projection kept
their defaults. The Rust importer preserves those stored keypad edits using
the panel and input IDs observed in the writer and reader, independently of
how the projected renderer matched them. The identical renderer receipts
have SHA-256 `092578f4618b177b9dc8bcd3bbee9a84132e6ffe4c8f4ca21b9b3b9483affc86`.

The Rust regression checks all 60 stock rows, both sideplate and main
overrides, explicit reset, and reservation of a slot with an unsupported
action. The import remains an unassigned profile. The Naga converter using
an existing device template keeps its overlay behaviour. Physical
application and delivered input require separate verification.

The isolated native X11 desktop preview showed 36 saved keys and 24 button
assignments. The saved editor changed Side 2 of the two-button plate from
Back to Forward on the Second layer. The other 59 assignments matched the
stock reference after a resident restart. Desktop receipt SHA-256
`8a720b0aeeddc65c014e0b7f9a2396e686b0018f67034a5a25d5e0b244850916`.
