# Logilux packaging alignment implementation plan

> Execute inline with superpowers:executing-plans; continue the overall 1.0 loop.

**Goal:** Match the release packaging approach inspected in the user's Logilux
repository: portable, Debian, RPM, AppImage and a downloadable checksum-pinned
binary AUR recipe, with real package/lifecycle validation before publication.

**Architecture:** Extend the existing Rust `razinux-dist` assembler and its shared
tested binaries/native payload. Keep the existing Arch package and VCS recipe.
Produce `razinux-bin` from exact release assets. Credentials only enter a narrowly
scoped optional AUR publishing job after successful stable publication. Current
prereleases never automatically update AUR or imply a published AUR listing.

**Spec:** Maintainer instruction on 2026-12-09 to inspect Logilux and package the
same way, plus the approved Razinux design and existing release acceptance plan.
Reference inspection: Logilux scripts/package-release.py, scripts/publish-aur.sh,
.github/workflows/release.yml and docs/releases/README.md. Packaging patterns are
the reference; no vendor protocol, DSP code, branding or private data is shared.

## Constraints and review focus

- Rust product/distribution code; no new dependencies without justification.
- No live package installation, root application, host permission changes or
  physical device access from tests. Exercise system installation in disposable
  containers; stage user payloads under temporary roots.
- Preserve existing user files and published assets/tags. Each package consumes
  exact tested executables and carries complete licence/source provenance.
- AUR version/source URL/checksum must match the release, including prerelease
  version mapping. `.SRCINFO` must match actual `makepkg --printsrcinfo` output.
- Verify packaging copies all executables, setup policy/helper and notices, and
  invokes package-manager access hooks only during actual package installation.
- AppImage elevation must establish a root-owned trusted helper; daemon lifetime
  must not depend on temporary AppImage mount lifetime. Test cancellation/cleanup.
- Preserve the current glibc 2.39 declaration until an older baseline is actually
  built and validated; Logilux's Ubuntu22.04 result does not transfer to Razinux.
- Release scope remains honest; full vendor parity and 1.0 stay unverified.

## Task P1 — release-pinned binary AUR recipe

Files: Rust dist `aur.rs`, existing assembler/artifact tests, CI recipe checks,
packaging documentation and README. Generated archive contains only PKGBUILD,
.SRCINFO and `razinux.install`; recipe installs the exact native payload from a
SHA-256-pinned release archive and uses the existing reviewed access hook.

- [x] RED: assemble candidate, extract recipe, verify version/source/hash and
  actual makepkg metadata; execute package() in isolated fixture directories and
  compare native payload/licences/helper/rule, never run installation hooks.
- [x] GREEN: generate recipe and archive in Rust from an already hashed candidate;
  include it in SHA256SUMS and non-overwriting publication. Keep the VCS recipe.
- [x] Verify fmt, strict Clippy, workspace tests, real makepkg metadata/package
  acceptance and exact-source CI. Record that AUR listing still needs publication.

## Task P2 — RPM from the same native payload

- [x] Add independent Rust RPM assembly or scoped rpmbuild invocation with matching
  dependencies, fixed access hooks, complete notices and exact version provenance.
- [x] Test extracted payload/metadata and clean install/upgrade/remove in disposable
  Fedora containers, including deferred udev activation and preserved user state.

## Task P3 — AppImage and lifecycle validation

- [x] Stage the original Razinux AppDir and fetch official, digest-pinned runtime
  and tooling with recorded provenance. Reuse tested binaries, never vendor assets.
- [x] Implement authenticated setup and persistent helper/service lifetime across
  window close and AppImage extraction cleanup. Verify with actual extracted image
  and disposable-container administrator fixtures, never host privilege changes.

## Task P4 — release and optional AUR publication

- [x] Keep exact-source successful-CI selection and immutable release assets.
  Add authored per-release notes, packaging outputs/provenance and format matrix.
- [x] Add optional AUR publication equivalent to Logilux: dedicated configured
  account/key, verified known_hosts, no force push, stable-only explicit release
  gating. Do not enable stable/1.0 publication before verified parity acceptance.
- [x] Fresh integration review of the usable packaging milestone, actual public
  download acceptance and target-distribution install/lifecycle checks; then
  publish a scoped prerelease and continue full Task12/1.0 work.

