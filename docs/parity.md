# Compatibility ledger

Full Synapse 4 compatibility: **not achieved**.

The target is the complete application. This table records the current boundaries; rows are not removed because their implementation is difficult. Device/firmware/transport-specific rows will expand from the recovered reference inventory.

| Area | Current evidence and implementation | Remaining acceptance |
| --- | --- | --- |
| Reference installation | Official App Engine/Synapse 4.0.896 packages acquired; Windows Synapse UI runs and reports frontend 4.0.86.2610281118 | Pin installed frontend/module payloads, complete screen/action inventory |
| Linux device inventory | Independent Rust sysfs enumeration; fixture and executable tests; live Naga Pro 1532:0090 enumeration | Hotplug monitoring, stable receiver/child identities, capabilities |
| Protocol 2.5 classification | Independent Rust classification, 90-byte encoding, checksum and correlated replies; Naga firmware/DPI/polling operation fixtures pass | Physical packet comparison, complete operation/transport coverage, cancellation and device-family variants |
| Native desktop and app lifecycle | Supplied 30-screen UI handoff adopted; theme, fonts, original SVG icons, capability model, demonstration backend, native shell, Home/setup, all six mouse pages, all four keyboard pages, headset pages, Profiles/Macros, support catalogue and shared unmapped templates implemented | Settings/capture/search screens; startup/tray, diagnostics and recovery; connect real device backends |
| Background service and storage | Validated multi-device workspace intent, transactional SQLite CAS snapshots, background desktop storage and shipped-window close/reopen/error tests; bounded socket framing foundations | Private IPC server/client, peer identity, reconnect and resident lifecycle acceptance |
| Profiles and linked applications | Native cards/empty, create/rename/duplicate/activate/delete, ordered app rules/fallback, per-device application results, bounded internal JSON import preview/conflicts and atomic export; cancellable portal protocol tested on an isolated bus; Save persists intent before applying | Actual native chooser interaction across desktops, vendor schemas/import/export/migration, foreground-window switching and onboard/software semantics |
| Assignments and Hypershift | Editor and module requirements observed; Hypershift constructor statically traced | Recover and implement assignment types, layers, inter-device and input lifecycle behavior |
| Macro editor and execution | Native list/empty/recording, focused-window key/mouse recording at frame timestamps, step/options editing, explicit durable saves, deletion/unassignment and precise assignment navigation; bounded cancellable engine tested for Once/While held/Toggle, speed/delays and release retry; GUI Test displays demonstration output | Global input capture, platform key-code fidelity, system input output, resident/closed-window playback, vendor conformance and real profile-transition/input lifecycle acceptance |
| Mouse controls | Naga UI/middleware acquired with REA; Windows device pages captured; Linux Naga query exchanges succeed (firmware prefix, mode, DPI and polling); reference profile intent differs from raw selector state; native mouse draft and lighting-preview workflows verified against demonstration data | Full selector/profile-state comparison; connect native controls to real devices, setting/readback workflows, sensor, power, scroll, calibration, mapping and memory paths |
| Keyboard/keypad controls | Native demonstration overview, configured per-key layers, base/Fn remaps and device choices; independent Fn classification/validation/copy and preview lifecycle tested | Real key maps and input lifecycle, gaming/analog/actuation controls, Rapid Trigger/Snap Tap and model-specific memory |
| Chroma | Matching module installer acquired | Reference module install/inventory; effects, maps, layers, sync, studio and integrations |
| Playback/microphone/spatial/haptic processing | In full scope | Recover hardware/host boundaries and reference algorithms; implement and measure |
| Other device families | In full scope | Inventory exact Synapse-exposed families and capabilities; implement and validate each |
| Account/cloud/content/SDKs | In full scope | Recover contracts and perform authorized end-to-end conformance checks |
| Pairing, firmware and onboard persistence | In full scope | Recover transactions, image validation/model checks, failure/recovery and controlled hardware tests |
| Packaging and source release | Public MIT source and verified 0.1.0-alpha.3 prerelease with portable/Debian/Arch artifacts, installer access policy, dependency notices and exact-source CI provenance | Full target-desktop package installation, distribution acceptance, upgrades/uninstall and complete documentation |

No device setting has been written by the Rust application. Static packet classification and enumeration do not establish device feature support.
