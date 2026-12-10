# Compatibility ledger

Full Synapse 4 compatibility: **not achieved**.

The target is the complete application. This table records the current boundaries; rows are not removed because their implementation is difficult. Device/firmware/transport-specific rows will expand from the recovered reference inventory.

[Alpha.10](releases.md#published-linux-input-frame-recording--010-alpha10)
packages selected-source CLI key/button/motion/wheel recording with private
schema5. All ten public files match the accepted candidate/preview. GUI global
recording, system playback, physical controls and DSP remain open below.

Unreleased source connects the selected-source recorder to the native GUI with
explicit consent and transactional draft completion/rollback. 731 workspace
tests, four native GUI checks and all local build/static checks pass after one
independent review and correction pass. All19 [exact-source CI gates](https://github.com/jonasthim/razinux/actions/runs/48550959250)
pass, including package and installer acceptance.
[Native GUI recording](research/native-gui-recording.md) distinguishes these
checks from the earlier kernel measurements and physical/vendor acceptance.

Current source stages input-event `uaccess` for reported vendor `1532` in the same
policy as USB hidraw. The Rust helper and native-package final-removal hooks
refresh exact observed matching event nodes. Software fixture tests establish
selection/lifecycle behavior; actual active/inactive-seat ACLs, other transports
and device-specific recording behavior remain unverified. This change and GUI
recording are being prepared for alpha.11; alpha.10 assets stay unchanged.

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
| Linux device inventory | Independent Rust sysfs enumeration; fixture and executable tests; earlier live Naga Pro 1532:0090 enumeration; guarded metadata capture and periodic service monitor and cached native Home with frozen paged observations, explicit freshness/failure states and native software fixtures | Physical hotplug acceptance, stable receiver/child identities, capabilities |
| Protocol 2.5 classification | Independent Rust classification, 90-byte encoding, checksum and correlated replies; Naga operation fixtures and [measured0090 read-only stage/profile/identity replies](research/naga-read-state.md); incomplete profile list retained | Physical comparisons for remaining operations, complete operation/transport coverage, cancellation and device-family variants |
| Native desktop and app lifecycle | Supplied 30-screen UI handoff adopted; theme, fonts, original SVG icons, capability model, demonstration backend, native shell, Home/setup, all six mouse pages, all four keyboard pages, headset pages, Profiles/Macros, support catalogue, Settings, capture workflow, searchable destinations/staged lighting actions and shared unmapped templates implemented | Startup/tray, diagnostics and recovery; connect physical settings controls |
| Background service and storage | Validated multi-device workspace intent, transactional SQLite CAS snapshots, background desktop storage and shipped-window close/reopen/error tests; private peer-checked Unix service/client, bounded16MiB workspace transfer, state identity/writer ownership and shipped nonblocking GUI persistence bridge; actual process and constructor close/reopen/conflict/error tests; bounded isolated-worker supervisor and real getter CLI attachment with controlled subprocess deadline/cancel/crash/reaping/parent-loss fixtures | Physical settings backend and input/runtime integration, complete reconnect/resident lifecycle and target-desktop acceptance |
| Profiles and linked applications | Native cards/empty, create/rename/duplicate/activate/delete, ordered app rules/fallback, per-device application results, bounded internal JSON import preview/conflicts and atomic export; cancellable portal protocol tested on an isolated bus; Save persists intent before applying | Actual native chooser interaction across desktops, vendor schemas/import/export/migration, foreground-window switching and onboard/software semantics |
| Assignments and Hypershift | Editor and module requirements observed; Hypershift constructor statically traced | Recover and implement assignment types, layers, inter-device and input lifecycle behavior |
| Macro editor and execution | Native list/empty/edit/save/delete/assignment navigation and labelled demonstration playback; tested bounded cancellable engine. Alpha.10 ships [selected-source CLI frame recording](research/linux-frame-recording.md), preserving raw Linux keys/buttons, six relative axes, report/sample timing and private schema5. Unreleased source adds [native GUI source choice and consent](research/native-gui-recording.md), truthful admission/progress and transactional completion/rollback, using the accepted resident client. [Key identities](research/macro-key-identity.md), [timing](research/macro-timing.md), [independent output adapter](research/linux-output-adapter.md) and [vendor runtime boundaries](research/native-macro-playback-runtime.md) retain their separate evidence and limits. | Installed-desktop end-to-end global capture acceptance, multi-source capture, full key/layout conversion, input-access installation, resident/system and closed-window playback, vendor conformance and real profile-transition/input lifecycle acceptance |
| Mouse controls | Naga UI/middleware acquired with REA; Windows device pages captured; Linux Naga query exchanges succeed (firmware prefix, mode, DPI and polling); alpha.8 adds [measured raw identity/profile and class1 stage reads](research/naga-read-state.md), preserving an incomplete profile list; reference profile intent differs from raw selector state; native mouse draft and lighting-preview workflows verified against demonstration data | Full selector/profile-state comparison; connect native controls to real devices, setting/readback workflows, sensor, power, scroll, calibration, mapping and memory paths |
| Keyboard/keypad controls | Native demonstration overview, configured per-key layers, base/Fn remaps and device choices; independent Fn classification/validation/copy and preview lifecycle tested | Real key maps and input lifecycle, gaming/analog/actuation controls, Rapid Trigger/Snap Tap and model-specific memory |
| Chroma | Matching module installer acquired | Reference module install/inventory; effects, maps, layers, sync, studio and integrations |
| Playback/microphone/spatial/haptic processing | In full scope; no Razer DSP-equivalence result established | Recover current Razer hardware/host/module paths with pinned REA and runtime evidence; compare reference inputs/outputs, formats, settings, tolerances, repeatability and latency; independently validate Rust/Linux and physical effects as applicable. [Acceptance requirements](research/validation-evidence.md) |
| Other device families | In full scope | Inventory exact Synapse-exposed families and capabilities; implement and validate each |
| Account/cloud/content/SDKs | In full scope | Recover contracts and perform authorized end-to-end conformance checks |
| Pairing, firmware and onboard persistence | In full scope | Recover transactions, image validation/model checks, failure/recovery and controlled hardware tests |
| Capture and diagnostics | Bounded local session, marks, finite authored demonstration reports, explicit local JSON export, retained failure/cleanup ownership and normal-close protection; native page and isolated-bus chooser tests | Actual USB/bus traffic observation, transport timing/identity, capture filtering, native chooser acceptance, forced-exit recovery and real-device acceptance |
| Packaging and source release | Public MIT source and verified alpha.10 portable/Debian/Arch/RPM/AppImage release, pinned AUR recipe, runtime source/relink materials, installer access policy/notices and exact-source CI; all ten public/candidate/preview files match, actual public AUR source download verifies; disposable Fedora schema4 refusal/fresh schema5/post-removal byte checks and Ubuntu installer/resident checks. Standalone portable setup removes the native-package prerequisite | Real target-desktop polkit/FUSE/live udev acceptance, remaining distribution coverage, AUR registry publication |

No device setting has been written by the Rust application. Static packet classification and enumeration do not establish device feature support.
