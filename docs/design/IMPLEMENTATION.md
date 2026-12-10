# Handoff adoption and implementation status

The maintainer supplied `/home/thim/Downloads/razinux-codex-handoff.zip` on 2026-12-08. Archive SHA-256: `6a55f4f35252b12e67e77f7fa65ac97e338298338c7f5dfdf46319dfc8a5ec6b`. Its 99 entries were imported without overwriting existing files.

This handoff is authoritative for the product UI: original neutral wording and art, purple default accent, the 30 screens, reported-capability controls and explicit draft/apply workflows. It supersedes the earlier idea of reproducing the vendor's visual branding. The goal of complete functional compatibility and the prohibition on consulting OpenRazer remain unchanged.

Existing crates and recovered protocol/storage work are preserved. `razinux-gui` uses egui/eframe; the existing `razinux-service` library remains the backend foundation and can expose a `razinuxd` executable. Module paths in the handoff are proposals; its appearance and behaviour rules remain binding.

Build order now follows HANDOFF.md. Step 1 establishes the workspace, theme, bundled font faces and native bootstrap. No designed product screen is claimed complete at this step. Step 2 adds the capability model, `DeviceBackend` abstraction and three sample devices exclusively in `MockBackend`. Real GUI/device integration stays deferred to step 12; tests send no hardware reports.

The handoff defines Save to profile as storing and applying, and Apply to device as applying without saving. The implementation must keep saved intent, acknowledgement and readback distinct and surface partial/failed application honestly. Dock behaviour belongs to its later step.

The added dependency is eframe 0.38, with Glow, X11, Wayland and accessibility support, for the native Rust GUI. Default font support supplies fallback glyphs. The handoff's three OFL font families are bundled separately, pinned to an upstream commit with hashes and licences in `crates/razinux-gui/assets/fonts/`. Their weight axes provide the five requested faces without modifying the font binaries. The full workspace now requires Rust 1.95.

The GUI's native bootstrap intentionally shows an empty base-colour canvas. The custom title bar, shell, widgets and all product screens belong to later steps. Shared widgets must use `FontRole::format` for tracking and line height, alongside the theme's colours and metrics; setting the toolkit's default font ID alone does not apply those typography details.

Prior administrator-authorised device-access setup remains installed. Adopting this handoff performs no additional root operation or device query and does not change host permissions.

## Step 1 verification

