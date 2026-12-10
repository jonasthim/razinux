# Alpha.11 recording milestone release

**Goal:** Publish the accepted native GUI recording and installer input-access
capability through the existing release pipeline. Full verified 1.0 remains open.

**Source scope:** accepted GUI recorder commits81c053e/3b3743e plus the cohesive
input-access task, documentation and version-only release preparation.
Protocol8/schema 5 unchanged. No dependency changes or compatibility adapters.

- [x] Complete combined input-access implementation/review and focused checks.
- [x] Set workspace/package versions to0.1.0-alpha.11 and author truthful notes.
- [x] Run required fmt, strict Clippy, workspace tests and relevant staged package
  checks once on the final source; reuse unchanged GUI/native reference evidence.
- [x] Push main and require all 19 existing exact-source CI gates.
- [x] Use successful exact candidate artifacts, preview workflow and existing
  disposable upgrade/ordinary-user GUI/package acceptance. Record which flows
  were actually exercised; live seat ACL/hardware/DSP acceptance remains open.
- [x] Create immutable candidate-bound prerelease tag only after acceptance;
  publish without asset overwrite, download/check all public checksums and update
  latest-release docs after successful publication. No AUR registry publication.

**Release limits:** recording source selection requires effective node access;
uaccess install tests do not establish active/inactive graphical-seat behavior.
Test remains demo playback. No physical setting writes, all-family compatibility
or vendor/DSP equivalence. GUI/services remain ordinary-user processes.

**Recovery:** preserve older tags/assets and user files. Unsupported private
formats are refused unchanged; close GUI/stop old service before switching all
components. Withdraw/label a defective preview and fix in a new prerelease;
never rewrite public assets. No operational notification or host deployment.

Published alpha.11 from `d7e21e0`; all ten public files match the accepted
candidate/preview. Live-seat and physical acceptance remain open. This task
checkpoint does not complete Handoff Task 12 or the full 1.0 goal.
