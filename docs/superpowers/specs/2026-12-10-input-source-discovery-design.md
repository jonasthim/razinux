# Linux input source discovery and observed-node binding

The next boundary makes actual Linux input sources discoverable to the resident
architecture without opening event streams. It supports later global recording;
it does not enable recording, permissions, source admission or vendor conversion.
The full approved design and continuous execution instruction cover this component.

Direct GUI enumeration couples filesystem callbacks to the UI and violates
ownership. A persistent monitor needs later lifecycle/public-IPC integration.
Use the existing guarded input child for one frozen metadata snapshot, transferred
in bounded chunks to the trusted caller. Capture and catalogue modes are exclusive
within a child. The CLI exposes the read-only diagnostic; GUI wiring comes later.

Six fresh UID1000 Linux6.18.67/uinput5 guest observations reused event2/rdev13:66
with the same authored IDs/name/capabilities, while node inodes137–142 and sysfs
input4–input9 changed. O_PATH metadata handles retained removed-node metadata.
Names/phys preserved authored newlines and acquired one sysfs LF. These are Linux
observations, not Razer behavior or evdev access/ACL acceptance. Private measurement
`linux-input-source-measure-1796866308747` was independently checked against all
131 manifest files,96 raw attributes, capability bits and process cleanup.

`InputNodeStamp` records filesystem, inode and character-device number from lstat.
`InputSelection` retains an absolute byte path, expected kernel InputIdentity and
that required stamp. Capture compares the opened descriptor's stamp before its
ID ioctl/clock configuration. It rejects a changed node; no old unbound capture
overload remains. This is a transient observation check, not permanent/unique
physical identity. No reconnect, stable receiver identity or capability mapping
is inferred. Pre-1.0 Rust/private-wire APIs may change; workspace schema4 does not.

`InputSource` carries the selection plus optional raw name/phys and the nine raw
capability masks ev/key/rel/abs/msc/led/snd/ff/sw. Remove exactly one framing LF;
preserve authored bytes and word layout. Unknown/oversized optional fields become
explicitly unavailable, never truncated. No serial/uniq, event data or effective
access check is read. Required ID/dev failures, node replacement, symlink or
non-character nodes count as unavailable entries. Root enumeration failure and
bound overflow are errors, never healthy empty inventories. Here root enumeration
means the sysfs class root; missing node lookups count per qualifying entry.

Project bounds:512 path bytes;256 bytes per optional field;256 sources;1024 scanned
directory entries;4MiB complete catalogue;512-byte transfer chunks. Sources are
sorted uniquely by path bytes. A single absolute deadline/cancellation covers
guard handshake, enumeration, frozen transfer and acceptance. The4096-byte body,
65536-byte frame and retiring-child pool ownership remain unchanged.

Private typed bodies, catalogue roots and nested structs require named objects;
positional arrays, duplicate/unknown fields, changed lengths, invalid offsets and
empty progress fail closed. Native tests use private fixtures/controlled children;
actual positive discovery and stale/fresh node binding use the owned guest. No
host input/USB/uinput stream, root app, host permission or package change is tested.
Metadata mode/owner never becomes a permission or clean-recording guarantee.

The one-shot CLI additionally confirms its private pool has collected the retired
child under the same original deadline before success. Resident discovery keeps
asynchronous retirement; failed/expired collection does not become an indefinite wait.
