# Saved macro timing

Development source stores macro offsets as `at_us: u64` and explicit waits as
`DelayUs(u64)`. Recorder and demonstration-player clock arguments use monotonic
integer microseconds. The editor keeps its millisecond fields: `10.166 ms`
roundtrips as 10166us without floating-point parsing; existing `40 ms` samples
remain 40000us. Packet capture/report timestamps still use milliseconds.

## Recovered and measured support

The installed Razer mapping library is version 1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
Its identity was rechecked against the current installed reference on 2026-12-09.
REA 6.7.0/Ghidra 12.1.4 recovered keyboard serialization and 32-bit relative
subtraction (`ev_29249acca44ccd604e2a891cdb24f0deacd01302d854cc353cb3fb0bfdd46a51`),
clock slots (`ev_c3e0899a8eb0e9c167a91d4f9b0bb8a1b5070adbd9c058cb239397ea065d23c1`)
and elapsed-adjusted FILETIME item production
(`ev_296078e7d07e8956da4b45e835dbd21bc5242251bccb0ef0712ee99b55051296`).

Six actual native A/main Enter/keypad Enter callbacks had relative payload times
0, 10166, 937576, 11132, 954918 and 21272. Consecutive raw item ticks and an
independent observer support microseconds for those measured intervals. They
are neither lifecycle-clock values nor absolute macro offsets. Full provenance,
clock-domain limits and raw/compiled key distinctions are in the
[native recorder observation](native-recorder-runtime.md).

Separately, actual [Rust Linux capture](linux-input-capture.md) retained kernel
monotonic microsecond timestamps matching an independent C observer. Its
transport is not connected to the focused GUI recorder or resident execution.

## Deliberate project policy

The Rust recorder normalises its first accepted edge to zero and preserves
subsequent integer offsets. Stopping balances owned held inputs at the last
valid/clamped time. The 24-hour limit remains 86400000000us. Playback speed uses
integer division; fractions smaller than one microsecond truncate. Once, held,
toggle, bounded work, release retry and a minimum 1000us repeat yield remain
tested project behavior, not an asserted native scheduling contract. A cycle
whose end cannot be represented in `u64` stops with an explicit clock error.

Focused toolkit input still shares one timestamp per frame. Its floating-point
seconds are checked and rounded to the nearest microsecond; storing more digits
does not improve hardware timestamp accuracy. The integer editor accepts up to
three decimal millisecond places and rejects negative, nonfinite, overflowing
or more precise values. Editing remains a draft until Save.

Private workspace/document schema 4 refuses previous schemas 2 and 3 without
migrating or replacing their files. Published alpha.8 remains schema 2; no
released asset changes. No compatibility adapters are promised before 1.0.

Tests cover fractional recording/stop releases, exact serialization, editor
roundtrips/rejections, event deadlines/speed, duration limits and playback clock
horizons. These verify the Rust intent boundary. Native playback precision,
cross-platform mouse/wheel units, long-gap/wrap behavior, global input integration, device
firmware and compositor delivery remain separate acceptance requirements.

## Rust acceptance

The timing milestone passed 542 ordinary workspace tests, strict Clippy/fmt,
the locked build and four explicit native CLI checks. Shipped-window storage
checks retained a 260123us step across an explicit save and reopen. A private
ordinary-user Xvfb run used actual alpha.8 binaries to create schema2, and an
independently retained prior-source GUI database supplied schema3. The new
service refused both with the exact preserved-schema diagnostic, no connected
endpoint and byte-identical old files. A separate fresh schema4 GUI process
restart retained the complete database; its SIGTERM/wait and resident stop are
not described as a graceful window-close observation. Private smoke created
no persistent workspace. No package was installed and no host input/policy or
physical device was accessed.

One fresh review found a release retry could be blocked by clock regression.
The regression test failed before correction and now verifies both poll and
trigger retry, including a failed first release, without later downs. An
unchanged inert installer fixture hit transient ETXTBSY in one full run; its
isolated retry and the subsequent complete suite passed. Both logs are retained;
this is not claimed as an installer fix. The exact Rust commit `9c10fd782f5948963eedab766de381072902d8a3`
passed [CI 48427235316](https://github.com/jonasthim/razinux/actions/runs/48427235316),
including all 19 steps and candidate DEB/Arch/RPM/portable/AppImage packaging,
extracted native checks, Fedora install/removal and Ubuntu installer/resident
boundaries. CI candidates are not a new public release or a versioned RPM
upgrade result. Full Task12 and 1.0 remain open.
