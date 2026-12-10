# Isolated device workers

The service library provides `isolated_worker::WorkerPool`. It supervises ordinary-user child processes with private pipes, without owning USB itself. The development Naga getter diagnostic and opt-in resident metadata monitor use this supervisor; the native GUI now reads cached inventory through a background IPC client. Physical control integration remains open. These worker, monitor and native desktop paths are published in [alpha.6](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.6). Older alpha.5 contains workspace persistence and its earlier direct getter session.

Create one pool for the service, with a capacity from 1 to 16. A device-generation key can have one owner. Pool capacity counts active and retiring children, so a failed operation cannot create unlimited replacements. Production code must construct a fixed trusted sibling worker command. The supervisor is an internal library; it does not expose a client-selected executable, shell text or arbitrary device reports through public IPC.

`ProcessWorker::exchange` admits one operation at a time through its mutable owner. Bodies are limited to 4096 bytes; the internal versioned, request-correlated JSON envelope uses the existing 65536-byte frame bound. A response with an incorrect version, request ID, body size or format invalidates the process. The Message envelope requires named JSON fields and rejects positional arrays, duplicates and unknown fields. The attached getter adapter also validates the typed operation and response inside the body.

Parent pipes are nonblocking. `exchange` supplies a deadline from a duration above zero to 30 seconds. `exchange_until` preserves a caller-supplied absolute Instant across composite operations; both pipe adapters use that original value. The deadline covers writing the request and reading the complete response. Partial writes and trickled responses do not reset it. Cancellation is checked between nonblocking syscalls and poll waits of at most 20 milliseconds. Standard IO treats `Interrupted` as retryable, so cancellation uses `ConnectionAborted` to leave those loops. Stderr is discarded to prevent an undrained diagnostic pipe from blocking a worker.

A transport, protocol, cancellation or deadline failure permanently invalidates that worker. The operation may already have reached the device; termination does not roll back an operation. Requests are never automatically replayed. A caller must recover observed state before deciding on a new operation. Invalid caller sizes or deadlines are rejected before sending and leave a healthy worker usable.

Retirement closes the parent's pipes, signals termination to its owned child and moves the child plus its generation/capacity lease to one pool reaper thread. The service path never waits indefinitely for process exit. The reaper uses nonblocking `try_wait` and releases the lease only after confirmed exit. An OS-uninterruptible child can therefore keep a generation busy; requesting termination is not proof that its IO stopped. A failed reaper makes the pool unavailable and prevents replacements. The actual Naga getter worker holds the existing per-device OS session lock, so another Razinux process cannot open a competing session.

Native tests use controlled Python subprocesses and private pipes. They verify real serial exchanges, body limits, generation/global capacity, failed spawn, bad and truncated frames, stale replies, crashes, blocked writes/reads, trickled replies, cancellation, lease retention, reaping and unrelated-process preservation. They do not touch hardware, live runtime paths, permissions or system input. These fixtures establish supervisor behavior, not physical cancellation, device support or full Synapse parity.

## Getter attachment

`naga-status` launches only its current compiled executable in the fixed internal getter mode. A guarded greeting and initialization precede queries. The child checks the expected launching PID, installs Linux parent-death `SIGKILL`, and reads the kernel setting back before accepting operations. Parent identity is checked again after installation to cover loss during startup. This guard applies only to hardware workers; the workspace service intentionally remains resident after GUI close. Linux ties the parent-death signal to the launching thread, so a future device actor must preserve its ownership thread for the intended worker lifetime.

The parent freezes product ID, device-node identity and sysfs target/identity from the selected Naga USB control candidate. The child rediscovers and requires exact token equality before opening; the existing diagnostic session checks generation again and holds the device lock. This generation token is not a stable receiver/child or physical-device identity. It never substitutes another candidate when a node name is reused.

