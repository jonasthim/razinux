# Razinux: complete Synapse 4 recreation in Rust

Date: 2026-12-08
Status: approved design; user confirmed approval and continuation on 2026-12-08.
Implementation approval: approved by user. Builder check returned 'nothing important left'.

## Intent and required outcome

Build an open-source replacement for the complete Razer Synapse 4 application so the user can control their Razer devices on Linux. Recreate the application's behavior and workflows, including its device-specific functionality, rather than delivering only a configuration UI. All product code is Rust: desktop, service, protocol adapters, input processing, lighting and audio components. Analysis tools may use their existing languages.

Full feature compatibility remains the acceptance target throughout incremental development. The connected Naga Pro is an early hardware validation target, not a reduction of the application or device scope. An implemented control, recorded preference or successful transport write does not establish a working feature.

## Confirmed constraints and observed starting state

- The user explicitly requires Rust, REA-driven reconstruction of the complete app, and no further consultation of OpenRazer. Do not read, derive from, depend on, or reuse OpenRazer code or documentation. Earlier exploratory consultation is excluded as an implementation reference.
- The user explicitly authorizes installing Synapse in the existing Windows VM.
- Linux is the initial host platform, inferred from this workstation and the razinux workspace; cross-platform architecture must not imply untested platform support.
- The workspace began empty and is not yet a Git repository.
- Host USB sysfs reports Razer Naga Pro, USB ID 1532:0090. This establishes enumeration only.
- Locally installed REA CLI 6.7.0 runs successfully. Its MCP tools are absent in this session; use its CLI without changing global agent configuration.
- The official download resolves through https://rzr.to/synapse-4-pc-download. The retained installer is 14,923,464 bytes, SHA-256 e4eabf1a0cf030b773a1a14ed22f4cb337c5f85638863260215b6315d83eb570.
- Initial REA analysis and archive inspection establish an installer package, not the complete installed Synapse app. Static extraction yielded 81 files. Installer metadata reports version 2.6.0.890; this is not the Synapse application version.
- Installer configuration names discovery3.razerapi.com and manifest3.razerapi.com. REA observes managed metadata and string references in Razer.Installer.Core.dll. Merely finding endpoints is not observing a successful package discovery request.
- The existing VirtualBox VM named windows 11 is running with Guest Additions 7.2.22, an existing GHub-reference-ready snapshot, and a logged-in thim account. Preserve existing reference applications and guest data.

## Approaches

1. Native Rust desktop plus separate Rust user-session service: recommended builder choice. The service owns profiles, input actions and device transports while the desktop reconstructs Synapse's layouts and workflows. Closing the window does not stop mappings or lighting. IPC and lifecycle require explicit testing.
2. One Rust GUI process owning all device behavior: simpler startup but couples input, lighting and profiles to window lifetime and UI stalls. It is a poor fit for a complete resident Synapse replacement.
3. Redistribute or run the Windows application under a compatibility wrapper: useful only as a reference environment; does not provide the requested independent open-source Rust implementation or Linux device integration.

The user has selected Rust and complete REA-based mimicry. Toolkit and internal module choices below are builder proposals, not additional user requirements.

## Architecture

### Desktop and user workflows

Use native Rust rendering; evaluate egui/eframe first against device diagrams, key maps, timelines, lighting layers, navigation fidelity, accessibility and text input before fixing the toolkit. No JavaScript/Electron application shell. Reconstruct actual screens and transitions from the installed reference. Preserve navigation, tabs, profile selection, editing semantics, dialogs, error states, startup/tray behavior and terminology. Use independently created redistributable visuals.

Provisional navigation to validate against the reference:

    Dashboard / Devices
        selected device -> capability-specific settings and assignments
    Profiles -> applications and linked profiles
    Macros -> recording, editing, assignment and playback settings
    Chroma / installed integrations -> reference-supported modules
    Settings -> background operation, language, diagnostics and updates

This is an inventory hypothesis. The installed reference determines the final screen map and module boundaries, including companion apps or services where Synapse delegates functionality.

### Session service and storage

A Rust background service exposes versioned typed messages over a private Unix socket, validates peer identity and bounds request sizes. It owns transactional SQLite persistence, stable device identity, per-application/default/manual profile state, macro scheduling and capability negotiation. Keep UI draft changes, saved preferences, applied hardware state and last observed state distinct.

Record exact apply results per setting. Failed or disconnected operations cannot become successful observations. Import/export is versioned, bounded, previewed, and based on recovered formats; imported macros or scripts never run during import.

### Device protocols

Implement independent Rust adapters for supported Razer transports, using hidraw, USB, kernel and Bluetooth interfaces only where evidence establishes the correct protocol. Model capability/range/transport/firmware differences explicitly. Serialize commands per device, correlate replies, enforce timeouts, validate lengths/status, invalidate sessions after disconnect and distinguish transport acknowledgment from verified state.

Implement device discovery, receiver/child identity and hotplug from actual OS observations. Do not infer identity or support from a matching friendly name alone. Onboard memory, pairing and firmware require their own recovered transaction contracts and controlled hardware validation.

### Input and profile switching

