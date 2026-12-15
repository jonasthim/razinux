# Changelog

## 0.1.0-alpha.55 — Cobra Pro profiles and Huntsman V3 Pro actuation

- Import Cobra Pro DPI stages, wired and wireless polling rates, lighting levels, supported assignments and included linked macros.
- Edit saved Cobra Pro button assignments and macro links.
- Import Huntsman V3 Pro actuation and release thresholds for the profile and each saved key and mapping on both layers.

## 0.1.0-alpha.54 — Edit imported Basilisk V3 profiles

- Import Basilisk V3 wheel mode, scroll acceleration, automatic switching, brightness, polling and independent X/Y DPI.
- Edit saved Basilisk V3 button assignments across both layers, including the 13 stock controls on each layer.
- Restart an idle alpha.52 or alpha.53 resident automatically after installation.
- Preserve supported Naga Pro stock assignments and saved brightness when opening Synapse 4 exports. Preserve saved Viper Mini brightness.

## 0.1.0-alpha.53 — Create and edit saved mouse profiles

- Start with Naga Pro or Viper Mini defaults and open the saved Buttons editor immediately.
- Import supported Viper Mini sensitivity, polling and button assignments from Synapse 4 exports.
- Edit saved Viper Mini buttons, including paired second-layer holds and restoring stock assignments.
- Import and edit supported Naga Pro main button assignments alongside the three sideplate layouts.
- Show the measured firmware version for the idle Naga Pro receiver.

## 0.1.0-alpha.52 — Saved text assignments and wired firmware details

- Import and edit saved Naga Pro Text Function assignments, including Unicode, spaces and multiline text.
- Show the complete firmware version on the wired Naga Pro Device page after reading on-board slots.

## 0.1.0-alpha.51 — Expand saved Naga Pro button editing

- Save sensitivity, wheel, double-click, Windows shortcut and profile-switch actions on an existing saved assignment.
- Preserve supported inter-device assignments when importing a Synapse 4 profile.
- Read the stored wheel and underside profile switch assignments in both banks on the measured wired six-button Naga Pro.
- Sample the active onboard profile ID with the read-only `naga-onboard-watch` diagnostic.

## 0.1.0-alpha.50 — Verify wired Naga Pro button assignments in the desktop

- Check the assignments shown on both layer tabs against the complete on-board banks for the measured wired six-button configuration.
- Keep the firmware-reported mode visible for assignments without bank corroboration.

## 0.1.0-alpha.49 — Read wired Naga Pro firmware and button banks

- Read all four firmware version fields over the wired connection.
- Compare both onboard button banks on the measured six-button plate and
  report differences across the 30 stored assignments per bank.

## 0.1.0-alpha.48 — Edit repeat on saved Naga Pro clicks

- Change or disable repeat on an existing saved click, Forward or Back action.
- Set a saved rate from 1 to 20 clicks per second.
- Use Ctrl+K to find saved Buttons settings by profile or mouse name.

## 0.1.0-alpha.47 — Save Naga Pro macro and media assignments

- Assign an existing macro or one of ten media actions to a saved Naga Pro
  sideplate key or mouse action on either layer.
- Import media assignments for all three sideplates, preserving the saved
  repeat option.
- Include AppStream metadata in native and portable distributions and the
  AppImage.

## 0.1.0-alpha.46 — Switch saved Naga Pro button actions and shortcuts

- Change an existing saved sideplate key or shortcut to a mouse action on either layer.
- Choose **Keyboard key…** to replace a saved mouse action with a key or shortcut.
- Import and edit saved Forward and Back actions. Keep the saved click when
  Synapse stores its turbo rate as numeric text.

## 0.1.0-alpha.45 — Edit saved Naga Pro click and layer assignments

- Import saved click, Disabled and turbo settings from supported Naga Pro
  Synapse profiles across the two-, six- and twelve-button plates.
- Edit existing click and Disabled assignments on either saved layer. The
  editor protects the last saved left click on each plate and layer.
