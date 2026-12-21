# Compatibility ledger

Full Synapse 4 compatibility: **not achieved**.

The target is the complete application. This table records the current boundaries; rows are not removed because their implementation is difficult. Device/firmware/transport-specific rows will expand from the recovered reference inventory.

[Alpha.50](releases/v0.1.0-alpha.50.md) verifies the displayed assignments
for all 11 visible buttons in each onboard layer on the wired six-button
Naga Pro, firmware `2.1.0.0`, slot 1 and mode `0/0`. Live edits still need
physical button output and restoration checks.

[Alpha.31](releases/v0.1.0-alpha.31.md) shows the raw proximity sensor ID,
state and configuration bytes on the measured wired Naga Pro. The packaged
desktop and resident repeated that physical readback on firmware 2.1.

[Alpha.30](releases/v0.1.0-alpha.30.md) adds wired Naga Pro lighting effect
readback and X11 click-to-select window picking. Physical button assignments
remain read-only.

[Alpha.29](releases/v0.1.0-alpha.29.md) adds tray operation, resident restart
and the focused-profile preview on X11.

[Alpha.28](releases/v0.1.0-alpha.28.md) adds opt-in desktop login startup and
readback of stored sleep and low-battery settings on the tested wired Naga Pro.

[Alpha.24](releases/v0.1.0-alpha.24.md) adds full twelve-button plate readback
and stored slot 1 brightness on the measured Naga Pro firmware 2.1 through
its linked USB receiver. Gear puts idle receivers under an expandable
details section. Assignment editing, active-connection identity and other
wireless plate settings remain in development.

[Alpha.21](releases/v0.1.0-alpha.21.md) adds measured Viper Mini USB
sensitivity, polling and brightness readouts, and Naga Pro USB receiver
battery, power, stored polling and top-button readouts. Gear labels each
connection. Automatic cross-transport grouping and physical edits remain
in development.

[Alpha.20](releases/v0.1.0-alpha.20.md) fixes the reported idle alpha.12
resident upgrade and adds a wired Naga Pro proximity sensor diagnostic.

[Alpha.19](releases/v0.1.0-alpha.19.md) adds battery readback for the wired
Naga Pro Device tab and command-line diagnostics for charge, charging, stored
idle timeout and low-battery threshold. All ten downloads match the accepted
main build. The published device pages are read-only.

