# Compatibility ledger

Full Synapse 4 compatibility: **not achieved**.

The target is the complete application. This table records the current boundaries; rows are not removed because their implementation is difficult. Device/firmware/transport-specific rows will expand from the recovered reference inventory.

| Area | Current evidence and implementation | Remaining acceptance |
| --- | --- | --- |
| Reference installation | Official App Engine/Synapse 4.0.896 packages acquired; Windows Synapse UI runs and reports frontend 4.0.86.2610281118 | Pin installed frontend/module payloads, complete screen/action inventory |
| Linux device inventory | Independent Rust sysfs enumeration; fixture and executable tests; live Naga Pro 1532:0090 enumeration | Hotplug monitoring, stable receiver/child identities, capabilities |
| Protocol 2.5 classification | Independent Rust status/command classification from focused REA evidence; literal fixtures pass | Framing, checksum, transaction correlation, actual transport, physical device comparison |
| Native desktop and app lifecycle | Approved design; reference UI available | Implement and compare all screens, dialogs, startup/tray, settings, diagnostics and recovery |
| Background service and storage | Approved architecture | Typed private IPC, persistence/migrations, reconnect and lifecycle acceptance |
| Profiles and linked applications | Reference navigation observed | Recover and implement schemas, switching, editing, import/export/migration and onboard/software semantics |
| Assignments and Hypershift | In full scope | Recover and implement assignment types, layers, inter-device and input lifecycle behavior |
| Macro editor and execution | Reference Macro navigation observed | Recording/editing, timing, repeat/toggle/held semantics, cancellation and profile transitions |
| Mouse controls | In full scope; Naga Pro discovered only | Model-specific DPI, sensor, report-rate, power, scroll, calibration, mapping and memory paths |
| Keyboard/keypad controls | In full scope | Key maps, gaming/analog/actuation controls, Rapid Trigger/Snap Tap and model-specific memory |
| Chroma | Matching module installer acquired | Reference module install/inventory; effects, maps, layers, sync, studio and integrations |
| Playback/microphone/spatial/haptic processing | In full scope | Recover hardware/host boundaries and reference algorithms; implement and measure |
| Other device families | In full scope | Inventory exact Synapse-exposed families and capabilities; implement and validate each |
| Account/cloud/content/SDKs | In full scope | Recover contracts and perform authorized end-to-end conformance checks |
| Pairing, firmware and onboard persistence | In full scope | Recover transactions, image validation/model checks, failure/recovery and controlled hardware tests |
| Packaging and source release | Local Git, Rust manifests and MIT license | Native installable app, distribution acceptance, upgrades/uninstall and complete documentation |

No device setting has been written by the Rust application. Static packet classification and enumeration do not establish device feature support.