- Set an existing saved Base-layer sideplate key to Hold for second layer,
  or replace a stored hold with a chosen key.

## 0.1.0-alpha.44 — Edit saved mouse chords and macro links

- Use **Keyboard key…** to change the sided modifiers in a saved mouse assignment.
- Preview the modifier order and save the complete chord to the selected profile.
- Point an existing saved mouse macro assignment to another macro while keeping its playback option.
- Protect a macro selected in a pending assignment until you save or discard the draft.

## 0.1.0-alpha.43 — Edit saved mouse keyboard assignments

- Open **Edit saved settings** from a profile card to change a saved mouse assignment.
- Keep the assigned button, layer, sideplate and modifier order when changing the primary key.
- Save changes to the selected profile, including inactive and unassigned imported profiles.
- Show sided modifiers when the supported Naga Pro assignment read reports a chord.

## 0.1.0-alpha.42 — Preserve Naga Pro second-layer triggers on import

- Save supported hold assignments from Synapse 4 exports for all three Naga Pro sideplates.
- Preserve the matching Second-layer assignments in saved and exported profiles.
- Show plain A–Z assignments by key name on the Buttons page.

## 0.1.0-alpha.41 — Preserve Naga Pro modifier chords on import

- Import supported Naga Pro chords with their original button, sideplate and layer.
- Preserve the modifier order and left/right identity in saved profiles and exports.
- Replace an idle alpha.39 or alpha.40 resident before saving chords.

## 0.1.0-alpha.40 — Inspect saved Huntsman V3 Pro actuation

- Inspect saved per-key actuation and release thresholds in supported Synapse 4 exports.
- Report the recorded key names, layers, and raw threshold values without a connected keyboard.

## 0.1.0-alpha.39 — Preserve Naga Pro key assignments on import

- Save supported plain key assignments from Synapse 4 exports for the main mouse buttons and all three Naga Pro sideplates.
- Keep Base and Second layer assignments separate and count them in the import preview.
- Preserve the saved bindings when exporting the Razinux profile.
- Refresh an idle alpha.38 resident during the desktop upgrade.

## 0.1.0-alpha.38 — Assign and compare wired Naga Pro profiles

- Import wired Naga Pro profiles and supported macro links without a template.
- Assign an imported profile to a wired Naga Pro from Profiles or the CLI.
- Compare saved active DPI and polling rate with the matching mouse's readback.
- Keep the assigned target local to the workspace when exporting a profile.

## 0.1.0-alpha.37 — Synapse 4 macros and profile assignments

- Preview and import supported Synapse 4 keyboard, mouse-button and wheel macros.
- Preserve direct Naga Pro macro links by button, sideplate and layer when importing a wired profile.
- Show saved links under **Macros → Assigned to**, including links in inactive profiles.
- Restart an idle alpha.36 resident when the desktop needs the updated profile protocol.

## 0.1.0-alpha.36 — Naga Pro profile import and resident equaliser

- Preview and import wired Naga Pro DPI stages and polling rate from Synapse 4 exports.
- Inspect Synapse 4 profile and macro records from the CLI, including checksum diagnostics.
- Capture the requested 31-band curve before starting a resident equaliser route and preserve an active route during an idle-upgrade request.
- Use the configured temporary directory when validating and publishing the AUR recipe.

## 0.1.0-alpha.35 — Wireless on-board profiles and resident app switching

- Show the resident's resolved application profile in the desktop on X11 and KDE Wayland.
- Read the active profile ID, occupied count and reported IDs through a linked Naga Pro receiver.
- Let the resident own an explicitly selected BlackShark playback equaliser route.

## 0.1.0-alpha.34 — Naga Pro connection grouping and readback

- Group cable and active receiver paths for a uniquely matched Naga Pro.
- Show numbered diagrams for measured six- and twelve-button sideplates.
- Show the wired mouse's active and reported on-board profile IDs.
- End the playback EQ worker cleanly if the PipeWire server disconnects.

## 0.1.0-alpha.33 — Playback routing and Naga connection diagnostics

