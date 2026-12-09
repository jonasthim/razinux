# Isolated Linux input kernel validation plan

> **For agentic workers:** Use superpowers:executing-plans inline. This is one
> Task12 evidence-preparation task; the overall development loop continues.

**Goal:** Measure native Linux uinput creation, event delivery and device-close
behaviour before integrating system macro output into the resident Rust service.

**Architecture:** Boot a private QEMU TCG guest from the installed matching LTS
kernel/module and an owned initramfs. An ordinary guest UID1000 Rust writer owns
one explicitly named virtual input device; a separate guest bootstrap/collector
reads only that device. The host runner never opens input nodes or grants access.

**Tech Stack:** Rust analysis writer, fixed C guest bootstrap/collector, Python
bounded runner/parser, installed QEMU11.1.4 and Linux6.18.67-1-cachyos-lts.
No product dependency or host package installation in this preparation task.

**Spec:** [Approved complete design](../specs/2026-12-08-razinux-design.md), Input
and profile switching / Verification and release; continued under the maintainer's
instruction to implement the full feature set autonomously through1.0.

## Global constraints

- Product stays Rust, no OpenRazer consultation, no vendor source redistribution.
- Physical setting writes, host input injection, host rule changes and mouse
  transfer are excluded. The latter still requires the pending fresh approval.
- This guest measurement does not establish vendor macro semantics, desktop
  compositor acceptance or complete Synapse compatibility. Task12 stays open.
- Existing approved evdev/uinput architecture is unchanged. QEMU TCG versus
  host injection is a builder validation choice, not a new product requirement.
- Keep analysis code/artifacts private. Publish only measured findings, hashes,
  scope and limits; no application or user-session service runs as root.

## Review focus

- Accidental host execution must fail before any input open or privileged action:
  the guest init requires PID1/root and a unique kernel command-line token; the
  Rust writer requires the same token and UID1000.
- VM arguments must admit no host device, disk, network or filesystem sharing;
  use a fixed argument constructor and no caller-supplied extra options.
- Kernel boot failure, missing/duplicate result or unexpected writer exit cannot
  be accepted as a successful observation: expect 0 for normal and 42 for drop-held.
- A held key followed by writer loss must be measured, not assumed released;
  distinguish observed events, input-node disappearance and desktop acceptance.
- Bound the guest runtime and output, reap only its owned QEMU PID and preserve
  all failure evidence without repeating a still-running producer.

## Task: Native kernel input observation

Files: private `.analysis/linux-input-kernel/{runner.py,test_runner.py,init.c,
writer.rs,abi.c}` plus a unique evidence directory with the owned initramfs and
all source/binary/kernel/module/header hashes; public focused findings and ledger.

Interfaces: `qemu_command(kernel,initrd,token,scenario)` produces only fixed
software-emulated/no-network arguments. `parse_result(log,scenario)` returns
one complete guest observation or raises; it never equates an exit code with
input delivery. Scenarios are `normal` and `drop-held`, with the latter recording
whatever kernel close behaviour actually occurs instead of asserting parity.

- [x] RED: parser rejects missing/duplicate/malformed result, wrong scenario,
  failed writer and missing ordinary-user/event evidence; command constructor
  rejects non-private or non-regular inputs and unknown scenarios.
- [x] GREEN: bounded runner and fixed guest guards. Compile ABI constants from
  actual installed Linux headers; compile a standalone static Rust writer and
  separate static bootstrap/collector. No shipped Rust API or unsafe policy change.
- [x] Run normal guest: create virtual keyboard/mouse, collect actual A/button
  press/release, relative X/Y and wheel events with sync frames, then close.
- [x] Run drop-held guest: record key/button down followed by writer exit and
  collect kernel output/node lifetime. Do not invent a release guarantee.
- [x] Validate/reconcile exact outputs and owned process exit, retain provenance,
  record reference-vs-OS evidence separately and next concrete adapter work.
- [x] Verify public links/evidence and required repository source checks; commit
  the focused facts without changing immutable alpha.7 or marking Task12 done.

Self-review: this task supplies OS runtime evidence for the existing input design.
Reference event identities/timing/repeats/layers and all other full-parity areas
remain required; an independent bounded Razer macro-contract investigation runs
in parallel. No new UI flow or vendor behaviour is approved by these measurements.

Acceptance: one review followed by one bounded correction pass; eight parser/argv
tests and compiled pre-privilege gate tests pass. Historical session1796830488736
and separate corrected session1796831462214 retain matching12/7-event observations
and clean guest shutdown. Repository fmt, strict Clippy and489ordinary tests pass.
Reference runtime recorder ABI preparation is ready for the next own-window VM
observation without a physical mouse transfer; actual activation remains untested.
Task12 and full1.0 scope remain OPEN.
