# Installer-managed Razer input access implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans for this cohesive task, split across independent file owners.

**Goal:** Install the recording input-event access policy through every existing installer.

**Architecture:** Keep one embedded/staged rule payload. Extend the Rust helper's
scoped activation and native package final-removal hooks; preserve authentication
and administrator overrides.

**Tech Stack:** Rust, existing setup/dist crates, POSIX package hooks, udev.

**Spec:** `docs/superpowers/specs/2026-12-10-input-access-design.md`

## Global constraints

- Rust; no dependencies, protocol/schema changes, backward adapters or GUI edits.
- Razer input vendor 1532, exact event-node activation, uaccess only.
- No host policy installation/triggers, input streams, USB reports or root tests.
- One Handoff Task 12 capability; no all-device/seat validation claim.

## Review focus

- Hot-unplug or symlink replacement must not broaden activation.
- Missing/malformed metadata must not silently become successful empty selection.
- Package upgrade must preserve its existing removal semantics.
- Existing administrator overrides and policy-file protections must survive.
- Inert hook tests must never run the real host udevadm.

## Task: Complete input-event policy and lifecycle

**Ownership:** worker A owns `packaging/70-razinux.rules`, setup private selection/
activation code and setup access/unit tests. Worker B owns Debian/Arch/RPM
removal hooks, setup installer hook tests and dist hook tests. Root owns docs,
integration, review and final checks. Both workers read the spec before editing.

**Interface:** shared input trigger shape is `trigger --action=change
--subsystem-match=input --sysname-match=eventN CANONICAL_EVENT_SYSPATH`.
No environment override is added to the elevated public helper.

- [x] Add failing source-policy/selection and inert package-hook tests for the
  listed matching, malformed, missing, changed-target and lifecycle cases.
- [x] Run affected tests and retain the expected failures.
- [x] Implement the rule, validated Rust event discovery/revalidation and exact
  activation; implement equivalent final-removal shell selection.
- [x] Run focused tests and `udevadm verify packaging/70-razinux.rules`; fix failures.
- [x] Root reviews the combined diff; obtain one fresh whole-capability review,
  resolve concrete findings in one correction wave.
- [x] Run fmt, strict workspace Clippy and workspace tests; stage/package checks
  as appropriate. Reuse unchanged completed reference and GUI evidence.
- [x] Update device-access/install/progress docs with implemented behavior and
  explicit unmeasured seat ACL limits. Commit, fast-forward main, push and check CI.

Actual live-seat acceptance remains open rather than being replaced by fixtures.

Local acceptance: 743 passed, 0 failed, 1 ignored across 120 groups; fmt, strict
workspace Clippy and workspace build pass. Fresh combined review: no Critical or
Important findings; the one Minor packaging-description omission was corrected.
Rule verification passed without device activation. Exact-source CI and alpha.11 publication/public-byte acceptance passed.

Published alpha.11 from `d7e21e0`; all ten public files match the accepted
candidate/preview. Live-seat and physical acceptance remain open. This task
checkpoint does not complete Handoff Task 12 or the full 1.0 goal.
