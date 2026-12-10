# Linux input source discovery and selection

Current source adds `razinux input-sources [--json]` and the resident-side
`input_worker::capture_sources` API. This work follows alpha.9 and is not in its
downloads. Discovery reads sysfs attributes and node metadata in a fresh guarded
ordinary-user child. It opens no event stream and does not establish read access,
recording readiness or stable physical identity. GUI source selection, access
setup, startup admission and global recording remain unfinished.

## Measured Linux facts

Before implementation, six owned Linux 6.18.67 LTS/uinput 5 observations reused
`event2`, character number `13:66`, and the same authored IDs/name/capabilities.
Node inodes changed from 137 through 142 and sysfs objects from input4 through
input9. O_PATH metadata handles retained removed-node metadata; these handles
did not establish ordinary evdev read access. Authored embedded/trailing name
and phys newlines survived, followed by one additional sysfs framing LF.
An independent collector retained 96 raw attributes. Root checked all 131
manifest files and independently decoded authored key bits 30, 272 and 767.
Private evidence: `linux-input-source-measure-1796866308747`.

A later UID 1000 host run of the actual metadata-only CLI returned 15 sources
and zero unavailable entries. A separate fresh sysfs/lstat observation matched
all selections, names, phys values and nine raw masks exactly: 240 attributes.
No input stream, serial/uniq, USB request or permission change was involved.
The host observation is not hardware-control or effective-access acceptance.
Private evidence: `evidence/input-source-discovery-1796866937710290562/host-metadata`.

## Project policy and implementation

`InputSelection` requires an absolute Unix byte path, expected Linux input ID
and `InputNodeStamp`: filesystem, inode and character-device number. Capture
compares the opened descriptor's stamp before its ID ioctl and clock selection.
There is no unbound legacy overload. This rejects an observed changed node;
inode reuse and matching IDs do not become permanent identity guarantees.

The scanner removes exactly one framing LF and retains raw metadata bytes.
Optional unreadable, invalid or oversized fields become `None`, never truncated
values. Required identity/device-number failures, changed nodes, symlinks and
non-character nodes count as unavailable entries. Failure to enumerate the sysfs
class root and bound failures return errors. A missing node root is counted per
qualifying sysfs entry; with no such entries it is not separately checked.
A snapshot is not
atomic with device removal or replacement.

Independent bounds are project policy: 512 path bytes, 256 bytes per optional
field, 256 sources and 1024 scanned directory entries. Capability masks remain
raw high-word-first kernel text; there is no key mapping or capability admission.
Sources are uniquely sorted by path bytes. JSON retains byte vectors; human
output escapes untrusted paths/names and explicitly states access is untested.

One private child supports either capture or catalogue mode. Catalogue mode
freezes one validated document, at most 4 MiB, and transfers consecutive chunks
of at most 512 bytes within the existing 4096-byte body/65536-byte frame limits.
The parent confirms the termination guard and accepts only a complete validated
document. Named-object shapes, duplicate/unknown fields, lengths, offsets,
progress and completion markers are checked. One original absolute deadline
and cancellation cover the handshake, scan, transfer and acceptance; failure
retires the owned worker. The process-spawn syscall itself is not time-bounded.

The one-shot CLI uses `capture_sources_collected`: its original deadline also
bounds confirmation that the private pool has collected the retired worker
before it prints a successful result. Resident callers keep asynchronous
retirement through `capture_sources`. Expiry/failure cannot make a stuck child
collected; the reaper retains ownership and capacity without an indefinite wait.

No new dependency or workspace schema is introduced. Platform/private-wire APIs
change before 1.0; schema4 and the immutable alpha.9 assets remain unchanged.

## Production CLI/client acceptance and review

An actual UID 1000 guest used the compiled CLI, public `capture_sources`, platform
capture and production CaptureSession. The independent C source/collector
retained 32 raw sysfs attributes across replacement. CLI and library inventories
matched in three phases: original restricted, replacement restricted and
replacement granted. Authored name/phys newlines and raw masks matched exactly.
Enumeration succeeded while independent ordinary-user event opens returned
EACCES. After guest-only access setup, the old selection failed in both platform
and worker paths; a fresh selection opened and returned an empty key snapshot.
Path, IDs and device number were reused, while inode137 became138.

