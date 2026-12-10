# Linux capture startup observations

This reconstruction research measures the actual Rust platform reader
and production CaptureSession separately. It prepares recorder admission; it
implements no admission algorithm, global recording or Razer behavior. The
subject is source `c29a52c` under UID1000/Linux6.18.67 LTS/uinput5.

An independent C source/collector owned two evdev clients: one for EVIOCGKEY,
one for CLOCK_MONOTONIC events. State queries therefore could not flush the event
observer's queue. Each case created its own authored virtual source, recorded
its node/IDs and granted guest-only access before opening the Rust reader.

| Source state before Rust open | Initial Rust observation | After the independent marker/stimulus |
| --- | --- | --- |
| A held | Key snapshot `[30]`; frame read `Pending` | Releasing A produced only an Up frame; there was no recorded Down. Snapshot then became empty. |
| A pressed/released entirely before open | Empty snapshot; `Pending` | No historical frames appeared. C retained the earlier Down/Up reports separately. |
| Clean source | Empty snapshot; `Pending` | A new Down/Up sequence produced two frames, even though the later snapshot was empty. |

Both actual APIs produced these results: six cases, six post-open Rust frames.
Their complete samples, report boundaries and every monotonic timestamp matched
the independent C observer exactly. C retained 24 raw input-event rows overall,
including pre-open history; these are not all events read by Rust. Twelve ID
ioctls, 30 raw state ioctls and 96 sysfs attributes remain in the private record.
Source writes, Rust open/snapshot/read intervals and markers have separately
recorded CLOCK_MONOTONIC bounds.

These observations distinguish current state from queued history. A pre-held
release must not silently become proof of a captured press. An empty snapshot
does not imply an empty capture queue, and `Pending` does not prove a clean
recording start. The earlier [queued clock-switch/loss probe](linux-capture-worker.md#measured-linux-prerequisites)
remains applicable. Barriers deliberately excluded an input race inside the
open/clock-switch interval in these six cases; they do not establish atomic
snapshot/queue reconciliation, a quiet-window rule or a universal startup policy.
No loss or terminal result occurred in these cases; loss handling was not
retested by forcing overflow here.

All six ordinary-user subjects exited0 and were reaped; all six authored sources
were destroyed and twelve observer clients closed. The three independently
identified UID1000 capture workers disappeared. The supervisor exited0 and was
reaped. QEMU exited0, was reaped and was absent afterward. The guest used TCG
without network, disk, shared filesystem or host-device passthrough. No host
input/device stream, permission policy, package or physical setting was changed.

Private evidence: `linux-input-capture-startup-1796869591912`. Root independently
reconciled serial records, packed little-endian C event bytes, Rust frames/times,
state bytes, markers, process receipts and all671 manifest files. The474-file
frozen snapshot matches all262 live Rust/Cargo files. Rust subject SHA-256:
`5e82b71694c23702f980eb284cda6b64489711f81cfff9634cab0dcb9de2fc84`.
Independent C binary SHA-256:
`c6691f67bd698e1c99569e4983bbf290be2f7cd75d7012cadcf6814c9167a2a3`.
Raw serial SHA-256:
`840889351a950c4c80ee2ff092e6591e8306f8dddac01026d712b530f98aac74`.

No product changes or failed guest attempts occurred. The root reconciliation
initially used Rust's phase label for C; correcting the filter to C's retained
`after-open` label and checking marker/event times resolved that verifier error.
No observed data or timestamp was changed. The [full parity ledger](../parity.md)
still requires GUI source consent, permissions, admission, resident recording/
playback, native behavior and hardware/DSP acceptance.