- Imported source check: all 92 files in the 99-entry archive match their original bytes; none was overwritten during import. Original reference/licence whitespace and line endings are retained to preserve their hashes.
- Font provenance check: all six font/licence files match `sources.json` sizes and hashes.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace`: 66 tests passed; none failed. Tests do not query or change real hardware.
- Native bootstrap launched and closed successfully under Xvfb using `--smoke-test`. A separate private font/colour verification fixture rendered at 1280 × 800 and was visually inspected; it is not a designed product screen.
- Fresh read-only code review: no actionable defects. Its optional suggestion to exercise typography formatting in the automated test is covered visually by the private fixture for this step; widget-level typography checks remain for shared widget work.

Checks ran on Rust 1.98.1. Rust 1.95 is the declared minimum for the GUI and its toolkit, not a separately tested compiler in this checkpoint. The private evidence and verification fixture stay outside the source release.

## Continuous development and step 2

The maintainer requested an active development loop through 1.0, releases at usable milestones, and no backward compatibility guarantees before 1.0. See the continuation plan and docs/releases.md. The public release repository is https://github.com/jonasthim/razinux; source publication and prerelease artifacts follow verified checkpoints.

Step 2 adds the capability/limits model, typed multi-device settings, workspace/profile/macro/capture data shapes and the DeviceBackend interface. MockBackend supplies the three original reference devices and sample settings, profiles, rules and macros with no OS or transport dependency. This is demonstration data, not a physical support database. The sample mouse is Partly mapped because its on-board capability is Partial; that follows the handoff's definition of support despite its inconsistent Fully mapped badge in the render.

Nine new behavioural tests cover advertised ranges, honest support, per-capability partial application, required left click, key/zone validation, temporary lighting preview/restore and disconnection. Existing Naga-specific storage is replaced when the multi-device profile workflow reaches persistence; no old-format adapter is planned. No dependencies were added in step 2.

## Step 3 — Window shell

The native GUI now draws the custom title bar, window buttons, navigation rail, capability-driven device side pane, draft dock, notice stack and reusable confirmation modal. The profile selector applies sample profiles through DeviceBackend, and refuses a switch while unsaved drafts remain. Product screen bodies, full search results and device art remain in their later handoff steps. The search modal is currently a shell container only.

The dock distinguishes edited, temporarily applied, saved and disconnected intent. Save validates and stores intent before application, preserving it when a device is offline. Discard restores preview and the observed baseline from before any temporary applications, including partial applications. Failed writes generate persistent failure notices; unmapped capabilities generate partial notices. Unknown or invalid settings cannot silently appear saved. Offline restoration/reconnect behaviour remains part of the disconnected screen and real daemon acceptance.

The status says Demo with a caution dot while this build uses sample data. This deliberate state difference from the connected Daemon render avoids implying a real service or hardware connection. Mouse support continues to derive from its Partial on-board capability. The dock uses the HTML content container, including the side pane, as its centring reference.

Dependencies added: the existing razinux-core crate for the backend boundary, and egui_extras 0.38 with only its SVG loader enabled to render the handoff's original assets. No OS/USB dependency enters the GUI.

Native shell, side-pane/dock and modal fixtures were inspected at 1280 × 800. The default destructive-dialog action is Cancel, verified by pressing Enter in a headless UI test. All prior checks still apply; screen completion is not inferred from shell completion.

## Initial public integration review

A fresh review found four material shell defects. The fix pass added regression coverage and corrected all four: retries now carry profile, draft generation and operation context, run through Draft bookkeeping and reject stale edits; an outstanding temporary application keeps the dock visible even when the edited values return to saved intent; an unapplied offline draft can be discarded locally; notices and modal text now create accessible nodes, with action descriptions carrying their context. A failed rollback remains explicit and can retry the restoration rather than reapplying cancelled settings.

Final local integration checks: formatting, strict workspace Clippy, 94 workspace tests and a locked workspace build passed. The actual newly built GUI launched and closed successfully as an ordinary user under Xvfb. AccessKit tree tests check both the explanatory text and the descriptions attached to destructive/dismiss actions. No hardware reports were sent.

Future capability/import acceptance must split Fn-layer support from base-key support and validate unmapped imported fields; the current three demonstration samples do not expose those variants. These remain acceptance work before real-device support or 1.0.

## Step 4 — Shared controls and layout

The shared widget module now contains the button variants, semantic badges, toggle, range slider and numeric input, segmented choices, dropdown, effect tile, colour swatch, number chip, cards, key/value rows, tables and rounded dot-grid stage. Values and choices come from callers and advertised limits. Cards force vertical layout even when placed in a horizontal parent. Numeric fields use the bundled mono face.

Seven new behavioural/characterisation tests cover anchored quantisation, invalid/non-aligned ranges, RGB hex input, keyboard toggle/slider behaviour, assistive slider actions, invalid numeric limits and accessible dropdown field/value names. Initial missing behaviour and assistive increment failures were observed before implementation. A native widget fixture was inspected at 1280 × 800. Formatting, strict workspace Clippy and all 101 tests passed locally. No new dependency or hardware access was added.

The first public Rust 1.95 CI run reached Clippy and reported three collapsible-match style lints not emitted by local Rust 1.98. They were rewritten as match guards without changing validation behaviour; the next CI run verifies the minimum compiler again. This is a compiler-check correction, not a pre-1.0 data/API compatibility layer.

Step 5: original SVG device art is colourised at runtime, fitted without distortion, reused in the side pane, and evicts replaced preview textures. Actual SVG raster/alpha/cache tests and a 1280×800 native three-device proof passed; full workspace fmt, strict Clippy and 105 tests passed (including the independent generic HID discovery correction).

Step 6: Home tile/list/empty and First run screens implemented against the backend. Configure, rescan, permission checks, catalogue/profile/capture links and Copy dispatch real application actions; remaining destination screen bodies follow the handoff order. Inventory omits disconnected devices, support and summaries derive from actual capabilities/settings, and Tile/List is saved through eframe storage. Eframe's persistence feature adds ron/enumn/typeid transitively; no new direct GUI dependency. Setup explicitly identifies demonstration results, uses the real installer check command, and leaves absent input/service implementations at Not yet with Copy disabled. It does not inspect or change host permissions.

Verification: five model/preference, four keyboard/accessibility/clipboard and two dispatcher regressions; full workspace133tests, formatting, strict Clippy and locked build passed. Final native Main/HomeList/HomeEmpty/Setup proofs inspected at1280×800; a separate native process restored List from the actual persistence file. Source .analysis proof files are private and excluded from publication. Mouse/keyboard/headset/profile/catalogue/settings/capture bodies remain later tasks; this is a demonstration UI, not full hardware control.


## Step 7 — mouse pages

Overview, Performance, Buttons, Lighting, Device and Not connected now run against the demonstration backend. Controls use advertised stages, DPI steps, polling/lift-off/power limits, button metadata and zone/effect lists. Button defaults and diagram anchors belong to backend data. Linked axes, stage addition/removal and both assignment layers are validated atomically; each layer retains a left click. Colour input rejects invalid hex text, all-zone effect choices use the intersection of advertised effects, and unrelated draft fields never enter lighting preview.

Lighting preview is owned until restoration succeeds. Leaving the page, Apply, Save and Discard restore it; failures keep explicit state and typed retries reject replaced drafts or a different page/profile. Normal app exit attempts restoration and logs a failure. Cleanup after a lost GUI connection remains a real-daemon requirement. Offline editing requires Edit saved settings; Save preserves profile intent while reporting that application failed. The GUI still uses sample data in memory and sends no physical reports.

The native render differs where the reference contains unsupported or unknown facts: Demo replaces a physical readback claim; maintenance/shared-lighting links are visibly unavailable; slot usage and charging are not invented; button change counts reflect actual defaults; and reconnect application is not promised before the daemon exists. Firmware support remains in full product scope. The shared not-mapped template is introduced for mouse capability gaps and will be extended for headset details in step9. These are explicit remaining implementation boundaries, not removals from the compatibility target.

Verification: formatting, strict all-target Clippy and all180workspace tests passed locally. The six default native pages, an edited Performance page, a persistent restoration-failure notice and separate axes at32000DPI were inspected at1280×800. The maximum-axis case first failed a text-bounds regression, then passed after a token-font fallback. No new dependency, live permission change or physical report was introduced.


## Step 8 — keyboard pages

Keyboard foundations now distinguish base remapping from the Fn capability when classifying, validating and copying settings. Advertised layer limits, atomic remap/layer mutations, configured-colour compositing, metadata-driven key geometry and swept drag selection are implemented. The per-key widget exposes full key names, keyboard activation, remap markers and contrast-aware text. Controller tests keep assignments/game mode as drafts, restrict previews to lighting, restore on navigation/discard and preserve offline intent with stale-retry protection.

The four keyboard pages are now connected: Overview, Lighting, Keys and Device. Overview uses current configured per-key colours and actual layer/remap counts. Lighting supports click/drag key coverage, add/reorder/duplicate/delete, names, advertised effects/directions and colour/speed/brightness. Keys supports independent base/Fn editing, tapped/held assignments and reset. Device uses the shared information/support template with advertised layout and polling choices. Maintenance and shared-lighting links remain visibly unavailable until runtime support exists. Configured colour snapshots do not implement animated/reactive/audio/screen effect runtimes or physical device control. No new dependency or hardware report is involved.


Step 8 verification: formatting, strict all-target Clippy and all 215 workspace tests passed. Thirteen keyboard interaction tests cover navigation, game-mode intent, base/Fn isolation, reset, keyboard and pointer layer operations, swept key selection, empty layers, modal isolation, unmapped help, invalid hex and offline dock saves. Ten native scenes were inspected at 1280×800: four default pages plus Static controls, empty layers, Fn, disconnected, failed restoration and unmapped. The sample's enabled Reactive layer produces a configured purple snapshot rather than the render's inconsistent Wave/Static toggles. No physical setting writes or effect-runtime conformance are claimed.

## Step 10 — Profiles checkpoint

The five Profiles screens now use workspace data: cards, first profile, ordered app rules, import preview and deletion. Create captures current device drafts and saved disconnected intent, commits first, then acknowledges and applies only unchanged captured drafts. Rename, duplicate, activate, rule editing/reordering and fallback selection use atomic workspace edits. Full per-device application results remain available beyond the three-toast limit. On-board slots show Unknown and writing remains unavailable because their contents and transactions are not mapped.

Internal JSON import preserves disconnected devices and supports Replace or Keep both. Reads are bounded, reject special files without blocking and run outside the paint loop; newer selections supersede pending reads. Export validates first, writes a private temporary file and atomically renames it. Existing files require an explicit Replace existing file action; links and non-regular destinations are refused. The shipped window waits for an authorised export, keeps errors visible and completes pending writes on exit. This is the independent Razinux bundle format, not a vendor-format compatibility claim.

Native file selection uses the XDG desktop FileChooser portal, with pre-subscribed response signals and cancellation through Request.Close. The GUI adds direct dependencies on the already locked zbus, futures-lite, async-io and percent-encoding libraries to implement this without a second dialog toolkit; rustix's already locked fs API supplies nonblocking file opens and atomic filesystem operations. No new package versions enter the lockfile. A working desktop portal/backend is required for browsing; an absolute path can also be entered. Isolated D-Bus tests verify fast responses, save options, cancellation and errors. Actual chooser interaction across target desktops remains acceptance work.

Formatting, strict all-target Clippy and all 267 workspace tests passed. Native 1280×800 cards/rules/empty/import/delete/create/export/application-results scenes were inspected. Native inspection exposed and corrected card spacing, centred titles and centred paragraph geometry; Home empty and disconnected headset views were rechecked after the shared text correction. Task 10 remains open for all three Macros screens, focused input recording, cancellable backend playback and final combined acceptance. No physical report or host permission change was made.

## Step 10 — Macro screens and runtime boundary

All three Macro screens now render workspace data: list/editor, first macro and recording. Step action/input/time editing, removal/addition, Once/While held/Toggle, speed and recorded-delay options stay in a macro draft until the shared dock's Save macro action. Creation, duplication and confirmed deletion/unassignment use the same validated workspace. A save is acknowledged only after its durable commit; failures and newer edits remain explicit. Assignment links select the actual device layer and key/button, focus the mouse assignment and support saved offline editing.

Recording consumes real egui key/mouse frame events while the window is focused, excludes recorder controls, records modifier transitions, filters repeats/unowned releases and balances held inputs on Stop/focus loss/navigation/exit. Cancel restores the previous recording intent, including the previous selection or empty state for a newly recorded macro. Frame timestamps limit capture precision; platform-global capture and precise platform key identities remain daemon work. Modifier-side identity is not invented.

The independent core playback engine accepts a MacroOutput backend and monotonic time. Once, While held and Toggle trigger behaviour, delay/speed scaling, work bounds, missed-cycle handling and cancellation/release retry are tested without system input. GUI Test plays one cycle into an explicitly labelled bounded demonstration trace. It does not inject keys or claim playback after the window closes. Global/resident input and real device/vendor conformance remain full-parity requirements. No dependency was added for this work.

Native 1280×800 editor/empty/recording/stopped/step/delete/output scenes were inspected, including corrected key badges, column alignment, option spacing and long assignment labels. The recording proof uses explicit fixture events; interaction tests exercise the shipped egui input adapter. The shipped-window constructor/exit path is covered by macro save/reopen and held demo-output release tests. Cross-desktop chooser interaction and physical/global input acceptance remain integration work.

Combined step 10 checks passed: formatting, strict all-target Clippy, locked workspace build and all 293 tests. The live desktop exposes FileChooser version 4 with the expected OpenFile/SaveFile signatures; interactive chooser behaviour across desktops remains unverified. The eight designed Profiles/Macros bodies and their bounded local runtime boundary are implemented. This does not complete the resident service, global input, physical settings or full Synapse parity.

A fresh prerelease integration review held the candidate for six important defects. The bounded correction pass now refuses schema initialisation for pre-existing empty/truncated databases, compares parsed UUID map keys for duplicates, preserves saved profile intent over stale backend defaults, preserves native Ctrl+C/X/V key edges during recording while forwarding ordinary clipboard editing through egui, stops on the first queued focus loss and virtualises step rows. Two smaller issues were corrected too: structural/playback held-input limits share one constant, and unknown saved-device destinations are disabled with an explanation. Regressions first reproduced these defects, then passed; the expanded workspace suite passes all 301 tests. The corrections were accepted and published in alpha.3 after exact-source CI/artifact acceptance; see docs/releases.md.


## Step 11 — catalogue, Settings, capture and search

The support catalogue is separate from connected inventory, with accessible type/name filtering and metadata-derived grouped capability words. The shipped demonstration backend supplies three sample models and keeps them listed while devices disconnect. Overall support includes capabilities omitted from the table, so the mouse remains Partly mapped due to on-board support. The ten-row reference is not a physical support database. Native table and no-match renders were inspected at1280×800; source wording explicitly identifies demonstration metadata.

Bounded capture sessions validate report/byte/mark limits, timestamp order, labels and observed report references before mutation. Stop freezes an exportable document; Cancel discards the current capture. Backend capture handles reject stale operations, bound each poll, expose demonstration provenance and report disconnection. The sample backend supplies finite authored reports without opening a device. Settings/Capture/search bodies and capture-file export wiring remain in progress. Formatting, strict Clippy, locked builds and311workspace tests pass at this foundation checkpoint. No new dependency, live permission operation, physical capture or setting write was added.


### Capture workflow checkpoint

The Capture page now follows the supplied layout with a guide, virtual report rows, explicit marks and a local export dialog. The demonstration backend supplies authored finite reports; the page and exported document identify that origin. Existing Start capture actions enter the running workflow directly. Mark indices describe the observed reports since the previous mark. Stop freezes a document; Cancel discards only the current session, preserving an earlier exported capture. A different device's previous capture cannot mask the new target. Unsaved completed data must be exported or explicitly discarded before another capture begins.

Capture and profile export share one private, bounded, atomic file writer. Capture JSON uses `format: razinux-capture`, version1, and includes its origin, device identity, raw reports and marks. Replacement is explicit; changed paths reset that choice. Links, special destinations and invalid documents are rejected, and an export failure leaves both existing files and retained reports intact. The cancellable XDG chooser has capture-specific title/filter/name options, exercised against an isolated desktop-portal test bus. No upload or report replay is implemented.

The desktop retains operation identity after failed cleanup and retries without collecting more reports. Disconnect or clock failure stops capture while preserving valid data. Normal window close stops an active capture, then keeps unsaved data visible for export/discard. The actual shipped wrapper waits for authorised file writes and keeps errors visible. Export acknowledgement is tied to the exact completed document. Forced-exit recovery and real transport/daemon capture remain task12 requirements.

All329workspace tests, formatting, strict all-target Clippy and a locked build passed. Active, export and retained-failure native1280×800 scenes were inspected; the failure image is a labelled visual fixture while actual failure transitions are tested independently. The final shipped GUI smoke test passed as an ordinary user with isolated XDG paths. No new dependency, root operation, live permission change, real device capture or hardware setting write was added. Settings and search remain open within task11.


### Settings checkpoint

The Settings page now uses the supplied two-column layout for General, Daemon and Map a new device. Startup, tray and restart are visibly unavailable until their runtime exists. App-switching changes saved workspace intent; its inline note makes clear that focused-application delivery is unfinished. Sample permission results carry their provenance, and the page does not claim that a real daemon is running. Check again refreshes backend results; Fix opens the existing setup workflow without administrator operations.

The four approved accent choices update the native controls, focus/selection styling, logo, rail, dock and notices. Choice persistence follows the actual desktop save/restore path. Unknown stored values are preserved with an explicit error until the user chooses a replacement. Configured device lighting, drafts and workspace settings are unaffected by a UI accent change. App-switching acknowledgement follows a successful transactional commit, and the shipped-window constructor/exit/reopen test proves that persistence path. A failed store leaves the previous value intact.

Capture selection comes from backend metadata, preferring a device with an advertised mapping gap. Start enters its running capture directly. The last-capture panel shows retained reports with sample provenance and a bounded preview; unsaved data blocks replacement. Export opens the existing explicit local-file workflow. No last capture is invented for an empty session. The required independent-project attribution is present.

Violet, Cyan and empty-capture native1280×800 Settings scenes were inspected. The history scene is a synthetic completed/exported demonstration fixture; actual export persistence is tested separately. All338workspace tests, formatting, strict all-target Clippy and locked builds passed, including real UI/assistive accent selection and the shipped-window durable app-switch test. The actual updated GUI passed ordinary-user native smoke with isolated XDG paths. No new dependency, host permission operation, real USB capture or hardware setting write was added. Search remains the unfinished part of handoff11.


### Completed tool screens and prerelease review

Search now filters typed destinations and actions from actual device/workspace metadata. It supports pointer and keyboard selection, stable command identities, virtualised result rows, query editing and guarded navigation. Profile selection opens its card without activating it; macro selection preserves dirty edits and never starts playback. Cross-device lighting actions stage reviewable drafts and leave saved settings and backend observations unchanged. Keyboard matching projects configured colour and brightness only; complete animated Chroma synchronisation remains required.

All four tool bodies and normal/empty/failure palette states were inspected at1280×800. Regressions cover stale focus after arrows, query focus, pointer selection, a1000-result list, capture-export modal guards and failed navigation cleanup before draft staging. A fresh integration review found a missing final capture poll on navigation and close; one bounded correction pass shares the final poll/keep-stop path across explicit stop, navigation, normal close and exit. Failures preserve valid reports and cleanup ownership. The same reviewer independently accepted both corrections at `d99a6394dba462d81bfbe52b6fbe72a06f063fa7`, including14 targeted tests. Final local formatting, strict Clippy, locked build,358 tests and shipped ordinary-user native smoke passed. The tool screens complete handoff step11, while real daemon/device integration and every full-parity requirement remain open. Alpha.4 passed its versioned exact-source CI, artifact, immutable publication and public-download acceptance; see docs/releases.md.


## Step12a — private session lifecycle (unreleased)

The Rust CLI now runs, queries and stops a real ordinary-user session service. Both ends verify kernel peer UID; the runtime and endpoint directory are private and opened without following symlinks. The server owns a single advisory lock, recovers only a refused owned socket, and preserves replacement paths during cleanup. Endpoint operations use pinned directory descriptors, including after directory rename. Up to eight peer workers handle bounded65536-byte frames with absolute read/write deadlines; malformed and partial messages are isolated. Shutdown wakes a native poll descriptor and joins every owned worker even after a worker failure.

The internal protocol is version2. Unused Naga-only prototype RPC variants were removed without a compatibility adapter. Replies correlate request/version identities; invalid channels are closed before reuse, and transport errors preserve their IO classification. Session status exposes an instance identity and explicit false workspace/device readiness. The service does not access USB, change permissions or own the GUI's storage yet. Bounded workspace transfer and the nonblocking desktop bridge are the next runtime parts. Existing locked nix APIs now enable socket/poll features; no package version was added.


### Step12b — workspace transfer backend (unreleased)

An explicitly attached Repository can now serve validated workspace snapshots over the private session connection. Read transfers retain one frozen document/generation while another client commits. Uploads require complete sequential receipt, strict document validation and an atomic expected-generation save before acknowledgement. Each peer has one transfer, at most two transfers are active per server, chunks are8192bytes, documents retain their16MiB limit and leases expire after60seconds without renewal. Storage responses have a15-second processing budget; actual frame IO remains bounded. A service without a repository returns an explicit unavailable error.

Native tests round-trip a valid document encoded to exactly16MiB through the ordinary client API, exercise stale-writer rejection, aborted/disconnected/incomplete/out-of-order/oversize input, duplicate-key rejection and stable reads across another commit. Corrupt stored documents are reported as storage failures and remain untouched. Client-side declaration checks reject invalid lengths, generations and identities before accepting chunks. No hardware, GUI persistence ownership or new runtime release is claimed by this backend checkpoint. The next step attaches storage in the service process and replaces the desktop's direct repository worker with its nonblocking client.


### Step12c — shipped service persistence bridge (unreleased)

The native desktop now opens its workspace through a background RPC client. The competing direct SQLite worker has been removed. The service process owns the repository and a private writer lock; directory and database identities are checked before operations, and a client verifies the service's reported state directory before loading or seeding. Existing unsafe, empty, corrupt or incompatible files are preserved. The CLI supports an explicit state directory, and default source startup uses the existing user state location.

The desktop launches the sibling ordinary-user `razinux service run` executable only for an absent/refused endpoint. Startup has a finite deadline, captures bounded diagnostics, cancels failed owned startup and reaps that child. A successful connection leaves the resident service alive. Each background job connects with peer/protocol/storage binding checks; one command is allowed in flight. Initialisation races reload the winning snapshot, while an uncertain commit is reported without replay. GUI frames only poll events.

Native tests cover the actual CLI process, shipped constructor and close/reopen paths, a persistent unchanged service instance after window close, stale writers, wrong-directory rejection, helper failure, state moves/database replacement and a proxy that drops a successful commit acknowledgement. Device operations still use DemoBackend. This milestone does not complete real USB control, global input, foreground switching, startup/tray, vendor conformance or any other remaining full-parity row.

The demonstration Settings service badge now names the pending device runtime explicitly. It does not conflate that missing integration with the working resident workspace persistence service. Setup reports preserve demonstration provenance.


Development native inventory connection: normal GUI startup now uses a cached background service client and an empty new workspace; `--demo` retains the labelled handoff workflows. Home displays reported HID interfaces, unknown products/transports and pending/empty/error/disabled/cached states without inventing physical identity, capabilities or Configure actions. No physical settings writes or input-runtime acceptance are implied. Task12 and the complete 1.0 ledger remain open.

Current source after alpha.9 adds an isolated metadata-only Linux input catalogue
and required observed-node selection at capture open. Independent guest discovery,
restricted-access, stale/fresh selection and CLI collection checks pass; source
`c29a52c` passed all 19 CI steps. This adds no GUI source consent, global recording
or resident playback. [Evidence and remaining integration](../research/linux-input-sources.md)