[Alpha.12](releases/v0.1.0-alpha.12.md) adds native window resizing, guarded initial
Rescan retry after explicit resident replacement and protected maintenance of
known installer-owned access policies. It retains selected-source native GUI/CLI
recording, consent and transactional draft completion/rollback. Exact source
`0d354a0` passes 772 tests (zero failed, two ignored), strict Clippy,
formatting/build and all 19
[mandatory CI gates](https://github.com/jonasthim/razinux/actions/runs/48596460864).
All ten public downloads match accepted candidate, preview and API hashes/sizes;
a fresh credential-free AUR recipe check downloaded and verified the published
Arch package. Fedora alpha.11 → alpha.12 schema5 upgrade/removal checks passed.
No AUR registry listing is published.

Fourteen private X11/Fluxbox resize checks passed. The development GUI also
passed right-edge and bottom-right-corner resize checks on Weston 15.0.1.
KWin Wayland 6.8.4 at scale 1 accepted six gestures each on installed alpha.12
and the development GUI. In all twelve checks its window geometry matched the
size of the buffer presented by the app.
The access helper accepts the observed native udev control alias and sound-input
topology, and refreshes exact observed vendor `1532` nodes. The desktop user could access all eight Razer HID interfaces present during
the inventory check; inactive-seat ACLs,
other transports and physical GUI recording remain unverified. Earlier Linux
capture evidence remains scoped to its original checkpoints; public byte equality
binds candidate execution checks to downloads. [GUI behavior](research/native-gui-recording.md),
[access scope](device-access.md) and
[release evidence](releases.md#published-window-resizing-and-installed-session-recovery--010-alpha12)
retain those boundaries.

The wired Naga’s raw stage bank has been read in the development Gear UI and
checked against independent USB replies. The edit and restoration requests
from the pinned Synapse components matched the Rust packets in a replay
through Linux USB and hidraw. The device replies that represent a change were
simulated. The [physical Linux trial](research/naga-read-state.md#physical-linux-edit-and-restoration)
confirmed **1600 → 1650 → 1600** on both axes of the selected stage after
explicit Apply in Gear Performance. The other four rows stayed unchanged and
the final read matched the complete original bank. [0.1.2](releases/v0.1.2.md)
enables coupled edits to the active stage on the wired firmware and slot
described in the evidence. Pointer displacement, restart persistence and
the installed Synapse write route remain open.
The development source now
reads wired Viper Mini firmware 1.3 sensitivity and polling. Physical outputs
matched the pinned middleware decoder, and the Linux guest replay showed
3200 DPI and 500 Hz in the Performance page. [Viper Mini evidence](research/viper-mini-dpi.md#physical-linux-readback)
[Wired DPI transport evidence](research/naga-read-state.md#linux-usb-replay)

The [wired validation build](research/naga-side-button-linux-input.md#apply-and-restore-from-buttons-in-the-wired-validation-build)
changed Base-layer side button 6 from **6** to **7** in Gear Buttons on the
physical six-button Naga Pro. Linux captured **6 → 7 → 6** before Apply,
after Apply and after Discard. Only the edited assignment changed, and an
independent sweep confirmed the restoration of all 60 rows. The later
[side button 5 trial](research/naga-side-button-linux-input.md#verify-a-letter-assignment-on-wired-side-button-5)
verified **5 → A → 5** and restored both banks. Razinux
[0.1.1](releases/v0.1.1.md) enables the scoped Base-layer edits in the standard
packages. Separate Hypershift input and the installed Synapse route remain open. The
[firmware effect lab](research/naga-effects.md#firmware-effect-edit-and-restoration-in-the-wired-usb-lab)
verified an edit and restoration with simulated USB replies. A later
[traced physical wheel trial](research/naga-effects.md#traced-repeat-on-wired-firmware-2100)
verified Off → Static `#2468AC` → Off with visible light and independent
readback on the measured wired six-button configuration. The regular
[0.1.4](releases/v0.1.4.md) build enables this wheel control. The [0.1.6](releases/v0.1.6.md) control adds arbitrary Static RGB input.
A [physical traced edit](research/naga-effects.md#physical-custom-colour-apply-and-off-on-firmware-2100)
confirmed both selectors for pink and cyan and restored Off. Other zones,
transports, colour accuracy and full Quick Effects rendering remain open.
The [0.1.5](releases/v0.1.5.md) diagnostic verified both brightness
selectors on the measured wired Naga Pro and checked the device context
before reporting the results. The [physical brightness trial](research/naga-lighting.md#physical-brightness-apply-and-restore-on-firmware-2100)
confirmed visible dimming at 50%, restoration to 75%, both selector bytes
and the original Off effect. Version 0.1.6 enables that bounded control.
Other brightness values, effects, zones, transports and persistence remain
open. [Brightness evidence](research/naga-lighting.md#native-linux-selector-diagnostic)

The Viper Mini polling lab verified a device-wide edit and restoration through
Linux USB with simulated replies. The transaction rejects a stale baseline or
an unconfirmed readback. Physical polling changes and cadence remain open.
[Viper Mini polling evidence](research/viper-mini-dpi.md#device-wide-polling-edit-in-the-isolated-linux-lab)

Basilisk V3 uses separate Windows registry roles for its interface 03
control binding and the input filters on interfaces 00 and 01. The pinned
reference code replay reproduced the role flags with fixture replies.
Linux routing and physical settings remain unverified.
[Basilisk V3 driver evidence](research/basilisk-v3-driver-roles.md)

DeathAdder V3 Pro product 182 saved-profile import preserves the full DPI
stage list and separate wired and wireless polling rates. The HyperPolling
edition, product 194, also retains saved wireless rates through 8,000 Hz.
Physical application and measured polling cadence remain open for both editions.
The saved Buttons editor also preserves the original two layers and can
restore both stock assignments when removing a second-layer hold.
[DeathAdder V3 Pro saved profile evidence](research/deathadder-v3-pro-performance.md#edit-saved-button-assignments)

Cobra Pro product 175 saved profiles preserve the DPI stage bank, both
polling rates and two independent light levels. The original writer and
reader replay includes wireless dock rates through 8,000 Hz with fixture
firmware. The saved Buttons editor imports both layers, including
the two sensitivity buttons and profile button, and restores stock
assignments when removing a second-layer hold. Saved macro links retain
their playback options and share one copy of each included macro. The saved
Lighting editor changes brightness and smart dimming independently and retains
the levels when disabled. Physical settings, measured cadence and triggered
playback remain open.
[Cobra Pro saved-profile evidence](research/cobra-pro-profile.md#linked-macros) ·
[Saved lighting evidence](research/cobra-pro-profile.md#editing-saved-lighting)

The development build imports Basilisk V3 saved profiles with independent
DPI axes, polling, brightness, wheel settings and standard macro assignments.
**Edit saved settings → Buttons** edits both layers of the imported profile
and shows the saved macro modes. Physical playback, application and restoration
remain open.
[Basilisk V3 saved-profile evidence](research/basilisk-v3-scroll.md#edit-saved-button-assignments)

Naga Pro profile import preserves the selected software lighting effect and
its mapped settings through a workspace reload and portable profile export.
Static, Breathing, Spectrum, Reactive, Audio and Tidal were verified against
the pinned Synapse writer and reader. **Edit saved settings → Lighting**
changes the saved selection and its mapped parameters. Live preview and
physical rendering remain open.
[Saved effect evidence](research/naga-quick-effects.md#edit-the-saved-software-effect)

The wired Naga returned 500 Hz for global polling and profile 1. Its complete
profile query matched the one generated by the pinned Synapse middleware,
which also decoded the captured reply. A separate wheel-click reassignment
experiment showed that the middleware can report completion after a simulated
device rejects the command. The wired top-button query returned identical
payloads for both layer selectors. Physical polling changes, separate
layer assignments and emitted input still require independent verification. [Polling observations](research/naga-polling.md)
and [button assignment observations](research/naga-button-assignment.md).

Unreleased source `0b0c0df` adds observed USB grouping and loaded-image worker
re-execution. All 790 tests (two ignored), formatting, strict Clippy, build and
[exact-source CI](https://github.com/jonasthim/razinux/actions/runs/48626524040)
pass. The actual metadata worker reports two USB connections/eight HID
interfaces matching direct sysfs. This is separate from published alpha.12 and
does not enable controls or establish stable physical identity.

Separate [relative motion/wheel measurements](research/linux-relative-motion.md)
match both actual Rust capture paths to independent C, including six axes,
wide reports, delayed SYN, real loss and removal. A
[frame-preserving recorder](research/linux-frame-recording.md) is
implemented:700 ordinary tests, four GUI checks and eight independently checked
production guest cases pass after one review/correction pass. All19
[exact-source CI steps](https://github.com/jonasthim/razinux/actions/runs/48523920628)
pass at that earlier recorder checkpoint. The current capture and playback
evidence appears in the table below. Synapse conformance still requires
independent reference measurements.

The earlier [Stop milestone](research/resident-key-recording.md) added external
completion, configurable Stop keys and all Linux EV_KEY codes. Those changes and
the frame recorder are included in alpha.10; their historical guest counts refer
to the named checkpoints, not current full application coverage.

The [BlackWidow V4 and Huntsman V3 Pro assignment study](research/keyboard-assignment-transport.md)
replayed a shared command path in the pinned middleware. Separate replays ran
each model's onboard slot task and profile metadata writes. The Linux USB
guest verified single-slot Normal and Hypershift edits and restoration
against both replays with simulated replies. The Rust batch lab verified
partial success and restoration against both models' recorded checkpoints.
The BlackWidow batch also passed an isolated replay through the pinned
Linux HID session and its lock and parent checks. The lab slot reader
matches both stock selector sequences and requires the complete set of
raw replies. The planner derives the hash for a plain edit from the
measured assignment groups in the slot snapshot. An isolated Linux HID
guest used both fixtures to read an entire slot, edit a key, reread and
verify restoration. It also checked that unrelated assignment drift
rejects Apply before the first write or leaves a completed write
unconfirmed when it occurs during readback. The lab worker carries both
operations across separate processes and rejects a stale draft. The
feature-gated per-user service now routes both operations through the same
worker by inventory connection handle. The feature-gated desktop
uses the handoff's Keys screen to edit one plain tap assignment with an
explicit lab layout. The native reader and per-user service choose a
button list for a known model from the reported edition and verify the
edition again after reading the slot. The isolated Apply path also
checks the edition before the key write, before the metadata writes
and after readback. The desktop uses the reported edition to select a
matching local key map. The worker can use built-in templates for the
two verified stock mapping tables and the Huntsman UK-table editions.
The UK Apply path keeps all raw rows in its readback checks, including
those omitted by the reference hash. The lab desktop includes US-English
key geometry for both models and UK-English geometry for Huntsman V3 Pro.
Installed Windows routing,
other locale diagrams, remaining assignment groups and physical mapping
collection remain open.

The [Viper Mini on-board button study](research/viper-mini-button-assignment.md)
replayed a mouse-specific route. The engine labelled a fixture reply by the
requested layer even when the report identified another layer. The
[Linux capture tool](research/viper-mini-assignment-capture.md) records both
values separately. The optional [resident edit lab](research/viper-mini-button-assignment.md#resident-edit-and-restore)
verifies the slot 1 alternate-layer edit and restoration over simulated USB.
The [lab desktop](research/viper-mini-button-assignment.md#buttons-desktop-editor)
stages that edit and confirms it through session IPC. Physical assignment
reads, edits and input delivery remain open for the Viper Mini.

Development builds import [Viper Mini saved macro assignments](research/viper-mini-button-assignment.md#import-and-edit-saved-macro-assignments)
on both layers and preserve independent paired holds. The preview reports
missing or unsupported links. The saved Buttons editor allows workspace
macro assignments. Physical playback remains open.

The two DeathAdder V3 Pro editions retain [saved macro assignments](research/deathadder-v3-pro-performance.md#import-saved-macro-assignments)
and paired holds. The importer enforces the measured edition-specific
playback modes. Live input and device assignment writes remain open.

Alpha.40 inspects the Synapse 4 profile file envelope, checks its profile
and macro records, and reports saved Huntsman V3 Pro actuation and release
thresholds with `--huntsman-actuation`. It can also prepare an importable
profile containing the supported wired Naga Pro DPI stages, polling rate and
plain key assignments by sideplate and layer. The desktop Import dialog can
preview the same settings using the active Razinux profile as a template.
The same dialog and the CLI can save supported keyboard, mouse-button and
scroll macros as unassigned workspace entries. Other settings, assignment
types and physical application remain open.
[Profile file evidence](research/synapse4-profile-files.md) ·
[Macro import evidence](research/synapse4-macro-import.md)

Development builds import product 678 Huntsman V3 Pro profiles as unassigned
keyboard settings. The workspace preserves the separate profile-level values
and all saved threshold positions per key and layer. It also keeps the
Continuous Rapid Trigger switch and the measured per-key sensitivity fields.
The import retains the Snap Tap switch, pair order and explicit priority.
The saved Keys page edits the ordered pair and toggles the setting while
preserving the pair ID and priority.
It preserves standard keyboard, Disabled and linked macro assignments by
actuation stage and layer. The macro view identifies each saved stage.
The saved Keys page can create a first key or Disabled assignment on
both layers, including in an imported profile with only saved thresholds.
It can change an existing output, remove a deeper assignment or restore
the standard action. A first assignment shares its actuation threshold
with the other layer as in the reference. The editor labels the both-layer
reset for a disabled Base key. It can add a deeper key or Disabled output
at the standard saved threshold, clear Rapid Trigger on that layer and
mirror the assignment when the reference creates the other layer. The
saved Keys page edits first and deeper actuation, shares the first point
across layers and warns when an implicit deeper output will clear.
It also edits the profile's Continuous Rapid Trigger switch while preserving
per-key sensitivity and mappings. The selected key's Rapid Trigger panel can
enable the setting and adjust press and split release sensitivity. The edit
updates that key's saved layers together. **Sync selected** copies to the
chosen keys' Base layer. **Sync all** uses the measured US input catalogue
and updates eligible keys on their existing layers or creates both layers.
**New profile → Start from → Huntsman V3 Pro defaults** creates the measured
US-layout preset with the profile-level actuation points, disabled Continuous
Rapid Trigger and the ordered A/D key pair. Other editions and physical key
behaviour remain open.
[Huntsman V3 Pro default profile evidence](research/synapse4-profile-files.md#start-from-huntsman-v3-pro-defaults)
The import retains the three saved Game mode states and shortcut choices.
The saved Overview edits these settings and restores the focus preference and
shortcut choices when Game mode is re-enabled. On-device application and
Linux shortcut enforcement still need verification.
[Saved Game mode evidence](research/synapse4-profile-files.md#edit-saved-huntsman-v3-pro-game-mode)
Physical actuation, Rapid Trigger, Snap Tap, remap and macro delivery
remain open.
[Huntsman V3 Pro import evidence](research/synapse4-profile-files.md#import-huntsman-v3-pro-actuation) · [Saved Snap Tap evidence](research/synapse4-profile-files.md#edit-a-saved-snap-tap-pair) · [Saved stage editing](research/synapse4-profile-files.md#edit-saved-assignments-by-actuation-stage) · [Rapid Trigger sync](research/synapse4-profile-files.md#sync-saved-rapid-trigger)

For BlackWidow V4 product 647, development builds preserve digital key
remaps, supported modifier chords, repeat rates, disabled keys and standard
macro links with their playback modes by layer in unassigned profiles. The saved Keys page edits the primary output,
disables keys and resets either layer while preserving untouched settings.
The saved Overview edits Game mode, the game-focus preference and the
shortcut choices for imported profiles with a mapped Game mode record.
Special controls, phased macros, combined keyboard and mouse actions, and
other profile settings remain open. Physical remapping and macro playback
still need independent acceptance, along with Linux shortcut enforcement
and game detection.
[BlackWidow V4 import evidence](research/synapse4-profile-files.md#import-blackwidow-v4-key-assignments) · [Saved Game mode evidence](research/synapse4-profile-files.md#edit-saved-blackwidow-v4-game-mode)

Alpha.43 can edit the primary key of an existing saved
mouse assignment without assigning the profile to hardware. It preserves
the imported modifier order and changes only the selected profile.
Alpha.44 adds editing sided modifiers and changing which macro an existing
assignment runs. The macro edit preserves playback, sideplate and layer.
Alpha.45 edits saved Naga Pro click, Disabled and second-layer hold
assignments. Alpha.46 switches saved mouse actions and keyboard shortcuts
and imports Forward and Back assignments. These edits retain their original
sideplate and layer.
Automatic application and physical assignment acceptance remain open.
[Saved profile editor](research/naga-button-assignment.md#editing-a-saved-profile-without-a-device)

The BlackWidow V4 saved Keys page assigns a workspace macro and sets its
playback mode on either layer. [Saved macro editing](research/synapse4-profile-files.md#edit-saved-blackwidow-v4-macro-assignments)
The saved Keys page also edits sided modifiers and repeat on both layers.
[Saved shortcut editing](research/synapse4-profile-files.md#edit-saved-blackwidow-v4-modifiers-and-repeat)

The pinned inter-device editor and profile-file replay covered 15 assignments
for profile navigation, keypad keymap navigation and mouse sensitivity.
The middleware replay demonstrated product-ID matching and paired sensitivity
messages. Duplicate devices still require independently verified physical
identity before Razinux can route those actions.
[Inter-device assignment evidence](research/naga-inter-device-assignments.md)

The Chroma row encoder matches the pinned BlackWidow V4 and Huntsman V3 Pro
middleware frames in isolated replay and is shared with the Naga Pro lighting
lab. Keyboard light output and per-key routing still need physical validation.
[Keyboard Chroma evidence](research/keyboard-lighting-transport.md#shared-rust-row-encoding)

Razinux imports and edits saved Naga Pro text assignments across the three
sideplates and both layers. The pinned middleware replay identifies clipboard
output on press. Linux clipboard delivery and physical activation remain open.
[Saved text assignment evidence](research/synapse4-profile-files.md#saved-text-assignments)

The pinned Naga Pro profile loader returned slot 1 with empty assignment
rows in the refused-read replay. The physical trial still needs independent
readback for each layer and input observations through restoration.

The alternate mapping-mode getter was refused on the tested wired Naga Pro
in mode 0/0. Standard assignment reads still returned the same layer and
assignment before and after that query.
[Alternate getter evidence](research/naga-button-assignment.md#alternate-mapping-getters)
[Refused read evidence](research/naga-button-assignment.md#refused-assignment-reads)

Naga V2 Pro software-profile import preserves its six wheel presets, both
custom curves, wheel flags and saved browsing application names and paths.
The saved Performance editor changes the mode, cycling order, tension,
steps and both curve directions. It can add and remove saved browsing
applications and keeps their list when detection is off. The editor saves
Linux window classes separately from Windows paths and the policy matches
measured classes. The resident resolves the active saved profile's browsing
flag per entry from Linux focus. Applying settings to a physical wheel
and reproducing Linux scroll behaviour remain in development.
[Naga V2 Pro wheel evidence](research/naga-v2-pro-wheel.md)

The pinned Naga V2 Pro wheel tasks and Rust wire codec agree on the wired
active preset, cycle order, custom metadata and generator table frames in
an isolated replay. The Rust curve compiler reproduces the pinned
compiler's Float32 values and the complete report sequence for two saved
curves. The browsing-mode codec matches the global flag reports triggered
by the pinned foreground-app worker. The ordinary receiver replay matches
the wired report bodies and the paired App Engine replay records separate
outgoing and incoming HID lookups. The mode transaction verifies a fresh
cycle order and active-preset readback after an explicit apply. The
custom transaction checks the reported point budget, then verifies
metadata, generator settings and every Float32 table value. The scroll
acceleration transaction verifies the default and associated slots after
a change. The browsing-mode policy matches imported executable names and
verifies the resulting global flag in protocol replay. Live routing of the
resident's browsing decisions and physical output remain open.
[Naga V2 Pro haptic wheel wire reference](research/naga-v2-pro-haptic-wire.md)

The DeathAdder V3 HyperSpeed saved editor imports DPI stages with independent
axis modes, distinct polling preferences, Rotation and sensitivity curves.
Viper V3 Pro and DeathAdder V3 HyperSpeed can edit saved in-game polling
independently of ordinary rates. Game detection, physical readback, receiver
capabilities, live button mappings and firmware acceptance remain open.
[Saved in-game polling evidence](research/saved-in-game-polling.md)

Both saved Performance editors can switch the DPI bank off while editing
the active stage, then switch it back on with the other stages intact.
[Saved DPI stage bank evidence](research/saved-dpi-stage-bank.md)

The DeathAdder V3 HyperSpeed editor uses the recovered eight-input layout
for saved buttons on both layers, including supported macro links.
Physical assignment updates and input timing remain open.
[DeathAdder V3 HyperSpeed button evidence](research/deathadder-v3-hyperspeed-buttons.md)
[DeathAdder V3 HyperSpeed evidence](research/deathadder-v3-hyperspeed-performance.md)

The Naga V2 HyperSpeed and both Orochi V2 product IDs now have saved-profile
import and performance editor coverage for DPI stages, axis preferences and
separate polling rates. Reference exports verify hidden stages and retain the
standalone DPI alongside the selected stage. Physical application, power
preferences and button assignments still require reference and Linux validation.
[HyperSpeed and Orochi configuration evidence](research/hyperspeed-mouse-configurations.md)

Both Orochi V2 saved Buttons editors cover the eight recovered inputs and
both layers, including paired holds, repeat, keyboard chords, media and
supported linked macros. Naga V2 HyperSpeed now imports and edits the nine
top inputs and fixed twelve side inputs on both layers, including paired
holds, linked macros and stock side-key restoration.
Physical application and the remaining vendor actions are still open.

| Area | Current evidence and implementation | Remaining acceptance |
| --- | --- | --- |
| Reference installation | Official App Engine/Synapse 4.0.896 packages acquired; Windows Synapse UI runs and reports frontend 4.0.86.2610281118 | Pin installed frontend/module payloads, complete screen/action inventory |
| Linux device inventory | Independent Rust sysfs enumeration, guarded metadata worker, periodic service monitor and cached Home with frozen paged observations and explicit freshness/failure states. Alpha.16 groups the measured Viper Mini `008a` and Naga Pro `0090` into observed USB cards with service-owned handles. The worker matches direct sysfs. A measured inactive Naga dongle appears under USB receivers while the wired mouse remains configurable. [Receiver identity](research/naga-connection-identity.md#gear-presentation) | Target-desktop hotplug acceptance, association across active connections, stable physical/receiver-child identities, capabilities and control routing |
| Protocol 2.5 classification | Independent Rust classification, 90-byte encoding, checksum and correlated replies; Naga operation fixtures and [measured wired and receiver stage/profile/identity replies](research/naga-read-state.md); incomplete profile list retained | Physical comparisons for remaining operations, complete operation/transport coverage, cancellation and device-family variants |
| Native desktop and app lifecycle | Supplied 30-screen UI handoff adopted; theme, fonts, original SVG icons, capability model, demonstration backend, native shell, Home/setup, all six mouse pages, all four keyboard pages, headset pages, Profiles/Macros, support catalogue, Settings, capture workflow, searchable destinations/staged lighting actions and shared unmapped templates implemented. Alpha.12 adds eight native resize directions and matching cursors, preserving the 1280 × 800 default with a 1056 × 726 minimum; 14 private X11/Fluxbox checks pass. Both alpha.12 and the development GUI resize on KWin Wayland 6.8.4 at scale 1. The development GUI also resizes on Weston Wayland. Alpha.29 adds opt-in tray operation. | Additional Wayland compositor coverage, remaining diagnostics and recovery, physical settings controls |
| Background service and storage | Validated multi-device workspace intent, transactional SQLite CAS snapshots, background desktop storage and shipped-window close/reopen/error tests; private peer-checked Unix service/client, bounded16MiB workspace transfer, state identity/writer ownership and shipped nonblocking GUI persistence bridge; actual process and constructor close/reopen/conflict/error tests; bounded isolated-worker supervisor and real getter CLI attachment with controlled subprocess deadline/cancel/crash/reaping/parent-loss fixtures. Alpha.12 permits guarded initial Rescan retry after explicit resident replacement, without automatic kill, state reset or schema conversion | Physical settings backend and input/runtime integration, complete reconnect/resident lifecycle and target-desktop acceptance |
| Profiles and linked applications | Native cards/empty, create/rename/duplicate/activate/delete, ordered app rules/fallback, per-device application results, bounded internal JSON import preview/conflicts and atomic export; cancellable portal protocol tested on an isolated bus; Save persists intent before applying. The resident resolves the focused app's profile on KDE Wayland and EWMH X11. Alpha.35 displays the resident's selection and keeps observing after the GUI closes. Alpha.38 imports and assigns wired Naga Pro profiles in a fresh workspace and compares saved DPI and polling with a matching mouse. The window picker fills a rule draft on KWin and EWMH X11. [Linux foreground evidence](research/linux-foreground.md) | Window picking and foreground observation on other Wayland compositors, background observation, automatic device application, vendor schemas/import/export/migration and onboard/software semantics |
| Assignments and Hypershift | Editor and module requirements observed. The Naga Pro Buttons page reads the five mapped top buttons over cable or active dongle. The cabled six-button plate shows six side assignments. The twelve-button plate shows all twelve side assignments over cable and an active dongle. Both layer requests returned the same reports on each tested plate on firmware 2.1. The pinned Synapse slot reader imported the captured six-button replies under the requested layers. The isolated Linux editor can edit and restore wired key assignments on either layer and a Base-layer hold assignment with distinct simulated replies. Alpha.27 refreshes assignments after a supported plate change. Alpha.42 imports hold assignments on all three sideplates and labels plain letter readbacks. Alpha.37 saves direct Naga Pro macro links by sideplate, button and layer and exposes them in the desktop. [Six-button readback](research/naga-button-assignment.md#wired-six-button-sideplate) · [Wireless twelve-button readback](research/naga-button-assignment.md#twelve-button-sideplate-through-the-usb-receiver) · [Layer import replay](research/naga-button-assignment.md#how-the-synapse-slot-reader-imports-layer-replies) · [Sideplate-specific software mapping replay](research/naga-button-assignment.md#software-mapping-by-sideplate) · [Device mode capture](research/naga-button-assignment.md#device-mode-in-the-assignment-capture) · [Synapse 4 profile macro links](research/naga-profile-macro-links.md) Alpha.62 displays stored repeat-click intervals. The wired Naga Pro lab exercised a Turbo edit and restore over simulated USB. [Turbo evidence](research/naga-button-assignment.md#repeat-while-held-clicks-in-the-wired-lab) | Physical Turbo application, timing and restoration, independent layer and input observations, assignment editing and readback, importing nested links and other assignment types, six-button wireless side assignments, two-button plate and other models, inter-device and input lifecycle behaviour |
| Macro editor and execution | Native list/empty/edit/save/delete/assignment navigation and labelled demonstration playback; tested bounded cancellable engine. Alpha.10 ships [selected-source CLI frame recording](research/linux-frame-recording.md), preserving raw Linux keys/buttons, six relative axes, report/sample timing and private schema5. Alpha.11 adds [native GUI source choice and consent](research/native-gui-recording.md), truthful admission/progress and transactional completion/rollback, using the accepted resident client. The development CLI runs a saved Linux macro once through the resident and an isolated worker. Xorg guest tests establish focused-window delivery. A private KDE Wayland desktop verifies portal Allow, Deny, Stop during consent and release after Stop with held input. The packaged alpha.26 GUI **Test** runs saved macros once on the verified KDE Wayland stack, with measured cancellation and release on Stop, navigation or close. [CLI playback](research/linux-output-bounds.md#resident-wayland-macro-playback) · [Desktop Test](research/linux-output-bounds.md#desktop-macro-test) [Key identities](research/macro-key-identity.md), [timing](research/macro-timing.md), [independent output adapter](research/linux-output-adapter.md) and [vendor runtime boundaries](research/native-macro-playback-runtime.md) retain their separate evidence and limits. | Installed-desktop end-to-end global capture acceptance, multi-source capture, full key/layout conversion, live input-access activation acceptance, GUI Test and delivery across more desktop stacks, closed-window triggers and other run modes, vendor conformance and real profile-transition/input lifecycle acceptance |
| Mouse controls | Naga UI and middleware inspected with REA. Linux Naga query exchanges cover firmware, mode, DPI and polling. [Raw identity, profile and class 1 stage reads](research/naga-read-state.md) preserve an incomplete profile list. The pinned [Viper Mini DPI and polling paths](research/viper-mini-dpi.md) ran in the Linux USB lab with simulated replies, including [full stage-bank edits and mismatch rejection](research/viper-mini-dpi.md#normal-stage-bank-edit-in-the-isolated-linux-lab) and device-wide polling edits. The wired Naga Performance page reads the [raw proximity sensor state](research/naga-sensor.md#desktop-sensor-readback). The saved Naga Pro Performance page keeps [lift-off choices](research/naga-sensor.md#saved-lift-off-choices) in the workspace. Lab builds exercise Naga DPI, [stored polling](research/naga-polling.md#linux-usb-lab-transaction) and lighting changes on simulated USB. [Idle-time and threshold setter research](research/naga-power-setters.md) reproduced the generic Synapse request and readback paths offline on synthetic replies. [Viper V3 Pro saved Rotation](research/viper-v3-pro-performance.md#saved-mouse-rotation) keeps the signed angle on disable. The [Viper V3 Pro Smart Tracking reference replay](research/viper-v3-pro-performance.md#smart-tracking-reference) exercised both cut-off modes and their refusal paths. The [Viper V3 Pro curve editor](research/viper-v3-pro-performance.md#editing-a-saved-curve) edits saved presets and custom points with sample equivalence to the pinned renderer. | Viper rotation output and physical path, physical acceleration curve application and readback, live calibration, Viper firmware readback and restore, Viper desktop hardware acceptance, Viper physical edits and readback, full selector/profile-state comparison, physical settings and readback, active lift-off adjustment and restoration, power, scroll, calibration, mapping and memory paths |
| Keyboard/keypad controls | Native demonstration overview, configured per-key layers, base/Fn remaps and device choices. The Huntsman V3 Pro lab checks actuation, Rapid Trigger, single-pair Snap Tap and adjustment mode against isolated reference fixtures. [Protocol and replay evidence](research/device-catalog.md#huntsman-v3-pro-actuation-edit-in-the-rust-lab) | Physical key maps and input lifecycle, actuation and release behaviour, Rapid Trigger and Snap Tap output, restoration after edits and reconnect, and model-specific memory |
| Chroma | Wired Naga Pro 0.1.6 supports the measured Static wheel RGB and Off effects, and 75% to 50% wheel brightness with restoration. Matching module installer acquired. The Naga Pro Lighting page reads reported zones and stored slot 1 brightness over cable and, with the twelve-button plate, through the linked receiver. Effect readback over cable and the measured linked receiver shows the available effects and keeps each requested selector with its returned profile. The receiver effect observation covered firmware 2.1, active slot 1 and six-button plate status 4. In the simulated USB lab, the colour field sends a temporary static frame and verifies restoration. [Lighting observations](research/naga-lighting.md) · [Effect readback](research/naga-effects.md#desktop-lighting-readback) · [Desktop preview](research/naga-static-preview.md#desktop-preview). An isolated replay carried captured native Static, Breathing, Spectrum and Tidal frames through the vendor row encoder and Linux USB stack. [Native frame evidence](research/naga-lighting-frames.md#native-renderer-to-linux-usb). The receiver subclass produced matching mode and Chroma report bodies through its own interface in an inert Synapse replay. [Receiver frame evidence](research/naga-lighting-frames.md#naga-pro-usb-receiver). Closing a preview connection stops the stream and verifies restoration in the same simulated wired scope. [Cancellation evidence](research/naga-static-preview.md#stopping-an-in-flight-preview). In the same lab, Gear Lighting Discard stops the running preview and confirms restoration on the page. [Desktop acceptance](research/naga-static-preview.md#saved-effect-previews-in-gear) The [all-zone brightness draft](research/naga-lighting.md#all-zone-edit-and-restoration-in-the-linux-lab) verifies every zone and restores the original values in the wired lab. | Reference module install/inventory, broader brightness ranges and physical zones/effects, colour accuracy, other wireless plates, wireless effect readback, maps, layers, sync, studio and integrations |
| Playback/microphone/spatial/haptic processing | [BlackShark V2 Pro 2020 APO research](research/blackshark-v2-pro-audio.md) isolated product binaries and measured Windows class activation, registration metadata and format queries before endpoint initialization. The pinned stream and mode effects returned measured virtual-endpoint audio, including a nonzero paired Default-mode reference with a 512-frame delay. Independent Rust prediction and isolated Linux PipeWire capture matched held-out audio within the stated lab bound for that empty-settings route. A separate [Rust EQ harness](research/blackshark-v2-pro-audio.md#independent-rust-eq-prediction) matched the enabled Windows single-band and multiband captures within `6.75e-9` at 48 kHz. The [live PipeWire EQ stage](research/blackshark-v2-pro-audio.md#live-pipewire-eq-stage) matched two enabled Windows captures within `4.66e-10` using the measured flat input. [Published alpha.32](releases.md#published-blackshark-playback-eq--010-alpha32) packages the selected-sink EQ command. Portable, AUR and AppImage builds passed isolated routing and Windows sample comparisons. The [resident EQ route](research/blackshark-v2-pro-audio.md#running-the-equaliser-through-the-resident) matched the measured Windows capture on private Linux graphs and kept the filter running after the requesting CLI exited. The [2023 headset package comparison](research/blackshark-v2-pro-audio.md#blackshark-v2-pro-2023-package-comparison) matched the measured 2020 Windows outputs and the isolated Linux mixed-EQ capture. | Device-page integration, target-desktop and physical DSP equivalence, other formats and enabled effects. Recover current Razer hardware/host/module paths with pinned REA and runtime evidence and compare reference inputs/outputs, formats, settings, tolerances, repeatability and latency. [Acceptance requirements](research/validation-evidence.md) |
| Other device families | The [REA-backed device catalog](research/device-catalog.md) indexes 336 Synapse products and 335 middleware manifests across four shared dependency groups. | Recover per-model capabilities, verify Linux device identity and test supported operations by model and transport |
| Account/cloud/content/SDKs | In full scope | Recover contracts and perform authorized end-to-end conformance checks |
| Pairing, firmware and onboard persistence | In full scope | Recover transactions, image validation/model checks, failure/recovery and controlled hardware tests |
| Capture and diagnostics | Bounded local session, marks, finite authored demonstration reports, explicit local JSON export, retained failure/cleanup ownership and normal-close protection; native page and isolated-bus chooser tests | Actual USB/bus traffic observation, transport timing/identity, capture filtering, native chooser acceptance, forced-exit recovery and real-device acceptance |
| Packaging and source release | Public MIT source, verified 0.1.6 portable, Debian, Arch, RPM and AppImage packages, pinned binary AUR recipe, runtime source and relink materials, installer policy and exact-source CI. All ten 0.1.6 downloads match the accepted build and preview. The AUR recipe rebuilt against the verified Arch package. An idle 0.1.5 resident was replaced when opening the new AppImage, and Gear recovered automatically. Earlier acceptance also exercised AppStream metadata and installer maintenance of known historical policies and administrator overrides. [0.1.6 release verification](releases.md#verified-016-release) · [Earlier packaging checks](releases.md#published-blackwidow-v4-saved-editors--010-alpha64) | Remaining target-desktop authentication and inactive-seat ACL acceptance, remaining distribution coverage, AUR registry publication |

Physical setting writes are verified for the specific devices, firmware,
connections and controls named in the linked acceptance records. Protocol
classification, enumeration and lab replay alone leave physical support
unverified.

Saved performance import now covers Naga Trinity, Viper Ultimate, DeathAdder V2 Pro,
Viper V2 Pro, Basilisk V3 Pro and Basilisk V3 X HyperSpeed using the
[measured middleware exports](research/legacy-pro-mouse-configurations.md).
These profiles retain the supported DPI stages, axis preferences, polling fields
and available brightness data. The six models remain unassigned to local hardware.
The [modern mouse performance study](research/modern-mouse-saved-performance.md)
adds saved performance for Viper 8Khz, Cobra, DeathAdder V3, Viper V3 HyperSpeed,
DeathAdder V4 Pro and Viper V4 Pro. Their saved settings retain model-specific
DPI, stage visibility, supported polling values and applicable brightness.
The V4 profiles also retain rotation and in-game polling. Hardware application,
additional functions remain pending. The [modern mouse assignment study](research/modern-mouse-saved-buttons.md) adds saved Buttons editing for those six models, including both layers, paired hold, supported repeats, relative profile navigation and macros. The Viper 8Khz retains the two distinct right-side inputs. Physical assignment writes and readback remain pending.
Saved button editing also covers Viper Ultimate, DeathAdder V2 Pro and Viper V2 Pro.
The [measured button contracts](research/legacy-pro-mouse-buttons.md) define both
layers, repeat eligibility, linked macro playback, relative profile navigation and
model-specific input positions. Saved Basilisk V3 Pro assignments also retain the separate wheel tilt, wheel
mode, clutch, sensitivity and profile cycle controls with the
[measured stock defaults](research/basilisk-pro-buttons.md). Basilisk V3 X HyperSpeed saved editing exposes its ordinary inputs and Base-only dedicated layer button. The original stock BossKey actions remain pending. Saved Naga Trinity assignments cover both layers of the interchangeable two-, seven- and twelve-button sideplates, using the [measured reference exports](research/trinity-saved-sideplates.md). Live controls, the underside selector and additional actions require further reference validation.

Saved keyboard import and editing now extends to BlackWidow V3, V3 Mini
HyperSpeed, V3 Pro, V4 X, V4 75% and DeathStalker V2, with their own measured
ordinary US key positions and saved Game mode. The settings editor keeps
supported keyboard assignments, repeat and linked macros in an unassigned
workspace profile. [Reference evidence](research/digital-keyboard-family.md)
records the source, renderer data and profile replay. Other input functions,
regional layouts and live firmware changes remain pending.

Saved playback equaliser import covers BlackShark V2 HyperSpeed, Kraken V3 Pro
and Kraken V4. The standard and available esports curves retain default and
current ten-band gains, preset selections and independently stored current
frequency data. The [headset family investigation](research/headset-family-equalizer.md)
compares the pinned native playback paths separately. All five measured Windows
packages matched the retained isolated Linux mixed-EQ samples, with physical
routing and ten-band conversion still pending. The imported profile is unassigned.

The [saved headset equaliser editor](research/headset-saved-eq-editor.md) adds
preset selection, ten-band editing, restore defaults and flatten for BlackShark
V2 HyperSpeed, Kraken V3 Pro and Kraken V4. The workspace retains the separate
standard and available esports banks. Physical routing and application remain pending.

The [saved playback enhancements investigation](research/headset-playback-enhancements.md) adds saved bass boost, sound normalisation and voice clarity for Kraken V3 Pro, Kraken V4 and BlackShark V2 HyperSpeed. Kraken V4's original combined editor allows one active enhancement. The other models use independent controls. Physical DSP application and endpoint equivalence remain pending.

The [verified 0.1.10 release](releases.md#verified-0110-release) records the current packaged saved mouse and headset acceptance, AppImage upgrade, AUR rebuild and public asset verification. Physical application remains limited to the separately measured device and firmware routes.

The [legacy wired mouse investigation](research/legacy-wired-mouse-performance.md) adds saved Performance for ten catalogue products, including Mamba Elite, DeathAdder Elite and Essential variants, Viper, DeathAdder V2, Basilisk V2 and Naga X. Variant identity, separate axes where exposed, stored polling, visibility and DPI limits follow the measured original renderer and storage writer. Physical application remains pending.

The [stage visibility investigation](research/legacy-wired-stage-visibility.md) adds saved DPI stage visibility for the same ten wired catalogue products. Restored stages retain stored values; hiding the active stage selects the next visible stage with wraparound. The minimum visible stage count is two, as observed in the original UI. Physical command behaviour remains pending.

The [legacy wired saved assignment investigation](research/legacy-wired-mouse-buttons.md) adds saved Buttons editing and macro links for ten wired catalogue products, including the Naga X twelve-button side group and the variant-specific Mamba layouts. Physical remapping remains pending.

The [verified 0.1.13 release](releases.md#verified-0113-release) records the six exact modern mouse saved Performance desktop tests, AppImage upgrade, AUR rebuild, public downloads and product page. Physical application remains pending for these models.

The [legacy wired brightness investigation](research/legacy-wired-mouse-brightness.md) adds saved Lighting brightness editing for ten wired catalogue products using the recovered switch and slider behaviour. The measured profile writer retained unrelated settings. Physical brightness application remains pending.

The [legacy wired effect investigation](research/legacy-wired-mouse-effects.md) adds saved Lighting effect selection and parameters for seven standard Chroma catalogue products. Mamba Elite variants expose their measured vertical Wave direction. Device application and special edition effect selection remain pending.

The [saved Pro and modern mouse lighting investigation](research/pro-mouse-saved-lighting.md) adds saved Lighting brightness and standard quick effects for six further Chroma models: Naga Trinity, Viper Ultimate, DeathAdder V2 Pro, Viper 8Khz, Cobra and Basilisk V3 X HyperSpeed. Physical application remains pending.

The [Basilisk V3 Pro lighting investigation](research/basilisk-v3-pro-saved-lighting.md) adds saved brightness and its nine standard Chroma effects, including Fire, Starlight and clockwise/anticlockwise Wave. Physical application remains pending.

The [digital keyboard brightness investigation](research/digital-keyboard-saved-brightness.md) adds saved Lighting brightness for six further digital keyboard models using the measured independent switch and integer slider. Per-key layers and physical firmware application remain pending.

The [digital keyboard saved effect investigation](research/digital-keyboard-saved-effects.md) adds twelve standard software-profile lighting effects for the six digital keyboard variants, including model-specific Wave and Wheel direction and Screen areas. Per-key layers, screen capture and physical effect application remain pending.

The [BlackWidow V4 and Huntsman V3 Pro saved lighting investigation](research/extended-keyboard-saved-lighting.md) adds saved brightness and the measured twelve and thirteen standard quick effects, including Radiate with a gradient pattern on Huntsman V3 Pro. Physical lighting and per-key layers remain pending.

The [saved microphone investigation](research/headset-saved-microphone.md) adds saved sidetone, microphone volume normalisation, voice clarity and ambient noise reduction for Kraken V3 Pro, Kraken V4 and BlackShark V2 HyperSpeed. Input volume, sensitivity, equaliser, live monitoring and physical DSP application remain pending.

The [saved microphone equaliser investigation](research/headset-saved-microphone-eq.md) adds the measured preset choices and custom band behaviour for Kraken V3 Pro, Kraken V4 and BlackShark V2 HyperSpeed. Kraken V4 has preset-only microphone EQ. The original renderer and middleware expose different frequency tables, so physical DSP equivalence remains pending.

The [additional digital keyboard family investigation](research/expanded-digital-keyboard-family.md) adds saved key assignment and Game mode editing for six Huntsman, Ornata and DeathStalker variants, including model-specific tenkeyless key layouts and linked macros. Physical device application, lighting and wireless integration remain pending.

The [additional digital keyboard lighting investigation](research/expanded-digital-keyboard-lighting.md) adds saved brightness and model-specific quick effects for the six additional keyboard families. Ornata V3 Tenkeyless offers eleven effects and the other five offer twelve. Physical application, per-key layers and wireless integration remain pending.

The [legacy digital keyboard family investigation](research/legacy-digital-keyboard-family.md) adds saved ordinary-key assignment and Game mode editing for eight BlackWidow, Huntsman, Ornata and Cynosa variants, including model-specific tenkeyless layouts and linked macros. Physical device application, special keys and lighting remain pending.

The [legacy digital keyboard lighting investigation](research/legacy-digital-keyboard-lighting.md) adds saved brightness and twelve quick effects for seven legacy keyboards. Huntsman Elite lighting, physical application and per-key layers remain pending.

The [verified 0.1.14 release](releases.md#verified-0114-release) records the six exact modern mouse saved Buttons desktop tests, AppImage upgrade, AUR rebuild, public downloads and product page. Physical application remains pending for these models.

The [verified 0.1.15 release](releases.md#verified-0115-release) records the three exact packaged headset equaliser editor trials, AppImage upgrade, AUR rebuild and public asset verification. Physical headset endpoint application remains pending.

The [verified 0.1.16 release](releases.md#verified-0116-release) records the three exact packaged headset enhancement editor trials, AppImage upgrade, AUR rebuild, public asset and product page verification. Physical headset endpoint application remains pending.

The [verified 0.1.17 release](releases.md#verified-0117-release) records the ten packaged legacy wired mouse Performance desktop trials, AppImage upgrade, AUR rebuild, public downloads and product page. Physical application remains pending for these products.

The [verified 0.1.18 release](releases.md#verified-0118-release) records ten packaged desktop stage visibility trials, AppImage upgrade, AUR rebuild, public downloads and the product page. Physical application remains pending.

The [verified consolidated 0.1.33 release](releases.md#verified-0133-release) includes the independently tested implementation milestones 0.1.19–0.1.32. Active-link Rust receiver readback and the full physical brightness range trial remain pending, along with device-specific physical application and the other gaps in this ledger.

The [older wired mouse performance investigation](research/older-wired-mouse-performance.md) adds saved Performance for nine additional wired mouse variants, including model-specific sensitivity, polling and stage visibility. Native application remains pending. The [older wired mouse lighting investigation](research/older-wired-mouse-lighting.md) adds saved brightness and the six model-specific quick effects for all nine products, plus vertical Wave on Lancehead TE. The [older wired mouse button investigation](research/older-wired-mouse-buttons.md) adds saved Buttons for Lancehead TE, Jugan, Basilisk, Basilisk Essential and DeathAdder V2 Mini. The [older Naga button investigation](research/older-naga-buttons.md) adds saved Buttons for Naga Hex V2, Naga Chroma, Naga Left-Handed Edition and Naga Classic Edition, including their independently stored sideplate groups. Physical sideplate detection remains pending.

The [verified consolidated 0.1.37 release](releases.md#verified-0137-release) covers the four saved-profile milestones for nine additional older wired mouse variants. Thirty-six isolated packaged desktop trials and all ten public assets passed verification.

The [additional older mouse performance investigation](research/older-mouse-performance-expansion.md) adds saved Performance for fourteen more wired and wireless mouse variants. Physical application, Buttons, Lighting and receiver-specific feature operation remain pending.

The [Lancehead and Turret mouse investigation](research/lancehead-turret-saved-performance.md) adds saved Performance for products 89 and 117. Lancehead retains single-DPI numeric values between the 100-DPI slider increments. Turret Mouse Xbox One Edition accepts a saved receiver polling field that is initially absent and can be created through the profile editor.

The [newer mouse performance investigation](research/newer-mouse-performance-expansion.md) adds seven exact catalogue products with model-specific DPI, stage visibility and separate polling rates. Advanced saved control and firmware application evidence remains pending.

The [remaining modern mouse performance investigation](research/remaining-modern-mouse-performance.md) adds seven exact catalogue products and records the Pro Click V2 models’ distinct device-level settings and nested application-profile export contract. Those two models require a separate device-level settings implementation.

The [remaining older mouse Buttons investigation](research/remaining-older-mouse-buttons.md) adds saved Buttons and macro editing for sixteen exact catalogue products with model-specific editable inputs and restrictions. Physical application and other assignment types remain pending.

The [remaining standard modern mouse Buttons investigation](research/remaining-standard-modern-mouse-buttons.md) adds saved Buttons and macro editing for nine further catalogue products, including measured wheel-mode editing on four Basilisk variants. Physical application and firmware defaults remain pending.

The [additional modern mouse Buttons investigation](research/remaining-complex-modern-mouse-buttons.md) adds saved Buttons and macro editing for four exact catalogue products, including stored AI prompt settings and dedicated second-layer defaults. Fixed wheel-mode controls are represented as read-only. Physical application, AI launching and additional assignment types remain pending.

The [Naga V3 Pro Buttons investigation](research/naga-v3-saved-buttons.md) preserves the separate two-, six- and twelve-button software mappings and the exact top controls. Live plate detection, device application and other assignment types remain pending.

The regular [0.1.41 release](releases.md#verified-0141-release) passed 68 isolated packaged desktop trials, verified the AppImage upgrade and binary AUR payload, and published all ten byte-matched assets. The product page lists 91 device cards. These software and packaging checks leave the physical application scope unchanged.

The [Pro Click V2 application-profile investigation](research/pro-click-v2-application-profiles.md) adds saved Buttons and macro editing for both models, preserves optional application polling fields, and retains the absence of device-level settings. Device-level Performance, physical application and advanced assignment types remain pending.

The regular [0.1.43 release](releases.md#verified-0143-release) passed 29 packaged desktop trials for twenty-five additional saved Buttons editors and four wheel-mode choices, verified AppImage upgrade and AUR packaging, and published all ten byte-matched assets.

The [additional older mouse Lighting investigation](research/remaining-older-mouse-lighting.md) adds saved brightness and model-specific quick effects for ten more mouse products. Physical application, receiver behavior and active Audio Meter processing remain pending.

The [additional modern mouse Lighting investigation](research/remaining-modern-mouse-lighting.md) adds saved brightness and measured quick effects for seven more mouse products. Five include rotational Wave, Starlight and Tidal. Physical application, receiver behavior and active Audio Meter processing remain pending.

The [additional lazy Lighting view investigation](research/remaining-lazy-mouse-lighting.md) adds saved quick effects for three further mouse products and saved brightness for two. Product 221 retains its absence of a saved brightness field. Physical application, receiver behavior and active Audio Meter processing remain pending.

The [Pro Click V2 application-profile lighting investigation](research/pro-click-application-lighting.md) distinguishes the two models’ nested quick effects from their device-level brightness. Saved quick effects are editable independently per application profile. Device-level brightness, DPI and physical application remain pending.

Both Pro Click V2 models now also expose [workspace-level device brightness defaults](research/pro-click-application-lighting.md#workspace-level-device-brightness) shared across application profiles for the same model. Physical identity pairing and live application remain pending.

The regular [0.1.46 release](releases.md#verified-0146-release) passed 36 packaged desktop trials covering seven further saved Buttons editors and prior editor regressions. All ten public downloads, the AppImage upgrade and binary AUR recipe passed. The product page now lists 93 device cards.

Both Pro Click V2 models now expose [device-level Performance defaults](research/pro-click-device-performance.md) with a shared local stage bank and original mode-specific bounds. Stored polling changes follow the original dual-scope writer. Physical identity, application switching and firmware operation remain pending.

The [additional digital keyboard investigation](research/remaining-digital-keyboards-i.md) adds saved ordinary-key assignments, both layers, linked macros and Game mode for six more full-size keyboard products. Physical device application, special keys and Lighting remain pending.

The [additional digital keyboard lighting investigation](research/remaining-digital-keyboards-i-lighting.md) extends saved brightness and twelve measured quick effects to the same six products. Physical application and per-key effect execution remain pending.

The [further digital keyboard investigation](research/remaining-digital-keyboards-ii.md) adds saved ordinary-key assignments, both layers, linked macros and Game mode for six more keyboard products. Physical device application, special keys and Lighting remain pending.

The [further digital keyboard lighting investigation](research/remaining-digital-keyboards-ii-lighting.md) extends saved brightness to the same six products and twelve quick effects to BlackWidow (577). Model-specific effect controls for the other five products and physical application remain pending.

The [model-specific keyboard effect investigation](research/remaining-digital-keyboards-model-effects.md) adds two fixed basic effects to four keyboards and five quick effects to Cynosa Lite. The editor follows each original renderer route and preserves absent imported effects until an explicit selection. Physical device application remains pending.

The regular [0.1.50 release](releases.md#verified-0150-release) passed 22 packaged desktop trials for further saved Lighting editors. Its AppImage upgrade, binary AUR recipe, retained preview, ten public downloads and 93-card product page passed verification.

The [additional Ornata and Huntsman investigation](research/remaining-digital-keyboards-iii.md) adds saved ordinary-key assignments, both layers, linked macros and Game mode for five products, including same-name Ornata variants. Physical application, special keys, Lighting and Huntsman polling remain pending.

The [additional Ornata, Huntsman and BlackWidow lighting investigation](research/remaining-digital-keyboards-iii-lighting.md) extends saved brightness and model-specific effect choices to the same five products. Physical application and per-key effect execution remain pending.

The [additional BlackWidow Lite, Pro Type and Turret investigation](research/remaining-digital-keyboards-iv.md) adds saved ordinary-key assignments, both layers and linked macros for four products, including Game mode and measured compact tenkeyless geometry on the Turret models. Physical application, special keys and Lighting remain pending.

The [additional BlackWidow Lite, Pro Type and Turret lighting investigation](research/remaining-digital-keyboards-iv-lighting.md) extends saved brightness and model-specific lighting to the same four products, including the original white-only Pro Type effects. Physical application remains pending.

The [Huntsman Mini US investigation](research/huntsman-mini-saved-keys.md) adds saved ordinary-key assignments, both layers, linked macros and common Game mode settings for product 599 using the measured five-row geometry. The original Fn+Z setting, Japanese product 617, lighting and physical application remain pending.

The [Huntsman Mini lighting investigation](research/huntsman-mini-saved-lighting.md) extends product 599 with saved brightness and twelve measured quick effects. Physical application and the separate Japanese model remain pending.

The [Japanese Huntsman Mini investigation](research/huntsman-mini-japanese-saved-keys.md) resolves the original Japanese layout selector and adds 63 editable ordinary usages, including the Japanese conversion keys. The profile remains unassigned, and physical application and lighting remain pending.

The [Japanese Huntsman Mini lighting investigation](research/huntsman-mini-japanese-saved-lighting.md) extends product 617 with saved brightness and twelve measured quick effects. Physical application remains pending.

The [additional Pro Type Ultra, Cynosa Pro, BlackWidow V4 Mini HyperSpeed and Joro investigation](research/remaining-digital-keyboards-v.md) adds saved ordinary-key assignments, both layers and macro links for four current products. Game mode is available where its original profile contains it. Special controls, Lighting and physical application remain pending.

The [additional current keyboard lighting investigation](research/remaining-digital-keyboards-v-lighting.md) extends four products with saved brightness and the measured quick effects for Pro Type Ultra, BlackWidow V4 Mini HyperSpeed and Joro. Cynosa Pro has a distinct active/inactive effect contract and remains pending.

The [Cynosa Pro colour investigation](research/cynosa-pro-saved-colours.md) adds its measured active and inactive colour selections, including the distinct three-colour Breathing gradient. Physical application remains pending.

The [additional BlackWidow V4 variants investigation](research/remaining-digital-keyboards-vi.md) adds saved ordinary-key assignments, both layers, linked macros and Game mode to the Pro, Pro 75%, Low-profile HyperSpeed, Low-profile Tenkeyless HyperSpeed and Tenkeyless HyperSpeed products. Special controls, Lighting and physical application remain pending.

The [additional BlackWidow V4 lighting investigation](research/remaining-digital-keyboards-vi-lighting.md) verifies saved brightness and twelve model-specific quick effects for the Pro, Low-profile HyperSpeed, Low-profile Tenkeyless HyperSpeed and Tenkeyless HyperSpeed profiles. Pro 75% Lighting, per-key layers, live sampling and physical application remain pending.

The [current SVG-based keyboard layout investigation](research/modern-svg-digital-keyboards.md) verifies saved ordinary-key editing for Pro Type Ergo, Reclusa X Mini and BlackWidow V4 75% Xbox. Global Game mode, Lighting, special controls and physical application remain pending.

The [current Chroma renderer investigation](research/modern-chroma-keyboard-lighting.md) verifies saved brightness and twelve quick effects for BlackWidow V4 Pro 75%, Reclusa X Mini and BlackWidow V4 75% Xbox. Pro Type Ergo uses a shared device-level lighting contract. Per-key layers, live sampling and physical application remain pending.

The [modern Huntsman analogue profile investigation](research/modern-huntsman-analogue.md) extends the saved Keys editor to Huntsman V3 Pro 8KHz and Huntsman Signature Edition. Both measured US layouts, two-stage key assignments, Rapid Trigger, Continuous Rapid Trigger and Snap Tap are available for saved profiles. Lighting, Game mode, special controls and device application remain pending.

The [additional modern analogue keyboard investigation](research/additional-modern-huntsman-analogue.md) extends the saved Keys editor to Huntsman V3 Pro Tenkeyless 8KHz, Pro Mini 8KHz, HE Magnetic Mini 65% 8KHz, V3 Tenkeyless 8KHz and HE Magnetic Tenkeyless 8KHz. Their standard saved analogue settings and measured US physical layouts are covered. Additional controls, dynamic sensitivity modes, Lighting, Game mode and hardware application remain pending.

The [Reclusa Mini analogue investigation](research/reclusa-mini-analogue.md) verifies standard saved two-stage key settings, Rapid Trigger, Continuous Rapid Trigger and Snap Tap for product 756 using its measured US physical layout. Device-calibrated per-key ranges require additional observations.

The [Huntsman V3 Pro Tenkeyless investigation](research/huntsman-v3-pro-tenkeyless-analogue.md) extends the standard saved analogue Keys editor to product 679 with its measured US layout and current renderer's shared actuation and Rapid Trigger contracts. Physical application and additional settings remain pending.

The [low-profile Huntsman investigation](research/huntsman-low-profile-analogue.md) adds product 742 with its measured 2.8 mm maximum and distinct secondary-stage limits. The saved profile editor retains its original stage when the secondary slider is disabled by the first-stage threshold. Physical application and other controls remain pending.

The [Huntsman V2 Analog investigation](research/huntsman-v2-analog-saved-stages.md) adds product 614 with its measured 1.5–3.6 mm range, ordinary two-stage saved assignments and Snap Tap. Rapid Trigger editing and physical application remain pending.

The [Huntsman V2 Analog Rapid Trigger investigation](research/huntsman-v2-rapid-trigger.md) adds per-key sensitivity edits and selected or all eligible ordinary saved keys. Digital controller and joystick assignments, additional controls and physical application remain pending.

The [legacy analogue Game mode investigation](research/legacy-analogue-game-mode.md) adds saved per-profile options to products 614 and 679. Nine newer analogue products declare distinct global Game mode state, which still needs implementation.

The [current analogue keyboard Lighting investigation](research/modern-analogue-saved-lighting.md) adds saved brightness and thirteen quick effects for products 719, 720, 721, 728, 740, 741, 742, 746 and 756. Physical application, per-key Chroma layers and global Game mode remain pending.

The [current analogue Game mode preference investigation](research/modern-analogue-game-mode-preferences.md) adds saved focus and shortcut preferences to the nine current analogue products. Device-wide enable state and live application remain pending.

The [older analogue Lighting investigation](research/legacy-analogue-saved-lighting.md) adds saved brightness and the measured model-specific effect lists to products 614 and 679. Physical application and per-key Chroma layers remain pending.

The [Huntsman V3 Tenkeyless 8KHz Alt+Space investigation](research/huntsman-741-alt-space.md) adds its saved shortcut preference. Custom combinations and physical application remain pending.

The [Huntsman V3 Tenkeyless 8KHz custom Game mode combination investigation](research/huntsman-741-custom-combinations.md) adds its three saved combination slots and nested profile import. Device-wide enable and physical application remain pending.

The [keyboard Game mode transport investigation](research/keyboard-game-mode-transport.md) reconstructs the current product 741 report codec from reference driver execution. Linux interface and firmware behavior remain pending.

The [BlackShark V2 Pro saved playback EQ investigation](research/blackshark-v2-pro-saved-playback-eq.md) adds both measured generations with their distinct gain ranges. Additional saved audio settings and live endpoint application remain pending.

The [BlackShark V2 Pro playback enhancement investigation](research/blackshark-v2-pro-saved-playback-enhancements.md) adds saved independent playback enhancement controls to both generations. Microphone controls and endpoint application remain pending.

The [BlackShark V2 Pro saved microphone investigation](research/blackshark-v2-pro-saved-microphone.md) adds saved sidetone and microphone enhancements to both generations. Microphone EQ, input sensitivity, actual monitoring and Linux DSP equivalence remain pending.

The [BlackShark V2 Pro saved microphone EQ investigation](research/blackshark-v2-pro-saved-microphone-eq.md) adds the five original renderer modes and editable ten-band custom settings for both generations. The 1320 middleware factory and renderer expose different band frequencies. Physical DSP equivalence remains pending.

The [BlackShark V3 saved playback enhancement investigation](research/blackshark-v3-saved-playback-enhancements.md) adds six PC, Xbox and PlayStation product profiles with their measured mutually exclusive enhancement controls. Other audio controls and physical endpoint application remain pending.

The [BlackShark V3 saved microphone enhancement investigation](research/blackshark-v3-saved-microphone-enhancements.md) adds four mutually exclusive saved microphone controls for the same six products. Sidetone, microphone EQ, live input and DSP equivalence remain pending.

The [BlackShark V3 microphone transport investigation](research/blackshark-v3-microphone-transport.md) recovers sidetone and microphone EQ packets for six product configurations and verifies the Rust codec against original methods with inert responses. Physical device routing, firmware correspondence and application remain pending.

The [BlackShark V3 game/chat balance investigation](research/blackshark-v3-game-chat-balance.md) adds an editable saved 0–20 balance with the original profile storage precedence and matching packet codec. Physical device routing and applied balance remain pending.

The [BlackShark V3 Pro active noise cancellation investigation](research/blackshark-v3-pro-anc-transport.md) establishes the global ANC state and exact request codec for three Pro products. Physical device routing, firmware readback and acoustic validation remain pending.

The [Kraken V3 family saved playback equaliser investigation](research/kraken-v3-family-saved-playback-eq.md) adds standard and esports EQ banks for three more headsets, with their original renderer ranges and product-specific preset identifiers. Physical audio endpoint application remains pending.

The [Kraken V3 family playback enhancements investigation](research/kraken-v3-family-saved-playback-enhancements.md) adds saved bass boost, sound normalisation and voice clarity for three products with independent switches and levels. Physical DSP application remains pending.

The [Kraken V3 family microphone enhancement investigation](research/kraken-v3-family-saved-microphone-enhancements.md) adds saved sidetone and independent volume normalisation, voice clarity and ambient noise reduction. Physical microphone and DSP application remain pending.

The [Kraken V3 family microphone equaliser investigation](research/kraken-v3-family-saved-microphone-eq.md) adds saved microphone presets and editable ten-band custom values to three products. The Kitty V2 Pro renderer uses distinct preset gains. Physical DSP equivalence remains pending.

The [original Barracuda saved playback equaliser investigation](research/barracuda-original-saved-playback-eq.md) adds saved standard and esports EQ banks for product IDs 1337 and 1339. Physical endpoint application remains pending.

The [Barracuda V2 X saved equaliser investigation](research/barracuda-v2-x-saved-playback-eq.md) adds its measured single standard bank and −6 to +6 dB editing range. Physical audio endpoint routing and application remain pending.

The [updated Barracuda playback equaliser investigation](research/barracuda-updated-saved-playback-eq.md) adds saved standard and esports EQ banks for independently pinned product IDs 1411 and 1412. Physical endpoint application remains pending.

The [Barracuda V2 Pro saved equaliser investigation](research/barracuda-v2-pro-saved-playback-eq.md) adds its measured single standard bank and −6 to +6 dB editing range using the distinct THX V4 storage action. Physical audio endpoint routing and application remain pending.

The [Barracuda V2 Pro saved playback enhancement investigation](research/barracuda-v2-pro-saved-playback-enhancements.md) adds saved bass boost, sound normalisation and voice clarity with model-specific exclusive selection and retained levels. Physical DSP application remains pending.

The [Barracuda V2 Pro saved microphone investigation](research/barracuda-v2-pro-saved-microphone.md) adds its measured exclusive volume normalisation, voice clarity and microphone sensitivity, plus independent 0–15 sidetone. Physical microphone and DSP application remain pending.

The [Barracuda Pro saved playback enhancement investigation](research/barracuda-pro-saved-playback-enhancements.md) adds saved independent bass boost, sound normalisation and voice clarity for products 1337 and 1411 through their distinct legacy storage paths. Physical DSP application remains pending.

The [Barracuda 2.4 saved playback enhancement investigation](research/barracuda24-saved-playback-enhancements.md) adds saved independent bass boost, sound normalisation and voice clarity for products 1339 and 1412, preserving the initially omitted voice clarity field until an edit. Physical DSP application remains pending.

The [Barracuda family saved microphone equaliser investigation](research/barracuda-family-saved-microphone-eq.md) adds saved microphone presets and custom values to both Pro and both 2.4 variants, including model-specific ranges and preset curves. Physical DSP equivalence remains pending.

The [Barracuda family microphone volume and sidetone investigation](research/barracuda-family-saved-microphone-volume-sidetone.md) adds saved volume and sidetone for products 1337, 1339, 1411 and 1412, including model-specific microphone mute gating. Physical microphone application remains pending.

The [Barracuda family saved ambient noise reduction investigation](research/barracuda-family-saved-ambient-noise-reduction.md) adds saved microphone ambient noise reduction with measured discrete or continuous levels and retained reference aliases. Physical routing and DSP equivalence remain pending.

The [Barracuda V2 Pro saved spatial audio investigation](research/barracuda-v2-pro-saved-spatial-audio.md) adds its measured stereo/spatial profile choice. Physical spatial rendering, calibration and application routing remain pending.

The [Barracuda Pro saved spatial audio investigation](research/barracuda-pro-saved-spatial-audio.md) adds the same saved profile choice for both legacy variants and records their live equaliser mode interaction. Physical rendering remains pending.

The [Barracuda 2.4 saved spatial audio investigation](research/barracuda24-saved-spatial-audio.md) adds the saved spatial choice and retained automatic/manual metadata for both variants. Physical rendering remains pending.

The [Barracuda X Chroma saved microphone investigation](research/barracuda-x-chroma-saved-microphone.md) adds its measured volume, mute and sidetone controls. Global firmware equaliser, lighting, power saving and physical application remain pending.

The [Barracuda X Chroma sidetone transport investigation](research/barracuda-x-chroma-sidetone-transport.md) reconstructs the direct and receiver protocol, including the firmware level conversion. Linux routing and physical readback remain pending.

The [Barracuda X Chroma firmware playback equaliser investigation](research/barracuda-x-chroma-speaker-eq-transport.md) reconstructs preset, group, enable state and signed ten-band messages. Physical routing and DSP equivalence remain pending.

The [Barracuda X Chroma brightness investigation](research/barracuda-x-chroma-brightness-transport.md) reconstructs the full raw and percentage range for direct and receiver brightness reports. Physical routing and brightness readback remain pending.

The [Barracuda X Chroma frame investigation](research/barracuda-x-chroma-frame-transport.md) reconstructs the single-row RGB lighting packet for both routes. Physical routing and lighting application remain pending.

The [Barracuda X Chroma battery investigation](research/barracuda-x-chroma-battery-transport.md) reconstructs battery and charging status reports for both routes. Physical battery and charging readback remain pending.

The [Nommo V2 saved playback equaliser investigation](research/nommo-v2-saved-playback-eq.md) adds saved playback editing for the Pro, V2 and V2 X speakers with the measured Custom preset behaviour. Physical audio routing and application remain pending.

The [Nommo V2 spatial audio investigation](research/nommo-v2-saved-spatial-audio.md) adds saved spatial audio for the V2 Pro and V2 speakers, preserving their saved equaliser banks. Physical spatial rendering remains pending.

The [Nommo V2 X coupled spatial investigation](research/nommo-v2-x-coupled-spatial-audio.md) adds its saved spatial setting and the Standard EQ reapplication. Physical spatial rendering remains pending.

The [Nommo V2 subwoofer investigation](research/nommo-v2-saved-subwoofer.md) adds saved subwoofer level for the V2 Pro and V2 speakers. The [subwoofer report investigation](research/nommo-v2-subwoofer-transport.md) establishes the offline packet codec. Physical firmware-gated application remains pending.

The [Leviathan V2 playback equaliser investigation](research/leviathan-v2-saved-playback-eq.md) adds saved EQ for both products. Physical speaker application remains pending.

The [Leviathan V2 spatial audio investigation](research/leviathan-v2-saved-spatial-audio.md) adds saved spatial audio and the measured Standard EQ reapplication. Physical spatial rendering remains pending.

The [Leviathan V2 centre focus investigation](research/leviathan-v2-center-focus.md) adds saved centre focus using its reference toggle and stored level semantics. Physical rendering remains pending.

The [Leviathan V2 dialogue filter investigation](research/leviathan-v2-dialogue-filter.md) validates the independent Rust variable dialogue filter for both driver builds at 44.1 and 48 kHz and six decoded native levels. Complete speaker signal-flow routing and physical audio application remain pending.

The [Leviathan V2 stereo path investigation](research/leviathan-v2-stereo-path.md) validates the 48 kHz flat-EQ stereo route, including the centre-focus filter, fixed output gain and the measured 512-frame delay. The packaged-style LADSPA processor also matches the native stereo capture through an isolated PipeWire graph. Both the foreground and resident `leviathan-stereo` commands match the native stereo capture through isolated selected-sink WirePlumber routes. The resident trial also verifies explicit stop, resident shutdown and death, stale identity rejection and target removal. The non-flat 31-band stereo EQ and combined centre focus also match the native captures in the independent Rust processor and an isolated PipeWire graph. Both the selected-sink and resident commands also accept a validated native EQ curve and match the native stereo capture through isolated WirePlumber routing. The saved Standard preset and centre-focus conversion to native stereo controls now matches the measured THX v3 library. The Rust reference importer extracts the same validated speaker EQ table from either pinned official driver archive without running the vendor installer. Spatial rendering, other enhancements and physical USB sink admission remain pending.

The [Leviathan V2 desktop playback integration](research/leviathan-v2-stereo-path.md#desktop-playback-device) adds explicit reference import, selection of an observed compatible USB speaker sink, application of the saved Standard EQ preset and centre-focus level, and resident route stop. The desktop/service test uses a real pinned reference import and synthetic USB playback observation. Physical speaker admission and audible output remain unverified.

The [measured audio default profiles](research/measured-audio-default-profiles.md) make twenty previously mapped headset and speaker saved settings available from Profiles → New profile without a reference export. Each bundled profile contains only the decoded, mapped stock settings from its original measured configuration. This creates a local unassigned profile and opens its Audio editor; physical USB speaker or headset application still follows the separate model-specific runtime evidence.

The [USB audio Gear discovery](research/usb-audio-gear.md) groups observed Razer playback sinks by the exact Linux USB parent generation and joins the same parent’s HID interfaces. Nine USB IDs are mapped to seven saved audio models using their pinned vendor driver bindings and configuration arguments. Configure audio opens an existing matching saved profile or a preselected local default dialog. Gear-originated Leviathan application remains bound to the selected parent and exact current stereo sink. Physical application and further USB model admissions remain pending.

The [BlackShark V2 Pro playback bridge and reference import](research/blackshark-v2-pro-playback-bridge.md) ties the ten-band saved EQ bridge to the already measured THX native conversion and distinguishes the 2023 hardware preset writes from the 2020 software route. The Rust CLI now imports the verified shared headphone configuration from either pinned driver installer. Desktop playback application and the 2023 firmware EQ path remain pending.

The [BlackShark V2 Pro (2023) hardware EQ transport](research/blackshark-v2-pro-firmware-eq.md) reconstructs the distinct Mxic packet format for remote mode, preset index, EQ group and ten-band values. The codec matches exact original middleware output and rejects malformed or unrelated responses. The raw firmware values and acknowledgements do not establish physical readback or successful application. Linux endpoint and hardware validation remain pending.

The [BlackShark desktop software equaliser](research/blackshark-v2-pro-desktop-playback.md) exposes the independently measured PipeWire playback EQ path for both BlackShark V2 Pro USB identities, with their saved curves converted through the measured THX native mapping. The desktop imports the exact headphone configuration and applies the saved software curve only after explicit user action. The 2023 hardware EQ transactions and physical application remain pending.

The [expanded USB audio Gear bindings](research/usb-audio-gear.md#expanded-driver-identified-models) add eleven more measured saved model associations from exact pinned device driver INF declarations. Gear now maps twenty-one USB product IDs to eighteen saved headsets and speakers, including both Barracuda V2 Pro USB identities. Physical application remains subject to each independently measured route.

The [original background-manager USB classification](research/usb-audio-gear.md#recovered-usb-catalogue-aliases) adds five unique model associations from the current vendor catalogue and exact classifier replay. Gear now maps twenty-six recovered USB product IDs to all twenty measured stock audio models. Physical device application follows the existing independently validated routes.

The [whole-catalogue USB model classifier](research/device-catalog.md#recovered-usb-model-classification) adds 395 unique USB and dongle identity associations from the current vendor catalogue. Gear uses the observed USB parent for reference naming fallback and connection metadata. Successful device communication and paired-child matching require their separate evidence.

The [digital keyboard stock configuration study](research/digital-keyboard-stock-defaults.md) adds direct saved-profile creation for all 55 digital keyboard models whose stock exports have been measured. Each profile is independently editable in the existing family-specific Keys, Lighting and Game mode screens where mapped. It starts as unbound local intent.

[Gear saved digital keyboard routing](research/digital-keyboard-stock-defaults.md#gear-profile-selection) associates recovered USB parent IDs with the 55 measured stock keyboard models. The action opens a uniquely matching saved entry or offers stock profile creation. Multiple matches require a profile choice. These actions modify software workspace intent only.

The [measured mouse stock defaults](research/mouse-stock-defaults.md) expose 66 additional mouse catalogue products as direct offline profile creation choices. The existing six specialised mouse presets remain available. Model variants with duplicate names have distinct choices. The existing import mapping limits continue to apply.

[Automatic native readback](research/automatic-native-readback.md) queues all mapped native readbacks for eligible mouse connections on discovery and shares the cached results across device pages. Receiver firmware is queried automatically for confirmed idle receivers. Optional refresh preserves the manual recovery path. The native hardware-control limits and explicit Apply gates remain as recorded.

[Mouse Gear profile selection](research/mouse-stock-defaults.md#gear-profile-selection) associates 98 recovered USB IDs with 70 measured saved mouse catalogue variants. The saved editors remain local; native controls follow the existing model-specific validation.

[Analogue keyboard stock defaults](research/analogue-keyboard-stock-defaults.md) expose eleven additional measured analogue presets in Profiles alongside the specialised Huntsman V3 Pro preset. They remain unbound to hardware.

[Analogue Gear profile selection](research/analogue-keyboard-stock-defaults.md#gear-profile-selection) associates thirteen recovered USB IDs with twelve analogue keyboard models, including Reclusa Mini USB and receiver identities. The combined digital and analogue routing covers 80 USB IDs and 67 keyboard models. Profiles remain unbound to hardware.

[Mouse mat saved lighting](research/mousemat-saved-lighting.md) maps brightness, toggle and model-scoped quick effects for seven original profile export formats. The Rust import and local workspace edit contracts preserve the Strider stock Wave selection with an unspecified direction. The device transport, firmware application and desktop lighting editor remain in development.

[Mouse mat desktop Lighting](research/mousemat-saved-lighting.md#custom-effects-and-desktop-editing) exposes the seven measured stock presets, local profile imports and edits, including 105 original custom-effect exports. Physical application and direct Gear routing remain pending.

[Mouse mat Gear selection](research/mousemat-saved-lighting.md#gear-profile-selection) associates seven recovered USB identities with the measured stock mat models and their saved Lighting editor. Physical settings remain unverified.

[Mouse mat display-triggered switch-off](research/mousemat-saved-lighting.md#display-triggered-switch-off) recovers the display preference and preserves the latent idle settings for all seven models. The desktop edits the saved preference; native system-event handling and physical lighting require further validation.

[Mouse mat native brightness investigation](research/mousemat-native-brightness.md) records the current original startup protocol choices, all 256 raw reads and 101 percentage writes per product through an inert bridge, and the independently reconstructed Rust report codec. Physical device delivery and system-event application remain unverified.

[Mouse mat host lighting and frame investigation](research/mousemat-native-lighting-frames.md) records seven current original Lighting Engine layout manifests, 43 original host effect creation requests, and the recovered legacy Firefly frame path. The original legacy and Chroma frame writers were replayed for all seven model output layouts, including transaction wrap. The independent Rust frame codec retains the declared layout mapping and reproduces all 126 original reports generated from 108 captured native renderer samples. The pinned Windows renderer produced frames for 36 non-audio model/effect combinations. Native audio meter rendering, Rust rendering equivalence and physical transport remain in development.

[Mouse mat uniform renderer](research/mousemat-uniform-renderer.md) shares the recovered Basic engine palette and startup logic with wired Naga previews. A 4 ms polling replay verified 8,357 renderer ticks from seven models and custom-colour or seeded random cases, including full Spectrum cycles on two layouts. Spatial effects, audio meter and physical mat delivery remain in development.

[Mouse mat host activation](research/mousemat-activation.md) reproduces the conditional device-mode setter and initial custom-frame command for all seven model declarations, plus the default-exit builder for the six Chroma class models. Legacy exit behaviour outside that builder, physical delivery and state restoration remain in development.

[Mouse mat Tidal renderer](research/mousemat-tidal.md) matches 8,016 native output ticks across the four multicolumn layouts, both directions and fixed/random colours. The shared calculation retains the recovered geometry-specific cycle lengths. Physical delivery and other spatial and audio effects remain in development.
