# Home USB connection grouping plan

Design: `docs/superpowers/specs/2026-12-10-home-usb-grouping-design.md`.

- [x] Read Home handoff/screens/HTML/tokens and actual USB parent observation;
  coordinate the frozen core API and GUI fixture ownership with the backend lane.
- [x] Add real egui grouping regressions and observe the two-device/eight-interface
  case fail against the existing raw-interface Home.
- [x] Keep existing native cards and add shared diagnostic details disclosure;
  consume observed USB groups and keep unresolved/error/cached states truthful.
- [x] Run focused GUI regressions, inspect the default-size presentation and
  return the Cargo slot and exact results to root for cohesive final checks.

Focused result: 26 Home/native-inventory tests pass, including eight native UI
regressions. Scoped GUI strict Clippy and owned-file formatting/diff checks pass.
A temporary synthetic-only example rendered at 1280 × 800 on a newly owned
private Xvfb; both connection cards and the existing chrome/footer fit. It closed
normally and both owned processes were reaped; the temporary source was removed.
Screenshot, source copy, behavioural RED/GREEN logs and receipts are retained in
main `.analysis/evidence/home-usb-grouping-current/`. These are presentation
checks, not a physical-device/settings acceptance claim. Root owns the final
required workspace suite.

Root integration: the combined source passed formatting, strict workspace
Clippy, all 790 tests (two ignored) and the locked workspace build. Independent
integration review found no actionable issue. Root inspected the retained
1280 × 800 render. The changes remain unreleased; no hardware control is mapped.

Scope excludes backend/core implementation, alpha.13 metadata, version/dist
changes, host UI/devices, commit/push/release and new dependencies.
