# Installed upgrade and access recovery

The reported alpha.9-to-alpha.11 installation left an old resident running on the
same endpoint, an unsupported schema4 workspace and an exact historical Razinux
rule in `/etc` shadowing the packaged policy. Live repair also exposed two OS
assumptions: udev262's documented native socket alias and valid sound-card input
parents without an `input` grandparent. These are measured failures, not vendor
protocol discoveries.

## Design

During explicit administrator access setup, recognise only the two exact retained
Razinux `/etc` payloads. Validate secure metadata and effective lower-priority
policy first. Archive the old inode under a collision-safe non-rules backup name
with no-replace semantics, preserving custom overrides, masks and unknown files.
Reuse the current packaged rule or install it through the existing protected
path. Read-only check and staging stay strict. This maintains installer-owned
policy; it introduces no old wire or workspace adapter.

Accept a real legacy udev control socket or the exact same-parent native
`io.systemd.Udev` alias backed by a real socket. Other redirects, broken aliases
and masks remain errors; absence still defers activation. Actual installed socket
unit and metadata establish this alias.

Input-event selection retains canonical devices-root containment, exact eventN,
immediate inputN parent, matching device link, reported vendor1532 and identity
revalidation. Remove the invalid extra grandparent-name condition in Rust and
all native-package removal hooks. Observed sound/cardN/inputN/eventN fixtures
must coexist with Razer inputs without blocking or broadening refresh.

Existing Home Rescan may explicitly retry only a failed initial workspace load:
no successful prior generation, pending operation, unsaved draft or native
recording. Reconnect through current verification, keep failed workers idle for
retry/close, and never reseed after an unconfirmed initial save acknowledgement.
No automatic process termination, schema reset, conversion or uncertain write
replay is added. Reopening remains valid on earlier installed binaries.

## Acceptance

Meaningful RED/GREEN tests cover the actual old-version peer/replacement path,
draft guards, known-policy archival and override safety, native socket aliases,
and observed alternate input topology. A separately requested ignored metadata
diagnostic calls the production selector with an inert callback against actual
sysfs; it runs without root, udev commands or event-stream opens.

The local old service was gracefully stopped using its matching binary. Its
schema4 state was preserved byte-for-byte in a named backup before fresh schema5
state and matching service startup. Reviewed temporary helper activation passed
on the actual desktop; package binaries remained unchanged. This establishes
local repair, not inactive-seat or all-device acceptance.

Rust only, no dependencies or GUI redesign. Private schema5/protocol8 unchanged.
Before1.0 no migration/compatibility guarantee is added. Full Handoff Task12,
physical settings and complete1.0 remain open.