- List playback sinks and corroborated USB parents from the CLI and the
  desktop session service.
- Require the current PipeWire graph cookie when starting the BlackShark
  EQ and end the route if the sink, graph or AppImage launcher disappears.
- Report the Naga Pro receiver link state and compare reported serials
  between a wired mouse and an active receiver.

## 0.1.0-alpha.32 — BlackShark playback EQ CLI

- Package the BlackShark V2 Pro (2020) playback EQ and expose it through
  `razinux blackshark-eq` for one selected 48 kHz stereo PipeWire sink.
- Load the pinned driver configuration locally. The package includes the
  Rust plug-in and excludes vendor files.
- The device Audio page and physical headset output remain unverified.

## 0.1.0-alpha.21 — Viper Mini and Naga Pro receiver readouts

- Read the measured wired Viper Mini's DPI stages, active stage, stored polling
  and logo brightness from Gear.
- Read charge, charging state, stored idle timeout, low-battery threshold,
  stored profile 1 polling and five top-button assignments through the active
  Naga Pro USB receiver.
- Distinguish the USB cable and wireless dongle in Gear's connection list.
- Recover an idle resident left running by an upgrade when it shares the
  desktop's workspace, including when both versions use the same protocol.

## 0.1.0-alpha.20 — Resident recovery after upgrading

- If an idle alpha.12 resident still owns the expected workspace, the desktop
  requests a graceful shutdown during initial loading and starts the installed
  helper.
- Add a wired Naga Pro proximity sensor diagnostic for the measured
  firmware. It reads the sensor ID, state and configuration bytes.

## 0.1.0-alpha.19 — Wired Naga Pro battery readback

- Add **Gear → Configure → Device → Read battery** for the measured wired Naga
  Pro. Show the reported charge percentage and charging flag.
- Add wired Naga battery and power diagnostics. The power diagnostic reports
  the stored idle timeout and battery threshold for the measured firmware.

## 0.1.0-alpha.18 — On-board slots in the wired Naga Device tab

- Add **Gear → Configure → Device → Read on-board slots** for the measured
  wired Naga Pro. The native Device tab shows the mouse's profile count and
  capacity. The readout retains the active ID and incomplete-list status.
- Add explicit polling rate Apply and Discard to the isolated USB lab build.
  The published desktop continues to offer readback on physical devices.

## 0.1.0-alpha.17 — Wired Naga Pro onboard profile readout

- Add `naga-onboard-status` for wired Naga Pro firmware 2.1. Report the active
  hardware profile, count, ID list and maximum capacity separately. The
  measured mouse reported active ID 1, count 1 and capacity 5.
- Add an isolated USB polling edit and readback path for source builds. The
  packaged device pages remain read-only.

## 0.1.0-alpha.16 — Wired Naga Pro lighting readback

- Read stored brightness for each reported wired Naga Pro zone. The CLI
  also reads the firmware's effect list and current effect responses.
- Group HID interfaces by USB connection. Open wired sensitivity, stored
  polling, top-button assignments and lighting through Gear.
- Resolve the active foreground profile in an open KDE Wayland session
  when application switching is enabled.

## 0.1.0-alpha.13 — Naga Pro sensitivity readout and profile rule picker

- Read a connected Naga Pro’s sensitivity stages on its Gear card. The wired mouse on firmware 2.1 returned five stages from 400 to 6400 DPI. Hardware settings remain read-only.
- Group HID interfaces into expandable cards for each observed USB connection. A rescan that observes removal or replacement cancels its pending stage read.
- Add **Pick a window** to **Profiles → App switching** on KWin. The selected window class opens in an editable rule draft. Save persists the rule. Foreground-triggered switching remains open.
- Start inventory, getter and input-recording workers from the resident’s loaded executable after a package replaces or unlinks its installed binary.
- Install the X11 cursor and input libraries on Arch and Debian, including Arch installations from the downloadable binary AUR recipe. Defer the udev refresh when removing a package from an offline image.
- Upgrade the private session protocol to 10 and inventory document to 2. Workspace schema 5 remains readable. Close the GUI and stop the previous resident before upgrading.

