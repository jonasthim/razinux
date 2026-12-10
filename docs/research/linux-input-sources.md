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
non-character nodes count as unavailable entries. Root-directory and bound
failures return errors rather than healthy empty results. A snapshot is not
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

No new dependency or workspace schema is introduced. Platform/private-wire APIs
change before 1.0; schema4 and the immutable alpha.9 assets remain unchanged.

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