The first production subject passed metadata/binding checks but two one-shot
CLI workers were collected by guest PID1 after their CLI parents exited.
A fresh reviewer independently reproduced this cleanup race and also identified
a test fixture that could adopt an existing temporary directory. One bounded
RED→GREEN correction adds the CLI collection wait under its original deadline
and exclusively claims the fixture root before writing/cleanup. The Minor
sysfs-root versus node-lookup wording was clarified. No second review was used.

The corrected guest repeated all three phases. Its independent C supervisor
sampled each metadata worker's parent/UID/exact command, then verified the worker
was absent after CLI exit0, before PID1 performed any orphan wait. All three
CLI workers were collected by their CLI parents. Async library retirement is
still a separate contract; zero adoptions in this particular sample is not a
general guarantee. All 13 observed CLI/worker PIDs disappeared; subject and
supervisor exited0 and were reaped, and both authored sources were destroyed.
QEMU exited0 and was reaped. There was no event read or host passthrough.

Private final evidence: `linux-input-source-production-collected-1796869071085`.
Root independently reconciled serial records, three catalogues, all32 attributes,
stale/fresh results, collection receipts, isolation arguments and all551 manifest
files. All shipping Rust/Cargo inputs match the live source. One integration
test expanded after freezing the474-file snapshot is recorded separately; final
tests ran that expansion. Measured CLI SHA-256:
`ebddc3ca62745ede25fe90ffa6120d9b27b9e537333d4fe902b5f930cc81f3ab`.
Serial SHA-256:
`405033cab62abbd0dbc55b1480e705aa43264fb1f9e8af764c8d4f3a8eac4e98`.
The pre-correction subject remains separately retained at
`linux-input-source-production-accept-1796868455952`.

Final local fmt, strict locked Clippy/build and 586 ordinary workspace tests
pass (0 failed/1 ignored in107 groups), plus four explicit native GUI checks.
This is source-component acceptance, not a new release, physical-device
acceptance, global recording or full Task12/1.0 completion.
Exact Rust commit `c29a52c` passed
[all 19 CI steps](https://github.com/jonasthim/razinux/actions/runs/48456169968),
including candidate assembly, extracted artifacts and isolated Fedora/Ubuntu
package/installer acceptance. Alpha.9 downloads remain unchanged.

## Separate key-state removal probe

Two additional owned guests measured the existing independent-client
`LinuxInput::key_state` path, without changing its implementation. The actual
Rust adapter held the original capture while its authored source was destroyed
and replaced with the same path/device number/IDs and constructor capabilities.
The old source held A (30), the replacement B (48). No Rust `read_frame` occurred
before the post-replacement snapshot. Independent old/fresh C clients returned
ENODEV and B respectively.

Ordinary removal reset the retained old inode to owner0/mode0000. The old Rust
snapshot returned EACCES. In a separate explicit guest-infrastructure control,
restoring only that previously admitted authored inode's owner1000/mode0600
changed the old Rust result to ENODEV, without returning replacement B. This
records top-level errors, not whether procfd open or its later ioctl failed.
It establishes neither a universal binding guarantee nor stable identity.
The current key-state implementation is retained on this evidence.

The baseline and corrected control exited and were reaped. An earlier control
failed its assumption that removal retained ownership; it remains rejected,
with no orderly Rust-grandchild cleanup claim. All three host QEMUs ended and
were reaped. Private evidence: `linux-input-key-state-rebind-1796868006676` and
`linux-input-key-state-permission-control-1796868229993`. Frozen native source
SHA-256: `3b46f0c527802b5b3cd270e4933a6cbff34474e6ea705c091c4a40d7dc5ccfa9`.

These are Linux measurements and explicit validation policy. They implement no
new Razer semantics. [Pinned Razer REA/runtime evidence](implementation-evidence.md)
and [independent hardware/DSP acceptance](validation-evidence.md) remain separate.
