# Isolated Linux input observation

This measures the Linux output boundary planned for resident macro playback.
It does not add system playback to the application or establish Razer macro
semantics. The [compatibility ledger](../parity.md) remains open.

## Experiment and isolation

On 2026-12-09 an owned initramfs booted Linux 6.18.67-1-cachyos-lts under QEMU 11.1.4
software emulation (`tcg`), with one CPU and 512 MiB memory. The guest had no network,
shared filesystem, disks or passed-through devices. No host input node was opened,
no host permissions changed, and the Windows reference VM and Naga stayed separate.

A standalone Rust analysis writer ran as guest UID 1000 and owned one named virtual
keyboard/mouse through uinput. A separate guest PID1 bootstrap loaded the matching
module, provisioned only guest access, and collected that device's evdev stream.
This bootstrap is validation infrastructure; the application and its service were
not run as root. Both guest programs reject accidental host execution before
input access, using process/credential and unique kernel-command-line guards.

The first analysis guest linked against this workstation's optimized static glibc
failed at an unsupported instruction before collecting input. Its missing result
was rejected despite QEMU exiting. The corrected writer uses Rust core plus the
previously pinned musl 1.2.5 build, and the separate collector uses the same libc.
This changes no product compiler or distribution requirement. All binaries,
headers, kernel/module inputs, serial logs and results are hashed in the private
manifests. Argument digests are retained in a labelled post-run provenance record.

## Observed results

The guest reported uinput API version 5. Independent C-header and Rust layouts
agreed on a 24-byte input event and 92-byte setup structure.

| Scenario | Actual kernel observation |
| --- | --- |
| Normal writer exit 0 | Twelve events: A down/up, left button down/up, relative X 16 / Y −4 and wheel 1, with synchronization frames. The collector indicated disconnection; a subsequent check found the owned node absent. |
| Writer exit 42 while holding A and left button | Seven events: two downs and their sync frames, followed by A-up, left-button-up and a sync frame. The writer supplied no explicit releases. The collector indicated disconnection; a subsequent check found the node absent. |

The final sync frame in the second case had value 1, unlike the writer's zero-valued
sync frames. It was retained unchanged. A future adapter must preserve event type,
code and value semantics instead of treating every value as a key/button edge.
The collector combines `ENODEV` and `POLLHUP` into one indication; it does not
distinguish them or timestamp node removal relative to that indication.

These observations concern one owned virtual device and this kernel. They do not
prove compositor/libinput behavior, cleanup after an uninterruptible operation,
shared-device key ownership, overlapping physical or macro inputs, all failure
modes, or vendor stop/disconnect/profile-transition behavior. Explicit owned-key
release remains a service requirement; kernel device removal is not a substitute.

## Evidence and next implementation

Private session `linux-input-kernel/session-1796830488736` retains complete source,
ABI constants, input hashes, host-refusal checks, exact QEMU arguments and both
serial/result files. Both guests exited and were reaped; neither was restarted
because of an observation timeout.

One independent review found gaps in the reusable harness. The corrected bootstrap
checks the exact kernel-provided token before mounts or reboot-capable failure
handling. Validation now requires the ordered down/sync prefix, matching writer
and collector ABI/context, no failure markers, and a later clean poweroff record.
Both original logs pass the stricter checks. Separate correction session
`linux-input-kernel/session-1796831462214` built new binaries and repeated both
scenarios, producing byte-identical structured observations. Historical binaries
and results remain unchanged; eight parser tests and the compiled pre-privilege
gate tests pass. No second review or reference parity acceptance is implied.

| Result | SHA-256 |
| --- | --- |
| Normal structured observation | `bce609159b6a7df6f44ffffb4e7e5dce749ec48c84688b4798994e829123f21c` |
| Held-input writer-exit observation | `59d233c739f47e410cb6fa6a239bc86511ecb1c38d0f70607c46892651ade546` |

Next implement a bounded, ordinary-user Rust output adapter behind the resident
service, preserving Linux code identity, sync frames and owned releases. Validate
that actual adapter in the isolated kernel before exposing system playback.
Reference event identities and timing have a separate
[recovered macro contract](macro-execution-boundaries.md); Windows scan codes and
flags must not be sent directly to evdev. Direct reference output and target
desktop acceptance remain required before any playback-parity claim.
