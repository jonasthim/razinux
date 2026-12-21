# Razinux

An independent, open-source Razer peripheral manager for Linux, written in Rust.
Razinux targets full Synapse 4 compatibility. **Physical device controls are
still in development.** See the [compatibility ledger](docs/parity.md) for
coverage and remaining work.

The desktop interface, resident service and device protocols are implemented in
Rust. Reference investigation uses REA and isolated Synapse middleware replay.
Release packages contain compiled Rust executables.

[Product page](https://razinux.thim.dev/)

![Razinux Gear showing the wired Naga Pro's five observed sensitivity stages](docs/images/development/wired-naga-sensitivity.png)

Discovery automatically loads all mapped native settings for eligible connected mice in the background.
Performance, Buttons, Lighting and Device share the cached readbacks.
**Gear → Configure → Performance** displays the wired Naga Pro’s observed sensitivity
stages and stored polling rate. The wired mouse shown here returned five
rows from 400 to 6400 DPI on firmware 2.1. The receiver offers sensitivity
readback from Gear.
[Hardware observations](docs/research/naga-read-state.md)

**Gear → Configure → Buttons** automatically shows the five mapped top
buttons and all twelve side assignments on the measured Naga Pro with the
twelve-button plate, over cable or a linked USB receiver. The cabled
six-button plate also shows its six side assignments. The Base layer and
Second layer views display the requested mode and the mode reported by the mouse.

In 0.1.1, the cabled Naga Pro six-button plate can change a supported
Base-layer side assignment from one plain keyboard key to another in
**Gear → Configure → Buttons**. Use **Apply to device** to write the change
and **Discard** to restore the previous assignment after verification.
The measured configuration is firmware `2.1.0.0` with onboard slot 1 active.
[Button assignment evidence](docs/research/naga-button-assignment.md)

On the measured wired Naga Pro, **Gear → Configure → Performance**
automatically loads the sensitivity stages and enables coupled DPI editing
for the active stage.
**Apply to device** confirms both axes and all five stages by reading them
back from the mouse. [DPI evidence](docs/research/naga-read-state.md#physical-linux-edit-and-restoration)

**Lighting** automatically loads the wheel effect and enables **Off** and **Static** with a
custom RGB colour on the measured wired Naga Pro with the six-button
plate. Use **Apply to device** to send the draft. With Static `#2468AC`
applied and the verified 75% baseline, the automatic brightness read also enables
a 50% wheel setting and restoration to 75%. Both changes were exercised
physically. Stored brightness readback remains available for both measured
wired plates and the twelve-button plate through the linked receiver.
[Wheel lighting evidence](docs/research/naga-effects.md#traced-repeat-on-wired-firmware-2100) · [Lighting readback](docs/research/naga-lighting.md)

## What you can use today

The [0.1.159 release](docs/releases/v0.1.159.md) opens measured saved Lighting profiles for seven mouse mat models directly from Gear, including brightness, quick effects and display-sleep preferences. Physical mouse mat settings remain in development. Twenty-one packaged desktop scenarios, the AppImage upgrade, the AUR recipe and all ten public downloads were verified.

The [0.1.155 release](docs/releases/v0.1.155.md) adds saved profile routing from Gear for 70 mouse catalogue variants across 98 recovered USB IDs and twelve analogue keyboard models across 13 recovered USB IDs. All eighteen packaged desktop scenarios, the AUR rebuild, the AppImage upgrade and ten public downloads were verified. The [0.1.152 release](docs/releases/v0.1.152.md) automatically loads available settings on Gear and device pages. Seventeen packaged desktop scenarios, the AppImage upgrade, the AUR rebuild and all ten published downloads were verified. The [0.1.148 release](docs/releases/v0.1.148.md) expands USB identity discovery to 395 recovered IDs and adds saved audio controls and selected-sink stereo EQ for BlackShark V2 Pro. All ten published packages matched the accepted build. The [0.1.143 release](docs/releases/v0.1.143.md) adds USB Gear discovery for seven measured saved audio models and native BlackShark V2 Pro driver reference import, with thirteen packaged desktop scenarios and isolated playback routes verified. Physical audio validation remains in development. The [0.1.141 release](docs/releases/v0.1.141.md) consolidates five milestones with measured stock profiles for twenty headsets and speakers, saved Leviathan playback EQ and centre focus converted to native targets, official driver reference import, and desktop selected-sink stereo playback control. Physical audio device validation and spatial rendering remain in development. The [0.1.136 release](docs/releases/v0.1.136.md) consolidates seven milestones with the independently verified Leviathan V2 48 kHz stereo signal path, including non-flat equalisation and centre focus in foreground and resident selected-sink PipeWire routes. Physical speaker and spatial rendering remain in development. The 0.1.129 release adds saved centre focus for both Leviathan V2 variants and the independently verified Rust dialogue-enhancement filter. Physical speaker rendering remains in development. The 0.1.127 release consolidates five milestones with saved subwoofer levels and corrected device classification for Nommo V2 Pro and V2, their reconstructed subwoofer report codec, and saved playback EQ and spatial audio for both Leviathan V2 products. The 0.1.122 release consolidates eight milestones with saved playback EQ and spatial audio for all three Nommo V2 speakers, including the V2 X coupled EQ behaviour, and reconstructed Barracuda X Chroma sidetone, playback EQ, brightness, Chroma frame, battery and charging report codecs. The 0.1.114 release consolidates five milestones with saved ambient noise reduction and spatial audio for both Barracuda Pro and both Barracuda 2.4 variants, saved spatial audio for Barracuda V2 Pro, and saved microphone volume and sidetone for Barracuda X Chroma. The 0.1.109 release consolidates five milestones with saved microphone enhancements and sidetone on Barracuda V2 Pro, independent playback enhancements, microphone equaliser banks, volume and sidetone on both Barracuda Pro and both Barracuda 2.4 variants. The 0.1.104 release consolidates five milestones with saved playback EQ for six Barracuda product variants, including model-specific banks and gain ranges, and saved exclusive playback enhancements on Barracuda V2 Pro. The 0.1.99 release consolidates five milestones with saved playback and microphone EQ, playback enhancements, sidetone and microphone enhancements for Kraken V3 HyperSense, Kraken V3 and Kraken Kitty V2 Pro, and the reconstructed BlackShark V3 Pro ANC control packet codec. The 0.1.94 release consolidates five milestones with saved microphone EQ for both BlackShark V2 Pro generations, saved exclusive playback and microphone enhancements and game/chat balance for all six BlackShark V3 and V3 Pro variants, and reconstructed sidetone and microphone EQ packets. The 0.1.89 release consolidates five milestones with saved Huntsman V3 Tenkeyless custom Game mode combinations, the reconstructed keyboard Game mode packet codec and saved playback and microphone enhancements for both BlackShark V2 Pro generations. The 0.1.84 release consolidates five milestones with saved lighting and Game mode preferences for eleven analogue keyboards, including model-specific quick effect lists and the Huntsman V3 Tenkeyless Alt+Space option. The 0.1.79 release consolidates five milestones adding saved analogue key editors for Reclusa Mini 65%, Huntsman V3 Pro Tenkeyless and Low-Profile Tenkeyless 8KHz, and Huntsman V2 Analog with model-specific Rapid Trigger. The 0.1.74 release consolidates three milestones adding saved analogue key editors to seven Huntsman keyboards and saved lighting to three additional keyboards. The 0.1.71 release consolidates six milestones covering twelve additional keyboard products, including saved ordinary keys, Game mode and model-specific Lighting where measured. The 0.1.65 release adds saved ordinary keys, Game mode and model-specific Lighting for eleven keyboard products. The 0.1.57 release consolidates saved device-level settings for both Pro Click V2 models and saved ordinary keys, Game mode and model-specific Lighting for twelve keyboard products. The 0.1.50 release consolidates saved Lighting for twenty-two more mouse products. The 0.1.43 release consolidates the saved Buttons editors for twenty-five additional mice. The 0.1.41 release consolidates development milestones 0.1.38–0.1.40 with saved Performance for thirty additional mouse products. The 0.1.37 release consolidates development milestones 0.1.34–0.1.36 for nine older wired mouse variants. The preceding 0.1.33 release consolidated milestones 0.1.19–0.1.32. The linked notes retain each milestone’s validation scope.

| Version | Desktop | Device diagnostics |
| --- | --- | --- |
| [0.1.165](docs/releases/v0.1.165.md) | Read all mapped mouse settings on discovery and share them across device pages. | Read-only IPC replay and receiver eligibility checks. |
| [0.1.164](docs/releases/v0.1.164.md) | Saved mouse mat Lighting editor. | Native-matched Tidal rendering for four layouts; physical delivery pending. |
| [0.1.163](docs/releases/v0.1.163.md) | Saved mouse mat Lighting editor. | Recovered host lighting activation and catalogue default exit reports; physical delivery pending. |
| [0.1.162](docs/releases/v0.1.162.md) | Saved mouse mat Lighting editor. | Native-matched Static, Breathing and Spectrum host renderer; physical delivery pending. |
| [0.1.161](docs/releases/v0.1.161.md) | Saved mouse mat Lighting editor. | Original layout and native frame report encoding for seven mat models; physical delivery pending. |
| [0.1.160](docs/releases/v0.1.160.md) | Saved mouse mat lighting remains available. | Reconstructed legacy and Chroma brightness reports for all seven models; physical delivery pending. |
| [0.1.159](docs/releases/v0.1.159.md) | Save the display-sleep lighting preference for seven mouse mats. | Fourteen original edited profile exports; physical system-event handling pending. |
| [0.1.158](docs/releases/v0.1.158.md) | Open existing saved mouse mat lighting profiles or create a measured preset from Gear. | Seven recovered USB identities; physical application pending. |
| [0.1.157](docs/releases/v0.1.157.md) | Create, import and edit saved mouse mat lighting in the desktop. | Seven models, 105 original custom effect exports; physical settings remain pending. |
| [0.1.156](docs/releases/v0.1.156.md) | Import and edit saved lighting for seven mouse mats in the Rust workspace. | 99 original profile exports; desktop editor and hardware application pending. |
| [0.1.155](docs/releases/v0.1.155.md) | Open existing saved analogue keyboard profiles or create measured defaults directly from Gear for twelve additional models. | 13 recovered USB IDs; physical application follows model-specific validation. |
| [0.1.154](docs/releases/v0.1.154.md) | Create editable stock profiles for eleven additional analogue keyboards. | Original stock export replay and Rust import comparison; physical application follows model-specific validation. |
| [0.1.153](docs/releases/v0.1.153.md) | Open existing saved mouse profiles or create measured defaults directly from Gear for 70 catalogue variants. | 98 recovered USB IDs; physical application follows model-specific validation. |
| [0.1.152](docs/releases/v0.1.152.md) | Gear and device pages read available native settings automatically. | Multi-device IPC replay and page readback checks. |
| [0.1.151](docs/releases/v0.1.151.md) | Create editable stock profiles for 66 additional mouse catalogue products without importing a file. | Measured stock exports and Rust import comparison; physical application pending. |
| [0.1.150](docs/releases/v0.1.150.md) | Open existing saved keyboard profiles or create measured defaults directly from Gear for 55 models. | Recovered USB identity mapping and local profile creation; physical application pending. |
| [0.1.149](docs/releases/v0.1.149.md) | Create editable saved defaults for 55 digital keyboards directly in Profiles. | Exact stock exports and Rust import comparison; physical application pending. |
| [0.1.148](docs/releases/v0.1.148.md) | Gear adds reference model and connection metadata for 395 recovered USB IDs across peripheral families. | Exact classifier replay; physical capability verification remains model-specific. |
| [0.1.147](docs/releases/v0.1.147.md) | Gear opens saved controls for all twenty measured stock audio models through twenty-six recovered USB product IDs. | Original USB catalogue classifier verified; physical audio routes pending. |
| [0.1.146](docs/releases/v0.1.146.md) | Gear recognises twelve additional driver-identified USB audio product IDs and opens their measured saved controls. | Twenty-one USB IDs map to eighteen saved audio models; physical application follows measured capabilities. |
| [0.1.145](docs/releases/v0.1.145.md) | Desktop BlackShark V2 Pro (2020 and 2023) saved equaliser curves, headphone reference import, selected stereo USB sink and explicit software EQ application. | Private desktop/service trial verified; physical headsets and firmware EQ application pending. |
| [0.1.144](docs/releases/v0.1.144.md) | Reconstructed BlackShark V2 Pro (2023) hardware playback EQ messages, including preset index, group and ten-band values. | Original middleware packet replay and Rust codec tests; physical transport pending. |
| [0.1.143](docs/releases/v0.1.143.md) | Import the verified BlackShark V2 Pro headphone configuration from either pinned driver installer using the Rust CLI. | The 2020 and 2023 middleware playback routes include different hardware operations. |
| [0.1.142](docs/releases/v0.1.142.md) | Gear groups Razer USB audio playback sinks with the matching HID parent and opens measured saved audio settings for nine driver-identified USB product IDs. | Private desktop/service and Linux metadata verification; physical headset and speaker application pending. |
| [0.1.141](docs/releases/v0.1.141.md) | Retire an idle older resident before using the imported Leviathan speaker reference. | Resident protocol 186. |
| [0.1.140](docs/releases/v0.1.140.md) | Create saved audio profiles from measured stock settings for twenty headsets and speakers without a Synapse import. | Physical device application follows each model’s measured capabilities. |
| [0.1.139](docs/releases/v0.1.139.md) | Desktop Leviathan V2 saved stereo playback device selection, local reference import, Apply to device and Stop processing. | Private desktop/service trial verified; physical speakers and spatial rendering pending. |
| [0.1.138](docs/releases/v0.1.138.md) | Import the verified Leviathan V2 speaker EQ table directly from either pinned official driver installer on Linux. | Desktop import and physical speaker validation pending. |
| [0.1.137](docs/releases/v0.1.137.md) | Verified the saved Leviathan playback preset and centre-focus conversion to native stereo controls. | Desktop application and physical speaker validation pending. |
| [0.1.136](docs/releases/v0.1.136.md) | Verified selected-sink and resident Leviathan stereo EQ and centre-focus routes. | Desktop and physical speaker application pending. |
| [0.1.135](docs/releases/v0.1.135.md) | Verified the non-flat Leviathan stereo EQ and centre-focus LADSPA processor in PipeWire. | Selected-sink control integration and physical speaker application pending. |
| [0.1.134](docs/releases/v0.1.134.md) | Verified non-flat Leviathan V2 stereo EQ and combined centre-focus processing at 48 kHz. | PipeWire integration and physical speaker application pending. |
| [0.1.133](docs/releases/v0.1.133.md) | Resident Leviathan stereo centre-focus route, with isolated playback, stop and recovery verification. | Physical speaker and desktop integration pending. |
| [0.1.132](docs/releases/v0.1.132.md) | Explicit Leviathan stereo centre-focus playback route, verified through WirePlumber and PipeWire. | Physical speaker trial pending. |
| [0.1.131](docs/releases/v0.1.131.md) | Verified the Leviathan stereo LADSPA processor in an isolated PipeWire graph. | Physical device routing pending. |
| [0.1.130](docs/releases/v0.1.130.md) | Verified Leviathan V2 flat-EQ stereo processing with centre focus. | Live PipeWire routing and physical audio application pending. |
| [0.1.129](docs/releases/v0.1.129.md) | Reconstructed and verified Leviathan V2 dialogue filter at 44.1 and 48 kHz. | Full speaker routing and physical audio application pending. |
| [0.1.128](docs/releases/v0.1.128.md) | Saved centre focus for both Leviathan V2 variants. | Physical rendering pending. |
| [0.1.127](docs/releases/v0.1.127.md) | Saved spatial audio for both Leviathan V2 variants with coupled EQ reapplication. | Physical spatial rendering pending. |
| [0.1.126](docs/releases/v0.1.126.md) | Saved playback equaliser for both Leviathan V2 products. | Physical speaker application pending. |
| [0.1.125](docs/releases/v0.1.125.md) | Reconstructed Nommo V2 subwoofer report codec. | Physical transport and readback pending. |
| [0.1.124](docs/releases/v0.1.124.md) | Corrected saved Nommo device classification in the desktop side pane. | Saved audio editor retained. |
| [0.1.123](docs/releases/v0.1.123.md) | Saved subwoofer level for Nommo V2 Pro and Nommo V2. | Physical subwoofer application pending. |
| [0.1.122](docs/releases/v0.1.122.md) | Saved spatial audio for Nommo V2 X with its coupled EQ behaviour. | Physical spatial rendering pending. |
| [0.1.121](docs/releases/v0.1.121.md) | Saved spatial audio for Nommo V2 Pro and Nommo V2. | Physical spatial rendering pending. |
| [0.1.120](docs/releases/v0.1.120.md) | Saved playback EQ for all three Nommo V2 speakers. | Physical routing and application pending. |
| [0.1.119](docs/releases/v0.1.119.md) | Reconstructed Barracuda X Chroma battery and charging status protocol. | Physical routing and readback pending. |
| [0.1.118](docs/releases/v0.1.118.md) | Reconstructed Barracuda X Chroma single-row RGB frame protocol. | Physical routing and application pending. |
| [0.1.117](docs/releases/v0.1.117.md) | Reconstructed Barracuda X Chroma brightness protocol over the full range. | Physical routing and application pending. |
| [0.1.116](docs/releases/v0.1.116.md) | Reconstructed Barracuda X Chroma firmware playback EQ protocol. | Physical routing and application pending. |
| [0.1.115](docs/releases/v0.1.115.md) | Reconstructed Barracuda X Chroma sidetone protocol. | Direct and receiver packet codec; physical application pending. |
| [0.1.114](docs/releases/v0.1.114.md) | Saved microphone volume and sidetone for Barracuda X Chroma. | Physical device application remains pending. |
| [0.1.113](docs/releases/v0.1.113.md) | Saved spatial audio for both Barracuda 2.4 variants, preserving the imported mode. | Physical spatial rendering remains pending. |
| [0.1.112](docs/releases/v0.1.112.md) | Saved spatial audio for both Barracuda Pro variants. | Physical spatial rendering remains pending. |
| [0.1.111](docs/releases/v0.1.111.md) | Saved spatial audio choice for Barracuda V2 Pro. | Physical spatial rendering remains pending. |
| [0.1.110](docs/releases/v0.1.110.md) | Saved ambient noise reduction for both Barracuda Pro and 2.4 variants, with variant-specific choices and preserved aliases. | Physical DSP application remains pending. |
| [0.1.109](docs/releases/v0.1.109.md) | Saved microphone volume and sidetone for both original and updated Barracuda Pro and 2.4 variants. | Physical device application remains pending. |
| [0.1.108](docs/releases/v0.1.108.md) | Saved microphone EQ on both Barracuda Pro and both 2.4 variants, with variant-specific ranges. | Physical DSP application remains pending. |
| [0.1.107](docs/releases/v0.1.107.md) | Saved independent playback enhancements for both Barracuda 2.4 variants, including their initially omitted voice clarity. | Physical DSP application remains pending. |
| [0.1.106](docs/releases/v0.1.106.md) | Saved independent playback enhancements for both Barracuda Pro variants. | Physical DSP application remains pending. |
| [0.1.105](docs/releases/v0.1.105.md) | Saved microphone enhancements, sensitivity and 0–15 sidetone for Barracuda V2 Pro. | Physical microphone and DSP application remain pending. |
| [0.1.104](docs/releases/v0.1.104.md) | Saved playback enhancements for Barracuda V2 Pro with mutually exclusive effects. | Physical DSP application remains pending. |
| [0.1.103](docs/releases/v0.1.103.md) | Saved playback EQ for Barracuda V2 Pro, including its distinct four-preset bank. | Physical routing and application remain pending. |
| [0.1.102](docs/releases/v0.1.102.md) | Saved standard and esports playback EQ for the updated Barracuda Pro and Barracuda 2.4. | Physical audio endpoint routing and application remain pending. |
| [0.1.101](docs/releases/v0.1.101.md) | Saved playback EQ for Barracuda V2 X, with its Default preset and ±6 dB range. | Physical routing and application remain pending. |
| [0.1.100](docs/releases/v0.1.100.md) | Saved standard and esports playback EQ for Barracuda Pro and Barracuda 2.4. | Physical audio endpoint routing and application remain pending. |
| [0.1.99](docs/releases/v0.1.99.md) | Saved microphone EQ presets and custom bands for three Kraken V3 family headsets. | Physical DSP and endpoint application remain pending. |
| [0.1.98](docs/releases/v0.1.98.md) | Saved sidetone and three independent microphone enhancements for three Kraken V3 family headsets. | Physical DSP and endpoint application remain pending. |
| [0.1.97](docs/releases/v0.1.97.md) | Saved independent playback enhancements for three Kraken V3 family headsets. | Physical DSP and endpoint application remain pending. |
| [0.1.96](docs/releases/v0.1.96.md) | Saved standard and esports playback EQ for Kraken V3 HyperSense, V3 and Kitty V2 Pro. | Physical audio endpoint routing and application remain pending. |
| [0.1.95](docs/releases/v0.1.95.md) | Reconstructed BlackShark V3 Pro ANC control packet codec. | Physical ANC application and device routing remain pending. |
| [0.1.94](docs/releases/v0.1.94.md) | Saved game/chat balance and reconstructed balance packets for six BlackShark V3 variants. | Physical device application and routing remain pending. |
| [0.1.93](docs/releases/v0.1.93.md) | Reconstructed BlackShark V3 sidetone and microphone equaliser packet codec for six products. | Physical device admission, routing and controls remain pending. |
| [0.1.92](docs/releases/v0.1.92.md) | Saved exclusive microphone normalisation, voice clarity, ambient noise reduction and sensitivity for six BlackShark V3 variants. | Other audio controls and physical DSP remain pending. |
| [0.1.91](docs/releases/v0.1.91.md) | Saved exclusive playback enhancements for six BlackShark V3 and V3 Pro variants. | Additional audio controls and physical endpoint application remain pending. |
| [0.1.90](docs/releases/v0.1.90.md) | Saved microphone equaliser presets and custom bands for both BlackShark V2 Pro generations. | Physical DSP and endpoint application remain pending. |
| [0.1.89](docs/releases/v0.1.89.md) | Saved sidetone and three independent microphone enhancements for both BlackShark V2 Pro generations. | Microphone EQ and physical endpoint application remain pending. |
| [0.1.88](docs/releases/v0.1.88.md) | Saved bass boost, sound normalisation and voice clarity for both BlackShark V2 Pro generations. | Microphone controls and physical DSP application remain pending. |
| [0.1.87](docs/releases/v0.1.87.md) | Saved playback equaliser for BlackShark V2 Pro 2020 and 2023 with measured ranges. | Additional saved audio controls and endpoint application remain pending. |
| [0.1.86](docs/releases/v0.1.86.md) | Reconstructed Game mode and custom combination report encoder and decoder from current product 741 driver. | Linux transport and physical application remain pending. |
| [0.1.85](docs/releases/v0.1.85.md) | Saved three custom Game mode combination slots on Huntsman V3 Tenkeyless 8KHz. | Global enable and physical application remain pending. |
| [0.1.84](docs/releases/v0.1.84.md) | Saved Alt+Space blocking preference on Huntsman V3 Tenkeyless 8KHz. | Custom combinations, global enable switch and physical application remain pending. |
| [0.1.83](docs/releases/v0.1.83.md) | Saved brightness and model-specific quick effects for Huntsman V2 Analog and Huntsman V3 Pro Tenkeyless. | Physical application, per-key Chroma layers and live host sampling remain pending. |
| [0.1.82](docs/releases/v0.1.82.md) | Saved Game mode focus and shortcut preferences for nine current analogue keyboards. | Device-wide switch, model-specific additional combinations and physical application remain pending. |
| [0.1.81](docs/releases/v0.1.81.md) | Saved brightness and thirteen quick effects for nine current analogue keyboards. | Physical application, per-key Chroma layers, global Game mode and live host sampling remain pending. |
| [0.1.80](docs/releases/v0.1.80.md) | Saved Game mode for Huntsman V2 Analog and Huntsman V3 Pro Tenkeyless. | Global Game mode for newer analogue products, Lighting and physical application remain pending. |
| [0.1.79](docs/releases/v0.1.79.md) | Saved Rapid Trigger and selected or eligible US sync for Huntsman V2 Analog. | Lighting, Game mode, other controls and physical application remain pending. |
| [0.1.78](docs/releases/v0.1.78.md) | Saved two-stage key assignments and Snap Tap for Huntsman V2 Analog. | Rapid Trigger editing, Lighting, Game mode, additional controls and physical application remain pending. |
| [0.1.77](docs/releases/v0.1.77.md) | Saved analogue Keys editor for Huntsman V3 Pro Low-Profile Tenkeyless 8KHz, including its measured 2.8 mm maximum and 1.3 mm secondary minimum. | Lighting, Game mode, additional controls and physical application remain pending. |
| [0.1.76](docs/releases/v0.1.76.md) | Saved standard analogue keys, two-stage mappings, Rapid Trigger and Snap Tap for Huntsman V3 Pro Tenkeyless. | Game mode, Lighting, special controls and physical application remain pending. |
| [0.1.75](docs/releases/v0.1.75.md) | Saved standard analogue keys, two-stage assignments, Rapid Trigger and Snap Tap for Reclusa Mini 65%. | Per-key calibration, dynamic sensitivity, special controls, Lighting, Game mode and physical application remain pending. |
| [0.1.74](docs/releases/v0.1.74.md) | Saved analogue Keys editors, both layers, Rapid Trigger and Snap Tap for five further current Huntsman keyboards. | Special controls, dynamic sensitivity, Lighting, Game mode and physical application remain pending. |
| [0.1.73](docs/releases/v0.1.73.md) | Saved analogue keys, two-stage assignments, Rapid Trigger and Snap Tap for Huntsman V3 Pro 8KHz and Huntsman Signature Edition. | Lighting, Game mode, special controls and physical application remain pending. |
| [0.1.72](docs/releases/v0.1.72.md) | Saved brightness and twelve quick effects for BlackWidow V4 Pro 75%, Reclusa X Mini and BlackWidow V4 75% Xbox. | Pro Type Ergo shared lighting, per-key layers and physical application remain pending. |
| [0.1.71](docs/releases/v0.1.71.md) | Saved ordinary keys, both layers and macro links for Pro Type Ergo, Reclusa X Mini and BlackWidow V4 75% Xbox. | Global Game mode, Lighting, special keys and physical application remain pending. |
| [0.1.70](docs/releases/v0.1.70.md) | Saved brightness and twelve quick effects for four further BlackWidow V4 variants. | Pro 75% Lighting, per-key layers and physical application remain pending. |
| [0.1.69](docs/releases/v0.1.69.md) | Saved ordinary keys, both layers, macro links and Game mode for five further BlackWidow V4 variants. | Dial, media, other special controls, Lighting and physical application remain pending. |
| [0.1.68](docs/releases/v0.1.68.md) | Saved Cynosa Pro Static and Breathing colour choices, including the three-colour gradient and retained inactive effect. | Physical device application remains pending. |
| [0.1.67](docs/releases/v0.1.67.md) | Saved brightness for four additional current keyboards and model-specific quick effects for Pro Type Ultra, BlackWidow V4 Mini HyperSpeed and Joro. | Cynosa Pro dual-effect colour selector and physical application remain pending. |
| [0.1.66](docs/releases/v0.1.66.md) | Saved ordinary keys, both layers, macro links and Game mode where present for Pro Type Ultra, Cynosa Pro, BlackWidow V4 Mini HyperSpeed and Joro. | Lighting, special controls and physical application remain pending. |
| [0.1.65](docs/releases/v0.1.65.md) | Saved brightness and twelve quick effects for the Japanese Huntsman Mini. | Physical application and live audio or screen sampling remain pending. |
| [0.1.64](docs/releases/v0.1.64.md) | Saved ordinary keys, both layers, macro links and Game mode for the Japanese Huntsman Mini. | Lighting and physical application remain pending. |
| [0.1.63](docs/releases/v0.1.63.md) | Saved brightness and twelve quick effects for the US Huntsman Mini. | Fn+Z, Japanese layout, physical application and live audio or screen sampling remain pending. |
| [0.1.62](docs/releases/v0.1.62.md) | Saved ordinary keys, both layers, macro links and common Game mode settings for the US Huntsman Mini. | Lighting, Fn+Z, Japanese layout and physical application remain pending. |
| [0.1.61](docs/releases/v0.1.61.md) | Saved brightness and model-specific effects for BlackWidow Lite, Pro Type and both Turret keyboards. | Physical device application, per-key layers and live audio or screen sampling remain pending. |
| [0.1.60](docs/releases/v0.1.60.md) | Saved ordinary keys, both layers and macro links for BlackWidow Lite, Pro Type and both Turret keyboards. | Physical device application, lighting and special keys remain pending. |
| [0.1.59](docs/releases/v0.1.59.md) | Saved brightness and model-specific quick effects for five further Ornata, Huntsman and BlackWidow products. | Physical device application, per-key layers and live audio or screen sampling remain pending. |
| [0.1.58](docs/releases/v0.1.58.md) | Saved ordinary keys, both layers, macro links and Game mode for five further Ornata, Huntsman and BlackWidow products. | Physical device application, lighting, special keys and Huntsman polling remain pending. |
| [0.1.57](docs/releases/v0.1.57.md) | Saved two-effect basic lighting for four keyboards and five model-specific quick effects for Cynosa Lite. | Physical device application and per-key layers remain pending. |
| [0.1.56](docs/releases/v0.1.56.md) | Saved brightness for six further keyboards and twelve quick effects for BlackWidow. | Five model-specific effect editors, physical device application and per-key layers remain pending. |
| [0.1.55](docs/releases/v0.1.55.md) | Saved ordinary keys, both layers, macro links and Game mode for six more digital keyboards, including a tenkeyless model. | Physical device application, lighting and special keys remain pending. |
| [0.1.54](docs/releases/v0.1.54.md) | Saved brightness and twelve quick effects for six further digital keyboards. | Physical device application, per-key layers and live audio or screen sampling remain pending. |
| [0.1.53](docs/releases/v0.1.53.md) | Saved ordinary-key assignments, both layers, macro links and Game mode for six additional full-size digital keyboards. | Physical device application, lighting and special keys remain pending. |
| [0.1.52](docs/releases/v0.1.52.md) | Saved device-level sensitivity stages and polling defaults for both Pro Click V2 models, with measured single-stage bounds. | Physical pairing, device application and live app switching remain pending. |
| [0.1.51](docs/releases/v0.1.51.md) | Saved device-level brightness defaults for both Pro Click V2 models, independently of application effects. | Physical device pairing and application, device-level DPI and active lighting remain pending. |
| [0.1.50](docs/releases/v0.1.50.md) | Saved quick effects for both Pro Click V2 application profiles, with independent effects and optional original values. | Device-level brightness, DPI and physical application remain pending. |
| [0.1.49](docs/releases/v0.1.49.md) | Saved quick effects for Basilisk V4 Pro, V4 HyperSpeed and Krakoff, with brightness for both Basilisk variants. | Physical device application and receiver lighting remain pending. |
| [0.1.48](docs/releases/v0.1.48.md) | Saved brightness and quick effects for seven additional modern mouse models, including rotational Wave. | Physical device application and receiver lighting remain pending. |
| [0.1.47](docs/releases/v0.1.47.md) | Saved brightness and model-specific quick effects for ten additional older mouse products. | Physical device application, receiver lighting and active Audio Meter processing remain pending. |
| [0.1.46](docs/releases/v0.1.46.md) | Saved Pro Click V2 application-profile Buttons and optional application polling fields, with ordinary chords from the combined editor. | Separate device-level settings, physical application and advanced actions remain pending. |
| [0.1.45](docs/releases/v0.1.45.md) | Saved Buttons for Naga V3 Pro with distinct 2-, 6- and 12-button plate mappings on both layers. | Physical device application, plate detection and advanced action types remain pending. |
| [0.1.44](docs/releases/v0.1.44.md) | Saved Buttons for four further mouse products, with dedicated second-layer holds, fixed wheel-mode controls and stored AI prompt assignments. | Physical device application, AI launching and advanced assignment types remain pending. |
| [0.1.43](docs/releases/v0.1.43.md) | Saved Buttons for nine modern mouse products, including editable wheel-mode actions on four Basilisk variants. | Physical device application and advanced assignment types remain pending. |
| [0.1.42](docs/releases/v0.1.42.md) | Saved Buttons for sixteen additional older mouse products, with measured two-layer assignments, macro links and supported turbo. | Physical device application and advanced assignment types remain pending. |
| [0.1.41](docs/releases/v0.1.41.md) | Saved Performance for seven further modern mice, with independent DPI stages, stage visibility and measured high polling choices. | Physical device application and Pro Click V2 device-level storage remain pending. |
| [0.1.40](docs/releases/v0.1.40.md) | Saved Performance for seven additional newer mice, with model-specific DPI, stage visibility and separate polling preferences. | Physical device application and advanced controls remain pending. |
| [0.1.39](docs/releases/v0.1.39.md) | Saved Performance for Lancehead and Turret Mouse Xbox One Edition, including distinct DPI slider and numeric increments and an initially unset receiver polling rate. | Physical device application remains pending. |
| [0.1.38](docs/releases/v0.1.38.md) | Saved Performance for fourteen more older mice, with model-specific DPI stages, stage visibility and stored polling rates. | Physical device application remains pending. |
| [0.1.37](docs/releases/v0.1.37.md) | Saved Lighting for nine additional wired mouse variants, including model-specific quick effects and Wave on Lancehead TE. | Physical device application remains pending. |
| [0.1.36](docs/releases/v0.1.36.md) | Saved Buttons editing for four older Naga mice, including independent sideplate groups on Naga Classic Edition. | Physical device application and sideplate detection remain pending. |
| [0.1.35](docs/releases/v0.1.35.md) | Saved Buttons editing for five additional older wired mice, including model-specific right-side and sensitivity inputs. | Physical device application remains pending. |
| [0.1.34](docs/releases/v0.1.34.md) | Saved performance for nine additional wired mouse families, including stage visibility and measured per-stage axes. | Physical device application remains pending. |
| [0.1.33](docs/releases/v0.1.33.md) | Consolidated saved mouse, keyboard and headset controls, including lighting for seven additional legacy keyboards. | Physical device application, DSP equivalence, per-key effects and active-link receiver acceptance remain pending. |
| [0.1.32](docs/releases/v0.1.32.md) | Saved key assignments, linked macros and Game mode for eight legacy BlackWidow, Huntsman, Ornata and Cynosa keyboards. | Physical device application remains pending. |
| [0.1.31](docs/releases/v0.1.31.md) | Saved brightness and model-specific quick effects for six further keyboards. | Physical device application and per-key effects remain pending. |
| [0.1.30](docs/releases/v0.1.30.md) | Saved key assignments, linked macros and Game mode for six additional full-size and tenkeyless keyboards. | Physical device application remains pending. |
| [0.1.29](docs/releases/v0.1.29.md) | Saved microphone equaliser presets and custom bands on three headset families. | Physical microphone DSP and endpoint application remain pending. |
| [0.1.28](docs/releases/v0.1.28.md) | Saved sidetone and microphone enhancements for the three headset families. | Physical audio endpoint application and DSP equivalence remain pending. |
| [0.1.27](docs/releases/v0.1.27.md) | Saved brightness and effects for BlackWidow V4 and Huntsman V3 Pro, including Radiate on Huntsman. | Physical device application and per-key effects remain pending. |
| [0.1.26](docs/releases/v0.1.26.md) | Twelve standard saved keyboard lighting effects and parameters for six digital keyboard models. | Physical device application and per-key effects remain pending. |
| [0.1.25](docs/releases/v0.1.25.md) | Saved keyboard brightness for six digital keyboard models, with measured layouts and shared saved settings. | Physical device application and per-key effects remain pending. |
| [0.1.24](docs/releases/v0.1.24.md) | Saved Lighting for Basilisk V3 Pro, including Fire, Starlight and rotational Wave. | Physical device application remains pending. |
| [0.1.23](docs/releases/v0.1.23.md) | Saved Lighting effects and brightness for Naga Trinity, Viper Ultimate, DeathAdder V2 Pro, Viper 8Khz, Cobra and Basilisk V3 X HyperSpeed. | Physical device application remains pending. |
| [0.1.22](docs/releases/v0.1.22.md) | Saved Lighting effects and parameters for seven older Chroma mouse variants, including Wave on the Mamba Elite variants. | Physical device application remains pending. |
| [0.1.21](docs/releases/v0.1.21.md) | Saved Lighting brightness editing for ten wired catalogue products, including switch and slider behaviour. | Physical device application remains pending. |
| [0.1.20](docs/releases/v0.1.20.md) | Saved Buttons editing for ten legacy wired catalogue products, including the fixed Naga X side controls. | Physical device application remains pending. |
| [0.1.19](docs/releases/v0.1.19.md) | Naga Pro receiver effect readback in Lighting and the CLI, including both profile selectors. | Physical getters measured on firmware 2.1, slot 1 and six-button plate. Live Rust receiver acceptance remains pending. |
| [0.1.18](docs/releases/v0.1.18.md) | Add and remove saved DPI stages for ten verified older wired mouse variants, restoring stored stage values. | Physical device application remains pending. |
| [0.1.17](docs/releases/v0.1.17.md) | Saved performance for ten older wired mouse variants, including model-specific DPI and polling options. | Physical device application and button editing remain pending. |
| [0.1.16](docs/releases/v0.1.16.md) | Saved playback enhancements (bass boost, sound normalisation and voice clarity) for BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4. | Physical DSP application remains pending. |
| [0.1.15](docs/releases/v0.1.15.md) | Saved Audio editing of playback equaliser presets and ten bands for BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4. | Physical endpoint application remains pending. |
| [0.1.14](docs/releases/v0.1.14.md) | Saved Buttons editing for Viper 8Khz, Cobra, DeathAdder V3, Viper V3 HyperSpeed, DeathAdder V4 Pro and Viper V4 Pro. | Physical device application remains pending. |
| [0.1.13](docs/releases/v0.1.13.md) | Saved performance for six more mice, including model-specific high-rate polling and V4 rotation and in-game polling. | Physical device application and button assignments remain pending. |
| [0.1.12](docs/releases/v0.1.12.md) | Import and edit saved Naga Trinity assignments across the two-, seven- and twelve-button sideplates with separate mappings on both layers. | Physical sideplate detection and firmware application remain pending. |
| [0.1.11](docs/releases/v0.1.11.md) | Import and edit saved assignments for Basilisk V3 Pro and Basilisk V3 X HyperSpeed, including the dedicated wheel or layer button controls. | These saved profiles remain unassigned. |
| [0.1.10](docs/releases/v0.1.10.md) | Import saved playback EQ presets for BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4. Edit both saved button layers for Viper Ultimate, DeathAdder V2 Pro and Viper V2 Pro. | The headset and mouse profiles remain unassigned to local hardware. |
| [0.1.9](docs/releases/v0.1.9.md) | Import and edit saved keys and Game mode for BlackWidow V3, V3 Mini HyperSpeed, V3 Pro, V4 X, V4 75% and DeathStalker V2. Compact layouts include their measured ordinary keys. | Saved keyboard profiles remain unassigned to local hardware. |
| [0.1.8](docs/releases/v0.1.8.md) | Saved Naga V2 HyperSpeed button editing on both layers, including the fixed twelve-button side layout. Import and edit saved performance for Naga Trinity, Viper Ultimate, DeathAdder V2 Pro, Viper V2 Pro, Basilisk V3 Pro and Basilisk V3 X HyperSpeed. | Receiver protocol research adds inert performance and power getter fixtures. |
| [0.1.7](docs/releases/v0.1.7.md) | Import saved Naga V2 HyperSpeed and Orochi V2 performance. Edit both Orochi button layers, repeat, chords, holds, media and linked macros in Profiles. | `naga-host-lighting-status` reads the verified wired Naga Pro host override state. |
| [0.1.6](docs/releases/v0.1.6.md) | Custom Static wheel colours, wheel brightness 75% → 50% and Restore on the measured wired Naga Pro. | Both wheel effect and brightness selectors were independently checked during physical trials. |
| [0.1.5](docs/releases/v0.1.5.md) | Gear marks configurable mice **Partly mapped** and reports idle dongles under **USB receivers**. | `naga-brightness-selectors` reads both brightness selectors on the measured wired Naga Pro. |
| [0.1.4](docs/releases/v0.1.4.md) | **Gear → Configure → Lighting** turns the measured wired Naga Pro scroll-wheel light Off or sets it to Static blue. | The traced hardware test verified both effect selectors and restored all original lighting settings. |
| [0.1.3](docs/releases/v0.1.3.md) | Device-access setup works from the mounted AppImage on FUSE. | The AppImage uses the fixed administrator installer for the USB and input permissions used by Gear. |
| [0.1.2](docs/releases/v0.1.2.md) | **Gear → Configure → Performance** applies and verifies coupled DPI edits to the active stage on the measured wired Naga Pro. | The hardware trial verified **1600 → 1650 → 1600** on both axes with all five original stage rows restored. |
| [0.1.1](docs/releases/v0.1.1.md) | **Gear → Configure → Buttons** applies plain Base-layer keys on the measured wired Naga Pro six-button plate and restores the previous assignment with **Discard**. | Hardware trials verified **6 → 7 → 6** and **5 → A → 5**. Both trials restored all 60 onboard assignment rows. |
| [0.1.0](docs/releases/v0.1.0.md) | **Profiles → Edit saved settings → Performance → Edit wheel…** saves the Naga V2 Pro browsing application list. | Naga Pro receiver lighting and Naga V2 Pro wheel report handling have additional isolated protocol coverage. |
| [Earlier alpha.67](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.67) | **Profiles → Edit saved settings → Performance → Wheel mode** saves the active preset, cycle order, and both Naga V2 Pro custom curves. | The packaged desktop reopened its workspace after the alpha.66 resident was stopped. The downloadable Arch recipe rebuilt from the released package. |
| [Earlier alpha.66](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.66) | **Profiles → Edit saved settings** opens DeathAdder V3 HyperSpeed Performance and Buttons. Viper V3 Pro and DeathAdder V3 HyperSpeed profiles can save separate in-game polling rates and edit the active DPI stage with stage cycling off. | The packaged desktop reopened its workspace after replacing an idle alpha.65 resident. The downloadable Arch recipe rebuilt from the released package. |
| [Earlier alpha.65](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.65) | **Profiles → Edit saved settings** opens Viper V3 Pro performance and button assignments. Naga Pro can restore stock macro assignments and edit supported inter-device actions. | The packaged desktop reopened its previous workspace after the alpha.64 resident was stopped. |
| [Earlier alpha.64](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.64) | **Profiles → Edit saved settings → Keys** assigns macros and edits modifiers and repeat on both BlackWidow V4 layers. **Overview** saves Game mode. | A packaged desktop reopened its saved settings and replaced the idle alpha.63 resident. |
| [Earlier alpha.63](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.63) | **Profiles → Edit saved settings → Performance** saves lift-off distance and asymmetric cut-off for the Naga Pro. The BlackShark EQ CLI can select a USB playback device. | An isolated packaged upgrade reopened workspaces from alpha.61 and alpha.62. |
| [Earlier alpha.62](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.62) | **Gear → Configure → Buttons → Read assignments** shows the repeat interval for supported Naga Pro click assignments. | The packaged upgrade replaces an idle alpha.60 or alpha.61 resident and reopens its saved workspace. |
| [Earlier alpha.61](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.61) | **Gear → Configure → Buttons** and **Lighting** open the active profile’s saved settings from the device page. | The packaged upgrade replaces an idle alpha.59 or alpha.60 resident and reopens its saved workspace. |
| [Earlier alpha.60](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.60) | **Profiles → Edit saved settings → Lighting** edits six saved Naga Pro effects from a compatible imported profile. | The packaged upgrade replaces an idle alpha.58 or alpha.59 resident and reopens its saved workspace. |
| [Earlier alpha.59](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.59) | Edits saved mouse DPI, polling, lighting and Basilisk V3 wheel settings. Adds mouse presets and keeps long profile names inside the title bar. | The packaged upgrade replaces an idle alpha.57 or alpha.58 resident and reopens its saved workspace. |
| [Earlier alpha.58](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.58) | **Profiles → Edit saved settings** opens the Huntsman V3 Pro **Keys** editor for saved Rapid Trigger and Key priority settings, and **Overview** for saved Game mode. | The packaged upgrade replaces an idle alpha.56 or alpha.57 resident and preserves the existing workspace. |
| [Earlier alpha.57](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.57) | **Profiles → Edit saved settings → Keys** edits first- and second-stage outputs and paired actuation points on both layers of saved Huntsman V3 Pro profiles. | The packaged upgrade replaces an idle alpha.53 or alpha.56 resident and reopens its saved workspace. |
| [Earlier alpha.56](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.56) | **Profiles → Import** saves supported BlackWidow V4, Basilisk V3 and Viper Mini macro assignments. **Edit saved settings** opens their saved Keys or Buttons editor. | The packaged upgrade replaces an idle alpha.53 or alpha.55 resident and reopens its saved workspace. |
| [Earlier alpha.55](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.55) | **Profiles → Import** saves Cobra Pro settings and linked macros, and Huntsman V3 Pro actuation settings on both layers. **Edit saved settings → Buttons** changes saved Cobra Pro assignments. | The packaged upgrade replaces an idle alpha.53 or alpha.54 resident and reopens the existing workspace. |
| [Earlier alpha.54](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.54) | **Profiles → Import** brings over Basilisk V3 performance, lighting and button assignments. **Edit saved settings → Buttons** saves edits on both layers. The desktop replaces an idle alpha.52 or alpha.53 background service after an upgrade. | The packaged upgrade test reopened the same workspace after replacing the older service. |
| [Earlier alpha.53](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.53) | **Profiles → New profile → Start from** opens the saved Buttons editor from Naga Pro or Viper Mini defaults. A supported profile card also opens it through **⋯ → Edit saved settings → Buttons**. | The idle Naga Pro receiver shows its measured firmware version. Live remapping still requires a physical edit and restore test. |
| [Earlier alpha.52](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.52) | **Profiles → Edit saved settings → Buttons** saves Naga Pro Text Function assignments, including Unicode and multiline text. **Device → Read on-board slots** shows the full firmware version on the measured wired Naga Pro. | The CLI firmware read matched the desktop's `2.1.0.0` and both on-board button banks were unchanged. |
| [Earlier alpha.51](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.51) | **Profiles → Edit saved settings → Buttons** saves sensitivity, wheel, double-click, Windows shortcut and profile-switch actions for existing Naga Pro assignments. **Gear → Configure → Buttons → Read assignments** includes stored wheel and underside profile switch assignments on both layer tabs for the wired six-button Naga Pro. Applying remaps to the physical mouse still needs an edit and restore test. | `razinux naga-onboard-watch` samples the active onboard profile ID on the measured wired mouse. |
| [Earlier alpha.50](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.50) | **Gear → Configure → Buttons → Read assignments** compares the Base layer and Second layer readings with both onboard banks on the wired six-button Naga Pro. The release verified 11 buttons in each layer on firmware `2.1.0.0`. Live remapping still requires a physical edit and restore test. | `razinux naga-button-banks-status` reads 30 assignments per bank on that configuration. |
| [Earlier alpha.49](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.49) | Open **Edit saved settings → Buttons** from **Ctrl+K** or a profile card. **Turbo…** edits repeat for a saved Naga Pro click, Forward or Back assignment, including with the mouse disconnected. | `razinux naga-firmware-status` reads the four wired Naga Pro firmware fields. `razinux naga-button-banks-status` reads 30 assignments per bank on the measured wired six-button configuration. |
| [Earlier alpha.48](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.48) | Added saved click repeat editing and **Ctrl+K** search by profile or mouse name. | The wired Naga Pro readout reports the assignment and firmware mode for each requested layer. |
| [Earlier alpha.47](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.47) | Right-click a card in **Profiles** and choose **Edit saved settings → Buttons** to assign an existing sideplate key or mouse action to a macro or media control. | The importer preserves supported media actions. Linux packages include AppStream metadata. |
| [Earlier alpha.46](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.46) | Right-click a card in **Profiles** and choose **Edit saved settings → Buttons** to switch saved Naga Pro assignments between mouse actions and keyboard keys or shortcuts. **Save to profile** works with the mouse disconnected. | `razinux prepare-synapse4-naga` imports Forward and Back assignments and preserves supported clicks whose saved turbo rate is numeric text. |
| [Earlier alpha.45](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.45) | Right-click a card in **Profiles** and choose **Edit saved settings → Buttons** to edit saved Naga Pro click, Disabled and second-layer hold assignments. | `razinux prepare-synapse4-naga` imports supported click, Disabled and turbo settings across all three Naga Pro sideplates. |
| [Earlier alpha.44](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.44) | Edits the key and sided modifiers in an existing saved assignment or changes which macro it runs. | The Naga Pro Buttons readout shows the left or right modifiers in reported key combinations. |
| [Earlier alpha.43](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.43) | Changes the primary key in an existing saved mouse assignment. | The Naga Pro Buttons readout shows the left or right modifiers in reported key combinations. |
| [Earlier alpha.42](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.42) | **Profiles → Import** saves second-layer hold assignments for all three Naga Pro sideplates. **Buttons → Read assignments** labels plain A–Z assignments. | `razinux prepare-synapse4-naga` prepares the same saved hold assignments. |
| [Earlier alpha.41](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.41) | **Profiles → Import** previews and saves supported Naga Pro modifier chords, preserving left and right modifiers and their order. | `razinux prepare-synapse4-naga` prepares the same saved assignments. |
| [Earlier alpha.40](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.40) | **Profiles → Import** previews and saves supported Naga Pro assignments. | `razinux inspect-synapse4 PATH --huntsman-actuation` reads saved Huntsman V3 Pro actuation settings from an export. |
| [Earlier alpha.39](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.39) | Naga Pro button-to-key assignments are saved by sideplate and layer, including in portable profile exports. | `razinux prepare-synapse4-naga` prepares the same assignments. Physical button remapping remains in development. |
| [Earlier alpha.38](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.38) | **Profiles → Import** saves supported wired Naga Pro settings and macro links without a template. **Assign wired Naga Pro** binds the imported profile to the wired mouse in the local workspace. | **Performance → Read performance** compares saved active DPI and polling rate with the matching wired mouse. |
| [Earlier alpha.37](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.37) | **Profiles → Import** saves supported Synapse 4 macros and direct Naga Pro macro assignments. **Macros → Assigned to** shows the saved button, layer and sideplate. | `razinux import-synapse4-macro` imports the same macro records. |
| [Earlier alpha.36](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.36) | **Profiles → Import** previews and saves a wired Naga Pro performance profile from a Synapse 4 export. | `razinux inspect-synapse4` reports individual record checksum failures. The resident captures the requested 31-band EQ curve when starting playback. |
| [Earlier alpha.35](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.35) | App switching shows the resident's selection. The Device page reads on-board profile IDs over a linked Naga Pro receiver. | The BlackShark playback EQ CLI can leave the selected route running under the resident. |
| [Earlier alpha.34](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.34) | Gear groups uniquely matched cable and receiver connections. Buttons adds measured sideplate diagrams. Device shows active and reported wired on-board profile IDs. | The wired Naga Pro and idle receiver passed the read-only diagnostics. The EQ worker exits on a PipeWire core disconnect. |
| [Earlier alpha.33](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.33) | The desktop retains the measured mouse readbacks. | `razinux audio-sinks` shows current PipeWire targets. `razinux naga-connection-status` checks the wired Naga Pro and receiver. |
| [Earlier alpha.32](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.32) | The desktop retains the measured mouse readbacks. | `razinux blackshark-eq` applies a 31-band EQ to one selected stereo PipeWire sink. |
| [Earlier alpha.31](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.31) | **Performance → Lift-off distance → Read sensor** shows the wired Naga Pro sensor ID, state and eight raw configuration bytes on tested firmware 2.1. | The packaged `razinux naga-sensor-status` matched the desktop readback. |
| [Earlier alpha.30](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.30) | **Pick a window** fills an application-rule draft on X11. | **Lighting → Read effects** shows each reported zone and profile selector on the tested wired Naga Pro. |
| [Earlier alpha.29](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.29) | Settings adds opt-in tray operation and **Daemon → Restart**. **App switching** previews the selected profile on X11 and KDE Wayland. | Retains the wired Naga Pro power and assignment readbacks. |
| [Earlier alpha.28](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.28) | **Settings → Start Razinux when I log in** registers a desktop login entry. | **Performance → Read power settings** reads the stored sleep timeout and low-battery threshold on the tested wired Naga Pro. |
| [Earlier alpha.27](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.27) | **Buttons** refreshes the measured six- and twelve-button Naga Pro layouts after detecting a sideplate change. | Assignment readback remains available on the supported wired and receiver configurations. |
| [Earlier alpha.26](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.26) | **Macros → Test** runs a saved macro with Linux input steps once. **Stop test**, leaving the page or closing Razinux ends the run. | The Naga Pro receiver retains its assignment and brightness readouts. |
| [Earlier alpha.25](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.25) | **Devices** lists 297 models with search, type filters and measured support labels. The Naga Pro receiver retains its assignment and brightness readouts. | `razinux play-macro` runs a saved one-shot Linux macro on the tested Xorg and KDE Wayland stacks. |
| [Earlier alpha.24](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.24) | Reads all twelve side assignments and stored brightness through the linked Naga Pro receiver with the twelve-button plate. Gear keeps idle receivers under **USB receivers**. | `razinux naga-buttons-status` and `razinux naga-lighting-status` support the measured receiver scope. |
| [Earlier alpha.23](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.23) | Shows the wired Naga Pro's twelve side assignments and the measured top buttons. The Device page shows the reported firmware after a battery or on-board slot read. | `razinux naga-buttons-status` reads the measured six- and twelve-button wired plates. |
| [Earlier alpha.22](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.22) | Shows the wired Naga Pro's six side assignments. Gear moves an inactive Naga dongle under USB receivers and keeps the cable-connected mouse configurable. | `razinux naga-buttons-status` reads the wired six-button sideplate and the measured top buttons. |
| [Earlier alpha.21](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.21) | Reads DPI, polling and logo brightness on the measured Viper Mini. The active Naga Pro receiver adds battery, power, profile 1 polling and top-button readbacks. Gear labels the wireless dongle separately from the USB cable. | `razinux viper-mini-status`, `razinux viper-mini-lighting-status` and `razinux naga-receiver-status` expose the measured readouts and the receiver link state. |
| [Earlier alpha.20](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.20) | Recovers an idle alpha.12 service left running during an upgrade and reopens the existing workspace. The wired Naga Pro Device tab reads battery and on-board slots. | `razinux naga-sensor-status` reads the measured proximity sensor on wired firmware 2.1. |
| [Earlier alpha.12](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.12) | Native edge/corner window resizing, guarded initial Rescan retry after explicit resident replacement, and safe maintenance of known installer-owned access policies. Retains selected-source GUI/CLI recording and all five package formats plus a pinned downloadable AUR recipe. System playback and physical controls remain unfinished. | The same expanded Naga Pro read-only diagnostic; no physical setting writes. |
| [Earlier alpha.11](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.11) | Native GUI and CLI selected-source recording, explicit consent, Stop/Cancel and transactional drafts; installers stage scoped Razer input-event access. Portable, DEB, Arch, RPM, AppImage and a pinned downloadable AUR recipe. System playback and physical controls remain unfinished. | The same expanded Naga Pro read-only diagnostic; no physical setting writes. |
| [Earlier alpha.10](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.10) | Native inventory, durable workspace and macro editing; selected-source CLI recording preserves Linux keys, buttons, motion and wheel reports. Portable, DEB, Arch, RPM, AppImage and a pinned AUR recipe. Private schema5 requires separate fresh state for older formats. GUI global recording and physical controls remain unfinished. | Expanded Naga Pro read-only diagnostics, measured on USB `1532:0090` firmware2.1; incomplete profile lists stay explicit. |
| [Earlier alpha.9](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.9) | Macro data and capture foundations with private schema4. | The same read-only diagnostic; no physical setting writes. |
| [Earlier alpha.8](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.8) | Installer and diagnostic preview with private schema2. | The same expanded read-only diagnostic; no physical setting writes. |

Older milestones are recorded in the [release history](docs/releases.md).

Alpha.36 can inspect Synapse 4 profile and macro files with
`razinux inspect-synapse4 PATH`. It decodes the available records and reports
checksum errors individually. **Profiles → Import** can copy wired Naga Pro
DPI stages and polling rate from a `.synapse4` file when the active Razinux
profile contains one Naga Pro mouse entry. The CLI can also prepare the same
draft from an explicit template. [Synapse 4 file evidence](docs/research/synapse4-profile-files.md)

Alpha.40 also shows saved Huntsman V3 Pro actuation and release thresholds
with `razinux inspect-synapse4 PATH --huntsman-actuation`.
[Huntsman V3 Pro inspection](docs/research/synapse4-profile-files.md#inspect-huntsman-v3-pro-actuation)

Alpha.55 imports those settings through **Profiles → Import**, preserving the
profile pair and each key's saved mapping thresholds on both layers in an
unassigned Razinux profile. Physical keyboard application remains in development.
[Huntsman V3 Pro import](docs/research/synapse4-profile-files.md#import-huntsman-v3-pro-actuation)

Development builds also keep the Continuous Rapid Trigger switch and
per-key press and release sensitivity values in Huntsman V3 Pro imports.
On the saved **Keys** page, flip **Continuous Rapid Trigger** and select
**Save to profile** to keep the setting. The switch leaves per-key sensitivity
and assignments intact.
Select a key and open **Rapid Trigger** in its settings card to enable it and
adjust press and release sensitivity in 0.1 mm steps.
Ctrl+click to add keys to **Sync selected**, or use **Sync all** to copy
the current key's setting to the eligible keys in the saved US layout.
[Saved Rapid Trigger](docs/research/synapse4-profile-files.md#sync-saved-rapid-trigger)
Open **Key priority** on the saved **Keys** page to turn Snap Tap on or off
and change the ordered key pair. **Save to profile** keeps these changes in the workspace.
[Saved Snap Tap](docs/research/synapse4-profile-files.md#edit-a-saved-snap-tap-pair)

**Profiles → New profile → Start from → Huntsman V3 Pro defaults** creates
an editable saved US-layout profile without a Synapse export. It opens the
saved **Keys** page. [Stock profile evidence](docs/research/synapse4-profile-files.md#start-from-huntsman-v3-pro-defaults)
Huntsman V3 Pro imports retain the saved Game mode and shortcut choices.
In **Edit saved settings → Overview**, edit the mode and choose **Save to profile**.
[Game mode evidence](docs/research/synapse4-profile-files.md#edit-saved-huntsman-v3-pro-game-mode)
Huntsman V3 Pro imports also retain supported key and macro assignments by
actuation stage and layer. In development builds, open **Profiles → Edit
saved settings → Keys** to assign an unmapped first stage, change an
existing output or disable it. The editor also opens for profiles that
only contain saved actuation thresholds. **Stage 2** can add a deeper key
or Disabled assignment with the standard actuation pair. The picker shows
when adding it also changes the other layer or clears Rapid Trigger.
The **Actuation** fields set the first and deeper press points on saved
profiles. The picker marks changes that clear an implicit deeper
assignment. The trash button removes the deeper assignment. **Default**
restores the key's standard action
and clears its deeper assignment. **Default (both layers)** appears when
restoring a disabled Base key also resets its Fn assignment. **Save to
profile** stores the change.
[Saved stage editing](docs/research/synapse4-profile-files.md#edit-saved-assignments-by-actuation-stage) · [Saved macros](docs/research/synapse4-profile-files.md#import-saved-macros-by-actuation-stage)

Development builds also import BlackWidow V4 key remaps and disabled
keys on both layers through **Profiles → Import**. Supported shortcuts
preserve modifier order and repeat rate. Macro assignments keep their
playback modes when the export includes a supported macro. The preview
reports skipped assignments and saves the supported settings as unassigned. Open
**Edit saved settings** from the profile card to change a saved key's
output, disable it or reset its assignment.
[BlackWidow V4 import](docs/research/synapse4-profile-files.md#import-blackwidow-v4-key-assignments)

Development builds also import Basilisk V3 standard macro assignments
and their playback modes on both layers, including wheel tilt. The import
preview reports skipped links when the export leaves out a macro.
[Basilisk V3 macro assignments](docs/research/basilisk-v3-scroll.md#import-and-edit-saved-macro-assignments)

Development builds preserve Viper Mini macro links and their playback modes
on both layers, including profiles with a paired second-layer hold. The
import preview reports missing macro assignments. Use **Edit saved settings
→ Buttons** to assign an existing workspace macro.
[Viper Mini macro assignments](docs/research/viper-mini-button-assignment.md#import-and-edit-saved-macro-assignments)

Development builds also preserve saved macro assignments on both
DeathAdder V3 Pro editions, including the HyperPolling sensitivity
button's While held playback.
[DeathAdder V3 Pro macro assignments](docs/research/deathadder-v3-pro-performance.md#import-saved-macro-assignments)

Development builds import and edit saved Viper V3 Pro assignments for
eight inputs on both layers, including the wheel directions and DPI button.
Open **Edit saved settings → Buttons** from the imported profile card.
[Viper V3 Pro button assignments](docs/research/viper-v3-pro-performance.md#saved-button-assignments)

The Viper V3 Pro importer also keeps linked macros and their saved playback
modes. The import preview counts skipped links when the export omits the
macro or uses an unsupported mode.
[Viper V3 Pro macro assignments](docs/research/viper-v3-pro-performance.md#saved-macro-assignments)

Use **Playback…** in a saved macro assignment's dropdown to edit its playback mode.
The options follow the selected input on Viper V3 Pro, Viper Mini, both
DeathAdder V3 Pro editions, and Basilisk V3.
[Saved macro playback](docs/research/viper-v3-pro-performance.md#editing-macro-playback)

Use the same dropdown to replace the macro with a mouse action or keyboard
chord while keeping the macro in the workspace.
[Replacing a saved macro assignment](docs/research/viper-v3-pro-performance.md#replacing-a-saved-macro-assignment)

Alpha.33 adds USB playback discovery, checks the selected PipeWire graph
when applying BlackShark EQ and reports Naga Pro receiver and cable
identity observations. [Alpha.33 release notes](docs/releases/v0.1.0-alpha.33.md)

The desktop demonstrations cover draft settings, lighting previews, profile
management, focused-window macro recording and sample capture export. The
demo's **Test** action shows an event log. The native inventory reports interface
presence. Stable physical and receiver-child identities, capability detection,
and hardware controls remain open. The Rust application has yet to write a
physical device setting. [Development progress](docs/progress.md)

Alpha.32 packages the opt-in BlackShark V2 Pro (2020) playback EQ command.
The portable, AUR and AppImage builds matched the measured Windows output
at 48 kHz on isolated Linux graphs. The desktop Audio page and physical
headset output remain open. [Build and playback route](docs/research/blackshark-v2-pro-audio.md#selecting-a-playback-sink-from-the-cli)

Gear groups interfaces by USB connection. Linux reported three
interfaces for the Viper Mini, five for the Naga Pro receiver and four for the
cabled Naga Pro. Expand **USB receivers** to see idle receivers and devices
whose link state is still unknown. On a simulated wired Naga, lab builds can apply active-stage
DPI and stored polling changes, and apply or restore one lighting zone's
brightness. The current release reads sensitivity and device-wide
polling on the wired Viper Mini, firmware 1.3. Open **Gear → Configure →
Performance** or run `razinux viper-mini-status`.
Its **Lighting** page reads the reported zone in slot 1 automatically.
[Viper Mini brightness evidence](docs/research/viper-mini-lighting.md)
[DPI lab](docs/research/naga-read-state.md#performance-editor-in-lab-builds) · [Polling lab](docs/research/naga-polling.md) · [Brightness lab](docs/research/naga-lighting.md#desktop-brightness-editor-in-the-lab) · [Viper Mini reference evidence](docs/research/viper-mini-dpi.md)

On X11 and KDE Wayland, **Profiles → App switching** shows the profile selected
by the resident for the focused app. Enable **Switch profiles by focused app**
in Settings and add an enabled application rule. The resident continues
observing the foreground application after the desktop closes. Automatic
device application remains pending.
[Foreground observations](docs/research/linux-foreground.md)

Enable **Settings → General → Keep running in the system tray** to reopen
Razinux from its tray icon or launcher. **Settings → Daemon → Restart**
replaces an idle resident and reopens the saved workspace.
[Tray and resident restart](docs/device-access.md#restart-the-resident-from-settings)

The Naga Pro read-only diagnostic includes measured
class1 stages, sideplate and onboard profile/identity fields. The profile list
reports five entries but returns only one ID; the command labels it incomplete.
It includes a reported serial display line, which should be removed before
sharing output.
[Read-state evidence and limits](docs/research/naga-read-state.md)

## Downloads and installation

[Release downloads](https://github.com/jonasthim/razinux/releases)
include x86_64 Debian, Arch and RPM packages, an AppImage and portable archive,
plus a checksum-pinned `razinux-bin` AUR recipe, complete AppImage runtime
source/relink materials, release notes and SHA-256 checksums. Every format uses
the same tested Rust binaries, built on Ubuntu 24.04 with Rust 1.95 and requiring
glibc 2.39 or newer and desktop graphics libraries.

Quit Razinux before upgrading. If it is running in the system tray, use
**Quit Razinux** from its tray menu. If the background service is busy, let
its operation finish before quitting. Reopen Razinux to load your workspace.

On Arch, download the `razinux-bin-*-aur.tar.gz` recipe from the release
you want to install. Extract it in a clean directory and run `makepkg -si`.
The recipe checks the Arch package checksum during the build.
[Release assets](https://github.com/jonasthim/razinux/releases) ·
[Packaging and installation details](packaging/README.md)

Install the Debian, Arch or RPM package through your system package manager, then
open **Razinux** from the app launcher. The package installs and refreshes the
Razer USB HID and reported-vendor input-event access policy for the active desktop user. The desktop and its
resident service run as your ordinary user.

In CachyOS Package Installer, choose **AppImage → From GitHub…** and enter
`https://github.com/jonasthim/razinux`. The installer looks up the latest
regular GitHub release. To use an AppImage you already downloaded, choose
**Add AppImage…** and select that file.

For the AppImage, grant execute permission with `chmod +x` and launch it.
Use `--appimage-extract-and-run` when FUSE mounting is unavailable; add
`--install-access` for its explicit administrator-authenticated access setup.
[Versioned release notes](docs/releases/)

To try an extracted archive, run `./bin/razinux-gui` from its root. To install it
under `~/.local`, run `sh packaging/install.sh` as your ordinary desktop user.
The portable installer requests administrator authentication and sets
up device access independently, using the same fixed setup operation as
AppImage. A native Razinux package is no longer a prerequisite. [Installer details](packaging/README.md)

For an upgrade, close the GUI and use the matching previous-version
`razinux service stop` before replacing the binaries. On Arch and Fedora,
upgrading from alpha.45 to alpha.46 preserved the saved workspace through
package removal. A separate private
`XDG_STATE_HOME` starts a fresh workspace for an unsupported older format.
[Package upgrade evidence](docs/releases.md#published-saved-naga-pro-action-and-shortcut-edits--010-alpha46)

## Build and run the current source

Use Rust 1.95 or newer, a C compiler and Linux desktop development libraries.
The CI setup lists the Ubuntu build dependencies. [Linux build setup](.github/actions/setup-linux-build/action.yml)
Build the whole workspace so the desktop can launch the sibling `razinux`
helper when needed.

```sh
cargo build --locked --workspace
./target/debug/razinux-gui
```

Use the demo flag to open the labelled sample devices.

```sh
./target/debug/razinux-gui --demo
```

Use `./target/debug/razinux-gui --smoke-test` for an isolated, timed launch
with sample data. To inspect reported interfaces from the CLI, run
`./target/debug/razinux devices` or `./target/debug/razinux hid-devices`.
`naga-status` queries specific Naga Pro USB interfaces.
`naga-identity` reads a wired Naga Pro identity key from matching serial
reports. [Wired identity evidence](docs/research/naga-connection-identity.md#wired-identity-key)
`naga-buttons-status` reads the five measured top buttons over USB and an
active dongle. For the twelve-button plate it also reads all twelve side
assignments. For the six-button plate it reads the six side assignments over
cable. The diagnostic displays the requested layer and returned mode separately.
[Device access and diagnostics](docs/device-access.md) · [Sideplate measurements](docs/research/naga-button-assignment.md)

`naga-effects-status` reads the effect IDs and effect replies from each
reported wired Naga Pro lighting zone. It displays the requested profile
selector and returned profile byte separately.
[Effect measurements](docs/research/naga-effects.md#razinux-diagnostic)

`razinux naga-onboard-status` shows the active on-board profile ID, count,
capacity and available IDs on the wired Naga Pro. On the measured firmware 2.1,
the count was 1 and capacity 5. The ID list remains labelled incomplete.
[On-board profile measurements](docs/research/naga-read-state.md#wired-onboard-profile-capacity)

In the current development source, the Naga Pro Device tab and
`razinux naga-battery-status` can read battery level on the firmware 2.1 cable
or active USB receiver connection. Use `razinux naga-receiver-status` to check
the receiver link. Its **Performance** page automatically reports
the stored on-battery timeout and low-battery warning. The same read is
available from `razinux naga-power-status`.
[Wireless power evidence](docs/research/naga-power.md#active-usb-receiver-read)
· [Battery measurements](docs/research/naga-battery.md)

## Start a saved Naga Pro sideplate profile

The development CLI can prepare a profile with the default sideplate
assignments for both layers of the two-, six- and twelve-button plates.

```sh
razinux prepare-naga-sideplate-profile "Naga side buttons" > naga-side-buttons.json
```

Open **Profiles → Import** and select `naga-side-buttons.json`. On the new
profile, choose **Edit saved settings → Buttons**, select the plate and layer,
and use **Save to profile** after editing. This workflow also works with the
mouse disconnected. Applying assignments to the mouse is still in development.
[Sideplate defaults and validation](docs/research/synapse4-profile-files.md#start-a-local-sideplate-profile)

In the development source, **Profiles → Import** also keeps the supported
main-button actions in a Naga Pro Synapse export. Open the saved Buttons
page to edit the main clicks, wheel, sensitivity and profile-switch actions
for either layer.
[Main-control import and editing](docs/research/synapse4-profile-files.md#preserve-main-control-assignments)

## Import a Viper Mini performance profile

The development build's **Profiles → Import** opens Viper Mini Synapse 4
exports. Choose a record to save its visible DPI stages, active stage and
wired polling rate. The saved profile remains available with the mouse
disconnected. When the export includes assignments, **Edit saved settings →
Buttons** opens both layers. Hardware application is in development.
[Viper Mini performance import](docs/research/viper-mini-dpi.md#import-saved-viper-mini-performance) ·
[Saved Viper Mini buttons](docs/research/viper-mini-button-assignment.md#saved-button-assignments-in-synapse-profiles)

## Import a Cobra Pro profile

In development builds with Cobra Pro import, **Profiles → Import** saves
the DPI stage bank, separate wired and wireless polling rates, brightness
and dimming from a Synapse 4 export. The profile preview shows the selected
settings before import. **Edit saved settings → Buttons** opens both layers
and supports removing a second-layer hold to restore the stock assignments.
Direct macro assignments are imported when their macro records are included.
Physical application remains in development.
[Cobra Pro saved-profile evidence](docs/research/cobra-pro-profile.md)

## Record one Linux input source

Run the matching ordinary-user service with `razinux service run`, then in a
second terminal:

```sh
razinux recording-sources
razinux record-input --source /dev/input/eventX --consent --stop-after-ms 5000 > draft.json
```

Use a source actually listed by the service; keep it idle and release its
keys/buttons before admission. The result is an unsaved JSON draft. The timer
requests Stop rather than promising an exact cutoff. Recording access to the
selected event node is required. The current installer policy covers input nodes
whose input parent reports vendor `1532`; other sources need their OS access
policy.
The native GUI also offers source selection and explicit consent.
[Recording behaviour and limits](docs/releases/v0.1.0-alpha.12.md#recording-and-downloads)

In alpha.26, save a macro with Linux input steps and choose **Macros → Test**.
The three-second delay gives you time to switch to the target app.
On the tested KDE Wayland desktop, the portal asks for permission for each
run. **Stop test** cancels the run. Hardware triggers remain in development.
[Desktop test evidence](docs/research/linux-output-bounds.md#desktop-macro-test)

The CLI also supports one-shot playback. Switch focus to the target window
before the command emits input.

```sh
razinux play-macro --name "Macro name" --consent
```

[Playback behaviour and limits](docs/research/linux-output-bounds.md#resident-wayland-macro-playback)

Current source can save supported keyboard, mouse-button and scroll actions
from a Synapse 4 profile export. Choose a macro in **Profiles → Import** and
confirm to save it. The CLI also accepts a one-based macro number through
`razinux import-synapse4-macro PATH MACRO_NUMBER`. Saved steps appear in **Macros**.
[Import scope and evidence](docs/research/synapse4-macro-import.md)

On current source, import a Naga Pro profile without a template, then open
the profile card’s menu in **Profiles** and choose **Assign wired Naga Pro**.
Razinux saves the local association and shows **Assigned** on the card.
The CLI also supports `razinux assign-naga-profile "Profile name"`.
With the profile active, **Performance** automatically shows the
saved DPI and polling rate alongside the wired mouse's readback.
Applying the imported settings to physical hardware is in development.
[Profile assignment and evidence](docs/research/naga-profile-macro-links.md#assigning-an-imported-profile-to-a-wired-mouse)

## Compatibility and development

Full parity includes automatic profile switching, assignments and Hypershift,
global macro recording and system playback, model-specific controls, Chroma,
audio and microphone processing, integrations, onboard memory, pairing and
firmware. Each feature needs its own software and physical acceptance where
applicable. [Compatibility ledger](docs/parity.md)

The [Synapse device catalog](docs/research/device-catalog.md) indexes 336 products
and 335 middleware manifests. The compatibility ledger tracks which controls
have passed Linux tests for each model and connection mode.

The Synapse reference produced saved macro and shortcut projections. In the
first controlled activation attempt, the scratch window received no A edges
from the macro. Equivalent Synapse trigger and playback behaviour still
requires reference measurements. [Measured boundaries](docs/research/native-macro-playback-runtime.md)

[Implementation evidence](docs/research/implementation-evidence.md) links source
boundaries to pinned Razer artifacts, recovered functions, direct observations
and remaining assumptions. Current installed native hashes have been rechecked.
[Rust/Linux and hardware/DSP acceptance](docs/research/validation-evidence.md)
remain independent requirements; no DSP-equivalence result is established.

Published alpha.10 includes the measured [Linux capture transport](docs/research/linux-input-capture.md),
[isolated worker](docs/research/linux-capture-worker.md),
[source selection](docs/research/linux-input-sources.md),
[admission boundary](docs/research/recorder-admission.md) and
[frame-preserving CLI recorder](docs/research/linux-frame-recording.md).
Eight production guest cases,700 ordinary tests and the release checks passed.
Its private workspace format is schema5; older formats are preserved and refused.

Alpha.12 retains [native GUI source recording](docs/research/native-gui-recording.md)
and adds resizing and installed-session recovery. Its 772 workspace tests pass
(two ignored), along with formatting, strict Clippy, build and all 19
[mandatory CI gates](https://github.com/jonasthim/razinux/actions/runs/48596460864).
The nonpublishing preview and disposable Fedora alpha.11 → alpha.12 upgrade/removal
checks passed. All ten uploaded assets were verified against accepted hashes
before publication. All ten fresh public downloads match candidate, preview and
API hashes/sizes; the public AUR recipe fetched and verified the Arch package.
[Release evidence](docs/releases.md#published-window-resizing-and-installed-session-recovery--010-alpha12)

Fourteen private X11/Fluxbox checks exercise native resizing with the unchanged
1280 × 800 default and a requested 1056 × 726 minimum. The development GUI
also grew and shrank on Weston Wayland via edge and corner drags. On KDE’s
KWin Wayland 6.8.4 at 100% scale, both the installed alpha.12 and development
GUI resized from an edge and a corner, reached the minimum and grew back to
1280 × 800.
The desktop user had access to all eight Razer HID nodes present during the inventory check;
physical GUI recording, inactive-seat ACLs, multi-source capture and physical
controls remain unverified or unfinished. [Access scope](docs/device-access.md)

Saved macros retain [explicit key identities](docs/research/macro-key-identity.md)
and [integer microseconds](docs/research/macro-timing.md), with exact decimal
millisecond editing. Pre-1.0 migrations are not provided.

Prereleases ship at tested milestones. APIs and data formats may change before
1.0. Razinux reports unreadable workspace data and preserves the files.
[Release policy and history](docs/releases.md)

See the [documentation index](docs/README.md) for runtime details, design
references and contribution checks. Razinux is independent of Razer and is
licensed under the [MIT License](LICENSE).
