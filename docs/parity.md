# Compatibility ledger

Full Synapse 4 compatibility: **not achieved**.

The target is the complete application. This table records the current boundaries; rows are not removed because their implementation is difficult. Device/firmware/transport-specific rows will expand from the recovered reference inventory.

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

The next functional priority is Naga DPI edit → Apply → verified device readback.
The wired Naga’s raw stage bank has been read in the development Gear UI and
checked against independent USB replies. An offline edit through the pinned Naga components produced the same 90-byte
set and read requests as Rust. A physical Synapse edit, independent readback,
restoration and a verified native Apply path remain outstanding. Viper Mini remains
unmapped. Neither device has mapped physical controls in the shipped UI.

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
pass at that earlier recorder checkpoint; GUI capture and installer access are
covered by the current-source entries above. System playback remains open, and
transport observations alone establish no vendor conformance.

The earlier [Stop milestone](research/resident-key-recording.md) added external
completion, configurable Stop keys and all Linux EV_KEY codes. Those changes and
the frame recorder are included in alpha.10; their historical guest counts refer
to the named checkpoints, not current full application coverage.

| Area | Current evidence and implementation | Remaining acceptance |
| --- | --- | --- |
| Reference installation | Official App Engine/Synapse 4.0.896 packages acquired; Windows Synapse UI runs and reports frontend 4.0.86.2610281118 | Pin installed frontend/module payloads, complete screen/action inventory |
| Linux device inventory | Independent Rust sysfs enumeration; guarded metadata worker, periodic service monitor and cached Home with frozen paged observations and explicit freshness/failure states. Unreleased source groups the measured Viper Mini `008a`/three HID and Naga Pro `0090`/five HID into observed USB cards with service-owned handles; the actual worker matches direct sysfs. Published alpha.12 still lists raw interfaces | Target-desktop hotplug acceptance, stable physical/receiver-child identities, capabilities and control routing |
| Protocol 2.5 classification | Independent Rust classification, 90-byte encoding, checksum and correlated replies; Naga operation fixtures and [measured wired and receiver stage/profile/identity replies](research/naga-read-state.md); incomplete profile list retained | Physical comparisons for remaining operations, complete operation/transport coverage, cancellation and device-family variants |
| Native desktop and app lifecycle | Supplied 30-screen UI handoff adopted; theme, fonts, original SVG icons, capability model, demonstration backend, native shell, Home/setup, all six mouse pages, all four keyboard pages, headset pages, Profiles/Macros, support catalogue, Settings, capture workflow, searchable destinations/staged lighting actions and shared unmapped templates implemented. Alpha.12 adds eight native resize directions and matching cursors, preserving the 1280 × 800 default with a 1056 × 726 minimum; 14 private X11/Fluxbox checks pass. Both alpha.12 and the development GUI resize on KWin Wayland 6.8.4 at scale 1. The development GUI also resizes on Weston Wayland | Additional Wayland compositor coverage, startup/tray, remaining diagnostics and recovery; connect physical settings controls |
| Background service and storage | Validated multi-device workspace intent, transactional SQLite CAS snapshots, background desktop storage and shipped-window close/reopen/error tests; private peer-checked Unix service/client, bounded16MiB workspace transfer, state identity/writer ownership and shipped nonblocking GUI persistence bridge; actual process and constructor close/reopen/conflict/error tests; bounded isolated-worker supervisor and real getter CLI attachment with controlled subprocess deadline/cancel/crash/reaping/parent-loss fixtures. Alpha.12 permits guarded initial Rescan retry after explicit resident replacement, without automatic kill, state reset or schema conversion | Physical settings backend and input/runtime integration, complete reconnect/resident lifecycle and target-desktop acceptance |
| Profiles and linked applications | Native cards/empty, create/rename/duplicate/activate/delete, ordered app rules/fallback, per-device application results, bounded internal JSON import preview/conflicts and atomic export; cancellable portal protocol tested on an isolated bus; Save persists intent before applying | Actual native chooser interaction across desktops, vendor schemas/import/export/migration, foreground-window switching and onboard/software semantics |
| Assignments and Hypershift | Editor and module requirements observed; Hypershift constructor statically traced | Recover and implement assignment types, layers, inter-device and input lifecycle behavior |
| Macro editor and execution | Native list/empty/edit/save/delete/assignment navigation and labelled demonstration playback; tested bounded cancellable engine. Alpha.10 ships [selected-source CLI frame recording](research/linux-frame-recording.md), preserving raw Linux keys/buttons, six relative axes, report/sample timing and private schema5. Alpha.11 adds [native GUI source choice and consent](research/native-gui-recording.md), truthful admission/progress and transactional completion/rollback, using the accepted resident client. [Key identities](research/macro-key-identity.md), [timing](research/macro-timing.md), [independent output adapter](research/linux-output-adapter.md) and [vendor runtime boundaries](research/native-macro-playback-runtime.md) retain their separate evidence and limits. | Installed-desktop end-to-end global capture acceptance, multi-source capture, full key/layout conversion, live input-access activation acceptance, resident/system and closed-window playback, vendor conformance and real profile-transition/input lifecycle acceptance |
| Mouse controls | Naga UI/middleware acquired with REA; Windows device pages captured; Linux Naga query exchanges succeed (firmware prefix, mode, DPI and polling); alpha.8 adds [measured raw identity/profile and class1 stage reads](research/naga-read-state.md), preserving an incomplete profile list. [Viper Mini normal DPI](research/viper-mini-dpi.md) has been exercised through the pinned UI and middleware using synthetic replies. Physical validation is outstanding. Unreleased Gear can request raw Naga sensitivity stages. Mouse editing and lighting preview use demonstration data | Full selector/profile-state comparison; connect native controls to real devices, setting/readback workflows, sensor, power, scroll, calibration, mapping and memory paths |
| Keyboard/keypad controls | Native demonstration overview, configured per-key layers, base/Fn remaps and device choices; independent Fn classification/validation/copy and preview lifecycle tested | Real key maps and input lifecycle, gaming/analog/actuation controls, Rapid Trigger/Snap Tap and model-specific memory |
| Chroma | Matching module installer acquired | Reference module install/inventory; effects, maps, layers, sync, studio and integrations |
| Playback/microphone/spatial/haptic processing | In full scope; no Razer DSP-equivalence result established | Recover current Razer hardware/host/module paths with pinned REA and runtime evidence; compare reference inputs/outputs, formats, settings, tolerances, repeatability and latency; independently validate Rust/Linux and physical effects as applicable. [Acceptance requirements](research/validation-evidence.md) |
| Other device families | In full scope | Inventory exact Synapse-exposed families and capabilities; implement and validate each |
| Account/cloud/content/SDKs | In full scope | Recover contracts and perform authorized end-to-end conformance checks |
| Pairing, firmware and onboard persistence | In full scope | Recover transactions, image validation/model checks, failure/recovery and controlled hardware tests |
| Capture and diagnostics | Bounded local session, marks, finite authored demonstration reports, explicit local JSON export, retained failure/cleanup ownership and normal-close protection; native page and isolated-bus chooser tests | Actual USB/bus traffic observation, transport timing/identity, capture filtering, native chooser acceptance, forced-exit recovery and real-device acceptance |
| Packaging and source release | Public MIT source and verified alpha.12 portable/Debian/Arch/RPM/AppImage release, pinned AUR recipe, runtime source/relink materials, installer access policy/notices and exact-source CI; all ten public/candidate/preview files match, actual public AUR source download verifies. Fedora alpha.11 → alpha.12 schema5 upgrade/removal and earlier refusal/installer checks pass. Two exact historical installer-owned policies are archived collision-safely; unknown overrides remain protected. Local active-user access is observed separately | Remaining target-desktop polkit/FUSE and inactive-seat ACL acceptance, remaining distribution coverage, AUR registry publication |

No device setting has been written by the Rust application. Static packet classification and enumeration do not establish device feature support.
