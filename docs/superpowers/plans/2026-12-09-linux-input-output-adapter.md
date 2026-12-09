# Rust Linux input-output adapter implementation plan

> **For agentic workers:** Use superpowers:executing-plans inline. Continue the
> overall Task12/1.0 loop after this scoped adapter milestone.

**Goal:** Implement and exercise the real Rust virtual-input boundary required by
resident macros, retaining explicit Linux key identity and owned cleanup.

**Architecture:** Add `razinux-platform::input_output` using evdev 0.13.2's safe
uinput API. A private generic session owns validation/state and a private native
writer owns exactly one virtual device; no descriptor is shared between jobs.
Exercise that shipped adapter as UID1000 inside the existing isolated TCG Linux
guest, with an independent tagged-node collector. Scheduling, vendor import,
recording, assignment triggers and GUI wiring remain subsequent integration.

**Tech Stack:** Rust, pinned `evdev =0.13.2` with default features disabled,
existing nix, and the retained Linux kernel/initramfs analysis harness.

**Spec:** [Approved complete design](../specs/2026-12-08-razinux-design.md),
especially service ownership, evdev/uinput and release-on-cancellation/failure;
[Task12](2026-12-08-handoff-to-1.0.md). The maintainer authorised continuous
implementation. This is an implementation step within that approved architecture,
not a replacement for full macro/vendor acceptance.

## Global constraints

- Product stays Rust and `#![forbid(unsafe_code)]`. The evdev dependency supplies
  safe kernel interfaces; no copied vendor implementation or protocol table.
- The GUI never opens input nodes. Native construction refuses effective UID0.
- Automated tests never open host input/uinput/HID, emit host input, install
  packages/rules or change host permissions. Guest bootstrap/collector may use
  guest root; the adapter/writer runs as guest UID1000.
- Preserve the existing guest experiments and binaries. New acceptance is a new
  subject, never a relabelled private FFI prototype.
- Linux EV_KEY codes, Windows VK/scan/hook flags, compiled descriptor flags and
  HID usages stay distinct. No implicit vendor-scan-to-evdev conversion.
- Preserve user files and published assets. No backward adapters before1.0.
- This adapter does not prove vendor scheduling, repeat/stop semantics, desktop
  delivery on every compositor/kernel or physical Razer support. Those remain
  full-goal requirements and must not disappear from the parity ledger.

## Evidence and dependency choice

[Actual Linux measurements](../../research/linux-input-kernel.md) establish the
uinput5/event24/setup92 boundary and an independent evdev observation on the
retained kernel. [Recorder observations](../../research/native-recorder-runtime.md)
establish distinct raw/editor/key namespaces and clock domains; none are used
as Linux event-code values.

