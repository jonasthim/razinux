# Development progress

Razinux is working toward verified Synapse 4 parity in Rust. The
[compatibility ledger](parity.md) tracks the full scope and evidence by feature.

## Latest published release

[0.1.0-alpha.7](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.7)
is the packaging preview from `bc8b3be`. The native desktop lists cached Linux
Razer HID interface metadata; new workspaces start empty and `--demo` retains
labelled samples. Physical device controls remain unconnected.

The release includes portable, Debian, Arch, RPM and AppImage formats using the
same Rust binaries, a checksum-pinned binary AUR recipe, complete runtime
source/relink materials, authored notes and checksums. All ten downloaded public
assets match the accepted CI candidate. Versioned checks passed 489 ordinary
tests, strict Clippy and the four explicit GUI storage checks. Disposable Fedora
install/upgrade/remove preserved actual workspace generation/document contents;
Ubuntu installer cancellation/success/deferred activation/retry and independent
AppImage resident lifetime checks passed. Downloaded AppImage GUI close/reopen,
resident reuse and restart preserve saved intent. The published AUR recipe's
actual public source download passes makepkg checksum validation.
[Release evidence](releases.md#published-packaging-preview--010-alpha7)

## Next development work

Current source expands the isolated Naga diagnostic with measured serial,
edition, sideplate, onboard profile and class1 stage reads. Direct ordinary-user
Linux capture found five stages with active rank3 in mode0. The profile list
reported5 but returned only ID1; Rust retains that incomplete observation rather
than inventing missing IDs. Stable identity, controls and writes remain open.
[Read-state measurements](research/naga-read-state.md)


The `56acd06` hosted run passed source checks but failed during AppImage input
acquisition for zlib. Fresh downloads still match all35 existing source/tool pins.
Current acquisition code now retries transfer or verification failures in fresh
named files, keeps the original hashes, and reports expected/actual diagnostics.
The replacement [CI run 48366439001](https://github.com/jonasthim/razinux/actions/runs/48366439001)
at `84312a8` passed Rust checks, all 503 ordinary workspace tests, GUI checks,
exact-source assembly, extracted artifacts, Fedora installation/removal, Ubuntu
portable/AppImage installer and resident checks, and artifact upload. These source
changes remain unreleased; alpha.7 is unchanged.

The reference UI supplied exact saved-macro and Play once shortcut projections.
An independent scratch window received its baseline A pair and all six
Ctrl/Shift/F8 trigger edges, but no macro A output during the observation tail.
The probe data was removed, owned processes reaped and tested keys released.
A later read-only enabled-flag observation was true; its value during the trigger
is unmeasured. Successful native playback and effective mapping remain open.
[Measured macro boundaries](research/native-macro-playback-runtime.md)

Current source removes the portable installer's native-package prerequisite,
matching Logilux's standalone setup flow. Portable, native and AppImage explicit
setup now share the pinned running-helper stream and fixed authenticated access
operation. The user installation is copied only after setup succeeds. All 492
ordinary workspace tests, formatting and strict Clippy passed at that packaging checkpoint. A disposable
Ubuntu 24.04 source-installer check passed cancellation, success, repeat setup,
refresh failure, root-private staging and cleanup with the real setup binary.
Exact-source CI 48351718756 at `e33333a` passed all archive, Fedora and Ubuntu package checks, including the actual portable archive. This is unreleased; alpha.7 remains unchanged. Real desktop authentication and
live udev activation remain open. [Installer details](../packaging/README.md)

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
active rank3 of5, IDs1..5 and42 zero-padding bytes, with correlated/checksummed
raw request/response retained. This is measured getter behavior, not a physical
write, vendor-runtime traffic capture or full protocol acceptance.

Recover and implement complete model/state contracts, connect physical device
identity, capabilities and observed settings to the native backend, and verify
explicit Apply/readback workflows. Resident input, profiles, remaining device
families and every full-parity row remain part of the 1.0 goal. Protocol analysis
and software fixtures establish contracts; they do not prove physical support.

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
