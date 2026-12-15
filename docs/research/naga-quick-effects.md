# Naga Pro Quick Effects and the Lighting Engine

The pinned wired Naga Quick Effects route persists a software profile
selection. A separate Lighting Engine consumes that selection, prepares the
device for a stream of custom frames and creates the requested host effect.
The [firmware effect diagnostic](naga-effects.md) reads firmware state. Its
replies alone cannot verify the selected host effect.

## Reference identities

The [product 143 UI and middleware](naga-pro-reference.md) are version
1.0.0, builds 2610141010 and 2611161215 respectively.

| Artifact | SHA-256 | REA evidence |
| --- | --- | --- |
| UI `main.060d6222.js` | `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` | `ev_ac21641737d4c48b179b849133c34e6dfe6b7bfd962acd71c3a313b346703691` |
| Middleware `7846.f61ac09d901526264e32.js` | `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | `ev_cd93de6c013ef5f8d8dcdd2e818a7aa0c8c16b10b599b6b349cdfdb35a728010` |
| Lighting Engine `main.501f0f6f.js` | `e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522` | `ev_16734fc6174372d9c2d3a8f667387ab2b083b82c940b4bb4e6b0ced5ebeef332` |

The installed reference logged requests for the Lighting Engine chunk and
`DeviceManifest_144_0.json` after launching Chroma. The official entry point
still names that chunk and identifies version 0.0.353, build 2610290805,
commit `4f2d6fa8058525b8bb339dfa17e8e40261b3d806`. The current downloads
pin the bytes analysed here. The old route log establishes which URLs were
requested. Installed bytes and the loaded wired manifest still need
runtime confirmation. [Razer Lighting Engine](https://apps.razer.com/synapse/lighting-engine/)

The wired manifest `DeviceManifest_143_0.json` (SHA-256
`3cb6ae4a028d62c53247f11140cd70929d08006f083b25d31fb98a16c74036c9`)
declares `rzDevice25` on interface 0. The receiver manifest (SHA-256
`1bdb5c1f0ab4fa699724debb670ca4cc23063da08ad6fe4bc069eb11d6a74d2d`)
declares `rzDevice25DualLinkMouse`. Their default LED configurations list
render regions 4, 1 and 17. Linux reported firmware regions 1, 4 and 5 on
the wired device. A mapping between render region 17 and a physical output
still requires direct measurement.

## Recovered path

The ranges below are end-exclusive UTF-16 offsets in the named chunks.

| Layer | Function or range | Recovered behaviour |
| --- | --- | --- |
| UI | `DeviceInfo` [4535582,4536683), `ls` [4875351,4875587), and `SET_SELECTED_EFFECT` within `RE` [4609499,4616061) | Emits `ON_SET_EFFECTS` with the selected effect and its parameters. The separate `ON_SET_HARDWARE_EFFECT` branch requires a flag absent from the pinned Naga UI model. |
| Product middleware | `ON_SET_EFFECTS` [1749421,1749993), worker `xt` [598385,601973), and persistence `k` [1350921,1351678) | Updates the active software profile's Quick Effects state, saves it and reports task completion. The explicit hardware event has a separate handler. |
| Lighting Engine | Profile storage handler [838370,844124), `applyRegionQuickEffect` [817138,819354), and `syncHWEffect` [819355,820457) | Reads Quick Effects from the active profile and selects the host or hardware path using device configuration and power state. |
| Lighting Engine | `applyCustomQuickEffect` [857316,862423) and colour converter [1071071,1074816) | The normal software branch requests mode 3/0, configures effect 8 at profile 0 and region 0 for custom frames, and creates a host effect. This path can also change the advanced engine state. |
| Native API bridge | Effect creation [1423317,1425927), `AddEffect` [308292,308972), `RzLightingAPI` [302184,302989) | Uses action 33 with engine-specific effect IDs and parameters. Converts RGB to the API's BGR order. |
| Lighting Engine teardown | `configureDevicesDefaultData` [870364,872584), default mode/effect encoders [506605,507174) | Prepares device-default reports using the manifest's effect-on-exit policy. |

REA and Ghidra 12.1.4 decompiled `RzLightingApi` at `0x180033490`,
its request helper at `0x180033600` and its response helper at
`0x180033300` in the archived Windows
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.
Evidence IDs `ev_7fa6ffcdb738b373bd53e506f4ba44d149f27e626ebdca533e35347e164a4a0f`,
`ev_2db82eba7b6765be1dca4e58aade30431ea35cb8b0a74e20396810bf3c352457` and
`ev_2225b7aa94eec22682849aae1ee760adfbe5b0ebafe93a5cba293fb6471cb8e1`.
The request helper includes Windows COM initialisation and calls a dispatch
routine at `0x18001fd90`. That routine selects a handler from the incoming
`Action` field. Action 33 reaches `0x180021ac0`. The dimension queries
20 and 21 reach `0x180021740` and `0x180021900`.
Dispatcher evidence ID
`ev_89f435849d1a16a4b69533c3085978b57dc24b7190363efd6af7eaebb5ebbc73`.
The response helper allocates and copies the result into an output buffer.
The [frame transport trace](naga-lighting-frames.md) follows the renderer
output into the AppEngine USB actions and the Windows native row translator.
Native rendering and physical frame scheduling still require runtime evidence.

## Offline runtime findings

Chromium 158.0.8127.107 executed the exact pinned UI action, reducer,
middleware event handler and profile setter against synthetic storage.
Choosing Static with fixture colour `#2468ac` emitted one
`ON_SET_EFFECTS` event and saved the selected profile. The other profile
remained unchanged. The replay captured task completion at the storage
boundary.