The [evdev0.13.2 VirtualDevice API](https://docs.rs/evdev/0.13.2/evdev/uinput/struct.VirtualDevice.html)
provides safe construction, file-descriptor borrowing and synchronized emission.
Use it instead of introducing unsafe ioctl/event-layout code into the product.
Its emit appends SYN_REPORT; callers must not append a second synchronization
frame. Keep the existing dependency notice/complete-source collection gates.

## Review focus

- A late invalid event in a batch must cause no writes or held-state change.
- An uncertain/partial write must retire the virtual device and never replay an
  edge; later operations must report the terminal state.
- A job must never release a key it does not own, including duplicate downs and
  unowned ups. Main Enter and keypad Enter remain distinct Linux codes.
- Normal shutdown releases held inputs before closing. Drop still closes on
  release failure; kernel cleanup observations are scoped to the tested guest.
- Tests must execute the real adapter in the guest, not merely a lookalike writer
  or root application. Observe the same exact tagged virtual node independently.

## Task O1 — validated native output and actual guest acceptance

**Files:** Add `crates/razinux-platform/src/input_output.rs` (split private native
writer if it grows), export it in platform `lib.rs`, update platform Cargo.toml
and Cargo.lock. Add ordinary-user unit tests with an inert private sink. An owned
private guest executable/harness consumes the real platform API; public docs
record its pinned subjects and exact limits. No live GUI/service activation yet.

**Interfaces:**

- `LinuxKeyCode::new(code: u16) -> io::Result<LinuxKeyCode>` validates the explicitly
  named Linux EV_KEY namespace against the inspected kernel ABI (non-reserved,
  within KEY_MAX). It exposes `code() -> u16`; no Windows/HID conversion exists.
- `RelativeAxis::{X,Y,Wheel,HWheel}` describes Linux relative axes.
- `OutputEvent::{KeyDown(LinuxKeyCode),KeyUp(LinuxKeyCode),Relative(RelativeAxis,i32)}`.
- `OutputCapabilities::new(keys: &[LinuxKeyCode], axes: &[RelativeAxis]) ->
  io::Result<Self>` bounds and deduplicates advertised capabilities; empty sets
  are invalid. It does not infer a physical device's feature support.
- `LinuxOutput::open(instance: u64, capabilities: OutputCapabilities) ->
  io::Result<LinuxOutput>` validates a nonzero instance before OS access, refuses
  root, creates an original bounded Razinux name/virtual bus identity, makes the
  descriptor nonblocking while preserving flags, and owns its kernel syspath.
- `emit(&mut self, events: &[OutputEvent]) -> io::Result<()>`,
  `release_all(&mut self) -> io::Result<()>`, `syspath(&self) -> &Path`.
- The private session validates whole batches of at most256 events against its
  capability set and held set before emission. Commit held state only after a
  successful frame. Unsupported codes/axes, duplicate down and unowned up fail
  before I/O. Empty/oversized batches fail before I/O. Value2 repeats and absolute
  motion are not implicitly fabricated.
- Any writer error is uncertain delivery: retire/close that device, retain an
  explicit terminal failure and refuse later emission. Do not retry event bytes.
  Normal release sends owned ups in bounded frames, then Drop closes even on
  error. Device retirement is not an OS/compositor release acknowledgement.

- [x] Inspect installed Linux headers and the retained guest interfaces before
  expected-event fixtures: EV_KEY/EV_REL/SYN_REPORT, KEY_MAX, ordinary/extended
  Enter, mouse button and wheel codes. Inspect the downloaded evdev source/API
  and dependency licence texts; say why the new dependency is needed.
- [x] RED: inert-sink tests for complete preflight atomicity, unknown capabilities,
  duplicate/unowned edges, frame bound, separate Enter ownership, relative signed
  values and synchronization shape. Failure injection after earlier successful
  downs must retire once, preserve the original error and forbid replay. Drop/
  release tests check exact owned ups, bounded cleanup and closing on failure.
- [x] GREEN: implement the typed private session and real safe writer. Do not call
  native construction from host tests. Do not map the existing string-key demo
  engine into this API by guessing a physical layout.
- [x] Run fmt, strict locked workspace Clippy and tests; keep the Linux root refusal
  and no-unsafe policy. Confirm release notice collection accepts new dependencies.
- [x] Build an owned guest executable against this real adapter. Its host refusal
  guard checks a unique kernel command-line token before constructing output;
  the guest bootstrap preserves the existing pre-privilege token/PID1 checks.
  Use generic Ubuntu runtime libraries if the host GNU libc requires unsupported
  CPU instructions; do not reuse the rejected static GNU result.
- [x] Boot a new isolated TCG guest with copied kernel/initrd, no network, disk,
  shared filesystems or host device passthrough. Collector readiness must precede
  output. Record actual UID, adapter build/input hashes, capabilities, event ABI,
  ordered events and terminal states. Exercise distinct Enter codes, button edges,
  relative X/Y and vertical/horizontal wheel; validate against independent reads.
- [x] Exercise normal owned release and a separate abrupt writer exit while held.
  Retain exactly observed cleanup/disconnection ordering; do not widen one kernel
  result into all failure/compositor guarantees. Reconcile/reap owned QEMU PIDs.
- [x] Update input research, progress/parity and the plan with exact evidence;
  obtain one fresh whole-milestone review, then one bounded correction pass with
  meaningful RED→GREEN checks if needed. No re-review loop. Commit/push only after
  actual acceptance, and follow the exact-source CI handle without restarting it.

O1 source `56acd06` is contained by `84312a8`, whose
CI48366439001/job148526566425 completed successfully through all package checks
and artifact upload. The earlier failed run established no package acceptance.
One independent review's evidence-parser finding was corrected with offline
RED→GREEN checks and retained-source receipts; no product defect was found.

## Subsequent full-goal integration

After this OS boundary is accepted, replace ambiguous string-key intent with an
explicit physical/logical input model; integrate resident worker/executor
ownership, cancellation, profile/disconnect transitions and capability/access
diagnostics. Measure native playback before claiming vendor timing/repeat/stop
conformance. Add global capture/triggers through inspected interfaces and retain
GUI/closed-window behavior and every remaining parity row. Installer uinput access
and desktop/compositor acceptance need their own real integration checks.