## 0.1.0-alpha.12 — Window resizing and installed-session recovery

- Restore native edge/corner resizing of the custom desktop frame, with resize
  cursors, the unchanged 1280 × 800 default and a 1056 × 726 layout-derived
  minimum. Keep title controls separate. Fourteen private X11/Fluxbox checks
  pass; Wayland acceptance remains unmeasured.
- Let Rescan retry a failed initial workspace load after explicit resident
  replacement, while protecting drafts and unconfirmed saves.
- Archive exact historical installer-owned access rules without overwriting
  backups or custom overrides. Accept the measured native udev control alias
  and sound-input topology during scoped access activation/removal.

- Publish all ten accepted assets after 772 passing workspace tests (two ignored),
  all 19 mandatory CI gates, nonpublishing preview and alpha.11 → alpha.12
  schema5 upgrade/removal checks. All ten public downloads match accepted bytes;
  the fresh public AUR source check passes. No new dependency or hardware setting
  write is added.

## 0.1.0-alpha.11 — Native GUI recording and installer access

- Install scoped Razer input-event access through the existing native, portable
  and AppImage setup. Refresh exact observed nodes on installation and native
  package removal; preserve administrator overrides. Live active/inactive-seat
  ACL behavior remains unverified.
- Prepare alpha.11 release metadata and synchronize the VCS recipe version with
  Cargo; actual makepkg metadata and packaged scope have regression coverage.
- Connect native desktop macro recording to an explicitly selected global Linux
  input source through the resident service. Require fresh source consent, retain
  native frames, restore the previous draft on cancellation/loss, and wait
  asynchronously for capture cleanup on navigation/window close. Demonstration
  recording and playback remain explicitly separate. 731 workspace tests, four native GUI checks and all local build/static checks
  pass at the GUI source checkpoint. The combined alpha.11 source passes 743 tests,
  all 19 mandatory CI gates, preview/upgrade acceptance and public-byte checks.

## 0.1.0-alpha.10 — Linux input frame recording

- Add native input-frame recording: ordered button/motion/wheel
  samples, report timestamps, grouped held releases and chunked unsaved results.
  The CLI is now `record-input`; protocol8/schema5 replace prior private formats
  without migration. The review correction pass and700 ordinary tests pass;
  eight corrected native guest cases and all19 exact-source CI steps pass.
  GUI global source selection and system playback remain unfinished.

- Add external/timed recorder Stop, configurable Stop keys and preservation of
  Linux EV_KEY codes 1..0x2ff. One original deadline bounds draining and all client
  requests. Six production guest cases and all19 exact-source CI steps pass. Full
  mouse motion/wheel recording and GUI integration remain unfinished.

- Add connection-owned global key recording through the resident service and CLI,
  with explicit source consent, reserved F12 Stop and paged unsaved results.
  Unsupported input/loss invalidates the draft. Seven production guest cases and
  exact-source CI passed. GUI integration, input-access installation and system playback remain open.

- Add conditional recorder input admission with Rust partial-buffer state and timed
  key observations. Pre-start frames drain before admission; backdated input and
  impossible live clocks fail. Service/GUI recording remains unfinished.

- Add metadata-only `input-sources [--json]` discovery in a guarded ordinary-user
  worker, with bounded frozen transfer and escaped human output.
- Require the observed filesystem/inode/device stamp as well as input IDs when
  opening a capture. This is a transient match check, not stable identity or
  recording admission. GUI source selection and global recording remain open.

## 0.1.0-alpha.9 — macro data and capture foundations

- Save distinct Linux, focused physical/logical and modifier key identities,
  with integer microsecond offsets/delays and exact decimal millisecond editing.
- Use private workspace schema 4. Older schemas2/3 are refused unchanged; choose
  a separate state directory to start fresh. No pre-1.0 migrations are provided.
- Add the isolated Linux capture worker/client and independent guest frame/time
  comparisons. Global recording, resident playback and physical settings remain
  unfinished.