A second replay drove the pinned Lighting Engine with the wired manifest,
using synthetic HID calls, native handles and API responses. All six
Naga Quick Effects requested mode 3/0 and profile 0, region 0, effect 8
before adding the host effect.

| Quick Effect | UI ID | Host effect ID from action 33 |
| --- | --- | --- |
| Static | 1 | 6 |
| Breathing | 2 | 5 |
| Spectrum Cycling | 3 | 4 |
| Reactive | 5 | 3 |
| Audio Meter | 12 | 12 |
| Tidal | 19 | 19 |

Static reached the native boundary with colour `0xAC6824`. Tidal requested
columns and rows through actions 21 and 20 before adding its effect. For
the synthetic 21-column, 9-row reply its centre was column 10, row 4.
Native rendering, audio input, timing and emitted light were outside the
replay.

When the simulated mode write threw an error, the Lighting Engine skipped
the custom-frame setup request and still created and enabled the host
effect. Completion at the host API therefore leaves device readiness
unconfirmed.

For the wired manifest, teardown prepared two 90-byte frames. The first
used class 0, command 4, payload `00 00` to restore mode 0/0. The second
used class `0f`, command `02`, payload `01 00 03 00 00 00` to select
Spectrum in profile 1, region 0. The fallback came from the manifest.
The replay generated reports in memory. Firmware acknowledgements and
actual restoration remain unverified.

## Import the saved software effect

REA 6.7.0 analysed a pinned projection of the product UI selectors, widget
handlers, middleware persistence and export, and profile reader. The projection
evidence ID is
`ev_05c181d156a4ad613d3abf0c2b8b82eb86ae67315647b221400cc87678caad82`.
The original source spans below use end-exclusive UTF-16 offsets.

| Behaviour | Pinned source |
| --- | --- |
| Effect defaults and selection | Product UI `si` [47284,47850) and `XS` selector [5120258,5120937) |
| Editable settings | Product UI `JA` Static [5098962,5099490), `MA` Breathing [5091656,5092826), `qA` Reactive [5097287,5098950), `GS` Audio [5113252,5114674), and `wS` Tidal [5117580,5119211) |
| Export | Product middleware task `nn` [621503,623175) |
| Read | Profiles UI `6360.49064bb7.chunk.js` instance `Ra` [180785,181823), SHA-256 `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` |

Chromium 158.0.8127.107 ran the original selectors, control handlers, reducer,
middleware event and writer, export task and profile reader. The replay used
synthetic profiles and storage, with no network requests or physical devices.
All twelve records produced identical Quick Effects in stored state, decoded
export and the profile reader. The untouched record started and ended with
`selectedEffectId: 3` alone. Two runs produced byte-identical receipts and
exports.

