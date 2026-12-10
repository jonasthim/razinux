# Window resize implementation plan

One Handoff step1 task, authorised by the reported resize regression.

- [x] Diagnose missing frameless native-resize handling and inspect the requested generic UI reference with licence review.
- [x] Derive minimum1056×726 from current Razinux geometry and preserve default1280×800.
- [x] Add independent tokenised resize routing and five meaningful input regressions (18 binary tests pass).
- [x] Validate actual resize geometry in private Xvfb/official Fluxbox:14 cases pass for both local and packaged candidate subjects with normal cleanup.
- [x] Review the cohesive correction (no findings) and run required workspace checks:772 passed,0 failed,2 ignored; fmt/strict Clippy/build pass.
- [x] Include the correction in alpha.12 notes/manifest and exact-source release acceptance.

Keep installer/session recovery in its preceding separate task. Do not equate
unit tests or private X11 checks with acceptance on the user's Wayland desktop.

Alpha.12 source0d354a0 is published with ten actual public downloads equal to candidate/preview. Tagged publication returned GitHub HTTP500 after creating an empty draft; the same draft was completed with API-hash-verified assets before publication. No Wayland or physical-control acceptance is claimed.
