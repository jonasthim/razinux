# Loaded-image device-worker re-execution plan

**Goal:** Keep guarded device metadata/getter worker launch usable when its loaded CLI inode is unlinked or its install pathname replaced.

**Design:** `docs/superpowers/specs/2026-12-10-loaded-image-worker-reexec-design.md`.

**Constraints:** CLI worker source/tests and this small plan/design only. Ordinary UID, fixed internal mode/parent PID and existing typed guards remain mandatory. No schema/version/dependency changes, host daemon repair, hardware/input/udev/root actions, commit/push/release or whole-workspace build in this lane.

- [x] Measure actual Linux proc-link versus resolved-deleted-path behaviour with a copied owned process before writing the regression; retain cleanup and errno/result evidence.
- [x] Add the copied-image replacement/unlink regression to existing `crates/razinux/tests/device_worker_cli.rs`. Observe behavioural RED against current production `command()` using `cargo test --locked -p razinux --test device_worker_cli loaded_image_workers -- --nocapture`.
- [x] Change only Linux executable selection in `crates/razinux/src/device_worker/client.rs` to literal `/proc/self/exe`; retain non-Linux fallback and all command/worker guards.
- [x] Run the same regression GREEN, then all `device_worker_cli` tests and existing binary-module `device_worker` typed/metadata-role tests (`cargo test --locked -p razinux --bin razinux device_worker`). Run strict scoped CLI Clippy and owned-file formatting/diff checks. Root owns full required workspace verification/review after this focused pass.
- [x] Retain exact commands, exits, source diff and results in main `.analysis/evidence/unlinked-worker-reexec-current/`; report remaining scope without repeating the already-completed host recovery.

Ruling: `device_worker` is a private binary module, not part of the library test target. The initial `--lib device_worker` selection ran0 tests; the corrected `--bin razinux device_worker` target supplies the required existing unit coverage.

## Root integration

Independent review found no Critical, Important or Minor issue. Required workspace checks passed:773 tests,0 failed,2 ignored across120 groups, formatting, strict Clippy and build. The separate installed-alpha.12 repair preserved all saved rows; the user confirmed Gear inventory visible again. This source correction is unreleased and does not change the immutable alpha.12 assets. Recording-provider launcher paths remain separate work.
