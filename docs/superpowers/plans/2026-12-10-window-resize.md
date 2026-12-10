# Window resize implementation plan

One Handoff step1 task, authorised by the reported resize regression.

- [x] Diagnose missing frameless native-resize handling and inspect the requested generic UI reference with licence review.
- [x] Derive minimum1056×726 from current Razinux geometry and preserve default1280×800.
- [x] Add independent tokenised resize routing and five meaningful input regressions (18 binary tests pass).
- [ ] Validate actual resize geometry in a private ordinary window manager.
- [x] Review the cohesive correction (no findings) and run required workspace checks:772 passed,0 failed,2 ignored; fmt/strict Clippy/build pass.
- [ ] Include the correction in alpha.12 notes/manifest and exact-source release acceptance.

Keep installer/session recovery in its preceding separate task. Do not equate
unit tests or private X11 checks with acceptance on the user's Wayland desktop.