Use Linux evdev/uinput for software input behavior where appropriate. Recover exact default/disabled assignments, Hypershift layer rules, key down/up ordering, macro repeat/toggle modes, delays, cancellation, inter-device actions and profile transition behavior. Ensure all emitted keys/buttons are released on cancellation, disconnect, profile transitions or service failure.

Foreground application detection needs separately verified X11 and compositor-specific Wayland adapters. A running process is not proof of foreground focus. Steam/Proton identities and launchers need reference-derived matching behavior. Missing platform capabilities remain visible parity gaps.

### Lighting, audio and integrations

Implement Rust lighting state, zones/per-key maps, effects, timelines, synchronization and integration contracts found in the pinned app. Determine how Synapse delegates to Chroma companion components before deciding process boundaries.

For audio/microphone/spatial/haptic features, separate hardware controls from host processing. Use Rust DSP and Linux audio integration where required. Vendor algorithm equivalence requires reference signals, output comparisons, timing/latency measurements and stated tolerances; matching UI labels or filter names is insufficient.

Account, cloud, sharing and SDK-dependent workflows remain in the parity inventory. Recover real contracts and validate authorized service access; do not silently substitute unrelated local behavior and call it compatible.

## REA reconstruction and evidence

1. Install the authorized official reference in the Windows VM without replacing existing applications. Do not restart the VM or transfer host USB devices without assessing the specific disruption. Installation authority does not automatically authorize detaching the user's active mouse.
2. Acquire the actual installed app, device packages, services, schemas and resources. Hash immutable snapshots and retain their version/origin. Keep vendor artifacts and raw logs outside public source releases.
3. Route each artifact through the appropriate REA static analysis: managed metadata/CIL, native providers, JavaScript resources only if actually shipped, archives and configuration. Use small focused queries and retain complete evidence records.
4. Map all screens, controls, actions, state transitions and module/service boundaries. Runtime inspections in the VM corroborate behavior; static analysis alone is not runtime proof.
5. For each feature trace inputs, validation, stored state, IPC, backend/device operations, output and failure behavior. Record evidence IDs and unresolved branches.
6. Use physical-device USB and input traces where needed. Additional physical devices and vendor accounts are empirical validation requirements, not reasons to omit features.
7. Implement and verify complete user paths in Rust, then expand coverage. Revisit the original feature inventory after every increment.

Maintain a parity ledger with: feature ID, reference build, screen/module, exact device/firmware/transport scope, inputs/state/output contract, source evidence, runtime evidence, Rust implementation, test evidence, hardware result and remaining gap. Statuses distinguish discovered, specified, implemented, reference-compared and physically verified.

## Required feature inventory

The following is a discovery checklist, not proof that every row exists for every model:

| Area | Inventory and reconstruction required |
| --- | --- |
| App lifecycle | Installation, onboarding, device discovery, startup/tray, settings, diagnostics, localization, updates and recovery |
| UI workflows | Every reference screen/tab/control, navigation, dialogs, editing/apply/reset behavior, empty/disconnected/error states |
| Profiles | Creation, duplicate/delete, switching, application links, persistence, import/export/migration, onboard vs software behavior |
| Assignments | Keyboard/mouse/media/system/app commands, disable/default, Hypershift, multi-action and inter-device actions |
| Macros | Recording, editing, timing, repeat/toggle/held modes, assignment, cancellation and transitions |
| Mice | DPI/stages/shift, report rate, sensor calibration, lift-off settings, scroll behavior, wireless/power and model-specific options |
| Keyboards/keypads | Key maps, gaming modes, analog/actuation, Rapid Trigger, Snap Tap, device memory and model-specific options |
| Chroma | Quick effects, zones/per-key control, studio/layers/timelines, synchronization, app/game/audio/screen integration where present |
| Audio/microphones | Playback/microphone controls, EQ, spatial processing, effects, monitoring, routing and reference-specific algorithms |
| Other device families | Cameras, speakers, mats, controllers, haptics, docks, receivers, laptop/device features actually exposed by Synapse |
| Modules/integrations | Companion applications, SDK boundaries, supported external integrations, account/cloud/content workflows |
| Device maintenance | Firmware/update delivery, integrity/model checks, pairing, onboard persistence and recovery |

Expand this list from the installed reference. Any discovered requirement remains open until implemented and validated or explicitly renegotiated with the user.

## Verification and release

- Use reference-derived fixtures for parsing, protocols, profile state transitions, macro event ordering and DSP, including malformed data, cancellation and disconnects.
- Verify shipping UI flows from an empty user installation; tests must create profiles/macros through real user paths rather than seeding past onboarding.
- Compare complete application workflows against the pinned Windows reference, including failure states.
- Hardware acceptance names exact model, firmware, transport and operation; fixture replay does not establish hardware support.
- Validate native desktop, background service, permission setup, clean install, upgrade, restart and uninstall on each declared Linux environment.
- Supply open-source source/build instructions, license/third-party notices, installable artifacts, checksums, user documentation and the complete parity report.
- Full compatibility cannot pass while a required feature is partial, blocked, unverified or omitted. Incremental builds must describe their actual coverage.

## Remaining empirical work

The actual Synapse application version, complete package/module inventory, UI framework, protocols, supported device inventory and reference behavior remain to be recovered. The Windows VM installation is now authorized and is the next discovery step. No product implementation has been written.
