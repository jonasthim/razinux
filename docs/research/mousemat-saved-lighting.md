# Mouse mat lighting profile reference

Acquired the current per-product Synapse middleware and renderer manifests on 21 December 2026. Original startup-resolved factories, configuration and export functions were executed twice in isolated Chromium 159.0.8154.112. The REA 6.7.0 configuration projection is `ev_34f6e023a895b7568cdea24cd086633e18127fd831902e09930f581b33931b61`. The replay establishes saved settings contracts with inert hardware boundaries and no physical USB operations.

## Original pinned artifacts

| Product | Name | Middleware version / build | Export chunk SHA-256 | Renderer main SHA-256 |
| --- | --- | --- | --- | --- |
| 3072 | Razer Firefly Hard Edition | 1.0.2 / 2610140918 | `e41b00c1af979cef665283043cbd3d5822d6e57fa8f85bbcd81745fb5aa9d31d` | `ca4f30bf513bd21ee064f9f4642e303e8947abc7ac2c03c1d09004f44d1a7f71` |
| 3073 | Razer Goliathus Chroma | 1.0.0 / 2610140922 | `3664d7187d002a3a50b3d15e7e10313186e5cee39e3007557fedeba02ccee1cf` | `23f4f11c372b42bd9267320bc99983f1b40a9a6454a2700b3924fffffac3cc62` |
| 3074 | Razer Goliathus Extended Chroma | 1.0.0 / 2610140918 | `628d3d69562f74c51be42670a041bd7bf25238f89c0c3d3a5c4e5228bc600611` | `7f6e033f8f92127ee1b55ecae0383511b2c28aedfc4a24ef25e855243dd652bd` |
| 3076 | Razer Firefly V2 | 1.0.0 / 2610140918 | `3b94af78cb346468816b07c98f23db1bc0d8ccbb032840b655229cf2d280dab6` | `5c96c5e34c602b1d256373b32612e9ec2cc5b5a58c32329a9af06ea7bb792f21` |
| 3077 | Razer Strider Chroma | 1.0.0 / 2610140925 | `1efc22ad71802ccdea31c371e883ab89e20cfbab143738c5cc11bf8f24382a49` | `3c1b0766ea24f87928595a59fb1553afaebc865a13d1ff6e1051bec1c98e32da` |
| 3078 | Razer Goliathus Chroma 3XL | 1.0.0 / 2610140924 | `2d7dfa2c474392cdf1b9619d32ade93d0e64c9b20ca353fdb284e949c3533086` | `bde6a05a11928c0ff072db2c0d4e7eda3bf2fac2a8d9fd707e1c03985a998214` |
| 3080 | Razer Firefly V2 Pro | 1.0.0 / 2610140926 | `015331407bd5cefee154c55455159bb9b223a365f75f7410be0c41d5f22ed4ea` | `4e16c200e5fe55b02d790996229543b6bebbe2725de4eaf2e525542020de4cf7` |

The source ranges for the original profile exporter, runner, brightness and effect task functions follow. The middleware ranges use the writer chunk hash above. The selector range uses the renderer main hash.

| Product | Exporter `nn` | Runner | Brightness function | Quick effect function | Selector module and range |
| --- | --- | --- | --- | --- | --- |
| 3072 | `[1624392, 1626073]` | `[1549900, 1550191]` | `['at', [1558893, 1561711]]` | `['Wt', [1601095, 1604710]]` | `8193` `[4269860, 4271660]` |
| 3073 | `[1624402, 1626083]` | `[1549910, 1550201]` | `['at', [1558903, 1561721]]` | `['Wt', [1601105, 1604720]]` | `8193` `[4138371, 4139742]` |
| 3074 | `[1584877, 1586558]` | `[1510420, 1510711]` | `['at', [1519410, 1522227]]` | `['Wt', [1561591, 1565205]]` | `8193` `[4271065, 4272496]` |
| 3076 | `[1624398, 1626079]` | `[1549906, 1550197]` | `['at', [1558899, 1561717]]` | `['Wt', [1601101, 1604716]]` | `8193` `[4271051, 4272485]` |
| 3077 | `[622445, 624117]` | `[548560, 548851]` | `['at', [557460, 560260]]` | `['Kt', [599327, 602915]]` | `8193` `[4286417, 4287890]` |
| 3078 | `[1624410, 1626091]` | `[1549918, 1550209]` | `['at', [1558911, 1561729]]` | `['Wt', [1601113, 1604728]]` | `8193` `[4269679, 4271090]` |
| 3080 | `[1624392, 1626073]` | `[1549900, 1550191]` | `['at', [1558893, 1561711]]` | `['Wt', [1601095, 1604710]]` | `8193` `[4180429, 4181890]` |