Internal typed bodies admit initialization once, guarded health inspection and only getter operations. Published alpha.7 admits firmware-prefix, device-mode,
DPI-selector, global-polling and profile-polling queries. Alpha.8 adds
reported serial, edition, sideplate, active onboard profile, profile count/list
and normal class1 stage queries; it validates the nested stage bank before
accepting a typed response. Request version/sequence/type/phase and response kind/selectors are checked. Empty struct variants enforce unknown-field rejection for fieldless getter operations. Malformed queries and setter-shaped bodies never reach the provider. Provider errors are bounded and close the session. Each greeting, initialization and query has a two-second parent deadline; metadata discovery in the parent is separate from these IO budgets. An uncertain or mismatched response closes the client without replay.

Additional native tests use a fake provider for typed dispatch and controlled subprocesses for client reply validation. Actual internal-mode tests inspect the kernel parent guard, refuse a changed parent and pre-initialization query, and observe/reap a real worker after its launching process exits. They perform no device initialization or hardware IO. Reusing the already-locked Serde packages adds explicit serialization dependency edges; enabling existing Nix process/signal features supports the parent guard. No new package version or backward adapter is added.

The production worker has completed ordinary-user getter measurements on
USB1532:0090, firmware major/minor2.1. The expanded source diagnostic matched an
independent raw-report capture for the additional getters, with mode0 before
and after. Serial display is informational; remove its line before sharing CLI
output. The incomplete profile list remains explicit. These observations cover
this measured read-only scope; writes, other firmware and cross-transport
identity remain unverified. [Read-state evidence](research/naga-read-state.md)

## Metadata capture

`hid-devices` now uses the same fixed internal device worker for metadata discovery. Its metadata-only provider reads bounded kernel sysfs records directly rather than using hidapi enumeration, whose locked backend can silently drop errors and unknown buses. Root/entry/identity/attribute errors propagate; unknown transports and absent product names remain represented. It never opens hidraw, reads report descriptors or extracts/forwards serial fields. Control-session discovery remains separate. Metadata and Naga control roles are exclusive: once metadata capture begins, that worker cannot initialize a control session or dispatch getters. Only reported HID path bytes, VID/PID, interface, transport and optional product name cross this boundary. Unknown product IDs and unknown/I2C/SPI transports remain explicit; metadata does not establish a stable physical identity, connected receiver child, mapped capability or settings state. Product text is untrusted data and controls are escaped for console output. No serial field is exposed.

The schema admits at most 1024 unique absolute non-NUL paths of at most 4096 bytes, interfaces from -1 to 255, and product names of at most 256 characters/1024 bytes. Invalid or oversized collections are errors. The ephemeral document has a distinct strict format/version and a 16MiB bound; it is not workspace storage. A frozen snapshot supplies 512-byte chunks within 4KiB worker bodies, checks identity/sequential offsets and expires 15 seconds after capture. The worker exits after the final chunk. Parent capture has one 10-second budget from the first operation after launch, with individual operations capped at 2 seconds and shared cancellation. Empty, inconsistent, incomplete or malformed chunks cannot become a successful inventory.

Tests round-trip a document larger than 64KiB through both the actual server over private sockets and a controlled subprocess, reject a schema-valid document exceeding 16MiB, and verify role exclusion, wrong identities/offsets, expiry, incomplete data, total page deadlines and cancellation. The CLI, service-owned monitor, paged IPC view and cached native GUI are now connected. Successful empty discovery and unavailable discovery remain distinct. The accepted integration-review corrections and published scope are tracked in [development progress](progress.md).

## Resident metadata monitor

`razinux service run --devices native` enables one service-owned monitor. It captures metadata immediately and then two seconds after each completed refresh. A rescan queues work and coalesces repeated requests while discovery runs; its acknowledgement does not mean discovery succeeded. `--devices off` is the current default, including the demonstration GUI's storage helper. Test fixtures explicitly use disabled or fake providers and never enumerate actual devices.

The monitor publishes validated immutable observations off the IPC thread. Status distinguishes disabled, pending, ready and unavailable, with revision, observation age, refresh activity and a bounded error. A successful empty collection advances the revision. Failure preserves the previous collection/revision/age and reports unavailable; no prior successful observation is explicitly distinguishable from an empty one. A provider panic becomes unavailable and stops automatic dispatch. Owned shutdown cancels and joins discovery; the production provider uses bounded worker IO. The service library has no platform/HID dependency.