- Publish portable, Debian, Arch, RPM, AppImage and pinned binary AUR recipe
  downloads after candidate/preview/public byte checks, private desktop lifecycle
  and isolated upgrade/removal acceptance. The AUR registry entry is not published.
- Verify independently declared fresh workspace schema and post-removal bytes;
  retain the pinned zlib source bytes through its official release asset URL.

## 0.1.0-alpha.8 — installer and diagnostic preview

- Let the portable installer authenticate its pinned setup helper directly; a native Razinux package is no longer a prerequisite. Cancellation preserves the existing user installation.
- Extend the isolated Naga diagnostic with measured serial, edition, sideplate, onboard profile and class1 DPI-stage queries. The measured profile list remains explicitly incomplete; reported serial text is informational and should be removed before sharing output.
- Retry failed AppImage input downloads in fresh files while retaining exact source/tool hashes and expected/actual diagnostics.
- Add the low-level Rust Linux virtual-input adapter and its isolated-kernel evidence. It is not connected to GUI or resident playback.
- Retain REA/native recorder and macro producer/activation research with its unresolved behavior explicit. Physical settings writes, native controls, global playback and full Synapse parity remain unfinished.

## 0.1.0-alpha.7 — packaging preview

- Add RPM, AppImage and a checksum-pinned `razinux-bin` AUR recipe alongside
  portable, Debian and Arch packages, all using the same tested Rust binaries.
- Include complete AppImage runtime/library source, licences and offline
  rebuild/relink instructions, plus changed-FUSE relink acceptance.
- Give AppImage resident services their own extraction lifetime; authenticate
  explicit device-access installation using the pinned running setup helper.
- Require complete immutable release assets and authored notes. Separate AUR
  metadata execution from the fresh publishing job that receives credentials.
- Check disposable Fedora install/upgrade/remove and Ubuntu installer/daemon
  lifecycle. AUR registry publication and physical controls remain unfinished.


## 0.1.0-alpha.6 — native inventory preview

This prerelease opens native interface inventory through the resident service. Reported interfaces do not yet establish stable physical/receiver-child identity or mapped controls. `--demo` retains labelled sample settings workflows. Neither mode writes physical device settings; full Synapse parity remains unfinished.

- Metadata enumeration now reads bounded kernel records directly, propagates scan failures and preserves unknown transports and absent names. Failed scans cannot replace the last observation with a successful empty result.
- The desktop retains its cache when a replacement service has not completed a scan, reports verified service connectivity independently of inventory capacity errors, and cancels between RPC stages/pages. Workspace IO is the sole GUI service launcher.
- Smoke mode no longer opens or changes normal GUI preferences. Its storage regression runs explicitly in CI with Xvfb; ordinary headless tests remain independent of a display server. Arch VCS checks declare their existing Python and D-Bus fixture tools.
- Stop an older resident service with its installed CLI before upgrading. The changed private protocol has no pre-1.0 compatibility adapter.

- The ordinary desktop entry point now shows cached native interface inventory. Background IPC keeps discovery off GUI frames, failed observations remain visibly unavailable, and raw interfaces never become fabricated configurable devices. A new workspace starts empty. `--demo` preserves labelled sample controls; `--smoke-test` remains isolated without persistence or hardware. Native startup explicitly enables the service monitor. Packaging provenance distinguishes native inventory from the available demonstration mode.

- Opt-in resident metadata monitoring (`service run --devices native`), with cached observations, refresh status and paged `service inventory`/`service rescan` commands. Failed discovery retains the previous observation and reports unavailable; an empty successful scan remains distinct. Discovery stays outside IPC threads in guarded workers. The CLI service default remains `off`; the native GUI explicitly enables monitoring.

- Razer HID metadata discovery now runs through the guarded worker too. A validated frozen document streams in bounded chunks with snapshot identity, ordering, expiry and a total capture deadline. Invalid or incomplete collections are rejected without truncation; metadata mode never opens a control session. Physical-device identity and settings controls remain later integration steps.