## Measured saved behaviour

All seven original selectors support a toggle and a brightness slider spanning 0–100 with increment 1. The original component emitted values 25, 0 and 100 and preserved the last numeric value while disabled. All editions enumerated by each original selector emitted the same supported effect list. The original effect action and reducer were replayed, then the original middleware task and exporter generated 92 changed profile files. The original stock exporter generated seven stock files.

| Product | Stock brightness | Stock effect | Effect IDs | Wave default when selected | Stock export SHA-256 |
| --- | --- | --- | --- | --- | --- |
| 3072 | 100% | 3 | 12, 2, 5, 3, 1, 19, 4 | 12 | `626996c1709217c498d2c8a0bd67d036598881a1e3d916bcea5ae1918508c02f` |
| 3073 | 100% | 3 | 12, 2, 5, 3, 1 | — | `9724b04e193b56cd2a35aae8c455ac72442576b9a2f74a03ac63e28b4f636d43` |
| 3074 | 100% | 3 | 12, 2, 5, 3, 1 | — | `388ff10dbaf4b6c895deaf278ac7b700a07755f92d9710b53dc0b64a660061ef` |
| 3076 | 66% | 3 | 12, 2, 5, 3, 1, 19, 4 | 12 | `30ababd16fbb5eed5530afbba1479918bf2cc7ad6804e6abf3fe428a2c1048cb` |
| 3077 | 66% | 4 | 12, 2, 5, 3, 1, 19, 4 | 12 | `ca1d3d8a003f51846776d3ada12ec50f117d022277e98d49b0677e0ec52bd141` |
| 3078 | 100% | 3 | 12, 2, 5, 3, 1 | — | `2158befe745ba775c808f1dece49969804ebc2f87386cf85a1058d2c9a28d229` |
| 3080 | 66% | 3 | 12, 2, 5, 3, 1, 19, 4 | 2 | `3cb186178c050596bcf15d868fd42568ce2056245a2ff416ec25010e8c6817f6` |

The Strider stock export selects Wave (ID 4) without a direction setting. The selection callback supplies direction 12 only when Wave is selected explicitly. The saved model must retain the unspecified direction in the stock export. The other six stock exports use Spectrum cycling (ID 3). The stock brightness toggle is enabled for every product. The quick-effect IDs are Static 1, Breathing 2, Spectrum cycling 3, Wave 4, Reactive 5, Audio Meter 12 and Tidal 19. Physical effects, LED zones and switch-off timer semantics require independent device validation.

## Native driver static inspection

The pinned vendor driver installers were acquired from the published product manifests. Their x64 driver entry points were inspected through REA using the configured Ghidra provider. Driver entry evidence alone establishes no native report contract.

