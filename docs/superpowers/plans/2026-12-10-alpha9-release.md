# Alpha.9 release implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to execute this single release task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publish immutable alpha.9 packages containing the accepted macro identity/timing and isolated Linux capture work, with explicit schema4 refusal and preserved older data.

**Architecture:** Reuse the existing exact-source CI, checksummed candidate, private runtime acceptance, disposable Fedora versioned-upgrade gate, nonpublishing preview and digest-bound annotated-tag publication. Never rebuild or replace an accepted public asset.

**Tech Stack:** Existing Rust workspace, native package assembler and GitHub workflows; no new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-08-razinux-design.md`, verification/release; `docs/releases.md`, current workflow and pre-1.0 format policy. The existing approved scope and continuous release instruction authorize this operational milestone.

## Global Constraints

- Rust application; ordinary-user GUI/service; no host package installation, live permission changes or physical input/USB access in acceptance.
- Never consult OpenRazer or reuse Logitech protocol/DSP code. Pinned Razer REA/runtime evidence remains distinct from independent Linux and DSP acceptance.
- Full Task12 BASE552d894d79dd2cbebb0b01d11d4dc0fe2003a97e and1.0 remain open. No new vendor behavior is introduced by this release task.
- Published alpha.8 and earlier assets/tags remain immutable. Alpha.9 uses private schema4, refuses schemas2/3 intact, supplies no migration or backward guarantee.
- All five formats contain the same tested executables. Ten download assets include authored notes, checksum-pinned binary AUR recipe and runtime source/relink material; no AUR registry publication.

## Review Focus

- Notes must not imply global recording/playback, physical settings, stable device identity, native playback conformance or DSP equivalence.
- A versioned alpha.8 schema2 upgrade must refuse unchanged old data and independently create/reopen fresh schema4 before removal preservation is accepted.
- Candidate/source/version and all ten preview/public bytes must agree; a different successful attempt cannot replace the accepted digest.
- Installer/native hooks and AppImage licensing/relink artifacts must match frozen source and remain validated without altering the workstation.
- Runtime lifecycle acceptance must distinguish SIGTERM/wait from an actual window close; live desktop FUSE/polkit/udev remains separate.

### Task 1: Version, accept and publish alpha.9

**Files:** modify workspace/lockfile/Arch VCS version seed; create `docs/releases/v0.1.0-alpha.9.md`; update progress/release/README only to observed states. Private receipts live under a fresh `.analysis/evidence/alpha9-*` directory.

**Interfaces:** existing CI `ci.yml`; `package-upgrade.yml` with old_run48399218241, exact new successful run, unsupported_old_workspace_schema2 and independently expected_new_workspace_schema4; `release.yml` preview; `scripts/accepted-release-digest.py`, `scripts/validate-release-assets.py` and digest-bound tag `v0.1.0-alpha.9`.

- [x] Author explicit shipped-scope and unsupported-schema upgrade notes; bump only workspace packages/Arch seed. Compare locked metadata to the intended version changes.
- [x] Run fmt, strict locked Clippy, locked workspace tests/build and four native GUI checks; one fresh milestone review and at most one bounded Important/Critical correction pass. Version-only edits need no new tautological tests.
- [x] Commit/push clean candidate, follow its exact-source CI to terminal success, retain raw job/artifact metadata and download/check the complete candidate.
- [x] Independently inspect outer/inner hashes, manifest, executable identity across formats, notes/licences, frozen policy/hooks and ordinary-user private GUI/AppImage lifecycle. Retain all failed attempts separately.
- [x] Run exact alpha.8→alpha.9 disposable Fedora unsupported-schema upgrade plus fresh-workspace/reopen/removal acceptance, then nonpublishing preview and compare all ten assets.
- [x] Bind the accepted checksum digest in the annotated exact-source tag, publish once, download all public assets and compare candidate/preview/public bytes and public runtime/AUR-source acceptance.
- [x] Record publication evidence and remaining full-parity gaps; keep the continuous development goal active.

Published accepted source7137ded; CI48444458003, upgrade48446725195,
preview48446740321, publisher48447157018. All10public/preview/candidate files
byte-identical. Candidate/public private native/AppImage close/reopen/restart,
schema4, extractioncleanup and actualpublicAURsourcedownload passed.
561ordinary/0failed/1ignored plus4native;311notices; no newCargo dependency,
hostinstall/livepolicy/devicewrite. Onefreshreview/2Important/oneboundedfixpass,
noMinor/re-review. Laternetwork acquisition and inertfixture failures retained
with scope/limitations in docs/releases.md. FullTask12/1.0 remainsopen.
