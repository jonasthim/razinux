# Linux capture transport implementation plan

Continue Task12 under the approved complete design. This step supplies the
resident worker's Linux input reader; global recording, triggers, scheduling and
vendor admission remain required integration work.

Evidence before implementation: installed Linux UAPI and kernel event-code
documentation, existing owned kernel output observations, and a new independent
C collector in isolated Linux6.18.67 LTS. The latter requested CLOCK_MONOTONIC
with EVIOCSCLOCKID and retained all43 normal/7 abrupt-exit event timestamps;
both sequences were ordered and bounded by the guest's monotonic clock. No host
input node was opened. Vendor native input admission is separately under REA.

Use pinned input-linux0.7.1 (MIT) for its safe descriptor/clock/ioctl interfaces.
Existing evdev0.13.2 supplies output but exposes no public clock selection.
Keep platform forbid(unsafe_code); inspect new dependency licences and resolved
notice collection. Read raw numeric events, preserving unknown types/codes and
signed values rather than passing them through a closed enum parser.

1. Add inert-source RED tests, then implement a bounded frame reader. Preserve
   CLOCK_MONOTONIC microseconds, SYN_REPORT boundaries, distinct Linux codes,
   repeats, relative axes and uninterpreted events. Detect dropped events,
   invalid/regressing timestamps and oversized frames. Loss invalidates the
   capture and closes it; never invent missing edges or splice recordings.
2. Native open must refuse root before OS access, open the caller-selected node
   read-only/nonblocking/close-on-exec/no symlink, validate the opened character
   descriptor and expected kernel input ID, and require clock selection success.
   Kernel input ID is a match check, not stable physical identity. No discovery,
   serial query, grab, injection, automatic reconnect or GUI/resident activation.
   Expose an explicit current-key snapshot, labelled non-atomic with the queue.
3. EAGAIN/EINTR yield pending; EOF/ENODEV produce terminal end including whether a
   partial frame was discarded. Other I/O errors close and propagate unchanged.
   Bound each call's native read and buffers. Never replay a failed read.
4. Exercise actual Rust reader as UID1000 in the owned TCG kernel guest alongside
   an independent C collector on the same unique virtual node. Compare complete
   frames and timestamps; test disconnect and read-only flags. No host input,
   permissions/package changes, network/disk/sharedFS/passthrough in the guest.
5. Run locked workspace tests, strict Clippy/fmt/build and notice checks. Update
   research/parity/progress honestly. Obtain one fresh milestone review, correct
   Important/Critical findings in one bounded RED→GREEN pass, commit/push and
   observe exact-source CI. Keep full1.0 and Task12 open.

This loss policy is for an individual capture's integrity. Continuous mappings
still need deliberate state reconciliation/cancellation in the resident owner;
a key snapshot cannot reconstruct lost relative motion or macro timing.

Implementation evidence: nine Rust tests; actual UID1000 reader/C comparison in
private session1796851423276 (43normal events/19frames, exact timestamps; 4-event
held prefix; actual normal ENODEV); eight offline evidence tests;311 dependency
notices including both new MIT texts. Rejected session1796851313281 demonstrated
EVIOCGKEY flushing the same client queue. The fix reopens the still-owned fd as
an independent client through /proc/self/fd; dup would share the destructive queue.
The original failed subject is retained. One fresh review identified misleading terminal-cause names; the bounded
RED→GREEN correction reports SYN_DROPPED and ENODEV without guessing their cause
and documents the Rust-only partial-frame flag. Final exact-source CI remains
required before this step is declared accepted.

Post-review guest session1796851828771 repeated both accepted scenarios against
final source; all samples/times still match the independent collector. Nine unit
tests and eight evidence tests pass. No re-review was dispatched.

Final local checks:525passed/0failed/1ignored in98groups; locked workspace build,
strict Clippy, formatting and changed-document links pass. Exact-source remote
CI is the remaining milestone publication check; full Task12/1.0 remains open.

Exact-source CI48410333112/job148683840995 completed successfully: all19steps,
including extracted candidates, Fedora installation/removal, portable/AppImage
installer and resident checks. Artifact16339641475 retains the ten-file candidate.
This accepts the3a8bfcd transport source, without publishing another version.