| Product | Installer SHA-256 | Extracted driver SHA-256 | Entry point | REA evidence |
| --- | --- | --- | --- | --- | --- |
| 3072 | `dcbd328adbe1088d67c64cb26c0dde18f54a4cb26fe24a9bec49264689c94e4b` | `61b7f244fdf519a7c936e5b5d8120dd18c543ff4f2fb51f35572b18e2d0a1e3a` | `0x140006af8` | `ev_5b725ebc81c36df8b8bfbcdd2c2b11b67d5303dc92da9bca58df5b49b4ccf1c4` |
| 3073 | `c3507fa5426db09444125205c5716f9d1fa1938f83359df03daebdf7cea98d9e` | `53ef2739ba3f613c6a6caa0500bce0a67890a3805aeb202a727da339f5f5441c` | `0x1400065b8` | `ev_2fe6d656df844045b46ff01e96b7f5bfb5c627fb3e5c347a59e5f8d2950aebb8` |
| 3074 | `4360683cb4e4f992f1985499fe9e29d45960c8e4bf1d169ec6914024c90160fe` | `05c75dc0ea346734c819db4864335c3bb5614b4b90c7128391ae19c2a7adae4a` | `0x140006af8` | `ev_c40e6ae97deb1578a65d7c07ed2846e8f129742491b2e18cdd3757a5a7a3b3b0` |
| 3076 | `621fc7afaa608019d3973ca5e0554821fc6bbef02d8b817670f0ae4e95c3fc9c` | `262ba38ae6c39ae0acad5020933a9e0e28cbb3e4c6c8f236ae3fa1c5d24b25eb` | `0x140006af8` | `ev_b5a0b930c8d778a2d95ccf6da1af3e03f39f1bc13a61ee4772f8a4051faa2ea6` |
| 3077 | `6b48d2b21df8f0e050b52728ff3c8dd8267aba35a3278c3e72614b985da2923c` | `d6975932c6d37ab0e4ac306fcaafccc27441cfa4b098a7937f2571d28d7d3ad2` | `0x140007ae0` | `ev_ca9153751f14f8f10c4184376fab958f7bf7fe4696d3f9eba050b92da445507b` |
| 3078 | `3d0dda2b4a40a230913bce639f089bba773060ee5e1c13e9586f8610caf8649c` | `ae3894874f76393f253be952e13119dd658cd35eaac40d7ca4919695630b0016` | `0x140007ae0` | `ev_edd4b1253477864c6bd70fc5f0217f5a7016d5f0216b90efbabf81a9a1da4de6` |
| 3080 | `ebc5cec2a120eed6805d1d2779f0cde29aa3fbb40598f2b62b45714222fe82ca` | `c71af85f037eb89edf14ba3a87c3f3bf9b5517ed47cbb5a909515d41466ef140` | `0x140007b80` | `ev_63eedcbbfb3fa56947fe080a448f627199d155b5e292d2d37342cd4ac7e683ef` |

## Retained replay receipts

- `acquisition.json` SHA-256 `4d4da4685eb26876f57eba05c66272914d269f19533d496c4406883220a556e4`.
- `ui-acquisition.json` SHA-256 `ba7d6544645fe9b1cece5e499f30e31782cdbdf08aea760a9a448b867246b4f4`.
- `chunks.json` SHA-256 `7b76c2c2381ab86207c6946c9c9b5d89e9c6b3e051536bbc97a800a32e2205a1`.
- `runtime-configs.json` SHA-256 `811fb1619136b8faeedfe22d8b3f70802b91ca785aba31b318c040d13e7b328a`.
- `mousemat-stock-exports.json` SHA-256 `a46385491e861692f0e0c03be4cb924bbc56193ac5758e9422dad24ecb657bf7`.
- `mousemat-edited-exports.json` SHA-256 `4ab2fa9daa97d7c09b054b7d386634099cafc9da99f01acc965e0499467a61eb`.
- `mousemat-brightness-runtime.json` SHA-256 `b7b0710f40fdfaaacc5aad85ec441892de52ec7af1b71d6293ae03c1a06248ab`.
- `mousemat-quick-effect-options-runtime.json` SHA-256 `1c40b28820a3737a7f1f86863abcd1c13a1bf7f2ee2bb57cd2f8f64d54591149`.
- `mousemat-effect-reducer-runtime.json` SHA-256 `9d4eb8c8b0d5123402f26921d5392cd3408a5ebc068bfe32a77bc4b073be80dd`.
- `driver-entry-evidence.json` SHA-256 `6299a8a27145bae62f8922ea15a7f45b6fb7c11bc3d62bce763a4c91110cc252`.
- `writers.json` SHA-256 `fbf79531292b08d2aefd6ebdf9ba5ca23dec3bf57165b66806b95971c609e47e`.

These observations concern original per-product modules replayed outside the running Windows Synapse shell. Live Windows renderer loading, physical mouse mat USB transactions, firmware behaviour and Linux application remain unverified.

## Rust validation

The seven original stock exports and all 92 edited exports are regression
fixtures. The tests compare the imported values to the observed defaults and
callbacks, edit the local workspace with the imported values and verify
serialization and profile export after every change. They reject invalid
brightness, unsupported effects and conflicts. The CLI prepared the original
Strider stock file with the 66% brightness and `UnconfiguredWave` selection.
Formatting, workspace Clippy and all workspace tests passed. Custom effect
parameter callbacks, the desktop editor and physical application are tracked
in the following milestones.

