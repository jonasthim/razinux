# Implementation evidence index

Use the Razer reference application and drivers to resolve vendor behavior before
implementing it. Keep recovered static facts, measured behavior, project policy
and unverified assumptions separate. A decompiled branch, successful callback or
synthetic fixture is not hardware/firmware or Linux integration acceptance.

This index links implemented boundaries to their supporting artifacts and
observations. The [compatibility ledger](../parity.md) retains the complete goal,
including features without an implementation. No Logitech protocol code or
OpenRazer source is used; shared Ghidra setup is tooling only.

[Alpha.9 publication acceptance](../releases.md#published-macro-data-and-capture-foundations--010-alpha9)
ties the packaged key/timing and isolated capture components to source
`7137ded`, exact-source CI and matching public bytes. Packaging and private
desktop checks do not establish native vendor behavior, global input, physical
settings or DSP equivalence. The observations below keep their own subjects
and measurement scopes.

## Current installed native reference

Read-only VM observations at 22:15–22:18 UTC on 2026-12-09 found App Engine file
version 4.0.896.29. The process's mapping DLL/HID module file paths and the two
installed driver files match the retained subjects below. The outer ASAR also
matches the earlier analysis input. This identifies the installed reference,
not the latest public vendor release or execution of every recovered path.

| Artifact | Version/context | SHA-256 |
| --- | --- | --- |
| RazerAppEngine.exe | File/product 4.0.896.29 | `a66a5e3755f4d2520f03e1a63753796cc57f07bacd129e5bec3bec261ae2e447` |
| resources/app.asar | App Engine package 4.0.896 | `e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec` |
| mapping_engine.dll | 1.3.17.2 | `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9` |
| HID.node | No PE version reported; loaded by that App Engine | `5f185c3c865fb37a8cfb85d52a61704555543d70ea954bead84bbadda66fcfac` |
| RzCommon.sys | 1.0.0.76 | `64b72ef9ce409bb17d31096c119b68c4a6a02ab35b7535d763157a4e1a587e59` |
| RzDev_008f.sys | 1.0.0.71 | `6c88125e071a2964680efc333ee6d239951bd9e3cb64123941d5af7fcefccaa3` |

Both driver services were still stopped/manual-start. No driver start, DLL
export, input injection, USB transfer or setting operation occurred in this
identity check. File hashes at loaded module paths do not establish whole-memory
equivalence. The earlier ASAR/unpacked integrity disagreement remains recorded.
Private `reference-identity/session-1796854490965` retains the probe sources,
raw observations and independent hash comparisons.

## Vendor-derived boundaries

| Implementation or research boundary | Recovered facts and exact support | Measured behavior | Still unverified |
| --- | --- | --- | --- |
| [Protocol classifier](../../crates/razinux-protocol/src/protocol25.rs) | App Engine ASAR above; `protocol25.js`/`protocol25Const.js`, REA `ev_a822a897b86e7683b7a6e2aec40bbcd8e07921184b8f6f765255354def64ab70`; [classification contract](protocol-25.md) | Later Naga diagnostic captures cover their own successful correlated replies | All command/status paths and device families; classifier tests alone prove no device support |
| [90-byte framing](../../crates/razinux-protocol/src/frame25.rs) and [Naga codecs](../../crates/razinux-protocol/src/naga_pro.rs) | Retained middleware build 2611161215; chunk hash `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`; module 87969 methods `_createDataSend`, `_calculateChecksum`, `_getTransactionId`; full main/chunk hashes and REA IDs in [protocol provenance](protocol-25.md) | Independent and production-Rust getters on USB 1532:0090, firmware 2.1, mode 0; raw correlation and exact getter scope in [read-state evidence](naga-read-state.md) | Middleware module freshness is separate from the native identity probe. Physical setters, persistence and other firmware/model/transport behavior remain unverified |
| [HID diagnostic session](../../crates/razinux-platform/src/hid.rs) and [exchange](../../crates/razinux-platform/src/transport25.rs) | HID.node above: send/get registration RVA 0xcc90, handlers 0x7f40/0x7340, queue 0x50e0→0x4800; full canonical IDs in [native transport findings](native-control-boundaries.md) | Actual Linux report prefix/length/transaction matching and selected getter values | Windows transport completion is not a Linux byte-count rule or setting acknowledgement. Parent deadlines, no OUT replay and extra frame validation are deliberate Rust policy |
| [Normal stage codec](../../crates/razinux-protocol/src/naga_pro/stages.rs) and [raw read state](../../crates/razinux-protocol/src/naga_pro/read_state.rs) | Same pinned middleware; `getDPIStages`/`setDPIStages`, decoders and exact source ranges in [protocol provenance](protocol-25.md) | Five class1 rows, raw IDs 1..5 and zero padding; independent profile-list observation reports5 but returns only ID1 | Setting-driven ID renumbering, missing IDs, sideplate capabilities and stable receiver/child identity are not inferred. Write constructors remain disconnected from physical Apply |
| [Naga connection identity](naga-connection-identity.md) | Pinned dashboard groups serials by canonical product. Exact middleware multi-device parser retains status and product for each row. | Wired and active receiver serial replies matched. The inactive receiver answered the multi-device getter with its own product and a sentinel row. | Gear groups a mutually unique active serial match in the desktop fixture. Live link transitions, two physical mice of the same model and simultaneous active-pair acceptance remain open. |
| [Naga Pro firmware effects](naga-effects.md#firmware-effect-edit-and-restoration-in-the-wired-usb-lab) | Pinned middleware 2611161215 hardware task, converter and effect SET ranges are recorded in REA. | Released Linux getters measured brightness and effects twice on the wired mouse. The isolated Linux USB guest verified one-region edits and restoration with simulated replies. | Installed Synapse path, physical edits, visible lighting, persistence and wireless controls |
| [Naga Pro physical side-button input](naga-side-button-linux-input.md#check-both-banks-and-the-normal-tap-together) | The linked slot-one bank reader establishes the observed assignment context. | Physical wired side button 6 emitted the Linux 6 key while both complete banks remained identical. | Physical edited and restored input, raw interrupt correlation and independent Hypershift output |
| [Naga proximity sensor and Smart Tracking](naga-sensor.md) | Pinned Smart Tracking engine maps six input combinations to lift mode and height codes. | Wired sensor list, state and configuration readbacks. Offline Smart Tracking Apply replay used synthetic replies. | Current UI and loaded engine equivalence, physical lift distances, active setting readback and restore |
| [Huntsman V3 Pro onboard assignment and metadata](keyboard-assignment-transport.md#huntsman-v3-pro-onboard-assignment-and-metadata-replay) | Middleware 2610210956. The linked report, hash and combined replay findings pin the engine chunks, selectors, source ranges and REA IDs. | Pinned Synapse renderer replay shows partial slot success. An isolated Linux HID guest verifies one slot's edit and restore in both layers and a refused write with zero metadata writes. | Installed Windows routing, physical input and persistence, firmware scope and reconnect |
| [BlackWidow V4 onboard assignment and metadata](keyboard-assignment-transport.md#blackwidow-v4-onboard-assignment-and-metadata-replay) | Middleware 2609301522, separate engine and planner ranges, and REA evidence for the 10-byte assignment and metadata route. | Pinned planner and engine replays identify the selected slots and partial success. The isolated Linux HID guest verifies single-slot edits, full restoration and refusal without a metadata write. | Installed Windows routing, native Linux interfaces, physical input and persistence and firmware scope |
| [Keyboard onboard batch](keyboard-assignment-transport.md#coordinating-onboard-slots) | Both pinned renderer receipts recorded a refused slot between two successful slots. | The Rust lab matches both sets of slot checkpoints. The isolated Linux HID guest verifies the BlackWidow batch through a pinned native session, including lock and parent checks, full restoration and final drift checks. The final re-read and refusal policy are deliberate Rust validation. | Live slot admission, native service integration, physical input and persistence |
| [Keyboard mapping hash derivation](keyboard-assignment-transport.md#deriving-the-mapping-hash) | Both pinned keyboard engines normalize a complete slot mapping and store the first six lowercase MD5 digits. The linked report pins the normalization and update ranges and REA evidence. | Both Chromium runs produced the same hashes. Rust matches their exact JSON and derives the edited hashes used in both models' plain-key wire replays. | Collection of the complete mapping on live keyboards and device restoration |
| [Keyboard slot reader](keyboard-assignment-transport.md#reading-a-complete-set-of-assignments) | Both pinned engines use their loaded product lists and per-layer exclusions. BlackWidow uses single reads. Huntsman uses batches. | Isolated renderer runs and Rust replay match the full stock selector sequences. Rust requires the complete set of returned selectors and rejects a changed metadata record. | Live layout selection, conversion of all observed assignment types, and physical readback |
| [Keyboard slot mapping](keyboard-assignment-transport.md#rebuilding-a-slot-mapping-from-the-raw-rows) | Both pinned engines interpret the measured raw functions through model and layer mapping tables. | The Rust conversion matches the fixture groups and the complete slot hashes before and after a plain-key edit. | Remaining assignment functions, live layout selection and physical readback |
| [Native keyboard slot read and edit](keyboard-assignment-transport.md#reading-editing-and-restoring-through-the-native-lab-session) | The same pinned engines, mixed assignment fixtures and stock layout selections support the lab exchange. | Linux `hidraw` completed and verified a full slot read, plain-key edit, reread and restore for both simulated models. Unsupported rows and changed metadata caused zero writes. | Live layout selection, physical input and persistence, desktop Apply |
| [Staged keyboard slot Apply](keyboard-assignment-transport.md#verifying-a-staged-edit-against-the-whole-slot) | The same mapping and report evidence supports the edit. Full-slot comparisons are Razinux policy. | The Linux guest confirmed edits, restorations and an unchanged refusal. It rejected an unrelated assignment change before writing and reported an unrelated change during final readback as unconfirmed. | Native service and desktop integration, live device selection and physical acceptance |
| [Keyboard slot worker](keyboard-assignment-transport.md#carrying-a-keyboard-slot-edit-across-the-worker-boundary) | Uses the same pinned fixture observations. The connection and snapshot digest is Razinux policy. | The ordinary-user Linux CLI and private workers confirmed read, edit and restore, rejected a stale draft and distinguished a refusal from failed final verification. | Per-user service and desktop integration, live layout selection and physical acceptance |
| [Keyboard slot service jobs](keyboard-assignment-transport.md#keyboard-slot-jobs-through-the-per-user-service) | Reuses the pinned slot and layout replay. Job ownership and inventory resolution are Razinux policy. | The ordinary-user native service carried the simulated read, edit, restoration and failure cases through the real Unix socket and inventory worker. The service regression also checked peer ownership and mismatched results. | Desktop integration, live layout selection and physical acceptance |
| [Keyboard Keys desktop lab](keyboard-assignment-transport.md#keyboard-keys-desktop-lab) | The desktop uses the pinned mapping templates and an explicit lab layout. Changes are staged locally. | The desktop regression checks both assignment layers, discard without Apply and a confirmed plain-key edit and restore through the service. | Vendor layout selection, physical keyboard acceptance, profile persistence and remaining assignment types |
| [Keyboard edition layout selection](keyboard-assignment-transport.md#selecting-the-slot-layout-from-the-edition-report) | The pinned manifests, shared runtime layout gate, button-list helpers and protocol 2.5 edition routes are recorded in REA. | Chromium replay selected each product's observed ordered tables. Linux `hidraw` read the stock and UK fixtures and rejected unknown or changing layouts with zero setting writes. | Physical edition readback, automatic desktop selection and firmware scope |
| [Naga Pro refused assignment reads](naga-button-assignment.md#refused-assignment-reads) | Pinned middleware build 2611161215 profile-loader and slot-reader ranges are recorded in REA. | Two offline replays with injected refusals left the affected layer empty while the profile loader returned slot 1. Complete readback for an edit baseline is Razinux policy. | Installed UI handling of empty assignments, physical refusal behaviour and delivered input |
| [Naga Pro saved click and Disabled assignments](synapse4-profile-files.md#click-and-disabled-assignments-in-naga-pro-profiles) | Pinned UI 2610141010, middleware 2611161215 and Profiles 2610141116 reducer, save and file routines are recorded in REA. | The pinned offline components wrote and reread 12 edited rows across all three plates. The alpha.44 candidate inspects those rows and omits them from typed profiles. | Typed import and desktop editing, installed UI and physical delivery |
| [Viper Mini button assignment capture](viper-mini-assignment-capture.md) | Middleware build 2610140919. REA ranges, digests and evidence for the [on-board engine](viper-mini-button-assignment.md#recovered-reference-path) and [active-profile and assignment getters](viper-mini-assignment-capture.md#reference-evidence). | The offline engine replay reproduced relabelling an aliased reply. The Linux guest retained each requested and reported layer separately through the measured USB descriptor with simulated replies. | Physical assignment replies, the loaded Synapse engine, delivered input, edits and restoration |
| Windows control/input driver research | RzCommon/RzDev hashes above; KMDF 1.15 entry/queue/query-interface paths and callback functions indexed in [driver evidence](native-driver-boundaries.md) | Installed file identity, INF bindings and stopped service state | No live cross-driver call or delivered input. Windows UnitId markers are not Linux event codes or USB fields. No Linux driver-equivalence claim |
| Native storage research versus [Rust persistence](../../crates/razinux-service/src/workspace_repository.rs) | mapping DLL above; export RVA 0x20920→0x2fa0→0xd4b80, [storage boundary](native-control-boundaries.md) | [Owned SDK storage callbacks and separate-process observation](native-storage-runtime.md); separately, actual Rust schema refusal/restart in [key identity evidence](macro-key-identity.md) | Native in-memory storage callbacks do not prove vendor disk persistence or hardware application. SQLite CAS/schema 4 is project policy, not a Synapse import format |
| [Saved macro identity](../../crates/razinux-core/src/workspace/macro_key.rs) and [focused recording](../../crates/razinux-gui/src/macro_editor.rs) | mapping DLL and pinned frontend hashes in [macro contracts](macro-execution-boundaries.md); raw/editor flag conversion and supporting functions in [recorder evidence](native-recorder-runtime.md) | Six native A/main Enter/keypad Enter edges distinguish scan/extended flags. Linux Enter 28/keypad 96 have separate guest observations. Rust namespace/persistence tests preserve those domains | Toolkit labels can omit native distinctions. No Windows VK/scan/flag/HID→Linux conversion is guessed. Other layouts, repeated/overlapping input and global capture integration remain open |
| [Saved macro timing](macro-timing.md) | Same mapping DLL; recorder serialization `ev_29249acca44ccd604e2a891cdb24f0deacd01302d854cc353cb3fb0bfdd46a51` and item clock `ev_296078e7d07e8956da4b45e835dbd21bc5242251bccb0ef0712ee99b55051296` | Native six-key callback gaps include 10166us; independent Linux capture preserves monotonic microseconds | Integer Rust timing/schema 4 is project policy. Native scheduler precision and global/resident integration remain unverified |
| [Native mouse recording](native-mouse-recorder.md) | Same mapping DLL; mouse hook RVA 0xda8c0 `ev_5ed6d46f5a4d0fb2442bfb713cec8e621a938ee7ec7e6c73d630dbf48d2a1bd9`, count helper 0x1b59c0 `ev_46311ba3ba6a44801ee76590b182ed100682fb929d5666cf2ad535fa5053bbf0` | 18 injected events/16 callbacks, signed wheel DWORDs, absolute screen coordinates and a motion batch; independent hook/window comparison. Full tag mismatched; lower 32 bits matched | Tag truncation cause, physical/high-resolution sources, compiled output, trailing motion and Linux units remain unresolved; no new Rust behavior |
| [Retained mouse frontend trace](macro-frontend-mouse.md) | Separately acquired Macro main.027c37dd.js SHA-256 `83b888b88ebafaf1b557339083bf9ca30cdf58d7a57d96bf971fc7e8cfdc6d47`; REA projection `ev_aafd30f76ce6e891b2f0573a3a1b7d53164ec3f905d4fb08c9c61fdadf28b66f`, exact branch ranges in trace | The native 18-event observation is an input to static comparison; current executable/ASAR identity was rechecked without UI calls | Loaded frontend identity, actual editor/compiler outputs and coordinate semantics remain unverified. Derived projections are not runtime observations |
| Native execution research versus [Rust demo player](../../crates/razinux-core/src/macro_runtime.rs) | mapping DLL above; manager enable/disable, input notification, dispatcher and wait/cleanup functions in [execution findings](native-input-enable-disable.md) | Actual UI-generated macro/shortcut projections and an [input-only activation attempt](native-macro-playback-runtime.md); no successful macro output observed in that attempt | Trigger admission, delivered output, repeat/queue/phased semantics, interruption and release ordering remain unverified. Rust scheduling/cleanup tests establish project behavior, not native conformance |
| [BlackShark V2 Pro 2020 audio](blackshark-v2-pro-audio.md) | Pinned installer 3.2.3.0, USB and APO INF, playback and microphone DLL hashes, and REA playback exports | Three exact COM classes activated in the isolated Windows lab and reported configuration and real-time interfaces | Endpoint, service and configuration activation, negotiated formats and DSP output equivalence |
| [Viper V3 Pro saved Rotation](viper-v3-pro-performance.md#saved-mouse-rotation) | Pinned product 192 renderer and middleware, REA projection and isolated writer/reader replay | Both signed endpoints and disabled-angle retention matched the retained Synapse profile records | Physical firmware and host delivery remain open |
| [Viper V3 Pro Smart Tracking](viper-v3-pro-performance.md#smart-tracking-reference) | Pinned renderer, Orca5 Plus engine, report builders and driver, inspected with REA | Replayed linked indices, separate symmetric and asymmetric request sequences, refusal paths and device-local persistence | Installed Windows route, Linux interface admission, firmware state and reversible physical calibration remain open |
| [Viper V3 Pro speed-dependent sensitivity](viper-v3-pro-performance.md#saving-imported-speed-dependent-sensitivity) | Pinned renderer, sampler, save task and Profiles reader recorded in REA | Seven exports reopened. Rust preserves custom samples and points, including disabled curves, through polling edits and workspace reload | Firmware application and independently measured physical acceleration remain open |
| [Viper V3 Pro saved curve editor](viper-v3-pro-performance.md#editing-a-saved-curve) | Pinned renderer sampler and four independent input curves | Rust matched the 250 Float32 samples for each case and reopened the edited profile after a preset round trip | Effective acceleration, native device routing and firmware application |
| [DeathAdder V3 HyperSpeed saved performance](deathadder-v3-hyperspeed-performance.md) | Pinned product middleware and renderer, isolated checksum-bearing profile replay and selected-stage axis handler replay | Profiles import and saved Performance editor | Hardware application, readback, assignment import and firmware acceptance remain open. |
| [Saved in-game polling](saved-in-game-polling.md) | Pinned renderer reducers, factory defaults and middleware writers for Viper V3 Pro and DeathAdder V3 HyperSpeed | Workspace edits preserve normal polling while exposing separate in-game rates | Runtime game detection, transport negotiation and physical acceptance remain open. |
| [Saved DPI stage bank](saved-dpi-stage-bank.md) | Pinned renderer toggle and axis handlers and middleware writer for Viper V3 Pro and DeathAdder V3 HyperSpeed | Saved profile editor changes the active stage with switching off and preserves the remaining stages | Firmware application and readback remain open. |
| [DeathAdder V3 HyperSpeed saved buttons](deathadder-v3-hyperspeed-buttons.md) | Pinned renderer layout, loaded lazy editors and REA-projected writer and reader | Saved import and Buttons editing cover eight inputs on both layers, plus supported macro links | Physical writes, independent layer input and unsupported host actions remain open. |

The middleware references identify the retained artifacts supporting those
implementations; they do not silently become part of the current native-file
identity observation. Serial text, cached UI intent and transfer success never
fill missing physical identity, capabilities or readback.

## Independently implemented Linux and application boundaries

| Source | Evidence | Classification and limit |
| --- | --- | --- |
| [Linux output](../../crates/razinux-platform/src/input_output.rs) | Actual UID1000 adapter under Linux 6.18.67 LTS/uinput 5, independent C collector, 43 normal events and abrupt-process cleanup; [complete observation](linux-output-adapter.md) | Measured kernel behavior plus explicit per-job ownership/no-replay policy. Real compositor delivery and native cancellation remain separate |
| [Linux capture](../../crates/razinux-platform/src/input_capture.rs) | Installed UAPI, independent monotonic-clock baseline, actual Rust/C frame/time comparison and snapshot-queue regression; [capture evidence](linux-input-capture.md) | Linux boundary validated in the owned guest. No host input stream was captured; global source selection/worker integration remains unfinished |
| [Input capture child/client](linux-capture-worker.md) | Actual CLI and resident-side Rust client under UID 1000/Linux 6.18.67/uinput 5; independent C matching 43 normal rows and two 40-sample frames, key-state queue preservation and child/process receipts | Project framing/ownership policy, separate from Razer behavior. Raw frame messages were not independently tapped. Startup admission, global recording, source selection/permissions and compositor/vendor conformance remain open |
| [Input source metadata/observed selection](linux-input-sources.md) | Six independently measured same-path/device-number reuses, raw sysfs name/phys/capability observations, and actual ordinary-user metadata-only CLI versus fresh host metadata | Unreleased Linux/process policy. Required descriptor stamp is a transient check; no stable identity, effective access or global recording claim. Separate old/fresh key-state probes observed errors, not replacement state; no universal guarantee |
| [Capture startup](linux-capture-startup.md) | Actual platform and worker API × pre-held/pre-open completed/clean cases; six post-open frames exactly match independent packed C events/times | Linux observations only. Snapshots and queue history are non-atomic; no forced in-open clock race, admission algorithm or vendor semantics |
| [Recorder input admission](recorder-admission.md) | Startup/wide native prerequisites, corrected actual gate/frame/time/cleanup acceptance and owned-peer boundary/deadline/failure tests | Unreleased Linux validation policy, not Razer behavior or atomic admission. GUI consent, permissions, service recording and playback remain unfinished |
| [Isolated worker](../../crates/razinux-service/src/isolated_worker.rs), resident service and GUI storage | Controlled ordinary-user child/process/failure tests, private IPC, actual GUI restart and package checks; [runtime workers](../runtime-workers.md) | Project architecture and tested Linux integration; not a reproduction of vendor internals |
| Wired lighting preview cancellation | A Linux USB guest stopped after 20 matching Spectrum frames. The original settings were verified while the worker held the device lock. [Cancellation evidence](naga-static-preview.md#stopping-an-in-flight-preview) | Razinux worker lifecycle policy. Physical light output and restoration still need validation. |
| Discarding a Gear lighting preview | The desktop stopped Spectrum after 23 matching frames in the Linux USB guest and confirmed restoration with the original profile intact. The resident test rejects stop requests from a different peer. [Desktop acceptance](naga-static-preview.md#saved-effect-previews-in-gear) | Razinux editor and worker lifecycle policy for the USB lab. Physical light output remains open. |
| Demonstration device controls and UI drafts | [Supplied design handoff](../design/HANDOFF.md), labelled mock capabilities, UI tests | Authored demonstration behavior. Native inventory supplies metadata only; unknown physical controls stay unmapped. No Rust physical setting write has occurred |

## Adding a behavior

Record the artifact's version or explicit missing-version observation, SHA-256,
entry function/source range and canonical evidence ID. Compare the recovered
contract with direct runtime and, where applicable, hardware/firmware evidence.
State the exact device, selectors, transport, versions and failure paths tested.
If they differ, investigate the difference instead of substituting a fixture or
assuming a callback means application succeeded.

Inspect actual Linux interfaces before making interface fixtures. Label inert
fault fixtures and independent project validation rules as such. Keep unknown
vendor behavior disabled or explicitly unfinished; carry it forward in the
compatibility ledger. Vendor artifacts, proprietary assets, decompiler bodies
and raw serial-bearing captures remain private.


## Independent acceptance

The [validation requirements](validation-evidence.md) define recovered code,
measured reference behavior, measured Rust/Linux behavior, project policy and
unverified assumptions. Hardware acceptance names model/firmware/transport,
readback and physical effects. DSP equivalence requires identified Razer
processing paths and reference-signal/output comparisons, justified tolerances,
repeatability and latency on the actual Linux/hardware path. No Razer DSP
algorithm-equivalence result is currently established.

## Resident key recording (unreleased)

Current development extends this Linux policy with external/timed Stop,
configurable Stop keys and all Linux EV_KEY codes. The client binds status and
the original Stop deadline to the connection; the native worker receives an
absolute deadline. After one review/correction pass, 649 workspace tests and four
native GUI checks and six actual service/CLI guest cases pass at `a6e9a83`.
Root matched real draft edges to packed C rows and bounded synthetic release
times with independent final-poll intervals; all 771 sealed files and 502 frozen
Git files match. Exact `a6e9a83` passed
[all19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48486160225),
including packages, extracted artifacts and isolated installer checks.
No new vendor behavior is inferred. The separately
measured packet boundary and its limitations are recorded in the
[recording evidence](resident-key-recording.md).

The [service/CLI key path](resident-key-recording.md) uses the measured Linux
source/admission components and existing Recorder, without adding vendor behavior.
Connection-scoped tickets/consent, F12 Stop, key-only scope and invalidation are
project policy at the earlier checkpoint. After one review/correction pass, 629 ordinary tests/4nativeGUI checks and all 19
exact-source CI steps pass for 2d7220c. Seven production guest cases passed; root
reconstructed both drafts from independent C events plus the declared balancing
policy and checked 780 files/495 source files/276 live Rust-Cargo files and cleanup.
This supplies no physical hardware, Razer playback or DSP-equivalence evidence.


## Fresh read-only Macro UI discovery

A separate December10 file/UI observation rechecked App Engine 4.0.896.29,
the ASAR and mapping_engine.dll 1.3.17.2 at the running reference's module path;
all three digests match the pinned table above. This hashes files, not loaded
memory or currently loaded frontend JavaScript. The guest clock was not
independently validated against host time, so its reported UTC is not a timing
comparison.

The existing Synapse window already displayed Macro. Its complete 78-node
ControlView tree includes RECORD, SAVE, New Macro and MY MACROS. RECORD's
parent advertises InvokePattern. SAVE's parent has a disabled CSS class despite
UIA reporting enabled. These are accessibility observations, not proof of action
handlers. No recording, invocation, navigation, input or configuration change
occurred. Start/Stop and control-input exclusion remain unmeasured.

Private `ui-reference-discovery/session-1796877039751790391` retains 18 hashed
files, sources, raw results, ownership checks and supervisor/cleanup receipts.
Root reconciled all 18 files and 78 nodes, including the observed same-executable
app child used by UIA. The 2240 ms worker completed/reaped; worker/supervisor were
observed absent afterward. No playback, hardware or DSP equivalence follows.

## Available installer preparation

The cached full [App Engine installer](installer-reference.md) contains exact
copies of the pinned AppEngine and mapping DLL bytes. REA recovered its temporary
runtime preparation and cleanup functions; the installer scripts, launch helpers
and runtime side effects remain unresolved. Package identity and static code do
not establish offline installation or portable execution. This pass adds no Rust
vendor behavior; owned runtime, hardware and DSP validation remain separate.
The recovered initializer `0x401abb..0x401df7` now conditionally links the pinned
artifact's header to the earlier engine offset/size. Original bytes, call and
literal encodings reconcile independently; the opened path, I/O success, child
execution and installation remain unobserved. See the linked initializer record.
