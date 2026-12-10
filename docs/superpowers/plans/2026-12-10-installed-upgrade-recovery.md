# Installed upgrade recovery implementation plan

> **For agentic workers:** execute this one Handoff Task12 recovery capability;
> independent source owners implement, root integrates and verifies once.

**Goal:** Recover failed initial workspace loads and installer-owned access policy
on the reported real Linux installation without discarding user state.

**Architecture:** Keep existing RPC verification and protected setup filesystem
operations. Add guarded initial-read retry, exact historical-policy retirement
and measured native udev/input topology support.

**Tech stack:** Existing Rust/egui/nix and POSIX package hooks; no new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-10-installed-upgrade-recovery-design.md`

## Constraints and review focus

- No old-wire/data adapters, automatic state reset or daemon termination.
- Preserve drafts, uncertain writes, custom policy, secure metadata and backups.
- Use only exact observed socket alias and kernel input identity relationships.
- Tests never install host policy, trigger udev, open input streams or send USB reports.
- Source version0.1.0-alpha.12, schema5/protocol8, full parity/hardware writes false.

## One cohesive task

- [x] Reproduce real failures; preserve old state and repair the actual service.
- [x] GUI owner: old-version peer regression then guarded existing Rescan retry.
- [x] Setup owner: exact known-policy archival and native socket alias regressions.
- [x] Setup and hook owners: observed sound-input topology regressions and minimal selector correction.
- [x] Run focused RED/GREEN and ordinary-user inert live metadata diagnostic.
- [x] Fresh combined review plus small native-alias follow-up; no actionable findings.
- [x] Root inspect topology delta and activate reviewed helper successfully on desktop.
- [x] Prepare all alpha.12 Cargo/Arch/manifest/notes metadata before candidate CI.
- [x] Run required fmt, strict workspace Clippy, workspace tests and build (767 passed, 0 failed, 2 ignored).
- [x] Record local limits, commit/push and require exact-source CI gates.
- [x] Accept candidate/preview/upgrade/public bytes, publish immutable alpha.12 and update current docs.

Local repair is separate from versioned publication and full1.0 acceptance.

The read-only actual-sysfs selector diagnostic also passed explicitly: 23 Linux input entries, four Razer targets, inert callback only. The installed alpha.11 environment was repaired separately, old schema/rule bytes preserved, access activation succeeded and the user confirmed visible devices. These observations do not constitute alpha.12 package acceptance or physical setting verification.

Combined alpha.12 source0d354a0 passes772 tests/0 failed/2 ignored and all19 CI gates. Public download/AUR acceptance passed after the same empty draft was completed following GitHub HTTP500; the tagged publisher remains failed. See docs/releases.md for the source-bound records.