## Custom effects and desktop editing

The original renderer's effect component selection was inspected for every
product using the pinned renderer main SHA-256 above. The original component
callbacks, parent update method and effect reducer were replayed twice in
isolated Chromium for each declared edition. All editions of a given model
produced identical effect broadcasts. The callback ranges below identify the
selected component constructor (or complete function for Tidal) in the
original renderer.

| Product | Static | Breathing | Reactive | Audio | Wave | Tidal |
| --- | --- | --- | --- | --- | --- | --- |
| 3072 | `Ge` `[75992, 76517]` | `te` `[68789, 69286]` | `Ue` `[74380, 75251]` | `IE` `[96529, 97939]` | `Xe` `[81233, 82743]` | `LE` `[100814, 102431]` |
| 3073 | `FS` `[4619470, 4619998]` | `IS` `[4612246, 4612743]` | `vS` `[4617842, 4618722]` | `lR` `[4640068, 4641488]` | — | — |
| 3074 | `Ge` `[76220, 76745]` | `te` `[69017, 69514]` | `Ue` `[74608, 75479]` | `IE` `[96757, 98167]` | — | — |
| 3076 | `he` `[75980, 76505]` | `_e` `[68777, 69274]` | `me` `[74368, 75239]` | `TE` `[96517, 97927]` | `xe` `[81221, 82731]` | `DE` `[100802, 102419]` |
| 3077 | `Ge` `[78360, 78885]` | `te` `[71157, 71654]` | `Ue` `[76748, 77619]` | `IE` `[98897, 100307]` | `Xe` `[83601, 85111]` | `LE` `[103182, 104799]` |
| 3078 | `He` `[86568, 87093]` | `ie` `[79365, 79862]` | `he` `[84956, 85827]` | `OE` `[107105, 108515]` | — | — |
| 3080 | `Ge` `[4249327, 4249852]` | `te` `[4242124, 4242621]` | `Ue` `[4247715, 4248586]` | `OE` `[4269864, 4271274]` | `Xe` `[4254568, 4256078]` | `LE` `[4274149, 4275766]` |

The callbacks changed static and reactive colours, both breathing colours and
random mode, reactive duration values 1 and 3, audio gain values 0.25, 1.75 and
4, the two supported Wave directions, and Tidal colours, random mode and
inward/outward direction. The original audio gain control declares a 0.25–4
range with 0.25 increments. Its callback omits the stock colour field on a
gain edit. The original middleware task and exporter replayed each of the 105
changed effect messages with inert hardware boundaries and produced matching
profile files twice. No device tasks or external requests were admitted.

- Selected component ranges and hashes receipt `3ad2fab12b2b5e0d440adbcea3c217389da0b5bd93e0f77a311de6f6fca57889`.
- Original parameter callback and reducer replay receipt `9b184127cdbb2f028a91dc8a076964609dd84a814267588f7871b63a5dc841f8`.
- Original middleware custom-effect export receipt `506ac2fff2783e1aa979f45a5c4049c84199263ff4848df40ba90697a53432e0`.

The Rust desktop uses the existing Lighting cards and profile dock. It opens
measured stock profiles, supports the original Synapse 4 exports through the
profile import dialog and edits unbound settings. The unconfigured stock
Strider Wave displays its unspecified direction until a user explicitly
selects Wave or another effect. The slider retains the independent brightness
switch. Hardware application and preview remain unavailable.

Formatting, workspace Clippy and all workspace tests passed for the desktop
milestone. The new GUI regression creates all seven stock presets and
exercises the Strider direction, independent brightness switch, discard,
profile save and disabled hardware application. An isolated 1280 × 800 X11
trial using the compiled Rust desktop and resident binaries created a Strider
profile, selected the Wave direction, discarded the draft, saved a new
selection and verified the stored workspace after restarting the resident.
The receipt SHA-256 is `0fdc38c410ac9c6233fdf4b32ce3dc30a5d30e03ef9f810f8e51e6c684047e9b`.
The original handoff supplies no mouse mat artwork; the shared stage displays
its saved-settings and unavailable-preview caption.

## Gear profile selection

