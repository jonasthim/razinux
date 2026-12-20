# Development progress

Razinux is working toward verified Synapse 4 parity in Rust. The
[compatibility ledger](parity.md) tracks the full scope and evidence by feature.

## Current regular release

Version [0.1.33](releases/v0.1.33.md) consolidates fifteen development milestones, expanding saved mouse Buttons and Lighting, keyboard Keys and Lighting, and headset microphone settings. All 68 isolated packaged desktop trials, the AppImage upgrade, binary AUR recipe rebuild and ten public downloads passed verification. The live product page matches its deployed source. Physical application and the remaining vendor behaviour are tracked in the parity ledger.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.33) · [Publication evidence](releases.md#verified-0133-release) · [Product page](https://razinux.thim.dev/)

## Published development previews

Alpha.67 edits the six Naga V2 Pro wheel presets, cycling order and both
saved custom curves. The packaged desktop verified independent curve edits,
Discard, and a save-and-reopen cycle. All ten downloads matched the accepted
CI build, and the downloadable Arch recipe rebuilt from the published package.
Live device writes and foreground activation remain in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.67) ·
[Alpha.67 release notes](releases/v0.1.0-alpha.67.md) ·
[Publication evidence](releases.md#published-naga-v2-pro-saved-wheel-editor--010-alpha67)

Alpha.66 adds DeathAdder V3 HyperSpeed saved Performance and Buttons.
Viper V3 Pro and DeathAdder V3 HyperSpeed can save separate in-game polling
rates and edit the active DPI stage with stage cycling off. All ten downloads
matched the accepted CI build, and the downloadable Arch recipe rebuilt.
Live game detection and physical application remain in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.66) ·
[Alpha.66 release notes](releases/v0.1.0-alpha.66.md) ·
[Publication evidence](releases.md#published-deathadder-v3-hyperspeed-saved-editors--010-alpha66)

## Editing saved mouse profiles

In alpha.61, **Gear → Configure → Buttons** and
**Gear → Configure → Lighting** offer **Edit saved settings** when the active
profile has a single compatible mouse entry with settings for that page.
**Save to profile** keeps the draft in that profile. Use **Device assignments**
or **Device brightness** to return to the mouse's reported values.
Physical button remapping and lighting changes still require hardware
verification.

The desktop opens **Edit saved settings** from a profile
card's menu when it contains supported saved mouse assignments. The Buttons
page edits the primary key of an existing assignment and preserves its
button, layer, sideplate and modifier order. Saving updates the selected
profile, including inactive and unassigned imported profiles. Device
Apply is disabled on this page.
[Profile editor evidence](research/naga-button-assignment.md#editing-a-saved-profile-without-a-device)

In the development build, **Ctrl+K** also finds **Edit saved settings**
by profile or mouse name. The result opens the saved Buttons page for
that pair, including inactive profiles and unassigned imported profiles.

Alpha.44 also offers **Keyboard key…** to change the sided
modifiers in an existing saved assignment. **Choose key** stages the edit
and **Save to profile** commits it. The preview shows the modifier order.
[Shortcut editing evidence](research/naga-button-assignment.md#changing-saved-modifiers)

The Buttons page in alpha.44 also retargets an existing saved macro link.
Changing which macro the button points to keeps its sideplate, layer and
playback option. The native test reopened the updated link after restart.
[Saved macro link evidence](research/naga-profile-macro-links.md#changing-a-saved-macro-link)

The alpha.45 Buttons page shows saved **Hold for second layer**
assignments. A saved Naga Pro Base-layer sideplate key can become a hold,
and an existing hold can become a chosen key. Changes stay in the
profile draft until Save.
[Saved layer-hold evidence](research/synapse4-profile-files.md#changing-saved-layer-holds)

The alpha.46 Buttons page can also change an existing saved Naga Pro
sideplate key into a click, Forward, Back or Disabled on either layer.
Use **Keyboard key…** on a saved mouse action to choose a key or chord.
Edits stay in the profile draft until **Save to profile**.
[Saved key-to-action evidence](research/synapse4-profile-files.md#changing-a-saved-sideplate-key-to-a-mouse-action) ·
[Saved action-to-key evidence](research/synapse4-profile-files.md#changing-a-saved-mouse-action-to-a-key)

The alpha.47 Buttons page can also replace a saved Naga Pro sideplate key
or mouse action with an existing macro. The draft uses the **Once** playback
mode and persists after **Save to profile**.
[Saved side-button macro evidence](research/naga-profile-macro-links.md#assigning-a-saved-side-button-to-a-macro)

The alpha.47 Buttons page can also save ten media choices on an
existing Naga Pro sideplate key or mouse action, including
**Media: Play / pause**. The Synapse profile importer keeps these assignments
on all three plates and both layers. The edited profile is available
with the mouse disconnected.
[Saved media evidence](research/synapse4-profile-files.md#media-assignments-in-naga-pro-profiles)

The alpha.48 saved Buttons editor offers **Turbo…** for existing
Naga Pro click, Forward and Back rows. It can stage and save a repeat
rate while preserving the original sideplate and layer.
[Click repeat evidence](research/synapse4-profile-files.md#editing-saved-click-repeat)

The wired Naga Pro lab also offers **Turbo…** directly in **Gear →
Configure → Buttons**. Set a repeat rate, then **Apply to device**. After
readback confirms the assignment, **Discard** restores the original
button mapping.
[Wired repeat-while-held verification](research/naga-button-assignment.md#repeat-while-held-clicks-in-the-wired-lab)

## Editing saved mouse performance

For Naga Pro, Viper Mini and Basilisk V3, use **Profiles → Edit saved settings →
Performance** to select a DPI stage, edit its values and change the wired
polling rate. The saved editor uses each model's verified profile limits.
Viper Mini keeps its axes coupled. The same draft dock is available on
Performance and Buttons, so **Save to profile** keeps both sets of changes
in one workspace update. **Discard** restores the saved values. Live device
application still requires physical verification.
[Naga Pro export evidence](research/synapse4-profile-files.md#prepare-a-wired-naga-pro-draft) ·
[Viper Mini export evidence](research/viper-mini-dpi.md#import-saved-viper-mini-performance) ·
[Basilisk V3 export evidence](research/basilisk-v3-scroll.md#import-a-saved-basilisk-v3-profile)

Cobra Pro and both DeathAdder V3 Pro editions also expose independent wired
and wireless polling rates in saved Performance settings. Enabled banks show
their visible stages for editing. Disabled banks show the stored standalone
DPI. Saving keeps hidden stages and their values intact.
[Cobra Pro saved performance](research/cobra-pro-profile.md#editing-saved-cobra-pro-performance) ·
[DeathAdder V3 Pro saved performance](research/deathadder-v3-pro-performance.md#edit-saved-dpi-and-polling-rates)

The Viper V3 Pro development editor also imports and changes saved mouse
rotation. The angle stays in the profile when Rotation is disabled.
Physical cursor movement remains open.
[Viper V3 Pro rotation evidence](research/viper-v3-pro-performance.md#saved-mouse-rotation)

The Viper V3 Pro Smart Tracking reference replay exercised symmetric and
asymmetric cut-off, request refusals and device-local storage. Physical
settings and readback remain open.
[Viper V3 Pro Smart Tracking evidence](research/viper-v3-pro-performance.md#smart-tracking-reference)

The Viper V3 Pro saved Performance page lets you select a preset or edit
a custom speed-dependent sensitivity curve. It retains the points and
compiled samples in the profile. Physical application remains open.
[Viper V3 Pro saved curve evidence](research/viper-v3-pro-performance.md#editing-a-saved-curve)

The DeathAdder V3 HyperSpeed development editor imports saved DPI stages,
per-stage X and Y settings, wired and wireless rates, in-game polling
preferences, Rotation and speed-dependent sensitivity. **Edit saved
settings → Performance** reopens the imported settings after restart.
The profile stays unassigned.
[DeathAdder V3 HyperSpeed performance evidence](research/deathadder-v3-hyperspeed-performance.md)

The DeathAdder V3 HyperSpeed **Buttons** page edits the eight recovered
inputs across Base and Second. Import keeps supported chords, mouse actions,
media, sensitivity actions, paired holds and linked macros.
[DeathAdder V3 HyperSpeed button evidence](research/deathadder-v3-hyperspeed-buttons.md)

For Viper V3 Pro and DeathAdder V3 HyperSpeed saved profiles, **In-game
polling** sets separate wired and wireless rates. Switching it off preserves
both rates for the next time it is enabled. Saving the profile keeps ordinary
polling rates intact.
[Saved in-game polling evidence](research/saved-in-game-polling.md)

For Viper V3 Pro and DeathAdder V3 HyperSpeed, **Enable stages** controls
saved sensitivity stage switching. With switching off, the editor still
changes the active stage's DPI. Saving preserves the other stages.
[Saved DPI stage bank evidence](research/saved-dpi-stage-bank.md)

## Naga V2 Pro saved wheel

Alpha.67 imports the six wheel presets, cycling order, linked
or independent custom curves and browsing preferences from a Synapse profile.
**Edit saved settings → Performance** changes the mode, cycling order,
tension, steps and curve points. Saving preserves both curve directions
across a resident restart. Applying wheel settings to a connected mouse and
activating browsing mode by application remain in development.
[Saved wheel evidence](research/naga-v2-pro-wheel.md)

## Basilisk V3 saved wheel

**Edit saved settings → Performance** edits Tactile or Free-spin mode,
scroll acceleration and automatic switching on saved Basilisk V3 profiles
that contain wheel settings. A desktop save and restart preserved all
three fields. Physical application and wheel behaviour remain open.
[Wheel editor evidence](research/basilisk-v3-scroll.md#edit-saved-wheel-settings)

## Cobra Pro saved lighting

**Edit saved settings → Lighting** edits brightness and smart dimming
in a saved Cobra Pro profile. Each switch keeps its saved percentage
when switched off. **Save to profile** persists both settings alongside
the existing profile. Physical lighting still needs device verification.
[Saved lighting evidence](research/cobra-pro-profile.md#editing-saved-lighting)

## Naga Pro and Viper Mini saved brightness

**Edit saved settings → Lighting** edits the saved switch and percentage on
supported Naga Pro and Viper Mini profiles. Their stock presets include the
reference brightness value. Linux desktop tests saved a nonzero enabled level
and then zero disabled, with all other profile fields preserved after restart.
[Saved Naga Pro evidence](research/naga-lighting.md#edit-saved-brightness) ·
[Saved Viper Mini evidence](research/viper-mini-lighting.md#edit-saved-brightness)

## Basilisk V3 saved brightness

**Edit saved settings → Lighting** edits the saved switch and percentage on
Basilisk V3 profiles containing brightness. The original Synapse writer and
reader replay confirmed the 70% stock setting and the transitions between
enabled and disabled values. Physical lighting still needs device verification.
[Saved Basilisk V3 lighting evidence](research/basilisk-v3-scroll.md#edit-saved-brightness)

## Naga Pro Audio Meter

The Rust lab matches 412 uniform colour frames from the Synapse native
renderer with synthetic endpoint peaks, and 24 complete wired USB report
bodies. Development profiles preserve saved Audio Meter settings. Live audio
routing, startup blending and physical lighting still need validation.
[Renderer and USB evidence](research/naga-audio-meter.md)

## Viper Mini brightness controls

The lab desktop applies and restores stored Logo brightness for the
simulated wired Viper Mini with firmware 1.3. The native resident
verified the exact original brightness byte after a fresh read in a
Linux USB guest. The release desktop offers readback while physical
brightness changes and restoration await acceptance.
[Desktop and USB lab results](research/viper-mini-lighting.md#desktop-apply-and-restore-in-the-isolated-lab)

## Huntsman V3 Pro controls

The development build imports saved Huntsman V3 Pro actuation and release
thresholds from Synapse 4 exports. Profiles preserves the profile-level pair
and the raw threshold entries per key and layer as an unassigned keyboard.
[Export replay and import](research/synapse4-profile-files.md#import-huntsman-v3-pro-actuation)

The development build verifies actuation, Rapid Trigger and single-pair
Snap Tap edits against isolated fixtures derived from the pinned Synapse 4
reference. It also checks entering and leaving adjustment mode. These operations
still need physical key behaviour, restoration and reconnect validation.
[Keyboard protocol and replay evidence](research/device-catalog.md#huntsman-v3-pro-actuation-edit-in-the-rust-lab)

## Naga Pro side-button input verification

The wired assignment read still returns the same reported layer for both
requests. A Linux diagnostic now isolates the two relevant evdev endpoints
and checks a deliberate side-button tap during each remap checkpoint. It
verified the two input paths and rejection cases in a disposable USB guest.
A combined guest trial verified edit, three input checkpoints and
restoration. It rejected stale input even when the edited assignment readback
matched, then verified the restored assignment and key. Physical button input
and assignment edits remain pending.
[Capture procedure and evidence](research/naga-side-button-linux-input.md)

The published `naga-firmware-status` diagnostic reports the four firmware
fields on the wired Naga Pro. The physical baseline returned `2.1.0.0` in
mode `0/0`.
[Extended firmware evidence](research/naga-extended-firmware.md)

The published `naga-button-banks-status` diagnostic reads both
onboard banks over the wired connection. All 30 action rows matched
between banks on the measured slot 1 profile. A later reversible edit
can now compare both complete banks before testing emitted input.
[Button bank evidence](research/naga-button-banks.md)

The isolated wired Naga Pro lab verifies an edit and restore when both
individual reports carry the same mode byte. It compares all 60 rows
before and after the bounded edit and verifies the simulated key separately.
Physical edit and input acceptance remain open.
[Shared-mode edit and restore](research/naga-button-banks.md#shared-mode-in-the-isolated-edit-and-restore-trial)

The isolated resident and USB worker also verified a Base-layer edit and
restore through the same job path the desktop uses. Mismatching snapshots
withheld edit eligibility, and a simulated edit affecting both banks
returned an unconfirmed outcome after one write.
[Resident and USB worker evidence](research/naga-button-banks.md#shared-mode-resident-and-usb-worker-replay)

The isolated X11 desktop also exercised **Apply to device** through the
actual resident and USB worker. Side button 6 showed Key 7 on the Base
layer, stayed at Key 6 on the Second layer and returned to Key 6 after
restoration. Staging and discarding produced zero writes. Stale readback
left the assignment read-only in two separate runs.
[Desktop round trip](research/naga-button-banks.md#wired-rebind-through-the-linux-desktop-and-usb-worker)

The measured banks contain no onboard Hold for second layer assignment.
The offline trial verifier can now check temporary Hold provisioning and
restoration around the two-layer input trial. Its synthetic replay accepts
the exact setup and confirms all 60 original rows after restoration.
Physical Hold press and release still require a separate observation.
[Trigger trial evidence](research/naga-side-button-linux-input.md#checking-temporary-hypershift-provisioning)

The pinned Synapse replay left refused assignment rows empty and returned
the profile even when all twelve reads failed. Razinux requires complete
readback before a button edit can use the assignment as its baseline.
[Refused read evidence](research/naga-button-assignment.md#refused-assignment-reads)

The pinned Synapse writer and reader preserved click and Disabled
assignments on all three Naga Pro plates in an isolated replay. The
development importer keeps the click, Disabled and turbo settings in
saved profiles and shows their count before import. The saved Buttons
page can change an existing click or Disabled assignment on either layer.
Assign another saved left click on the same plate and layer before
replacing its last one.
[Saved click and Disabled evidence](research/synapse4-profile-files.md#click-and-disabled-assignments-in-naga-pro-profiles)

## BlackWidow V4 and Huntsman V3 Pro onboard assignment research

Both pinned Synapse 4 engines exercised the edit and restore of a plain key
in each layer with simulated device replies. Independent reads exposed
partial slot success in both models. The isolated Linux USB guest verified
the single-slot Rust edit and restore through HID against both captures.
The batch lab reports each verified slot outcome and rechecks the final
state after mixed results. The native Linux HID lab session passed the
BlackWidow replay, including the lock, parent and uncertain-session checks.
The slot reader matches both stock layout traces and rejects aliased layer
replies. The plain-key planner rebuilds the mixed fixture mappings from raw
rows and verifies their stored hashes. The native HID lab read both
fixtures, changed one Normal key, independently reread the slot and
verified full restoration. A staged edit now requires the entire slot to
match before writing and verifies the entire result afterward. Unmapped
assignment types, physical mapping collection, delivered input and
reconnect remain open before desktop controls can be enabled.
The lab's isolated device worker now carries the read and explicit Apply
across separate processes, binding the draft to its observed slot and
USB connection generation.
Feature-gated builds can run those jobs through the per-user service
using the inventory connection handle. The Linux guest verified both
fixtures through that service. In the desktop lab, **Keys** can read,
stage, discard and apply one plain tap assignment through that route
with a supplied lab layout.
The native slot reader and per-user service can also choose the
observed stock or UK button table from the edition report for a known
model and slot. The service checks that the edition stays the same
during the read. A staged edit checks that edition before the key and
metadata writes and after readback. The desktop lab now picks its
display layout and assignment templates from the reported edition.
The lab worker can apply a plain key edit using the built-in stock
catalogue or the Huntsman UK table. In the native guest it confirmed
Normal and Hypershift edits, full restoration and refusal to write when
an omitted raw row changed. The built-in desktop layouts cover US English for both models and UK
English for Huntsman V3 Pro. Physical keyboard remapping verification
remains open.
[Assignment evidence](research/keyboard-assignment-transport.md#rust-verification)

## Earlier alpha.35 acceptance

Alpha.35 adds resident app-profile selection on X11 and KDE Wayland and
Naga Pro on-board profile readback through a linked USB receiver. The
BlackShark CLI can leave an explicitly selected playback EQ route under the
resident. The exact portable package passed the X11 profile-switching
test. The extracted AppImage reproduced the measured Windows EQ samples
on an isolated stereo PipeWire graph. Physical remapping, profile
selection and headset output remain in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.35) ·
[Alpha.35 release evidence](releases.md#published-resident-profiles-and-receiver-readback--010-alpha35)

## Earlier alpha.34 acceptance

Alpha.34 adds matching cable and receiver paths in Gear, numbered Naga Pro
sideplate diagrams and the wired Device page's observed profile IDs. The
packaged desktop read the wired profile and button assignments. The packaged
EQ worker exited cleanly after the selected PipeWire graph disconnected.
Physical remapping remains in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.34) ·
[Alpha.34 release evidence](releases.md#published-naga-pro-grouping-and-readback--010-alpha34)

## Viper Mini button assignment research

The source-only capture tool records the active profile and both requested
button layers on the measured Viper Mini USB interface. The offline Synapse
engine replay reproduced an aliased reply and the Linux guest verified that
the collector preserves the requested and reported layers independently.
The isolated lab desktop now reads the same assignments through the
resident. The Buttons page keeps the requested layer and reported
mode visible when the two differ. Physical assignment capture, edit
and emitted input remain open.
[Viper Mini resident and desktop evidence](research/viper-mini-assignment-capture.md#resident-and-desktop-readback-in-the-isolated-lab)

The isolated USB lab also verifies a resident edit of the alternate-layer
Back button from Forward to wheel click and restores Forward. It confirms
normal-layer Back at both checkpoints. The resident reports an
acknowledgement with unchanged readback as unconfirmed and rejects status
polls from a different client. The lab desktop now stages that edit and
its restoration on **Buttons → Second layer** and submits them only after
**Apply to device**. Discard, uncertain readback, and the aliased-row
read-only state passed the native desktop run. Physical assignment capture,
edits and emitted input remain open.
[Viper Mini capture procedure](research/viper-mini-assignment-capture.md) ·
[Resident edit and restore evidence](research/viper-mini-button-assignment.md#resident-edit-and-restore) ·
[Desktop edit evidence](research/viper-mini-button-assignment.md#buttons-desktop-editor)

## Earlier alpha.33 acceptance

Alpha.33 exposes USB playback observations through the CLI and resident and
requires the current PipeWire graph cookie for EQ. The packaged route stops
when the selected sink or graph disappears. The wired Naga Pro and idle
receiver passed the packaged read-only connection check.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.33) ·
[Alpha.33 release evidence](releases.md#published-playback-routing-and-naga-connection-diagnostics--010-alpha33)

## Earlier alpha.32 acceptance

Alpha.32 ships `razinux blackshark-eq` and the matching stereo PipeWire
plug-in. The accepted portable, binary AUR and AppImage packages matched
3,584 aligned Windows samples per channel at 48 kHz on isolated graphs.
The headset Audio page, physical audio validation and physical button
remapping remain in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.32) ·
[Alpha.32 release evidence](releases.md#published-blackshark-playback-eq--010-alpha32)

## Earlier alpha.31 acceptance

Alpha.31 adds wired Naga Pro proximity sensor readback. The exact packaged
desktop and resident displayed the sensor data from the attached firmware
2.1 device. The public downloads match the accepted main build, including the
binary AUR recipe and its advertised Arch package. Physical remapping and
lift-off adjustment remain in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.31) ·
[Alpha.31 release evidence](releases.md#published-wired-naga-pro-proximity-sensor--010-alpha31)

## Earlier alpha.30 acceptance

Alpha.30 adds wired Naga Pro lighting effect readback and the X11 window
picker. The exact packages passed a private desktop upgrade from alpha.29,
AppImage restart, an isolated Arch install and removal, and a Linux USB
replay through the release resident. Physical button remapping remains
in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.30) ·
[Alpha.30 release evidence](releases.md#published-wired-naga-pro-effects-and-x11-window-picker--010-alpha30)

## Earlier alpha.29 acceptance

Alpha.29 adds tray operation, resident restart and the X11 focused-profile
preview. The accepted packages passed isolated Arch installation,
the desktop upgrade from alpha.28, AppImage restart, tray lifecycle on X11 and
KDE Wayland, and X11 profile resolution after a window manager restart.
Physical button remapping remains in development.
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.29) ·
[Alpha.29 release evidence](releases.md#published-tray-resident-restart-and-x11-profile-preview--010-alpha29)

## Earlier alpha.28 acceptance

[0.1.0-alpha.28](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.28)
adds opt-in desktop login startup and reads the stored sleep timeout and
low-battery threshold on the tested wired Naga Pro. The packaged desktop
passed the login and power readback checks. Physical button remapping remains
in development.
[Alpha.28 release evidence](releases.md#published-desktop-login-and-naga-pro-power-readback--010-alpha28)

## Earlier alpha.27 acceptance

[0.1.0-alpha.27](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.27)
refreshes Naga Pro assignments after a supported sideplate change. The
packaged desktop preserved the six-button readout through an unchanged
hardware check. The isolated Linux replay verified the twelve-to-six
transition. Physical remapping remains in development.
[Alpha.27 release evidence](releases.md#published-naga-pro-sideplate-refresh--010-alpha27)

## Earlier alpha.26 acceptance

[0.1.0-alpha.26](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.26)
connects **Macros → Test** to saved one-shot playback. The packaged KDE
Wayland desktop passed permission, cancellation, stale workspace rejection
and release of a held key on Stop, navigation and close. It also ran
against the published alpha.25 resident in the same workspace.
[Alpha.26 release evidence](releases.md#published-desktop-macro-test--010-alpha26)

## Earlier alpha.25 acceptance

[0.1.0-alpha.25](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.25)
adds a searchable **Devices** catalogue with 297 models and manual one-shot
CLI playback for saved Linux macros. Packaged KDE Wayland playback passed
permission, cancellation and held-input release tests. The Naga Pro receiver
readouts passed the packaged Linux USB replay, and the Arch package and
alpha.24 upgrade checks passed.
[Alpha.25 release evidence](releases.md#published-device-catalogue-and-one-shot-macros--010-alpha25)

## Earlier alpha.24 acceptance

[0.1.0-alpha.24](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.24)
reads the Naga Pro's twelve side assignments and stored brightness through
its linked USB receiver when the mouse reports firmware 2.1 and the
twelve-button plate. Gear puts idle receivers and receivers with an unknown
link state under **USB receivers**. The Linux desktop showed both readouts
on the physical device. Assignment editing and wireless lighting editing
remain in development.
[Alpha.24 release evidence](releases.md#published-naga-pro-receiver-readouts--010-alpha24)

## Earlier alpha.23 acceptance

[0.1.0-alpha.23](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.23)
shows all twelve side-button assignments on the cabled Naga Pro with firmware
2.1 and the twelve-button plate. The packaged X11 desktop also verified the
second-layer read and cleared results when leaving the Buttons page. The Device
page shows the firmware reported by battery and on-board slot reads.
[Alpha.23 release evidence](releases.md#published-naga-pro-twelve-button-sideplate--010-alpha23)

## Earlier alpha.22 acceptance

[0.1.0-alpha.22](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.22)
reads six side-button assignments on the measured wired Naga Pro plate. Gear
shows the idle dongle under USB receivers. The packaged desktop and CLI
confirmed the wired readout, and six Linux USB guest replays covered the
previous receiver and Viper Mini readouts. Assignment edits and other
sideplate paths remain in development.
[Alpha.22 release evidence](releases.md#published-naga-pro-side-buttons-and-receiver-status--010-alpha22)

## Earlier alpha.21 acceptance

[0.1.0-alpha.21](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.21)
adds readouts for the measured Viper Mini USB connection and Naga Pro active USB
receiver. Gear distinguishes the cable from the dongle. The exact packaged
readouts passed six Linux USB guest replays, and the upgrade replay used the
published alpha.19 helper. Automatic grouping and physical edits remain in
development. [Alpha.21 release evidence](releases.md#published-viper-mini-and-naga-pro-receiver-readouts--010-alpha21)

## Earlier alpha.20 acceptance

[0.1.0-alpha.20](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.20)
recovers an idle alpha.12 helper left running during the reported upgrade.
It also adds the wired Naga Pro proximity sensor diagnostic. The AppImage,
Arch, Debian, RPM, portable and downloadable AUR formats share the same binaries.

The published builds match the accepted main build at `19c3041`. The packaged
desktop replaced the actual idle alpha.12 helper and preserved the saved
workspace. A busy helper or a different workspace remained in use.
[Release evidence](releases.md#published-resident-upgrade-recovery--010-alpha20)

## Earlier alpha.12 acceptance

[0.1.0-alpha.12](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.12)
adds native edge/corner resizing, guarded initial Rescan retry after explicit
resident replacement, and collision-safe archival of the two exact historical
installer-owned access policies. Unknown administrator overrides remain protected.
Access activation accepts the observed native udev 262 socket alias and actual
sound-input topology. No automatic resident kill, state reset, schema conversion,
hardware setting write or new production dependency is added.

Exact source `0d354a0` passes 772 workspace tests (zero failed, two ignored),
formatting, strict Clippy, build and all 19
[mandatory CI gates](https://github.com/jonasthim/razinux/actions/runs/48596460864).
The [nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/48599498934)
and [Fedora alpha.11 → alpha.12 upgrade/removal](https://github.com/jonasthim/razinux/actions/runs/48599504514)
passed. The publisher hit GitHub HTTP 500 after an empty draft existed; the same
draft was completed with all ten accepted assets, verified before publication.
All ten fresh public downloads match candidate, preview and API hashes/sizes.
The public AUR recipe fetched and verified the Arch package in an empty
credential-free cache; no AUR registry entry is published.
[Release evidence](releases.md#published-window-resizing-and-installed-session-recovery--010-alpha12)

Fourteen private X11/Fluxbox resize checks passed. In a separate Weston 15.0.1
session the development GUI in demo mode grew and shrank by dragging the right edge and
bottom-right corner. It advertised a 1056 × 726 minimum. Weston allowed a drag
to 960 × 660, where Gear still scrolled, and a return to the 1280 × 800 default. These checks cover Weston
and Fluxbox. KDE Wayland resize behaviour remains to be measured.

Native GUI selected-source recording, consent, Stop/Cancel and
transactional drafts remain available. Save remains explicit and Test remains
demonstration playback.

Schema5/protocol8 are unchanged. Close the GUI and stop the old resident using
its matching previous-version binary before updating all components. Older
schemas are refused and preserved; no migration is provided before 1.0.
[Upgrade instructions](releases/v0.1.0-alpha.12.md#upgrading-and-private-data)

## Installed desktop and next device work

Installed alpha.12 inventory was recovered by replacing a stale alpha.11
resident, and the user confirmed Gear visible. Earlier state and historical
rule backups remain preserved. Current active-user access works
for eight observed Razer HID nodes. This is a local observation, not inactive-seat
revocation or physical GUI recording acceptance.

The Viper Mini `008a` exposed three HID interfaces. The Naga Pro receiver
`0090` exposed five. With the Naga connected by cable, Linux identified product
`008f` and four interfaces. Published alpha.12 listed those interfaces
individually. Source commit `0b0c0df` grouped them by observed USB parent.
Its 790 workspace tests and all 19 mandatory CI gates passed.
[Grouping CI](https://github.com/jonasthim/razinux/actions/runs/48626524040)

The Naga returned five sensitivity rows on both connections on firmware 2.1.
In alpha.16, **Configure** opens the read-only Performance page for
the observed Naga Pro connection. **Read performance** on the wired mouse
displays the stage bank and the stored polling rate when profile 1 is active.
The receiver card offers **Read sensitivity stages**. The resident checks the
selected connection, firmware and mode before accepting the observation.
The Rust DPI transaction passed a USB replay in a disposable Linux guest
using the measured interface descriptor. The replay covered edit and restore,
Busy handling, a stale draft, a wrong active stage and disconnect after SET.
The lab build now runs the same transaction through the locked HID session.
A wrong USB parent and the receiver PID were rejected before the Apply
transaction sent a report.
The isolated device worker returned separate results for pre-write failures,
stale baselines, verified readback and uncertain writes. The guest reproduced
a timeout after SET and observed the worker slot and lock held until the
pending USB reply completed.
The lab resident now exercises read, Apply, restoration and fresh readback
over the normal Unix socket. A client disconnect or deadline kept the result
unconfirmed and prevented a second write while the kernel held the first
worker's slot and lock.
The lab Performance page now exercises an explicit DPI draft and Apply
against the simulated wired connection. Discard sent no Apply and an
unconfirmed result required a fresh read before another edit. The normal
desktop build remains read-only.
Native editing and Apply still require the physical Synapse edit and
restoration experiment and independent Linux readback. [Naga observations](research/naga-read-state.md#performance-editor-in-lab-builds)
· [Polling observations](research/naga-polling.md)

The wired Naga polling lab can now apply a stored rate and read it back in
the same profile. Eight isolated Linux USB cases covered edit and restore,
stale baselines, Busy without resend, mode and slot changes, and disconnect
after SET. The packaged polling row remains read-only pending physical
validation. [Polling lab evidence](research/naga-polling.md#linux-usb-lab-transaction)

The lab resident now carries polling edits through the isolated device
worker. Seven USB guests exercised the normal socket, including readback
after an edit and restore, and lock ownership across a deadline and peer
disconnect. The lab Performance page now stages the advertised rates and
applies them through the dock. Three desktop guests verified discard
without a setting report, edit and restore, an unconfirmed readback and
default read-only behaviour. Physical validation remains open.
[Lab desktop polling evidence](research/naga-polling.md#polling-editor-in-the-lab-desktop)

The wired Naga power experiment now stages sleep timer and battery warning
edits through the resident and isolated USB worker. Nine Linux USB guest
cases verified readback, exact restoration, stale drafts and the device
lock after a timeout or peer disconnect. The native editor still needs to
connect to this path, and physical changes still need validation.
[Power Apply evidence](research/naga-power-setters.md#resident-power-experiment)

The wired Naga returned identical payloads and Hypershift mode for both
layer requests on five top buttons. The `naga-buttons-status` diagnostic
reports the requested selector and returned fields separately. The wired desktop
**Buttons** page shows the same five assignments and preserves the returned mode
when switching the selected request. The source-built GUI and resident passed
an ordinary-user X11 hardware read. Assignment editing still needs
layer-specific readback and observed input. [Desktop readback](research/naga-button-assignment.md#wired-desktop-readback)

The wired Naga Pro's Lighting page reads stored slot 1 brightness for each
reported zone. On USB `1532:008f`, the scroll wheel, logo and backlight all
returned 0%. The recovered decoder, independent Linux capture, Rust CLI and
desktop agreed. Effects, live output and colour remain unmapped.
[Lighting observations](research/naga-lighting.md)

A lab-only brightness Apply verifies a complete brightness readback and
exact restoration through Linux USB and the native resident. Ten disposable
resident cases passed, including a deadline and peer disconnect while a USB
reply was pending. The lab desktop now exercises brightness drafts, verified
Apply and exact restoration through the resident socket. Discard sent no
write and an unconfirmed outcome required a fresh read. The release build
offers readback. Physical brightness writes still need validation.
[Desktop acceptance](research/naga-lighting.md#desktop-brightness-editor-in-the-lab)

The wired lab editor also accepts **All zones**. It verifies independently
that every reported zone has the requested brightness and checks the effect
state. Restore verifies each original brightness byte.
[All-zone edit and restoration](research/naga-lighting.md#all-zone-edit-and-restoration-in-the-linux-lab)

REA recovered the wired Naga effect-list and effect-read queries. Linux
measurements returned six effect IDs per zone and identical effect payloads
for profile selectors 0 and 1. The source-built `naga-effects-status` CLI
matched all nine independently observed replies through the device worker.
Effect editing and observed light output remain open.
[Effect query evidence](research/naga-effects.md)

REA identified the separate Lighting Engine behind all six Naga Quick Effects.
Offline replay captured software-mode requests, native effect arguments and
device-default teardown frames. The render manifest and the wired getters
reported different region lists. Physical colour, frame delivery and
restoration remain open.
[Quick Effects trace](research/naga-quick-effects.md)

The lighting lab now has a Rust render-frame encoder. Four reports matched
the pinned JavaScript renderer byte for byte through a simulated Linux USB
device. REA also traced the archived Windows native writer and found its
different transaction-counter handling. Frame delivery to the physical Naga
and verification of emitted light remain open.
[Frame transport evidence](research/naga-lighting-frames.md)

The lighting lab now runs a guarded static preview as a complete USB
transaction. Eleven guest cases covered mode and frame setup, a lost
connection, and independent restoration checks for brightness and effects.
Seven further Linux guests exercised the normal resident socket. A client
disconnect, expired result or shutdown request kept the preview's device
reservation through cleanup. A changed effect or lost connection left
restoration unconfirmed.
The lab Lighting page sends the latest colour from its swatches or hex field
and verifies restoration through the resident. In the desktop test, leaving
the page dropped the queued colour and an unconfirmed outcome required a fresh
read. Physical light output and restoration remain open.
[Static preview evidence](research/naga-static-preview.md)

Closing a preview connection now stops the animated stream in the USB lab.
The Spectrum test sent 20 matching frames, then reset mode and verified the
original settings before serving another read. Physical output still needs
acceptance. [Cancellation evidence](research/naga-static-preview.md#stopping-an-in-flight-preview)

Discard in the Gear Lighting editor now stops the USB-lab preview while the
page stays open. The desktop confirmed the original settings in 1.34 seconds,
and the workspace was identical after the draft was discarded.
[Desktop acceptance](research/naga-static-preview.md#saved-effect-previews-in-gear)

The wired lighting lab renders fixed single- and two-colour Breathing
from the engine's first black frame through a full preview cycle.
All 527 RGB frames matched the pinned Synapse renderer, and cleanup
verified the original lighting state. One random-colour preview also matched
701 reports across four cycles while retaining the native colour sequence.
Physical lighting still needs validation.
[Startup evidence](research/naga-lighting-startup.md) ·
[Random-colour evidence](research/naga-random-breathing.md)

On KDE Wayland, the open desktop app shows the profile selected by saved
application rules and the fallback. Private KWin tests covered native Wayland
and XWayland class matching, unchanged workspace during focus changes, and
observer unloading after disabling the preference or closing the app.
The resident owns focus observation while app switching is enabled. The
App switching page and `razinux service focused-profile` read the same
selection. The resident continues resolving saved rules after the window
closes. Applying the selected settings to devices remains pending.
[Foreground observations](research/linux-foreground.md)

Linux read DPI stages, device-wide polling and slot 1 logo brightness on the
wired Viper Mini `1532:008a` with firmware 1.3. The captured replies matched
the pinned Synapse decoders, and separate Linux desktop replays showed the
values after explicit reads. Physical editing remains open.
[Viper Mini Performance evidence](research/viper-mini-dpi.md#physical-linux-readback)
· [Lighting evidence](research/viper-mini-lighting.md)

System playback, other families, Chroma, audio/DSP, pairing,
firmware and full Synapse parity remain unfinished.

## Earlier GUI recording and installer access checkpoints

Current source connects the accepted resident frame recorder to a native source
picker, unchecked global-input consent and the existing macro editor. Focus loss
does not end capture; cancellation/loss restores the complete prior draft.
Navigation/window close waits asynchronously for owned capture cleanup. Save
remains explicit; Test remains demonstration playback. 731 workspace tests, four explicit native GUI checks, formatting, strict Clippy
and the build pass. One independent review and one correction pass cover
phase/trigger instructions and visible source-list keyboard focus.
Exact source `3b3743e` passed all19 mandatory [CI gates](https://github.com/jonasthim/razinux/actions/runs/48550959250),
including package extraction, Fedora/Ubuntu installer boundaries and retained
candidate artifacts. The initial Rust1.95 Clippy failure is retained; its
equivalent expiry-condition correction passed the replacement run.
[Behavior and evidence boundaries](research/native-gui-recording.md)

Alpha.11 also stages the scoped
Razer input-event access rule through each existing installer. Rust activation
and native-package final removal refresh exact observed matching event nodes;
conflicting administrator policy remains untouched. Private metadata/command
fixtures cover selection and lifecycle behavior. At that checkpoint, actual
active/inactive-seat ACL changes remained unverified. Current local observations
are scoped above. [Device-access scope](device-access.md)

The combined alpha.11 source passes 743 workspace tests, formatting, strict
Clippy and the build after a fresh review with no blocking findings. Package CI,
preview, upgrade, publication and public-byte acceptance have passed. Multi-source
capture, inactive-seat acceptance, system playback, physical controls and full
Synapse parity remain open.

Playback research found a concrete [output boundary](research/linux-output-bounds.md):
a minimal C-only six-axis device split 256 samples into 19 kernel reports; tested
512/4096 bursts had actual loss. Classification failed in that guest, and
desktop delivery remains unmeasured. These facts gate the native Test path;
they do not widen the existing Rust adapter or establish vendor equivalence.
A separate metadata-only probe on the actual desktop found keyboard/mouse tags
for an ordinary keyboard-plus-pointer descriptor; minimal A-only and
wheel-only descriptors lacked those tags. It emitted no input and verified
temporary-node removal. This informs descriptor policy, not delivery acceptance.

## Completed implementation milestones

Separate [relative motion/wheel measurements](research/linux-relative-motion.md)
matched244 samples and16 report timestamps through both actual Rust capture
paths against independent C. Root checked2227 sealed files,502 Git blobs,
281 current Rust/Cargo files, packed events/writer intervals, executed binaries,
real loss/removal and normal cleanup. These measurements precede the
[accepted frame-preserving recorder](research/linux-frame-recording.md), now
implemented with `record-input`, protocol8/schema5 and byte-chunk transfer.
The single review and correction pass is complete:700 ordinary tests, four
explicit GUI checks, formatting, strict Clippy and the locked build pass.
Eight corrected production guest cases pass at `b49f4e8`; root reconciled2633
sealed files/all512 Git blobs/raw C results/executed binaries and normal cleanup.
The paced actual CLI matches512 reports at255.99 reports/s.
[All19 exact-source CI steps](https://github.com/jonasthim/razinux/actions/runs/48523920628)
pass, including packages, extracted artifacts and disposable Fedora/Ubuntu
installer checks. This milestone is complete; full handoff Task12 and1.0 remain
open. Alpha.10 is published with separate versioned artifact acceptance. No native playback,
compositor, physical or vendor equivalence is proved.

Separate [Linux foreground discovery](research/linux-foreground.md) identifies
the actual KDE backend schema and a successful normal-caller snapshot read.
Only types and counts were retained in that initial probe. Later KWin scripting
measurements used the window class that Razinux stores in each rule.

The current [recorder Stop extension](research/resident-key-recording.md) adds
external completion, configurable Stop keys, a timed CLI and all Linux EV_KEY
codes. After one review/correction pass, 649 ordinary tests (0 failed/1 ignored),
four native GUI checks, fmt/strict Clippy/build and six production guest cases
pass at `a6e9a83`. Root independently checked all 771 sealed evidence files, 502
frozen Git files, 281 current Rust/Cargo files, raw C events, completed drafts,
clock bounds, embedded binaries and cleanup. Exact Rust commit `a6e9a83` passed
[all19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48486160225),
including package assembly, extracted artifacts and isolated Fedora/Ubuntu
installer checks. This is not a new public release.
It is Linux project policy, not recovered Synapse Stop behavior. A separately
checked kernel prerequisite shows that nonpartial Pending can hide an unreported
kernel packet; the drain boundary is explicitly not atomic. Published alpha.9 is
unchanged. GUI integration, full motion/wheel recording and installer access
remain required.

The earlier checkpoint adds [resident key recording](research/resident-key-recording.md)
through explicit source tickets/consent, the actual guarded child and a new CLI.
After one review/correction pass, 629 ordinary tests (0 failed/1 ignored), strict
Clippy/fmt/build and four native GUI checks pass. Seven production guest cases
passed; root independently matched both completed drafts to C timing/Stop-prefix
and held-key policy, verified all 780 evidence files and495 frozen source files,
and reconciled cleanup. Exact Rust commit `2d7220c` passed
[all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48472096771),
including packages, extracted binaries and isolated installer checks. This is not
a new public release. GUI recording remains focused-window based; input-event
access installation and system playback remain unfinished. No vendor behavior
or workspace format changes in this Linux integration milestone.

The earlier [recorder admission](research/recorder-admission.md) adds
timed key observations, explicit Rust partial-buffer state and a resident-side
gate that drains pre-start input and rejects later backdated frames. This is
Linux validation policy, not recovered Razer behavior or an atomic-start claim.
After one review/correction pass,609 ordinary tests (0 failed/1 ignored), strict
Clippy/fmt/build and four native GUI checks pass. Corrected production guest
acceptance matched eight admitted frames, four direct wide frames and eight
observations against independent C evidence. Invalid poll budgets, overlapping
clock intervals and impossible live times now retire instead of admitting input.
Exact Rust commit `538ea01` passed [all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48465905460), including package assembly, extracted binaries and isolated Fedora/Ubuntu installer checks. Global service/GUI recording is not enabled; this candidate is not a new public release.

The earlier checkpoint adds [Linux input metadata discovery](research/linux-input-sources.md)
through the guarded worker, a fixed-root `input-sources [--json]` CLI and mandatory
observed-node checks at capture open. Metadata does not establish access or stable
identity. After one review/correction pass, checks pass 586 ordinary tests
(0 failed/1 ignored), strict Clippy/fmt/build and four explicit native GUI checks.
Host metadata matched an independent observation. Corrected production guest
acceptance matched three CLI/library inventories and 32 independent attributes,
rejected stale selections, opened fresh selections after access setup and
confirmed each successful CLI collected its own worker. This is separate from the published
alpha.9 and adds no vendor behavior, dependency or workspace schema.
Exact Rust commit `c29a52c` passed
[all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48456169968),
including packaged candidates, extracted binaries and isolated Fedora/Ubuntu
installer checks. This candidate is not a new public release.

Separate [startup observations](research/linux-capture-startup.md) now compare
pre-held, completed pre-open and clean input through both actual Rust capture
APIs. Six post-open frames match independent C timestamps exactly. Current-key
snapshots and queued history remain non-atomic; no admission algorithm or global
recording is enabled by these measurements.

Further [Razer REA tracing](research/native-input-enable-disable.md) recovers
queued cleanup continuations and their next virtual-call boundary on pinned
mapping DLL1.3.17.2. Callback movement/posting does not prove delivered releases
or completed cancellation. No Rust vendor behavior is inferred from this static
pass; reference runtime, Linux and hardware/DSP acceptance remain separate.

A later bounded REA pass resolves the wrapper's return-only target and its
conditional branch/thunk companion. The concrete cleanup receiver operation
remains unresolved; these bodies do not prove completed releases or cancellation.
Inclusive source ranges and branch bytes were independently checked, with no
new vendor execution or Rust behavior inferred. [Static findings](research/native-input-enable-disable.md)

Alpha.9 includes an [isolated input capture worker](research/linux-capture-worker.md)
and resident-side typed client. Actual UID 1000 guest execution compared complete
frames/times with an independent C observer, including two 40-sample frames,
key-snapshot queue preservation, removal and cleanup. It preserves raw Linux
values and explicit loss; Ready is not a clean-start guarantee. Global recording,
source selection/permissions, triggers and resident output remain required.
One fresh review led to strict top-level/envelope shape checks and original
absolute-deadline forwarding. The corrected subject passed the same three guest
scenarios; final 558 local workspace tests, strict Clippy/fmt/build and four
explicit native tests pass. Exact Rust commit `8a1b9c1` passed
[all 19 candidate CI steps](https://github.com/jonasthim/razinux/actions/runs/48438559762),
including isolated Fedora and Ubuntu package/installer acceptance.

Alpha.9 preserves [integer microsecond macro intent](research/macro-timing.md),
including exact decimal millisecond editing and bounded playback clock horizons.
Private schema 4 refuses schemas2/3 unchanged; no released alpha.8 asset changes.
This retains measured interval precision, without claiming native playback timing.
The timing milestone passes 542 ordinary workspace tests (one native test is
separately enabled), four explicit native CLI/storage checks, strict Clippy and
the locked build. Actual private desktop/service execution preserved prior
schema2/3 databases unchanged and retained a fresh schema 4 database across
SIGTERM/wait, resident stop and relaunch. This is not a versioned RPM upgrade.
One reviewed clock-error fix ensures pending owned releases can retry even
while the scheduling clock remains behind its last accepted value.
Exact Rust commit 9c10fd7 passed [all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48427235316),
including candidate packaging and isolated Fedora/Ubuntu native acceptance.
Those timing changes are now included in alpha.9; alpha.8 downloads remain unchanged.

The [retained Macro frontend trace](research/macro-frontend-mouse.md) follows
measured raw mouse shapes into recovered editor/compiler branches. It exposes
sign-only wheel conversion, motion grouping and coordinate formulas, without
claiming the current UI loaded those bytes. A fresh read-only query reconfirmed
App Engine executable/ASAR hashes and found no owned debug listener. Actual
frontend and Rust/Linux behavior remain separate tests.

[Validation requirements](research/validation-evidence.md) now explicitly link
vendor decisions to artifacts/functions/runtime observations and require
independent hardware and DSP acceptance. No DSP equivalence is established;
that work remains in the full 1.0 scope. No Logitech protocol/DSP code is used.

A separate [native mouse-recorder observation](research/native-mouse-recorder.md)
compared 18 injected events with 16 callbacks, independent low-level hooks and
window messages. It resolved observed signed wheel data and motion batching;
requested motion differed from delivered motion. The full 64-bit injection tag
mismatched while its lower 32 bits matched, with cause unresolved. Physical inputs,
Linux conversion and native playback remain unverified; no mouse/wheel Rust
behavior was added from this observation. Both owned processes exited, with no
held buttons or exposed Razer USB/HID device afterward.

A read-only reference recheck on 2026-12-09 matched the installed App Engine
4.0.896.29 ASAR, loaded mapping/HID module file hashes and stopped RzCommon/
RzDev_008f drivers to the retained analysis subjects. Further REA work traces
executor construction and queued cleanup, without claiming completed releases.
The [implementation evidence index](research/implementation-evidence.md) now
separates recovered facts, measured behavior, project policy and remaining gaps.

Alpha.9 saves distinct Linux codes, focused physical/logical
labels and aggregate modifiers, retaining each namespace through recording,
editing, held-state ownership and persistence. The identity milestone used private schema3 and deliberately
refused older formats without changing them. Actual accepted alpha.8 binaries
created the schema2 file used in a private runtime refusal/preservation check;
a fresh schema3 GUI process restart retained the exact database and tagged keys.
That identity milestone passed535 workspace tests, strict Clippy and the locked build. Global
capture/resident output integration remains open.
[Key identity and format evidence](research/macro-key-identity.md)

After alpha.8, the Rust Linux capture transport matched an independent C observer
on the same guest virtual input: all43 normal events/19 frames and their exact
monotonic timestamps, plus the held-input prefix in a separate abrupt-exit run.
The actual reader checked its read-only/nonblocking/close-on-exec descriptor,
rejected a wrong input ID and detected normal device removal. The first attempt
exposed EVIOCGKEY queue flushing; snapshots now use an independent client, with
the unchanged event sequence passing. No host input was captured. After one review/correction pass, all525 workspace
tests, formatting, strict Clippy and the locked build passed. GUI/global
recording and resident playback remain unconnected.
[Capture evidence](research/linux-input-capture.md)

REA recovered the USB input-interface enable/disable scheduling and manager
event signalling in eight more native functions. These calls touch execution
state; their acknowledgements do not establish completed cancellation or release.
[Recovered boundary](research/native-input-enable-disable.md)

Alpha.8 ships standalone portable authenticated access setup without a native
Razinux package prerequisite. Cancellation preserves the existing user install.
It also includes fresh-file AppImage input-download retries with unchanged pins,
and the expanded isolated Naga diagnostic. These reads were measured on one
USB `1532:0090` firmware 2.1 device in mode 0: five class1 stages, active rank 3, and a
profile list reporting 5 while returning only ID 1. The incomplete list stays
explicit; reported serial text does not establish stable receiver/child identity.
[Read-state measurements](research/naga-read-state.md)

The reference UI supplied exact saved-macro and Play once shortcut projections.
An independent scratch window received its baseline A pair and all six
Ctrl/Shift/F8 trigger edges, but no macro A output during the observation tail.
The probe data was removed, owned processes reaped and tested keys released.
A later read-only enabled-flag observation was true; its value during the trigger
is unmeasured. Successful native playback and effective mapping remain open.
[Measured macro boundaries](research/native-macro-playback-runtime.md)

The standalone installer flow follows Logilux's approach and shares the pinned
running-helper stream with native and AppImage explicit setup. Application files
are copied only after setup succeeds. The reviewed source and actual portable
archive passed clean Ubuntu cancellation, repeat setup, refresh failure and
private administrator staging/cleanup checks before publication. Real desktop
polkit-agent interaction and live udev activation remain open.
[Installer details](../packaging/README.md)

The new Rust platform output adapter passed a real isolated-kernel observation
as UID 1000: 43 normal events, including separate Enter keys, five mouse buttons,
both wheel axes and explicit owned cleanup. Abrupt writer exit produced the
observed kernel releases. Seven Rust tests and ten offline evidence tests
cover validation, ownership, no replay after partial failure and cleanup. All 499
workspace tests, formatting and strict Clippy passed. GUI/resident playback and
vendor conformance remain open. [Adapter evidence](research/linux-output-adapter.md)

Native physical identity/capabilities/settings, software input/remapping,
remaining device families and full Synapse parity remain open. Real target
desktop polkit-agent interaction, FUSE mounting and live udev activation need
separate acceptance. Containers and isolated Xvfb do not establish those.

No AUR registry entry or AUR credential has been used. Optional stable AUR
publication is prepared with executable metadata validation in a credential-free
job and a fresh publisher handling only accepted digest-bound recipe data.
Stable publication and 1.0 remain disabled until full parity is verified.

REA/Ghidra has decompiled the native HID send/get handlers and mapping-engine
storage path. The recovered contracts distinguish transfer completion,
in-memory mapping updates and physical readback. See the
[native decompilation findings](research/native-control-boundaries.md).

The installed Windows reference now supplies matching loaded-module paths/file
hashes and measured native storage set/get/replacement/deletion and shutdown.
A separate writer/reader experiment found the own key absent in a fresh process;
both exited with code 0. These narrow observations validate neither device
profile application nor physical readback. [Runtime evidence](research/native-storage-runtime.md)

Native REA driver inspection now covers installed RzCommon and RzDev_008f.
Their control/query interface matches across independent passes, and installed
INF bindings identify physical filters and virtual child roles for both Naga
PIDs. This remains static evidence, with the drivers stopped.
[Driver boundaries](research/native-driver-boundaries.md)

Further native driver inspection traces ordinary/second-role mouse and keyboard
connection callbacks and their Windows input markers. The selected request
branches distinguish queued input and staged reports from a physical setting
acknowledgement. These remain static facts; no input event or setting was injected.

Current source also includes a pure Naga normal-stage codec with bounded
decoding and full-bank readback comparison. Its nine software tests cover the
recovered wire contract; physical stage control remains unconnected and
unverified. [Stage-bank evidence](research/protocol-25.md#normal-dpi-stage-banks)

A subsequent actual Linux read captured the class1 stage bank on1532:0090:
active rank 3 of5, IDs1..5 and42 zero-padding bytes, with correlated/checksummed
raw request/response retained. This is measured getter behavior, not a physical
write, vendor-runtime traffic capture or full protocol acceptance.

Recover and implement complete model/state contracts, connect physical device
identity, capabilities and observed settings to the native backend, and verify
explicit Apply/readback workflows. Resident input, profiles, remaining device
families and every full-parity row remain part of the 1.0 goal. Protocol analysis
and software fixtures establish contracts; they do not prove physical support.

## BlackShark V2 Pro audio reference

The pinned product driver package supplies separate playback stream, playback
mode and microphone endpoint processors. All three exposed their registration
properties and accepted matching mono and stereo float32 formats at 48 kHz
in isolated Windows queries before endpoint initialization. An eight-channel
input and stereo output returned different results across the stream and mode
processors. A separate discovery call reproduced the Windows endpoint lookup
error when the lab had no active render endpoint. The stream effect then
initialised with the lab's generic virtual render endpoint and returned
1,536 stereo frames unchanged in a locked run with empty effects settings.
The configured mode effect returned silence in Default and passed the same
signal through bit-for-bit in a direct Raw control. Both calls reported
approximately 10.67 ms. Pairing the stream and mode effects activated one
mixer slot and yielded a nonzero signal delayed by 512 frames. Repeated
captures matched. A Rust model calibrated with the two impulse responses
matched held-out audio through an isolated Linux PipeWire graph within
`7.45e-9` per channel. With the accepted 31-band state and spatial off,
the pinned processor measured about +5.91 and −5.91 dB for the +6 and −6
settings at 1 kHz. REA recovered the EQ filter construction, and an
independent Rust cascade predicted the paired Windows impulse, tone, and
two mixed stereo captures at 48 kHz within `6.75e-9` per sample using the
earlier flat baseline. The same EQ ran in a live, isolated PipeWire graph
and matched the two multiband captures within `4.66e-10` per sample using
the measured flat output. The workspace now builds the tested stereo
plug-in from Rust source. The build-tree CLI applies the EQ to one
selected stereo sink, and isolated WirePlumber runs verified the routed
audio and restoration after the process stopped. The installer, device
Audio controls and physical headset acceptance remain open. A separate
spatial-on fixture faulted during processing setup.
[Audio reference evidence](research/blackshark-v2-pro-audio.md)

## Acceptance still open

The isolated Windows native software recorder now has measured start/stop
callbacks, independent registration/install acknowledgements and activity 0/1/0
without transferring the mouse. A second owned process returned six key edges
matching its foreground scratch window, including the distinction between main
and keypad Enter. Raw recorder flags differ from compiled-output descriptors;
item and lifecycle ticks have different observed domains. Both owned processes
shut down and exited 0. Successful native playback remains unverified; the later
[activation attempt](research/native-macro-playback-runtime.md) retained an
input-only negative trace.
[Recorder observations](research/native-recorder-runtime.md)

Static macro research now distinguishes Windows virtual keys, scan codes,
extension flags and editor/native timing projections. Its complete source
hash/range index is retained, with partial REA coverage stated explicitly.
[Macro contracts](research/macro-execution-boundaries.md)

A separate ordinary-user Rust writer delivered actual key/button/movement/wheel
events inside a private Linux kernel guest. An abrupt writer exit while holding
inputs was followed by kernel release events and device removal in that guest.
This establishes a bounded OS observation, not application system playback or
vendor stop semantics. [Kernel evidence](research/linux-input-kernel.md)

Hosted CI found that the private file-chooser cancellation test could cancel
before its D-Bus fixture had registered a request. The regression now waits for
request registration and deliberately delays fixture setup beyond the old timer.
It still verifies a real `Request.Close` call on the private bus. This changes
test synchronisation only; target-desktop file chooser acceptance remains open.

- Verify discovery and reconnects on physical hardware. Establish stable
  device and receiver-child identities, map capabilities, and verify
  device-specific reads, writes and readback. The Rust application has yet to
  write a physical device setting.
- Complete resident lifecycle, automatic profile switching, global
  recording and system playback. Exercise package installation, upgrades,
  uninstall and native file chooser interaction on target desktop sessions.
- Implement and verify the remaining Synapse device families and feature
  areas, including Chroma, audio and microphone processing, integrations,
  onboard storage, pairing and firmware. [Full parity scope](parity.md)

A bounded Razer REA follow-up recovered a candidate assignment/factory path
through constructor 0x134e44. Its association to the earlier cleanup receiver and
virtual target remain unproved. Root checked all27 evidence files and original
PE ranges/branches. No new vendor behavior or runtime/hardware/DSP claim follows.
[Static scope](research/native-input-enable-disable.md#bounded-constructorassignment-follow-up)
