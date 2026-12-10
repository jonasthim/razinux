# Measured Linux relative motion and wheel frames

One owned Linux guest compared the actual `LinuxInput` and isolated
`CaptureSession` transports with an independent C evdev observer. The frozen
production subject is `a6e9a8368422036a076a075cd29580eb439f4653`, protocol7;
its Rust/Cargo files also matched development source before this next change.
No host input stream, physical peripheral, compositor or Windows VM was used.

The guest ran Linux6.18.67/uinput5. Its C writer, observers and Rust subjects ran
as UID1000 with access only to their authored nodes. A normal pointer advertised
BTN_LEFT and REL_X/Y/WHEEL/HWHEEL/WHEEL_HI_RES/HWHEEL_HI_RES. A separate capacity
profile retained64 MT slots without producing ABS events. These are synthetic
profiles, not Razer device capabilities or firmware behavior.

## Direct observations

- Both Rust paths matched C's244 non-report samples and16 report timestamps
  exactly. Ordinary input comprised56 rows/14 reports; the wide report had201
  rows; the removal prefix had3 rows.
- All six relative codes, signed high-resolution fractions, opposing deltas
  and repeated equal deltas were retained. Explicit REL zeros were filtered;
  a zero-only requested packet produced no observed rows.
- Fractional high-resolution input did not create legacy wheel events in this
  authored profile. Two SYN groups in one write remained two reports. Neither
  outcome establishes a physical device's compatibility-wheel behavior.
- A write containing X5/Y−2 at2359697..2359706us produced C EAGAIN and both
  Rust `Pending{partial_frame:false}`. SYN at2362257..2362268us later delivered
  both deltas and the report timestamped2362262us. Pending is not a kernel fence;
  earlier authoring time is not the delivered event timestamp.
- The wide report was read as128+73 rows. Both actual Rust paths exposed
  partial Pending, one complete200-sample frame, then nonpartial Pending.
- One4096-report bounded burst preserved8192 rows on the draining C client.
  The lagging witness observed actual SYN_DROPPED; both Rust paths returned
  `Lost(SynDropped)` followed by Closed. The test did not author a loss marker.
- Removal after a matched prefix and an unreported X delta produced C ENODEV
  and Rust `Ended(Unavailable,partial_frame_discarded:false)`, then Closed.

The [versioned Linux event-code documentation](https://github.com/torvalds/linux/blob/v6.18/Documentation/input/event-codes.rst#ev_rel)
defines120 accumulated high-resolution units per detent and permits legacy wheel
approximations without per-event alignment. Preserve the observed streams and
their grouping; these measurements justify no pixel conversion, deduplication,
scaling, acceleration, physical support or Razer equivalence claim.

## Provenance and cleanup

The private run is `linux-relative-motion-measure/session-1796891545029149740`.
Its2227-file seal is `eb3edab5448f23551b4b1aeb73115e2e50056cc34f01662c06633f5970671569`.
Root independently reconciled the seal,502 Git blobs,281 current Rust/Cargo files,
packed C bytes, both Rust outputs, kernel timestamps against independent writer
intervals, loss, embedded executable bytes and cleanup.

The Rust helper SHA256 is
`a6318801aec7558a666078a7fd11329771f98cd18e49ff75241dbf0113bb6b22`;
the actual production worker CLI is
`a0a798f6ca6034e2c2af9ed93da3b3f76061146e9c6a07c51672eba78dafe653`.
The raw serial SHA256 is
`0b4883be6740f13097d5000dacbc1db0180c331102f724ffe623fb05034a82e3`.
All four subjects and their workers were collected. The guest powered off
normally; QEMU exited0, was reaped and was absent afterward. There were no
failures, reruns, adopted descendants or product changes in this measurement.

The resident recorder still rejects relative input at this checkpoint. Capturing
this transport correctly does not establish a completed motion recorder,
resident playback, compositor delivery, hardware behavior or DSP equivalence.