The [recovered USB identity classifier](device-catalog.md#recovered-usb-model-classification)
associates the following seven direct USB product IDs with their original
catalogue products. Gear checks the observed connection handle again before
selecting a unique active or saved profile, or opening the measured stock
preset in New profile. The selection refers to a local profile. No device
setting is applied through the Gear connection.

| USB product ID | Catalogue product | Model |
| --- | --- | --- |
| `0c00` | 3072 | Firefly Hard Edition |
| `0c01` | 3073 | Goliathus Chroma |
| `0c02` | 3074 | Goliathus Extended Chroma |
| `0c04` | 3076 | Firefly V2 |
| `0c05` | 3077 | Strider Chroma |
| `0c06` | 3078 | Goliathus Chroma 3XL |
| `0c08` | 3080 | Firefly V2 Pro |

The local formatting, Clippy and workspace tests passed. An isolated 1280 × 800
X11 trial with a synthetic catalogue USB observation opened the Strider stock
preset from Gear, edited and saved the Wave direction, reopened that same
saved profile from Gear and verified persistence after restarting the resident.
The trial used no physical device. Receipt SHA-256 `811488acc025a404b7f3f734169cde56862af3bf80125eb1c5ceea924c741cb0`.

## Display-triggered switch-off

The same pinned renderer and middleware chunk hashes in the preceding tables
identify the source of the display-sleep preference. REA 6.7.0 analysed a
source-range projection of the original component, reducer and task writer
as evidence `ev_89e01c49d8531bb43a40fbbd75dc052b015d4d4ee464b3fc4c0e363476cbb046`.
The original class is connected to the active brightness and switch-off
reducers and appears in each model's Lighting panel. The projection retains
the original component, reducer case and writer body with their exact ranges.

| Product | Component range | Reducer case range | Writer range |
| --- | --- | --- | --- |
| 3072 | `[138839, 139536]` | `[4470628, 4471136]` | `ut [1567436, 1569215]` |
| 3073 | `[4685704, 4686403]` | `[4341479, 4341988]` | `ut [1567446, 1569225]` |
| 3074 | `[139067, 139764]` | `[4471906, 4472414]` | `dt [1527949, 1529729]` |
| 3076 | `[138827, 139524]` | `[4471415, 4471923]` | `ut [1567442, 1569221]` |
| 3077 | `[141207, 141904]` | `[4488610, 4489118]` | `dt [565919, 567700]` |
| 3078 | `[149415, 150112]` | `[4470015, 4470523]` | `ut [1567454, 1569233]` |
| 3080 | `[4312063, 4312760]` | `[4497735, 4498243]` | `ut [1567436, 1569215]` |

Two isolated Chromium replays per product invoked the original component's
rendered checkbox callback and reducer without launching the complete
Synapse application. The original checkbox is disabled when brightness is
disabled. When enabled, toggling the display setting reverses
`isDisplayOn` and preserves `isIdleEnabled` and `idleMinutes`.
The replay also supplied an artificial existing idle setting of true and 13
minutes to confirm that the callback preserves those fields. This is a
preservation observation. A configurable idle timer has not been established
for these products. The original writer and exporter processed the resulting
messages twice with inert Windows listener interfaces and generated fourteen
matching exported files. The stock setting is display false, idle false,
one minute for all seven products.

- Original source projection SHA-256 `a5ddf9bae80cb1c68c7e2f013d12a5214dcd31fa0bc2fe1c81bb93b958cbf80a`.
- Component and reducer replay receipt SHA-256 `b6d6246b6ae1fa9dbf8b9253379879cb5845540ef23d697950edd71a0d5733b3`.
- Writer and export replay receipt SHA-256 `2c5f304767aaa0fd308c2445aa37918b88641ffa97634a6db49ea79a8f7dba97`.

The Rust saved profile stores the three fields and allows a user to edit
the display preference in the existing Lighting panel while brightness is
enabled. Workspace edit validation retains the accompanying idle fields.
Physical light switching, Windows system-event behaviour and Linux display
power integration remain unverified. The origin of the checkbox field does
not establish that a specific firmware supports a native switch-off timer.

The Rust workspace passed formatting, Clippy and all workspace tests. An
isolated 1280 × 800 X11 trial created the stock Strider profile, changed the
display setting, discarded the draft, repeated the change, saved it and
verified the persisted setting after resident restart. The receipt SHA-256
is `0f989d7848d422a0d61f3ac96f294d240551baebd80659800c1ae60619c6f71f`. Physical devices were excluded from the trial.
