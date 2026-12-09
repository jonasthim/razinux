# Razinux

An independent, open-source Rust reconstruction of Razer Synapse 4 for Linux, driven by REA analysis of the shipped application and comparison with a Windows reference.

**Development is underway. Full Synapse compatibility is not implemented.** The current source opens a cached native Razer HID interface inventory through a separate per-user Rust service and isolated metadata workers. Reported interfaces do not yet establish stable physical/receiver-child identity or mapped controls. The GUI has no device-transport dependency and does not write hardware settings. A new native workspace starts empty; saved profiles and macros persist through the service. Existing stored intent is preserved.

Run `razinux-gui --demo` for the labelled sample mouse, keyboard, headset, profile and macro workflows. Demo recording captures this focused window and Test shows demonstration output; capture exports authored sample reports. Native mode exposes none of those sample devices or working hardware controls. Startup/tray, resident switching, global capture, system playback and physical settings integration remain in development. The published alpha.5 release predates native GUI inventory and opens demonstration devices by default.

## Build and inspect connected devices

Requires Rust 1.95 or newer for the full workspace, including egui/eframe 0.38. Linux HID access uses hidapi's native Rust backend and basic-udev.

```sh
cargo build --workspace
cargo run -p razinux -- devices
cargo run -p razinux -- hid-devices
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Discovery reads Linux USB sysfs and needs no root access. It does not open device nodes, read serial numbers or send hardware commands. Device names are displayed with control characters escaped. In development source, `hid-devices` performs HID metadata discovery in the guarded worker and validates the complete bounded snapshot before printing it. These are reported interfaces, not proof of device/receiver-child identity or feature support. `devices --sysfs-root PATH` supports diagnostics against a supplied sysfs tree.

The development resident service can opt into metadata monitoring with `razinux service run --devices native`. `razinux service inventory` reads its cached observation; `razinux service rescan` queues a refresh. Status distinguishes pending, ready, disabled and unavailable, retaining the last successful observation after discovery failure. The CLI service default remains `off`; normal native GUI startup explicitly enables metadata monitoring. These commands do not open a control session or change device settings. This source is newer than the published alpha.5 release; see [runtime details](docs/runtime-workers.md).

Normal native installation includes device permissions; the app stays unprivileged. Portable installation uses a trusted native-package helper for system integration. See [installer integration](packaging/README.md).

For `naga-status`, see [Linux device access](docs/device-access.md). This separate command sends query requests through the actual USB control interface; it requires device-node access and reports failed operations explicitly. Read-only here means no setting changes, pairing or firmware updates. In current development source, USB open/getter IO runs in a separate ordinary-user worker, with a two-second deadline per initialization/query and exact selected-generation matching. Worker failures are not automatically replayed. This attachment is newer than alpha.5.

The supplied [UI handoff](docs/design/HANDOFF.md) defines the desktop's appearance and build order. The current native build contains the window shell, shared theme/fonts, a capability model, Home tile/list/empty/setup screens, all six mouse pages, all four keyboard pages and an explicitly labelled demonstration backend. Home navigation, rescanning, clipboard actions and local view preference work against sample data. Mouse sensitivity, polling, sensor, power, assignments and zone-lighting edits work against sample data, with draft/apply/save and temporary preview restoration. Keyboard per-key layer editing, base/Fn remaps and device choices also work against sample data. Headset, profile management and focused-window macro editing are also implemented against sample data. The supported-device catalogue shows labelled backend support metadata with type/search filters. Settings and local sample-capture export are implemented. The search palette navigates actual entries and stages lighting drafts for explicit review. Physical control integration remains unfinished; this is not yet a usable physical device-control app. Run native inventory with `cargo run -p razinux-gui`, or these sample controls with `cargo run -p razinux-gui -- --demo`. Sample devices do not establish physical support. The GUI depends on the core backend interface and has no device-transport dependency. The native inventory connection is part of step 12; physical controls and the remaining runtime are still open. See [implementation status](docs/design/IMPLEMENTATION.md).

Development continues through 1.0 with prereleases at usable milestones. APIs and data formats may change freely before 1.0; see [release policy](docs/releases.md). Public source and releases: [jonasthim/razinux](https://github.com/jonasthim/razinux).

## Reconstruction scope

The approved goal is the complete app: UI workflows and lifecycle, profiles, assignments and Hypershift, macros, model-specific controls, Chroma, audio and microphone features, integrations, onboard memory, pairing and firmware where the reference exposes them. The complete [design](docs/superpowers/specs/2026-12-08-razinux-design.md), [plan](docs/superpowers/plans/2026-12-08-razinux-reconstruction.md) and [parity ledger](docs/parity.md) track that scope.

Product code is Rust throughout. OpenRazer is excluded as a code and documentation reference. Existing Razer assets and binaries are retained only as local analysis inputs; they are excluded from this source repository.

The pinned reference includes App Engine package 4.0.896; the installed Synapse frontend reports 4.0.86.2610281118. Component versions are recorded separately. See [discovery notes](docs/research/2026-12-08-discovery.md) and [protocol provenance](docs/research/protocol-25.md).

## Source layout

- `crates/razinux-protocol`: independently reconstructed wire-behavior contracts.
- `crates/razinux-platform`: native OS integration, initially read-only Linux USB discovery.
- `crates/razinux`: device inventory and Naga query diagnostics.
- `crates/razinux-core`: capability model, settings validation, backend interface, demonstration data and typed intent.
- `crates/razinux-service`: private resident Unix service, transactional workspace storage and opt-in metadata monitor; a bounded isolated-worker supervisor. GUI device controls and input runtime remain unfinished. See [worker supervision](docs/runtime-workers.md).
- `crates/razinux-dist`: Rust prerelease assembly, dependency notices, native package metadata and provenance.
- `crates/razinux-setup`: fixed installer-only device-access policy staging and administrator integration.
- `crates/razinux-gui`: native shell, draft/apply state, theme, original SVG icons and bundled font faces.
- `docs`: approved design, plans, evidence provenance and compatibility gaps.

Native desktop, background service and further device functionality follow the recovered reference contracts. Tests distinguish static contract checks, runtime comparisons and physical-device acceptance.

MIT licensed. This project is independent of Razer.

## Development session service (unreleased)

The current source can run the private user-session IPC service. From an active desktop session, start it in one terminal and query or stop it from another:

```sh
cargo run -p razinux -- service run
cargo run -p razinux -- service status
cargo run -p razinux -- service stop
```

The service runs as your ordinary user, checks kernel peer credentials and owns workspace persistence. The desktop starts the sibling `razinux` helper when needed and communicates through a background client; closing the window leaves the service and saved workspace available. Build the full workspace before launching the desktop so that helper is present. Device controls still use the labelled demonstration backend. These runtime features are included in the verified [alpha.5 prerelease](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.5). `--runtime-dir` selects an existing private mode `0700` directory, and `--state-dir` selects a private workspace directory for development; no permission installation is performed.