Acceptance: alpha.7 was published from `bc8b3be` after CI 48311774144,
versioned RPM upgrade 48314326668 and manual preview 48314327019 passed.
Publication 48314658797 reused the exact candidate. All ten public assets match
CI bytes; actual makepkg public-source download/hash validation and downloaded
AppImage resident close/reopen/restart checks passed. The one independent review
was followed by a bounded RED-to-GREEN correction pass and full suite. Real
target-desktop polkit/FUSE/live udev remain unverified; AUR registry publication,
physical controls and the overall Task12/1.0 goal remain open. See
[release evidence](../../releases.md#published-packaging-preview--010-alpha7).

## Task P5 — portable installer without a native-package prerequisite

The maintainer renewed the instruction to package like Logilux. Inspection of
its current checkout (`a7e7e88`, with local packaging changes) shows that its
portable installer requests device-access setup directly. Razinux's native-first
portable requirement is therefore a remaining mismatch. Use the already tested
AppImage running-helper stream for every explicit `request-access`, including
portable/source installations. Authentication receives the pinned running file,
stages it privately as administrator and runs only `install-access`; no mutable
user filename, GUI or session service is elevated. Native package hooks continue
to install access directly. This extends the existing approved installer scope.

Files: `crates/razinux-setup/src/authentication.rs`, setup tests,
`packaging/install.sh`, container installer validation and installation docs.

- [x] RED: a portable installer with an inert setup fixture must request access
  without a system helper, install all three binaries on success and preserve the
  destination on cancellation. Existing staging must never request authentication.
- [x] GREEN: route portable installation through `razinux-setup request-access`;
  use the same pinned running-helper stream for native, portable and AppImage
  requests. Keep cancellation, policy conflicts and activation retries explicit.
- [x] Verify ordinary-user tests, formatting, strict Clippy and the workspace
  suite. In a disposable container, exercise the real portable setup binary with
  the fixed inert authenticator: cancellation, success, repeat, refresh failure,
  root-private staging and cleanup. Never change host permissions or devices.
- [x] Update README, installer/release/parity/progress docs to distinguish
  unreleased source behavior from immutable alpha.7. Obtain one fresh review,
  resolve findings in one bounded pass and retain exact-source CI evidence.

The glibc 2.39 baseline remains explicit. Logilux's 2.35 baseline needs an actual
older-baseline build and acceptance; dependency declarations alone cannot lower
it. AUR recipe availability does not establish a registry listing.

P5 source acceptance: `e33333a` CI48351718756/job148473797733 completed
successfully, including the actual extracted portable archive and all existing
AppImage/Fedora checks. One independent review found no actionable issues.
The standalone flow remains unreleased; alpha.7 is unchanged.

## Task P6 — recover verified input downloads and expose failures

Run48361214924 at `56acd06` passed Rust checks and GUI smoke, then failed while
acquiring source input32, zlib1.3.2. Its temporary response was not retained, so
the exact bad-response cause cannot be established from that log. A fresh copy
of the same source matches the existing size and SHA-256; a fresh complete
acquisition also verifies all35 source/tool inputs. No pin changes are justified.

- [x] Reproduce rejection/recovery using inert download programs: corrupt and short
  successful responses, partial transfer failure, persistent mismatch and missing
  downloader. Verify bytes before promotion and stop after three attempts.
- [x] Download into a new named private file per attempt. Retain one bounded payload
  at a time; discard rejected bytes and retain asset/expected/actual diagnostics.
  Existing corrupt cache entries remain preserved and rejected. Do not retry by
  appending to stdout, change hashes, or execute unverified downloads.
- [x] Resolve a separately reproduced test-only ETXTBSY race: use one immutable
  fixture executable with independent case data, rather than writing executables
  while parallel tests fork. The production downloader is unchanged by that fix.
- [x] Verify formatting, strict Clippy, workspace tests, focused repeated cases and
  real fresh acquisition. Obtain one independent review and one bounded correction
  pass if needed, then commit/push and follow the new exact-source CI to terminal
  state. The failed run supplies no accepted release candidate.

P6 source acceptance: `84312a8` CI48366439001/job148526566425 completed
successfully through packaging, installation/resident checks and artifact upload.
All 503 ordinary workspace tests passed. Twenty focused repetitions and a fresh
acquisition of all35 unchanged pins passed locally; one independent review found
no actionable issues. Published alpha.7 remains unchanged.