| Selection | What the profile round trip established |
| --- | --- |
| Static (1) | One RGB colour survived. |
| Breathing (2) | Both colour entries and the random flag survived. The vendor saved a blank second colour as `no-color`, distinct from an RGB colour. |
| Spectrum (3) | An untouched default omitted the settings object. Selecting the effect wrote an empty settings object. |
| Reactive (5) | RGB and duration choices survived. The control exposes 1–3. The export held 1 and 3, and the storage receipt also held the default 2. |
| Audio (12) | The default saved colour and gain. Choosing gain 1.75 saved gain alone. The quarter-step range 0.25–4 comes from the control, and Razinux stores gain as an integer number of quarter steps. |
| Tidal (19) | Both colours, random flag and direction survived. The direction control uses 0 for inward and 1 for outward. |

The Naga Pro unbound-profile importer keeps the selected software effect with
the portable profile and the saved workspace. Unsupported selections, unknown
parameters and unsupported scopes leave the independent settings import intact.
A nested `effectId` is checked against the outer selection when present. The
import maps the observed region-zero scope and absent or false global flag.
Those checks define the import scope. The saved effect stays separate from
firmware lighting registers and the existing device application path. Live
output and rendering equivalence remain open.

The replay fixture is
`crates/razinux/tests/fixtures/naga-quick-effects.synapse4`, SHA-256
`502ac43cf17128893eb79bfb965c8400af2e845ea07d9996b11b3308015061e9`.
Private evidence in `naga-saved-quick-effects.tZ77xqTl` includes the REA
provider audit, closed session and expanded replay receipt SHA-256
`af3745eb67f43a0743c237e8c2a29e8dd731a0391a310cc07f7d5ffb21091fdc`.

## Edit the saved software effect

From **Profiles → Edit saved settings → Lighting**, a Naga Pro profile with
a mapped effect can select Static, Breathing, Spectrum, Reactive, Audio
or Tidal. The chooser uses the pinned product's selections and defaults.
New Naga Pro presets start with Spectrum, as in the untouched export.
Colour fields preserve blank as a distinct choice where the vendor allows
it. Reactive uses the three ordinal durations, Tidal has an inward and
outward direction, and changing Audio gain clears the optional saved
colour as observed in the product writer.

The same original `XS` selector and selected-effect reducer were replayed
with a Static → Spectrum → Static sequence. The first Static selection
used the factory default, and returning to Static restored the changed
colour from the renderer's effect cache. Both repeated runs produced
receipt SHA-256
`85033257cd93404e01376bd403fc7150a541e32bd5a3d9c2b20c40accfb225fb`.
Razinux keeps this scratch state while the profile has a draft. Saving
commits only the selected effect with the other edited settings. Discard
restores the saved fields. The workspace checks the original saved values
before it accepts the edit.

The saved editor reuses the handoff's effect tiles, swatches, hex field
and brightness controls. It adds labelled controls for mapped settings
specific to the selected effect and scrolls inside the card when needed.
The stage shows a representative colour for applicable selections.
Live preview, physical rendering and device application remain open.

The native Linux desktop ran with devices disabled and no hidraw nodes.
It imported a Static selection, verified that a draft colour survived
switching effects, and verified that Discard restored the saved colour.
It saved each of the six selections through the dock, including a changed
Reactive duration, Audio gain, and Tidal colours and direction. The
workspace generation stayed unchanged until Save to profile. A fresh
resident reopened the exact final workspace. Desktop receipt SHA-256
`c578d668c366647cf5a24baeac4382e3511550a06bff611e8deb760036545484`.


## Physical validation boundary

A wired reference capture needs the loaded UI, product middleware, Lighting
Engine and manifest identities, plus the active native DLL paths and hashes.
Record baseline mode, brightness and effect observations on the same wired
connection before touching a control. Capture the selected profile change,
owner transitions, USB frames and observed colour during one reversible
Static change. Capture the exit reports and recheck input, operating mode,
original profile and emitted light after cleanup. This experiment separates
actual rendering from profile-save completion and identifies the relationship
between firmware and render regions. No physical setting changed during
the offline experiments.

Private evidence in `naga-wired-quick-effect-reference-current` includes
these receipts.

| Receipt | SHA-256 |
| --- | --- |
| Current official engine acquisition | `014faa7e9b8c6db81137c63911edfa33d37adab95ef1494bd478d44f58d4b6d5` |
| UI and middleware replay | `814e6fda5390c99d3754a67d4ccd4473711c478c479994ac14854136324f39a3` |
| Lighting Engine replay and teardown frames | `abd8710172330f675a08296b4b8d2fe386dd712e54ebc8944eadc0f9676606c7` |