- The Naga getter diagnostic now uses a fixed isolated child for USB open/query IO. Typed messages admit only the existing getters, pin the selected node/sysfs generation and correlate each response. Two-second operations, parent-death termination, root refusal and no replay bound failures without adding settings writes. Native software tests exercise initialization/state validation and the actual internal process without opening hardware.

- Bounded isolated-worker supervisor for the real-device runtime: serialized correlated exchanges, cancellation and absolute pipe deadlines, per-generation/global capacity, and deferred child reaping. Failed workers are invalidated without automatic replay and retain their capacity until exit is confirmed. Native software fixtures cover malformed replies, crashes and blocked IO. The getter attachment uses this supervisor; no physical setting controls were added.

## 0.1.0-alpha.5 — resident workspace preview

This prerelease connects saved workspace intent to the separate ordinary-user Rust service. Device controls, capture and playback remain explicitly demonstration-backed. Full Synapse compatibility, device/input runtime and physical setting writes remain unfinished.

- The desktop now loads and commits its workspace through the separate ordinary-user session service. A private directory identity and writer lock bind it to the intended data. Background startup and RPC replace the direct GUI SQLite worker; window close preserves the resident process, pending saves and existing unreadable files. Failed startup reaps only its owned helper, and uncertain commits are never automatically replayed. Device controls remain demonstration-backed.

- Native workspace transfer API for the session server: validated documents up to 16 MiB travel in bounded chunks with generation checks, fixed read snapshots, transfer identities, resource limits and cancellation/expiry. Invalid or incomplete uploads preserve existing data. The source CLI and GUI now attach that persistence backend.

- Private user-session service and client with kernel peer identity, bounded connections, absolute frame IO deadlines, safe endpoint recovery and owned shutdown. The `service run|status|stop` CLI controls exercise the real process lifecycle. Device controls remain on the labelled demonstration backend while workspace storage uses the resident service.

## 0.1.0-alpha.4 — tools preview

This prerelease adds catalogue, Settings, sample capture/export and search workflows against **labelled demonstration devices**. Physical settings writes, real USB capture, resident service and full Synapse compatibility remain unfinished. The limited Naga Pro getter diagnostic is unchanged.

- Backend support catalogue with type/name filters, accessible navigation and explicit sample provenance. It lists actual backend metadata independently of connected devices; it does not establish physical support.
- Bounded local capture models and backend operation identities, with validation, stop/cancel and stale/disconnect handling tested against authored demonstration traffic. Capture now has a native page, explicit marks, cancellation and local JSON export. Explicit stop, navigation and normal close collect one bounded final batch before retaining reports. Normal close protects unsaved reports and waits for an authorised export; failures preserve collected data and existing files. Real-device capture remains in progress. No hardware write was added.

- Native Settings page with working local accent preferences, saved app-switching intent, clearly labelled sample diagnostics and retained-capture controls. Startup, tray and restart stay disabled until implemented. The actual desktop save/restore path preserves unknown accent values until an explicit choice; theme changes do not modify device lighting. Durable preference saving/reopening, failed saves and assistive accent selection are tested.

- Search palette with capability-driven destinations, profile/macro navigation, query filtering, keyboard and pointer selection, virtualised results and operation guards. Lighting actions prepare reviewable drafts; matching copies the keyboard's configured colour and brightness, while full animated Chroma synchronisation remains unfinished. Search does not activate a profile, play a macro or apply staged device settings.

## 0.1.0-alpha.3 — profiles and macros preview

This prerelease adds durable saved intent, profile management and focused-window macro workflows against **labelled demonstration devices**. Test shows demonstration output; global recording, system input playback and physical settings writes remain unfinished. The limited Naga Pro getter diagnostic is unchanged.