`service inventory` obtains a frozen status and collection through protocol version 5, with sequential single-endpoint pages, a 15-second absolute server lease and at most two active readers across peers. Each endpoint fits the existing frame bound; document/count/schema limits still apply. The client validates every entry and the complete collection under a single ten-second acceptance deadline. Expiry, invalid operations and disconnect release reader capacity. Workspace and inventory leases expire on every incoming operation. Cached failures remain failures in CLI exit status and are labelled when displayed; only a ready observation can print a successful empty result.

`service rescan` only queues a refresh; it reports disabled/stopped sources explicitly. The normal GUI now uses this cached source; `--demo` explicitly selects labelled sample devices. Interface metadata does not establish receiver-child identity, capability support or settings state. Restart an older resident service before using this changed private protocol; there is no pre-1.0 compatibility adapter. The immutable alpha.5 artifacts remain unchanged.


## Cached native desktop

Normal `razinux-gui` startup requests a native metadata service; `--demo` requests the storage-only sample preview. `--smoke-test` opens only in-memory demonstration data. All automated runtime/constructor fixtures use explicit disabled or fake providers. Existing compatible storage-only services are never replaced silently; native Home reports disabled and explains that the service must be stopped before reopening. A protocol mismatch remains an explicit restart error.

The workspace worker alone launches the resident service. The native backend only verifies/connects to an existing service on one background RPC thread with a coalesced refresh channel. Its one-second retry wait is interrupted on close, and cancellation is checked before/after status, between refresh/load stages and between inventory pages. A bounded in-flight frame may finish; cancellation invalidates the channel before a later page. Teardown joins this client without a competing launcher that could terminate the workspace service. The service alone owns discovery workers.

The client replaces a single pending cache entry and performs no IPC in GUI frames. Read/connect failures retain the previous observation and advance its age. A replacement service without a successful scan also retains the old observation as explicitly cached/unavailable until a successful observation or explicit disabled mode; successful empty discovery clears it. Verified workspace connectivity is recorded independently from inventory command failures such as reader capacity. A rescan notice means queued work, never scan completion. Smoke mode disables app/window/egui persistence and routes framework storage to the Linux null sink; private-XDG regression checks preserve existing demonstration preferences and find no workspace/service/application storage artifacts.

Interface observations are exposed separately from `Device` entries. No stable device IDs, receiver children, capabilities, settings, battery or firmware are inferred from PID/name/path metadata. Native Home lists escaped names and lossless escaped paths with explicit transport/interface information, including unknown transports/products. Long fields retain complete accessible text and inspection tooltips. Empty, pending, disabled, failed and cached states stay distinct. Native Setup reports cached service connectivity, without claiming verified USB-control permissions or input playback. New native workspaces start empty, and existing stored intent is preserved. Physical controls, capture, input runtime and all remaining compatibility rows are still required.


## Isolated input capture

Alpha.9 includes a separate fixed input-worker role, rather than mixing
continuous input with HID metadata/getter sessions. Its resident-side Rust client
uses the same process pool, parent guard and bounded private pipes. Complete
raw Linux frames cross in 32-sample pages under one absolute logical-frame
operation deadline; input loss, end and non-atomic snapshots remain explicit.
See [source, measured guest scope and remaining integration](research/linux-capture-worker.md).
No GUI/public capture IPC or global recorder is enabled by this component.

Current source after alpha.9 adds an exclusive metadata-catalogue mode to the
same input role. `input_worker::capture_sources` and `input-sources [--json]`
collect one bounded frozen sysfs/node observation without opening an event
stream. Capture now requires its observed node stamp as well as input IDs.
The [source evidence](research/linux-input-sources.md) separates transient matching,
read access and recording readiness; GUI source selection and resident capture
orchestration remain open. No alpha.9 download is replaced by this change.