- Multi-device workspace validation, atomic profile/rule/macro edits, bounded profile import/export and transactional storage foundations. Saved device intent is now connected to a background workspace store in the shipped desktop.
- Profile cards and first-profile workflow; create, rename, duplicate, activate and delete; ordered app rules and fallback editing; complete per-device application results. Slot contents remain unknown and physical writing remains unavailable.
- Profile JSON preview/conflict choices and export, with cancellable XDG desktop file selection, background bounded reads and atomic writes. Replacing an existing file requires an explicit action. Desktop close waits for an authorised export and keeps failures visible. Native chooser interaction across target desktops remains acceptance work.
- Macro list/empty/recording screens, editable steps, timing/run/speed/delay options, saved-profile assignment links, explicit draft Save/Discard, duplication and confirmed deletion/unassignment. Save waits for durable storage and preserves newer edits. Recording uses focused-window input at frame timestamps and excludes controls; Cancel restores previous intent. Test displays bounded demonstration output. Global capture, resident app switching and system input playback remain in progress.
- Independent cancellable playback engine with Once/While held/Toggle semantics, speed scaling, bounded polling and owned-input release/retry after cancellation or backend failure. No physical input injection or hardware settings writes were added.
- Prerelease integration corrections preserve existing empty/truncated database files and reject duplicate UUID identities during import. New profiles preserve current saved/draft intent, including unassignments. Recording retains native clipboard shortcut keys and stops at coalesced focus-loss events; large step tables render visible rows. Macro validation shares the playback input bound, and unavailable saved-device links remain visible without opening empty editors.

## 0.1.0-alpha.2 — device pages preview

This prerelease adds mouse, keyboard and headset pages against **labelled demonstration data**. It is not full Synapse compatibility. The real-device diagnostic still supports only the existing limited Naga Pro getter requests; no hardware settings writes were added. Demonstration edits and saved-profile intent are held in memory and reset on exit; only the Home view preference persists in this preview.

- The shipped desktop window now forwards exit cleanup, restoring an owned lighting preview before closing. All-key lighting layers report their actual key selection to assistive technology.

- Headset overview, zone lighting and hardware information, with a metadata-driven unmapped-feature view. Capture examples are explicitly labelled as sample data; audio controls remain unavailable. Headset editing follows the same draft, preview-restoration and offline-save behaviour as mouse and keyboard editing.

- All four keyboard pages against demonstration data: configured per-key colours, layer editing and drag selection, base/Fn remaps, reset and advertised layout/polling choices. Keyboard editing preserves the existing draft and lighting-preview lifecycle.
- Lighting artwork now follows enabled layers and renders Off as dark rather than the stored colour.

- All six mouse screens against demonstration data: capability-driven controls, base/second-layer assignments, zone lighting, offline profile editing and explicit unavailable maintenance.
- Atomic draft edits, lighting-only preview and restoration on navigation/exit, with persistent failures and stale-retry protection. No physical setting writes added.

## 0.1.0-alpha.1 — foundation preview

This prerelease is an early development preview, **not full Synapse compatibility or a finished device-control app**.

- Rust native desktop with the supplied original theme, artwork and fonts.
- Home tiles/list/empty/setup, keyboard-accessible navigation, clipboard checks and remembered view choice. The GUI uses fictional demonstration devices; device configuration page bodies are still being built.
- Capability/settings model, mock backend, draft/apply/rollback state and bounded profile/IPC foundations.
- Real Razer USB/HID metadata discovery across product IDs. The separate Naga Pro `008f`/`0090` diagnostic sends getter requests only. No settings writes, pairing or firmware updates are exposed.
- Native package access policy and installer helper, with staged integration tests. Different administrator overrides are preserved. Portable installation requires the trusted helper from a native package; direct archive execution remains available for the demonstration.
- Portable archive, Debian and Arch package assembly with complete resolved-target dependency/font notices, checksums and source provenance. Publication requires successful CI and extracted-artifact validation.

The resident daemon, remaining designed screens, profiles/macros workflows, Bluetooth and other device protocols, hardware writes, audio processing/integrations, pairing/firmware and complete device coverage remain in development. See [the full compatibility ledger](docs/parity.md).

Before 1.0, internal APIs and file formats may change without compatibility adapters. Unreadable user files must be preserved and errors explicit.
