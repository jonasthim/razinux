# Releases before 1.0

Razinux publishes regular 0.x development releases on the way to 1.0. GitHub lists the current release for AppImage managers that use its latest-release endpoint. Before 1.0, internal APIs, profile formats and storage schemas may change freely; there is no backward compatibility guarantee and no compatibility-adapter requirement. Keep errors explicit and preserve user files rather than silently deleting incompatible data.

A release version describes a tested artifact, not completeness. Development release notes must state which workflows run against sample data, which hardware operations are physically accepted, and what remains in docs/parity.md. Only a verified full feature set may be labelled 1.0.

Release destination: github.com/jonasthim/razinux. Packaging and CI are developed alongside the handoff tasks; published binaries must exclude private .analysis artifacts and all vendor source/binaries/assets. Bundled fonts retain their OFL notices.

The Rust 1.95.0 workspace and device lab checks run in parallel with Linux
package assembly and validation. The workspace job runs formatting, strict
Clippy, the full test suite, the build and an ordinary-user Xvfb smoke test.
The package job builds the portable, Debian, Arch, RPM and AppImage candidates
and the binary AUR recipe. It checks extraction, installs and removes the RPM
in a Fedora container, and checks the portable and AppImage installers in
Ubuntu. Both jobs use the pinned toolchain and Ubuntu dependencies.
[CI workflow](../.github/workflows/ci.yml)

The `linux` job waits for both jobs. It fetches the validated package artifact
by ID, verifies the complete asset set against the workspace version, commit
and checksums, then retains it as `razinux-linux-x86_64-<attempt>`. When only the
workspace job is rerun, GitHub retains the successful package job's artifact
ID and reruns the final job. The accepted bundle is then available under the
new attempt number. Tagged releases reuse artifacts from a
successful main CI run for the exact commit.
[GitHub job reruns](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)

## Verified 0.1.8 release

The exact packaged desktop edited the Naga V2 HyperSpeed saved button
assignments and restored a paired Side button 5 hold to Key 5 on both layers.
It changed secondary click to Forward, preserved the linked macros, keyboard
chord and other assignments, and reopened the same workspace after restart.
The six new mouse profile exports imported through the packaged CLI. In a separate
packaged desktop trial the Naga Trinity wired polling rate changed from 500 to
1000 Hz and the selected DPI stage from five to three. Its independent hidden
stage and direct DPI remained unchanged. The saved profiles stayed unassigned.
Both desktop trials ran without physical devices.

An isolated AppImage upgrade replaced the idle protocol 72 resident with
protocol 73. The binary AUR recipe rebuilt against the accepted Arch package
and matched its executables and device-access policy payload.

All ten public downloads matched the accepted build of
`f87fa86a60ccea1acd110ea13f4dfdc198dc3109` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `3ccf9caa6ed4bce820de9c930f5afeeeaa5a46098f937bca8d13d82ab4def13d`
- AppImage upgrade receipt manifest SHA-256 `d8b2660c36fd60478c040928afb13dd7f9f681b2c9b2a789d809be38a609b578`
- Naga V2 HyperSpeed desktop receipt SHA-256 `8d23f17c1d5808d2e9deaca695159f11aa39641e1fd1a349b9c0f65a82c20c25`
- Naga Trinity desktop receipt SHA-256 `53a22cdc67a1d45d55e5c5cbf0bb2467bf8605e5db9b6b29ec95ecea462a91a8`
- Six CLI imports receipt SHA-256 `f852a48739910ff3b232bfb3083ec0657a6f38b503e1f14122922e09913ad046`
- Binary AUR rebuild receipt manifest SHA-256 `cd68eac10149ee60b321d81206532137fe52da7ca16a014efb3e345046e5bf35`
- Public download verification receipt SHA-256 `1ea5dc5029f80454071bc7cc6cc75329f1c340f40f5ed1c8a627608e10b0710b`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.8) ·
[Release notes](releases/v0.1.8.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50630856501) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50632510233) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50632791928)

## Verified 0.1.7 release

The packaged desktop imported Orochi V2 assignments, edited a Secondary click
action on the second layer, restored a paired Side front hold to its original
Forward action on both layers, and reopened the saved workspace after restarting.
The macro link, keyboard chord and other mapped rows were preserved. All desktop
profile editing checks used a private workspace with hardware disabled.

An isolated AppImage upgrade replaced the idle 0.1.6 resident with the new
protocol 72 resident. The newly supported profile imported successfully afterwards.
The binary AUR recipe rebuilt against the accepted Arch package and matched its
executables and device-access policy payload.

A separate ordinary-user hardware diagnostic on the wired Naga Pro
`1532:008f`, firmware 2.1, read Host lighting override On. Independent wheel
and brightness readbacks before and after the diagnostic matched exactly.
The diagnostic made no setting writes.

All ten public downloads matched the accepted build of
`cdba14bcfde44ba1595dc5f89343b7a28997e3a2` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `8037e83f2b91ff1b9c7f91bce6efdc2e93166667a9736a7ad42f6833ac172e12`
- AppImage upgrade receipt manifest SHA-256 `9702079ab8ec7af38073a8ca86bb918d29b3d538373ba3382fdf4161de15b759`
- Orochi saved desktop receipt SHA-256 `0ce0c45d9ba59fb373d44f47f52bb2e7aa88ca2ca84266c0e995f09424297fdb`
- Wired Naga readback receipt manifest SHA-256 `aed0981dcd649c5a1c7be3f3aa61325573f9510a5948767638e9d1a02f6a5efd`
- Binary AUR rebuild receipt manifest SHA-256 `51f5bf54fe4323dde096ec3782ba437e4a34f72ea0018a510c1af379d3d8baab`
- Public download verification receipt SHA-256 `e9603c4ffb0b6d3702c487cea39f3de0b191f4a6e1803d440798be36fb17f961`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.7) ·
[Release notes](releases/v0.1.7.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50626772005) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50628102637) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50628405982)

## Verified 0.1.6 release

The regular release enables the measured wired Naga Pro wheel colour
and brightness controls. Physical trials confirmed Static RGB readback,
visible dimming from 75% to 50% and brightening on restoration, and the
original Off effect. The exact packaged binary subsequently read the
same device state and reported the scoped hardware editing capability.
No setting writes occurred during that packaged verification.

An isolated AppImage upgrade replaced the idle 0.1.5 resident with the
0.1.6 service. Gear briefly displayed the previous protocol error during
startup, then showed both USB connections and all nine interfaces without
Rescan. The receiver's lighting write capability remained unavailable.
The binary AUR recipe rebuilt against the accepted Arch package and
matched the three executables, device-access rule and install helper.

All ten public downloads matched the accepted build of
`76e6968734118b1c135148c481d2d8773bcbab75` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `865785022e1b3574b99384c6774d3a13e016906294659d527bc62793e81ee104`
- Packaged lighting receipt manifest SHA-256 `438ddf86db6798e6387334187d92d7cef546e0521b7699531e871169ee9fe809`
- AppImage upgrade receipt manifest SHA-256 `ee393595ed925d007a0b9431df6059bd008006771d99bdf882a9522a87f03ba0`
- Binary AUR rebuild receipt manifest SHA-256 `4f5cc9700109199e077ad6f6ccc8f9418385fc5343915c148b05656dbd1a847c`
- Public download verification receipt SHA-256 `9e54910539dabae40341e59587b93b71c78e8cdef9591e004e1ede4fec7fedca`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.6) ·
[Release notes](releases/v0.1.6.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50617712744) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50619439415) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50619727973)

## Verified 0.1.5 release

The packaged desktop shows the wired Naga Pro as **Partly mapped** in Gear
and puts the idle dongle under **USB receivers**. The packaged
`naga-brightness-selectors` diagnostic read both brightness selectors on the
wired Naga Pro 2.1.0.0. The sample covered profile slot 1 and the six-button
plate. The trace recorded 17 getter requests and zero setting writes.

All ten public downloads matched the accepted build of
`eb7a457f8468779dc74744c97db3bf215d5c5297` and its nonpublishing preview.
A failed-job rerun reused the passing package job and retained the accepted
bundle at attempt 2. The binary AUR recipe rebuilt from the verified Arch
package. The rebuilt executables, device-access rule and install helper
matched the accepted payloads.

- Accepted checksum manifest SHA-256 `2e937963ce7c2db86c66a902a2434b4ae528ced7df678ee65f6f4cf7b1128428`
- Packaged readback and Gear receipt manifest SHA-256 `0fa9b7ddfd6796ac1d77d6bef0fa15a934ad1ad2047c30174bd587454ab2c42f`
- Public download verification receipt SHA-256 `faaec66ea80166ed6992a5671fb9b0685696977bee05bbdad1ffc95db2b7158a`
- Arch recipe rebuild receipt manifest SHA-256 `f10367f41df3e8e479d7acefef16caeba10de2efd42c20c348c59fda33575d12`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.5) ·
[Release notes](releases/v0.1.5.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49856212926/attempts/2) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49864806453) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49865410557)

## Current release workflow

1. Update the workspace version, lockfile and Arch VCS seed. Author
   `docs/releases/vVERSION.md` with shipped behaviour, upgrade instructions and
   remaining limits. The assembler includes those exact notes in the portable
   archive, native documentation and checksummed download assets.
2. Obtain successful main CI for that exact commit, integration review and actual
   candidate acceptance. A failed CI attempt cannot supply release artifacts.
3. Use **Release packages** manually on main with Publish unchecked to retain a
   validated download preview. It reuses the successful CI attempt; it does not
   rebuild or publish packages.
4. Hash the accepted candidate's `SHA256SUMS`, then create an annotated matching
   version tag at the accepted main commit with exactly one trailer:
   `Razinux-Candidate-SHA256: <64 lowercase hex characters>`. This binds all ten
   asset bytes to that acceptance. The tag workflow verifies the annotation and
   source, checks the complete downloaded set and rejects a different checksum
   manifest before any release creation. A later successful CI attempt cannot
   silently replace the accepted preview. A plain 0.x version publishes as a regular GitHub release. Manual publication is also possible from main or the matching tag after that exact version tag exists.

### Publish a reviewed acceptance record from GitHub Actions

`Publish accepted release` supports publishing an exact successful
main build from `packaging/accepted-release.json`. After reviewing the full
downloaded asset set, merge a record on `main` with the version tag, source
commit, CI run ID, attempt and SHA-256 of that candidate's `SHA256SUMS`.
Keep the accepted source at the tip of a release branch while the receipt
advances `main`. GitHub allows the workflow token to tag that branch head.

```json
{
  "tag": "v0.1.0-alpha.16",
  "source": "<40 lowercase hex characters>",
  "run_id": 123456789,
  "attempt": 1,
  "checksums_sha256": "<64 lowercase hex characters>"
}
```

The preview job has read access. It checks the recorded CI attempt, release
manifest, authored notes and every asset against the accepted source and
checksum, then retains that preview. The publication job rechecks the preview,
creates the annotated tag for the recorded source and uses the existing draft
publisher. To retry a transient job failure, rerun all jobs so the new attempt
retains its own preview. The original CLI and version-tag route remains available.

Publication refuses existing releases and drafts. Each run creates a draft with
a unique title. If GitHub reports a creation error, the run checks whether its
own empty draft exists for the exact tag and release channel. Once confirmed, it can
upload the accepted files and publish with the normal release title. A
failed upload leaves a draft for inspection; do not move a released tag or
replace its assets.

For 1.0 and later, the acceptance-record workflow checks candidates against their exact
source revision, checksum manifest and AppImage provenance. The approved
candidate must report both full Synapse compatibility and verified hardware
setting writes. The current assembler produces 0.x development packages.
Assembly at 1.0 requires verified acceptance of the full
[compatibility ledger](parity.md).

## Versioned package upgrade acceptance

The manual **Accept versioned package upgrade** workflow takes two successful
main CI run IDs, checks both complete checksummed candidates and requires the
newer run to match its own source. Parallel jobs use the accepted RPMs on
Fedora and rebuild both binary AUR recipes with their accepted Arch packages
on Arch. Each disposable container creates a demo workspace as an ordinary
user, stops the resident service, upgrades, reopens the newer desktop and
compares the saved generation and document hash. Removal must preserve the
post-reopen database and private workspace data.
The default path requires normal persistence. For an intentional private-format
break, `unsupported_old_workspace_schema` explicitly declares the old schema:
the newer service must report that exact unsupported schema, preserve the full
database byte for byte and leave no connected resident. Service and status exit
codes/stdout/stderr must match the measured refusal and absent endpoint exactly;
mixed diagnostics, crashes and permission errors are rejected. The upgraded RPM
must then create and reopen a fresh persistent workspace in a separate private
state directory. `expected_new_workspace_schema` independently declares the
required new schema (5 for alpha.10,4 for alpha.9); the observed SQLite schema must match.
Post-reopen receipts record the full database digest as well as schema,
generation and document digest. After removal, the refused old database must
match its original receipt byte for byte and the fresh database must match its
post-reopen receipt. Supported upgrades use their own post-reopen receipt for
the removal check, allowing legitimate SQLite layout changes during upgrade.
These observations are printed in the retained job log. Earlier version-pair
removal gates checked database-path existence and a separate sentinel; they did
not establish post-removal database byte identity. Current source uses
schema5; alpha.9 schema4, alpha.8 schema2 and earlier private schema3 are refused.
No migration is provided. [Alpha.8 → alpha.9 acceptance](https://github.com/jonasthim/razinux/actions/runs/48446725195)
passed the corrected gate, including observed schema4 and post-removal hashes.
The original old receipt remained private inside the container; printed results
are checks by the tested helper, not a separately exported before/after dataset.
This tests that particular version pair; it establishes no compatibility
promise before 1.0. No package is installed on the developer workstation.

## Optional AUR publication

Downloadable `razinux-bin` recipes are independent of an AUR registry listing.
No entry has been published. Prereleases never update AUR automatically.
The prepared **Publish accepted stable AUR recipe** workflow is an explicit
manual step on main after an accepted stable GitHub publication. It compares
the public checksums with the exact successful main CI attempt, checks full
parity provenance and verifies actual makepkg metadata in a credential-free job.
A fresh publishing runner independently downloads the accepted assets and checks
the validation receipt against the archive digest. It handles recipe files only
as data and pushes without force; it never runs makepkg or sources PKGBUILD.
Current prereleases fail its acceptance gate before AUR transport is used.

When a verified stable release is ready, configure an AUR account with a
dedicated SSH public key and these repository settings:

- Variable `AUR_USERNAME`: that account's name.
- Secret `AUR_SSH_PRIVATE_KEY`: its dedicated private key.
- Secret `AUR_KNOWN_HOSTS`: host entries checked against the official AUR SSH
  fingerprints through a trusted channel.

SSH requires those exact host entries. The recipe validator and publisher
create private working directories under `TMPDIR` when configured, or
`/tmp` by default. Keys live only in the publisher's temporary directory.
With no account configured, the AUR workflow is
skipped; GitHub releases and downloadable recipes continue to work. Real AUR
publication remains unaccepted until the account and accepted stable release
exist. This preparation does not establish Synapse parity or enable1.0.

Device access is part of installer integration, with no root GUI or daemon.
Existing OS permissions are reused when sufficient. Manual administrator rule
installation is a development/repair fallback. Current source removes the
portable installer's native-package prerequisite: explicit native, portable and
AppImage setup uses the same pinned running-helper stream, private administrator
staging and fixed operation. Native package hooks continue to install access
directly. Published alpha.7 is unchanged and retains the earlier portable
prerequisite. Policies must cover supported transports and whole device families
rather than a single model.

Maintainer requirement (2026-12-08): the installer must install the required device-access policy for Razinux. System packages perform this through their normal privileged installation step; portable/user-local installation must provide an explicit installer integration step when system policy is absent. Reuse an adequate installed policy and keep application processes unprivileged. Do not rely on an unrelated application having installed permission rules. Test policy files and installer actions against a staging root; do not mutate the development workstation's live permissions during automated tests.

Installer implementation checkpoint: `razinux-setup` supplies fixed policy staging
and administrator integration; `packaging/install.sh` stages the complete payload
or requests authenticated access setup before copying a user installation. Arch
VCS metadata and Debian configure/remove hooks install and refresh access. Staged
filesystem, CLI, override and package-hook tests do not alter host rules. Release
artifact generation, extraction and staged installation are verified; full native
package installation on target desktop sessions remains unverified. See
`packaging/README.md`.

The initial version is0.1.0-alpha.1, a foundation preview. `cargo run --locked --release -p razinux-dist` builds the locked release executables from a clean checkout and assembles Cargo-reported artifact paths; it accepts no external binary override. It validates executable versions and preserves existing output files. Portable contents are explicitly whitelisted; private analysis/vendor artifacts are excluded. Identical assembly inputs produce identical archives; this does not assert identical compiled binaries across different toolchains or OS packages. Dependency notices are collected offline from the resolved target crates and pinned upstream files, including font licences; missing texts or altered pins fail assembly. See [licence provenance](../packaging/licenses/README.md).

CI retains candidate artifacts for 14 days. The v0 tag workflow publishes
the exact accepted main build as a prerelease after verifying the manifest,
version, target and checksums. Stable publication uses the reviewed acceptance
record. A failed runtime or package check keeps a candidate unpublished. A
public defect is fixed in a new release with an explicit changelog.

CI checks native package generation and staging. Full package installation on target desktop sessions remains open. The published alpha.9 desktop defaults to cached Razer HID interface inventory and offers labelled samples through `--demo`. Older alpha.5 opens demonstration devices by default. `naga-status` remains a limited Naga Pro getter diagnostic. Physical settings controls remain in development. See [development progress](progress.md).

Release review gates include read-only pacman metadata/install-script validation, fakeroot VCS payload staging, collision-safe scratch cleanup, GitHub-safe download basenames (Debian control versions retain prerelease ordering), standard-library copyright notices from the actual compiler sysroot, and locked Cargo compilation before source provenance is assigned. These have explicit regression tests. Hosted artifact execution and actual target-desktop package installation remain distinct checks.

## Published foundation preview

[0.1.0-alpha.1](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.1) was published from `a44c457d6a9407f3e725a52b745adf44e212c0a5` after [CI 48182253728](https://github.com/jonasthim/razinux/actions/runs/48182253728) and [publication 48184080513](https://github.com/jonasthim/razinux/actions/runs/48184080513) passed. All five downloaded public assets match the accepted CI candidate byte for byte; outer and portable-payload checksums, executable versions, native smoke launch, package metadata and staged installer checks passed. The GUI uses demonstration data, and no hardware settings writes or full compatibility are claimed.

## Published device-pages preview

[0.1.0-alpha.2](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.2) was published from `d57781c58185104d0e6123be76eeae7f30fc4ea4` after [CI 48200204809](https://github.com/jonasthim/razinux/actions/runs/48200204809) and [publication 48201891204](https://github.com/jonasthim/razinux/actions/runs/48201891204) passed. All five public assets are byte-identical to the accepted exact-source candidate. Outer/inner checksums, executable versions, ordinary-user native launch, staged access installation and native package metadata passed acceptance. No host permissions or real device settings were changed by these checks.

This preview adds the mouse, keyboard and headset demonstration pages, including draft/preview/offline behaviour and explicit unmapped audio. It fixes shipped-window exit cleanup and all-key lighting accessibility state. Demonstration edits and saved-profile intent reset on exit; durable profiles/macros workflows remain in development. Alpha.1 stays available unchanged. Full target-desktop package installation, hardware controls and complete parity remain separate acceptance work.

## Published profiles and macros preview — 0.1.0-alpha.3

[0.1.0-alpha.3](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.3) was published from `06150b9d14756714ad5aae2e8636c5d6c900153d` after [exact-source CI48223545981](https://github.com/jonasthim/razinux/actions/runs/48223545981) and [publication48225003641](https://github.com/jonasthim/razinux/actions/runs/48225003641) passed. The fresh integration reviewer accepted all six Important and two Minor corrections at `8ebe5ab4f98da14a971eaac92c8fe08458d2d1a6`. Formatting, strict Clippy, locked builds, 301 local tests and ordinary-user native launch passed. All five public assets are byte-identical to the accepted CI candidate, with outer/inner checksums, frozen-source policy/hooks, package metadata and staged installation verified. No live permissions or hardware settings were changed.

This preview contains durable profile management, ordered app rules, bounded internal JSON transfer, macro editing and focused-window recording with demonstration playback. Global capture, system input output, resident switching and physical controls remain unfinished. Alpha.1 and alpha.2 stay unchanged. Catalogue, capture and subsequent work after the frozen release revision is unreleased. Full target-desktop package installation, native chooser interaction and verified full parity remain separate acceptance work.

## Workspace persistence

The development desktop saves workspace intent under `$XDG_STATE_HOME/razinux/workspace.sqlite3`, or `~/.local/state/razinux/workspace.sqlite3` when that variable is unset. It creates a private application directory and refuses symlinks or a directory with broader access. Saves run on a worker; draft acknowledgement and device application follow a successful transactional commit. Failed or stale writes preserve the existing document and pending edits. Unknown or unreadable schemas are reported and preserved without migration.

The desktop completes pending storage on exit. A normal close request waits for the operation; a failed commit keeps the window open to show its error. Smoke mode and test fixtures use memory or isolated temporary directories. The GUI still controls demonstration devices; persistent intent does not establish hardware support. This behaviour is included in alpha.3. The immutable alpha.2 release still resets saved demonstration intent on exit.


## Published tools preview — 0.1.0-alpha.4

Handoff step11 adds the honest support catalogue, local Settings preferences, bounded sample capture/local export and searchable destinations with staged lighting drafts. The fresh integration review accepted the capture-tail and README corrections at `d99a6394dba462d81bfbe52b6fbe72a06f063fa7`;14 independently repeated targeted tests passed. Local358-test, format, strict Clippy, locked build and ordinary-user native-smoke checks passed before version preparation. [Alpha.4](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.4) was published from `552d894d79dd2cbebb0b01d11d4dc0fe2003a97e` after [exact-source CI48237367362](https://github.com/jonasthim/razinux/actions/runs/48237367362) and [publication48238757367](https://github.com/jonasthim/razinux/actions/runs/48238757367) passed. All five public assets are byte-identical to the accepted candidate. Outer/inner hashes, manifest/version/toolchain/scope, dependency notices, executable versions, staged policy and package hooks against frozen source, Debian/Arch metadata and ordinary-user native launch passed. The downloaded public GUI also passed its isolated smoke test. No live policy or device settings were changed.

The GUI remains demonstration-backed; configured keyboard-colour projection does not establish animated Chroma synchronisation. Real daemon/IPC, hardware settings/readback/capture, global/resident behavior, vendor conformance, native chooser and target-desktop package acceptance remain required before 1.0. Published alpha.1–alpha.3 assets and tags stay unchanged.


## Published resident workspace preview — 0.1.0-alpha.5

This prerelease adds the private ordinary-user Rust service, kernel peer checks, bounded workspace transfer and the shipped nonblocking GUI connection. Saved intent survives normal window close and service restart; conflicts, missing acknowledgements, unreadable files and incorrect state-directory bindings remain explicit. A fresh integration review found no Critical or Important defects, and accepted the two status-wording corrections at `1328ca4f336a4f646728cfa3b61ca41cc6ae9d78` after17 targeted checks. The401-test local suite, strict Clippy, locked builds and native launch passed before version preparation.

[Alpha.5](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.5) was published from `f9a28fb2b97d06b2868a31e4a987339edf0d0a90` after [exact-source CI48251313344](https://github.com/jonasthim/razinux/actions/runs/48251313344) and [publication48252941643](https://github.com/jonasthim/razinux/actions/runs/48252941643) passed. The versioned401-test local suite, strict Clippy, locked builds and native launch passed. All five public assets match the accepted CI candidate byte for byte. Outer/inner hashes, versions/toolchain/scope, dependency notices, staged access policy and frozen hooks, Debian/Arch metadata and native launch passed acceptance. Both candidate and public extracted binaries passed normal GUI close/reopen, resident same-instance reuse and service restart with unchanged saved workspace generation/document. These checks used private temporary state and Xvfb; no live permissions or hardware settings were changed.

This is a persistence-service milestone; global input, foreground switching, real device controls, firmware, audio, vendor conformance and full1.0 acceptance remain open. No new dependency or backward adapter was added. Older prerelease tags and assets remain unchanged.


## Published native inventory preview — 0.1.0-alpha.6

[Alpha.6](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.6) was published from `3af6125a6c951294677a56a21d3e0844956250cf` after [exact-source CI48276895875](https://github.com/jonasthim/razinux/actions/runs/48276895875), attempt1, and [publication48279176811](https://github.com/jonasthim/razinux/actions/runs/48279176811) passed. The same integration reviewer accepted the correction pass at `6140059` after the original process/cache/discovery/storage findings and the display-test portability correction. Versioned format, strict Clippy, locked builds, 463 ordinary tests and the explicit GUI storage regression passed. The normal native GUI also passed private close/reopen, resident reuse and service restart with unchanged saved workspace generation/document.

All five downloaded public assets match the accepted CI candidate byte for byte. Acceptance covered outer/inner hashes, version/revision/toolchain/target, native-inventory plus explicit-demo provenance, 278 dependency notices and compiler standard-library copyright, executable dependencies, Debian/Arch metadata and payloads, frozen package hooks/access policy and staged installer output. Candidate and public extracted binaries both passed smoke without application storage artifacts, then normal GUI/helper close/reopen/resident reuse/restart with persisted intent unchanged. These checks used private XDG paths and Xvfb; no live permission changes or physical control queries/writes were performed.

The default UI now exposes reported interfaces without manufacturing physical device IDs, receiver children, capabilities or settings. New workspaces start empty, previous valid intent is preserved, and `--demo` retains sample controls. The metadata provider preserves unknown buses and absent names and propagates scan failures. Cache replacement, cancellation, single workspace-launch ownership and smoke storage isolation are covered by software regressions. Stop the old resident service with its installed CLI before upgrading; private IPC has no pre-1.0 compatibility adapter.

This remains a metadata/runtime preview. Physical controls, global input/playback, full vendor conformance, remaining families/features and target-desktop package installation remain open. No Rust physical setting write or full Synapse parity is claimed. Older tags/assets remain unchanged.

## Published packaging preview — 0.1.0-alpha.7

[Alpha.7](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.7)
was published from `bc8b3be2594ceb4e891e0e8384a515aa7c7afd99` after
[exact-source CI 48311774144](https://github.com/jonasthim/razinux/actions/runs/48311774144),
[versioned RPM upgrade 48314326668](https://github.com/jonasthim/razinux/actions/runs/48314326668)
and [non-publishing preview 48314327019](https://github.com/jonasthim/razinux/actions/runs/48314327019)
passed. [Publication 48314658797](https://github.com/jonasthim/razinux/actions/runs/48314658797)
reused those accepted CI bytes and published the immutable annotated version tag.

The ten assets contain portable, Debian, Arch, RPM and AppImage formats, a
checksum-pinned binary AUR recipe, complete runtime source/relink archive,
release metadata, authored notes and SHA256SUMS. All public downloads match the
accepted candidate byte for byte. Actual public AUR recipe source acquisition
and its SHA-256 verification passed with makepkg, without installing anything.
No AUR registry entry or credential was used.

The independent packaging review's three blocking findings were corrected:
elevation now pins and streams the running helper inode; publication validates
the exact complete asset/checksum set before draft creation; executable AUR
metadata validation runs on a different runner from the credentialed publisher.
Versioned local/CI checks passed 489 ordinary tests, strict Clippy and the four
explicit GUI/storage checks. Fedora DNF install/upgrade/remove preserved actual
saved workspace generation/document contents. Ubuntu administrator fixture
cancellation/success/deferred activation/retry and AppImage resident lifecycle
checks passed. The downloaded public AppImage also passed private Xvfb normal
close/reopen, independent daemon extraction, stop cleanup/restart and unchanged
saved intent, after granting the fresh download execute permission as documented.

Deferred minor review findings: generated .SRCINFO field order is semantically
equivalent rather than byte-identical to makepkg output; RPM hooks defer on a
non-socket udev control node while explicit Rust setup rejects it; the pinned
appimagetool continuous URL can disappear or change upstream (digest mismatch
fails closed). Real desktop FUSE mounting, a live polkit agent and live udev
activation remain unverified. These checks do not establish physical controls,
full Synapse parity or readiness for 1.0.


## Published installer and diagnostic preview — 0.1.0-alpha.8

[Alpha.8](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.8)
was published from `86f15d83a7e2a8a0aa5a36a361a1f4a8926fa121` after
[exact-source CI 48399218241](https://github.com/jonasthim/razinux/actions/runs/48399218241),
[alpha.7 → alpha.8 RPM upgrade 48402402713](https://github.com/jonasthim/razinux/actions/runs/48402402713)
and [non-publishing preview 48402429922](https://github.com/jonasthim/razinux/actions/runs/48402429922)
passed. [Publication 48403093645](https://github.com/jonasthim/razinux/actions/runs/48403093645)
validated the annotated acceptance tag and reused the accepted CI bytes.

The tag binds SHA256SUMS digest
`ff139b410ddd67820e0d1faa2d2108f24f497c0279aa38b7f91054b312829a2f`.
The publisher checks this before any release creation, after complete asset-set
and checksum validation. Tests reject a second self-consistent artifact set for
the same version/revision when its bytes differ from the accepted preview. Real
Git fixtures cover absent, lightweight, malformed, duplicate and wrong-source
acceptance tags. This corrected the integration review's blocking finding.
Release-note links use the immutable version tag so downloaded copies work too.

All ten public assets match both the accepted CI candidate and the non-publishing
preview byte for byte. Acceptance covered outer/inner hashes, versions/revision,
Rust 1.95/target/scope, 309 dependency notices and standard-library copyright,
ELF equality across all formats, frozen access policy and package hooks, RPM
headers/scripts, Debian/Arch metadata and actual makepkg recipe metadata. The
recipe's actual public source download matched the accepted native package;
no AUR registry entry or credential was used, and no host package was installed.

Versioned source checks passed 516 ordinary tests, strict Clippy, locked builds,
four GUI storage checks and isolated native smoke. Candidate and public
extracted GUI/AppImage builds passed private normal close/reopen, resident reuse,
independent daemon extraction, stop cleanup/restart and saved intent checks.
Disposable Fedora upgrade preserved the actual saved generation/document;
the removal check retained the database path and a separate sentinel without
checking the database's post-removal digest.
Ubuntu installer success/cancellation/deferred activation/retry passed.

## Published macro data and capture foundations — 0.1.0-alpha.9

[Alpha.9](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.9)
was published from `7137dedfbe994a8018a5a5ff214db5bf5c164b97` after
[exact-source CI48444458003](https://github.com/jonasthim/razinux/actions/runs/48444458003),
[Fedora upgrade48446725195](https://github.com/jonasthim/razinux/actions/runs/48446725195),
[nonpublishing preview48446740321](https://github.com/jonasthim/razinux/actions/runs/48446740321)
and [publication48447157018](https://github.com/jonasthim/razinux/actions/runs/48447157018)
passed. All ten public downloads match the accepted candidate and preview byte
for byte. The annotated tag binds SHA256SUMS digest
`3a9372427116d0c0595fa95a122f1627f01a7d20a81a0d31c000e40af7e12026`.
Older release tags and assets remain unchanged.

This preview includes distinct saved key namespaces, integer microsecond macro
intent with exact decimal millisecond editing, and the isolated Linux capture
adapter/worker. Raw input, frame boundaries, loss and process ownership have
their separately recorded Linux guest observations. These components do not
enable global recording, resident output, physical settings or native playback
conformance. Vendor behavior still requires pinned Razer REA/runtime evidence;
hardware and DSP equivalence remain independent acceptance work.

The versioned source passed 561 ordinary tests (0 failed/1 ignored), four
explicit native GUI checks, formatting, strict Clippy and locked builds.
Acceptance verified outer/inner hashes, versions/revision, 311 dependency
notices and standard-library copyright, identical executables in five formats,
frozen access policy/hooks/notes, RPM headers and Debian/Arch metadata. The
public binary AUR recipe downloaded and verified the actual published native
package. No AUR registry entry or credential was used.

Alpha.9 uses private schema4 and preserves unsupported schemas2/3 without
migration. The actual alpha.8 → alpha.9 Fedora run verified the exact schema2
failure, unchanged old data, fresh schema4 creation/reopen and both database
files after package removal. The new schema is checked against an independently
declared value. The tested checkpoint helper compares old bytes with the original
receipt and fresh bytes with its post-reopen receipt, printing schema/generation/
document/database hashes. The original old receipt was not separately exported
from the container; this is not an independent raw before/after dataset.
The fresh create and post-removal schema4 records have the same database digest:
`019464008c4a68c3113bbd131f78249fc44011a64e6fa18c9e22866e731f7943`.

Candidate and public extracted desktop/AppImage builds separately passed private
normal window close/reopen, resident reuse/restart and saved intent checks.
AppImage acceptance also checked independent daemon extraction and cleanup.
Those checks sent WM_DELETE_WINDOW to the owned window under private Xvfb;
Fedora's SIGTERM/wait check alone does not establish a normal window close.
No package was installed on the developer workstation, and no live permissions
or hardware settings were changed. Live desktop FUSE/polkit/udev remains open.

One fresh release review found two Important gaps in the upgrade gate: a
consistently wrong fresh schema could pass, and removal checked only path/
sentinel retention. One bounded RED→GREEN correction added the explicit schema
and database-byte checks, including tests against the actual post-removal stage.
No second review was requested.

A later CI attempt rejected three undersized zlib source responses. The release
uses the official GitHub asset with the original version/size/SHA unchanged;
local downloads from both origins were byte-identical. The rejected CI bodies
were not retained, so their exact cause is unproven. A separate local installer
test returned126 once; 100 diagnostic attempts did not reproduce it. Inert
executable creation now occurs in a waited child to avoid the known writable-
descriptor inheritance hazard, with fuller diagnostics and unchanged hook
assertions. This does not establish the cause of that exit126 failure.
The final exact-source CI and public acceptance passed afterward.

Full Task12/1.0, global source selection/permissions/admission, triggers, resident
output, remaining device families and physical/DSP acceptance remain open.

Alpha.8 ships standalone portable access setup and expanded read-only Naga
queries. It does not enable physical controls or GUI/resident playback. Other
hardware/firmware, stable identities, mode/writes/readback/persistence, real
polkit/FUSE/live udev and the full compatibility ledger remain open. No new
dependency or backward adapter was added during version preparation. Older
release tags and assets remain unchanged.


## Published Linux input frame recording — 0.1.0-alpha.10

[Alpha.10](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.10)
was published from `1276e1d3863c01e1e0fb0a254b16d9ebb9914a90` after
[exact-source CI48525413097](https://github.com/jonasthim/razinux/actions/runs/48525413097),
[nonpublishing preview48528402984](https://github.com/jonasthim/razinux/actions/runs/48528402984)
and [publication48530099164](https://github.com/jonasthim/razinux/actions/runs/48530099164)
passed. The annotated tag binds accepted checksum-manifest digest
`0faf2f00ebf26d21e61ab9ef1e9f3181ff472a40478f302ce6d992392507340a`.
All ten actual public downloads match candidate and preview bytes, including
notes,311 dependency notices and the runtime source/relink companion.

The versioned source passed700 ordinary tests, four explicit GUI checks,
formatting, strict Clippy and the locked build. Eight actual versioned native
CLI/service/worker cases passed against independently packed C events as UID1000;
root reconciled2645 sealed files and513 frozen Git blobs, timestamps, returned
frames, executed binaries and normal cleanup. This covers selected-source Linux
key/button/motion/wheel recording and unsaved draft transfer, not physical Razer
settings or vendor/DSP equivalence. The single implementation review/correction
pass and the later CI-exposed normal-workspace deadline regression remain
recorded; the final16MiB regression and all19 CI steps pass.

Portable, Debian, Arch, RPM and AppImage formats contain identical tested
executables. Actual candidate and public portable/AppImage normal window close,
reopen, resident reuse/restart, fresh schema5 and cleanup checks passed. The
actual downloaded source companion rebuilt and relinked with a changed FUSE
probe as UID1000 with build networking disabled; unchanged runtime source and
all11 private link inputs were checked. Public identical bytes inherit that
candidate relink result; the same rebuild was not repeated after publication.
The public AUR recipe fetched and verified the real Arch package in a fresh
credential-free cache. There is no AUR registry listing.

[Alpha.9 → alpha.10 upgrade48528199399](https://github.com/jonasthim/razinux/actions/runs/48528199399)
passed on disposable Fedora: exact schema4 refusal, rejected resident absence,
fresh observed schema5 close/reopen and post-removal database/document hashes.
The tested helper verifies old-byte preservation, but its original old receipt
was not independently exported. This is measured refusal/fresh-state behaviour,
not a backward compatibility promise or migration. Older tags/assets remain
unchanged.

The actual downloaded public CLI also completed a read-only NagaPro USB0090
query as an ordinary user, with firmware2.1 and mode0 unchanged. GUI global
recording/source consent, installer event-node access, multi-source and absolute
capture, system/resident playback, device settings, other families, Chroma,
app switching, pairing/firmware and hardware/DSP acceptance remain full1.0
requirements. No new dependency or backward adapter was added.

## Published native GUI recording and access — 0.1.0-alpha.11

[Alpha.11](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.11)
ships native GUI selected-source recording and installer-managed input-event
access from exact source `d7e21e0b671652d7a0ff00ce49503c45cafe404c`.
The immutable annotated tag binds checksum-manifest SHA-256
`cf762fcffca54849f31700526bb43136fcbca69745281801be967060d805867f`.
All ten public assets match the accepted candidate and nonpublishing preview
byte for byte; names, sizes and server digests also match.

743 workspace tests, formatting, strict Clippy and the build pass. All 19
mandatory [CI gates](https://github.com/jonasthim/razinux/actions/runs/48571868525),
the [preview](https://github.com/jonasthim/razinux/actions/runs/48575579878),
[upgrade/removal](https://github.com/jonasthim/razinux/actions/runs/48575587139)
and [publication](https://github.com/jonasthim/razinux/actions/runs/48576833545)
passed. Schema5/protocol8 are unchanged. The Fedora helper measured the same
schema5 database digest after reopen and removal; its original old receipt
remained inside the container and was not independently exported. This is a
version-pair check, not a pre1.0 compatibility promise.

Five package formats retain identical binaries, policy/hooks, exact authored
notes and 311 dependency notices. Candidate ordinary-user portable/native and
AppImage demo resident lifecycles passed; public execution evidence is reused
through actual byte identity, without claiming a second public GUI execution.
The fresh public AUR recipe actually fetched and verified the published Arch
package. It remains a downloadable recipe, not an AUR registry entry.

All 65 runtime-companion member contents/modes and the actual normalized AppImage
runtime prefix match the earlier independent offline source/relink proof. Recipe,
source manifest, build tools and changed-FUSE proof are unchanged. That proof is
reused for identical content. The new CI builder-image ID differs and was not
independently rebuilt or asserted identical; current CI covers its build.

The initial candidate's stale release-scope metadata and VCS fallback version
were corrected before publication, with regressions and full checks rerun. No
older release asset was changed. Actual physical GUI recording, active/inactive
seat ACLs, system playback, device settings/readback, other families, Chroma,
DSP, pairing, firmware and full parity remain unverified or unfinished.
[Release notes](releases/v0.1.0-alpha.11.md)

## Published window resizing and installed-session recovery — 0.1.0-alpha.12

[Alpha.12](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.12)
was published from `0d354a0a3a8d8a70ef29be2b52e9ce7506d9756c` with all ten
accepted assets. The immutable annotated tag binds checksum-manifest SHA-256
`482ce04450b5d844785aad38abdcb56d54fa75414a15cea0f845a71141a22868`.
All ten actual public downloads match candidate, preview and API hashes/sizes.
The fresh credential-free AUR recipe check started with an empty cache and
downloaded and verified the published 10,118,841-byte Arch package. No AUR
registry entry is published.

772 workspace tests pass (zero failed, two ignored), with formatting, strict
Clippy and build. All 19 mandatory gates and all 24 terminal steps in
[exact-source CI48596460864](https://github.com/jonasthim/razinux/actions/runs/48596460864)
succeeded. The [nonpublishing preview48599498934](https://github.com/jonasthim/razinux/actions/runs/48599498934)
and [Fedora alpha.11 → alpha.12 upgrade/removal48599504514](https://github.com/jonasthim/razinux/actions/runs/48599504514)
passed. Schema5/protocol8 are unchanged. The upgrade helper printed matching
post-reopen/removal database and document digests, generation1 and schema5;
its original old receipt was not independently exported. This is version-pair
acceptance, without a migration or pre1.0 compatibility promise.

The [tagged publisher48601547413](https://github.com/jonasthim/razinux/actions/runs/48601547413)
failed when GitHub returned HTTP 500 during release creation, after empty draft
`477023682` existed. The maintainer-authorised recovery completed that same draft
with the accepted ten assets, verified every API hash before publication, and
published it as a prerelease. It created no replacement release, moved no tag
and replaced no existing asset. The workflow remains failed; subsequent public
download acceptance verifies the completed release separately.

The custom frame now starts native resizing on every edge/corner, shows matching
cursors and keeps resize presses separate from title dragging and controls.
Fourteen private Xvfb/Fluxbox checks pass with normal cleanup. Default size remains
1280 × 800; the minimum is 1056 × 726, derived from the existing layout. Wayland
compositor acceptance remains unmeasured.

Rescan can retry a failed initial workspace load after explicit resident
replacement, subject to draft/recording/pending-operation guards. It never kills
the resident or resets state. Setup archives only two exact historical
installer-owned USB policy payloads without overwriting backups or unknown
overrides, accepts the observed native udev 262 control alias and handles the
actual sound-input topology during scoped refresh/removal.

All 65 normalized runtime-companion member contents/modes, the runtime prefix,
recipe, tools and source manifest match the prior independent offline
source/relink proof. Reuse is scoped to identical content. The new CI
builder-image ID differs and was not independently rebuilt or asserted
identical; current CI covers its build.

The separately repaired installed-alpha.11 environment retained its old schema4
state and historical rule backup, started the matching resident and showed Gear
devices as confirmed by the user. Local active-user access works for the eight
current Razer HID interfaces across two USB parents: Viper Mini `008a` has three
and Naga Pro `0090` has five. The UI still lists raw interfaces without grouping,
detected capabilities or physical controls. No inactive-seat revocation or
physical GUI recording acceptance follows from that local observation.

Naga DPI edit → Apply → verified readback is the next functional priority; current
work is static REA, read-only facts and capture preparation, without an
operational setter or changed setting. Viper Mini remains unmapped. System
playback, other device protocols, hardware settings/readback, Chroma, audio/DSP,
pairing, firmware and full parity remain open. No new dependency was added;
older tags/assets and the authored release notes are unchanged.
[Release notes and upgrade instructions](releases/v0.1.0-alpha.12.md#upgrading-and-private-data)

## Local Naga button readback preview — 0.1.0-alpha.15

The unpublished local preview was built from
`d2519d4e006c54b8073e90b289b1ff8a08582a2d`. Its complete ten-file set
passed the release checksum verifier. The portable, Arch, Debian, RPM and
AppImage payloads contain the same three executables. The release-generated
Arch binary recipe was also built and checked separately. A clean install
and removal passed, along with an alpha.12 upgrade that preserved the saved
workspace. [Preview release notes](releases/v0.1.0-alpha.15.md)

The local AppImage independently rebuilt its runtime offline from the
shipped source companion. The changed FUSE build linked only private
inputs and produced a different runtime from the same runtime source. An
ordinary-user X11 run checked GUI close and reopen, resident stop and
restart, extraction cleanup, and unchanged saved workspace. The portable
and AppImage installer checks covered approval, cancellation, deferred
activation and retry in disposable Ubuntu 24.04. A separate ordinary-user
launch mounted the AppImage through FUSE, opened its GUI and left no mount
behind. Live desktop authentication remains a separate check.

The AppImage's extract-and-run path also displayed five assignments from
the physical wired Naga Pro. The Base layer and Second layer requests
returned the same five assignments and mode. Configuration remains
read-only on physical devices. [Button evidence](research/naga-button-assignment.md#wired-desktop-readback)

Private evidence is under `alpha15-local-preview`. The Arch receipt
`acceptance.json` has SHA-256
`1bf03b57a362498b33987d54ec906bb2de0089c53322bf93858122c9f1b43ba0`.
The full asset and AppImage receipt `appimage-local/acceptance.json`
has SHA-256
`8cac478a7c2a4d926c64670b52e4480f4164baf19ba23839915a733135ed9d1e`.
GitHub publication still requires an accepted hosted build and the tagged
publisher.

## Published wired Naga Pro lighting readback — 0.1.0-alpha.16

[Alpha.16](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.16)
ships exact source `a8894e962ee3217253a4802838ff5cca0403581f`, built by
[main CI 48701866853](https://github.com/jonasthim/razinux/actions/runs/48701866853)
attempt 1. The accepted `SHA256SUMS` digest is
`7dffddf1b31d555d4b8c8114ce391e43f002375d95bbe7015a5bad817e300da5`.
The annotated version tag records that digest.

[Publication attempt 2](https://github.com/jonasthim/razinux/actions/runs/48704728253/attempts/2)
passed after a release source branch was added at the exact accepted commit.
GitHub refused the tag ref in attempt 1 after the acceptance receipt moved
`main` ahead of the source. The successful attempt retained the preview and
published those same bytes. Each of the ten public downloads matched the
accepted candidate digest and size. The downloadable AUR recipe fetched the
public Arch package into an empty credential-free source cache and verified
its checksum.

Installer checks passed in disposable Arch, Fedora and Ubuntu containers.
An alpha.12-to-alpha.16 Arch upgrade preserved the fixture workspace. The
packaged desktop read all three wired Naga Pro brightness regions in an
isolated Linux USB guest with no physical passthrough. The installed
physical device pages remain read-only.
[Release notes and upgrades](releases/v0.1.0-alpha.16.md)

## Published wired Naga Pro onboard profile readout — 0.1.0-alpha.17

[Alpha.17](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.17)
ships exact source `d0a08fee2a520157b41c311c862129d17c89888b`, built by
[main CI 48712242497](https://github.com/jonasthim/razinux/actions/runs/48712242497)
attempt 1. The annotated tag binds the accepted `SHA256SUMS` digest
`e018c03864126d84a497b28afd03e94254170ec4adf8ffe6332085c7a9ac0680`.
The [publication workflow](https://github.com/jonasthim/razinux/actions/runs/48714430864)
retained the preview and published the same ten files. Fresh public downloads
matched GitHub's displayed hashes and the exact hosted candidate. The
downloadable AUR recipe fetched and checked the Arch payload in an empty source
cache.

The rebuilt binary recipe passed installation, ordinary-user X11 launch and
removal on disposable Arch. The hosted Fedora and Ubuntu installer checks
passed. The packaged CLI replayed all eight captured getter exchanges in an
isolated Linux USB guest and showed count 1, capacity 5 and an incomplete ID
list. The earlier physical capture used the wired Naga Pro on firmware 2.1.
The packaged device pages remain read-only.
[Release notes and upgrades](releases/v0.1.0-alpha.17.md)

## Published on-board slots in the wired Naga Device tab — 0.1.0-alpha.18

[Alpha.18](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.18)
ships source `a9498fd7828dac71bfdab77c207728f0c21d88f2` from
[main CI 48717689795](https://github.com/jonasthim/razinux/actions/runs/48717689795)
attempt 1. Its annotated tag records the accepted `SHA256SUMS` digest
`2367added01a385b62a678213bf31cbbcb87449de5fa5d58183cde15f0326d47`.
All ten fresh downloads match that candidate and GitHub's published hashes.
[Publication workflow](https://github.com/jonasthim/razinux/actions/runs/48720313883)

The packaged Device tab reproduced eight getter exchanges from the wired Naga
Pro firmware 2.1 capture in an isolated Linux USB guest. It displayed 1 of 5
slots used and cleared the observation when opened again. The receiver fixture
sent zero on-board profile reports. The physical-device pages are read-only.

The downloadable binary AUR recipe fetched and checked the public Arch
package in an empty source cache. The rebuilt package installed, opened an
ordinary-user X11 window and uninstalled on disposable Arch. The hosted Fedora
and Ubuntu installer checks passed. The AUR registry listing is pending.
[Release notes and upgrades](releases/v0.1.0-alpha.18.md)

## Published wired Naga Pro battery readback — 0.1.0-alpha.19

[Alpha.19](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.19)
ships source `ff528db2934998e53ed83c90e4f4d8ce69ba3cd7` from
[main CI 48723299574](https://github.com/jonasthim/razinux/actions/runs/48723299574)
attempt 1. Its annotated tag records the accepted `SHA256SUMS` digest
`d727d2d9fac73b90afc4864accb39fe97cea6229d34f8865eb27b51784c6cdaf`.
All ten fresh downloads match that candidate and GitHub's published hashes.
[Publication workflow](https://github.com/jonasthim/razinux/actions/runs/48725330275)

In an isolated Linux USB guest, the packaged Device tab reproduced five
battery getters and eight on-board profile getters. It displayed 100% and
1 of 5 slots used together and cleared both values when reopened. The
battery-only receiver replay sent zero application reports.

A manual ordinary-user read from the packaged CLI on the wired Naga Pro
firmware 2.1 reported 100%, charging, a 60-second idle timeout and a 5%
low-battery threshold. The published device pages are read-only.

The downloadable binary AUR recipe fetched and checked the public Arch
package in an empty source cache. The rebuilt package installed, opened an
ordinary-user X11 window and uninstalled on disposable Arch. The hosted Fedora
and Ubuntu installer checks passed. The AUR registry listing is pending.
[Release notes and upgrades](releases/v0.1.0-alpha.19.md)


## Published resident upgrade recovery — 0.1.0-alpha.20

[Alpha.20](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.20)
ships source `19c30419db0c10ecaeed718adcf55648de14dfce` from
[main CI 48731298107](https://github.com/jonasthim/razinux/actions/runs/48731298107)
attempt 1. Its annotated tag records the accepted `SHA256SUMS` digest
`97029359bf973a04ed96e2ed8c11c9f59d1509226d07f88027837198cc9bf787`.
All ten public downloads match that candidate.
[Publication workflow](https://github.com/jonasthim/razinux/actions/runs/48734302435)

The exact portable GUI replaced an idle alpha.12 helper in a private X11
session and preserved the workspace generation, profiles and macros. A busy
helper and a different workspace remained in use. The upgrade replay receipt
has SHA-256 `6c0b2e8f20c429ffd72212a786a223856b150072ebefc7cd445e090117f18dfe`.

The packaged desktop reproduced five wired battery and eight on-board
profile getters in an isolated Linux USB guest. The checksum-pinned binary
AUR recipe fetched and verified the Arch package from an empty source cache.
It installed, opened an ordinary-user X11 window and uninstalled on disposable
Arch. The AUR registry listing is pending.
[Release notes and upgrades](releases/v0.1.0-alpha.20.md)

## Published Viper Mini and Naga Pro receiver readouts — 0.1.0-alpha.21

[Alpha.21](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.21)
ships source `4a2ef746d258e536ba4f6efe27de1424aece8a96` from
[main CI 48743871415](https://github.com/jonasthim/razinux/actions/runs/48743871415)
attempt 1. Its annotated tag records the accepted `SHA256SUMS` digest
`85818789fc6b99794d71c3bce40776b8c7a1439e8af72e5318e61e91c6c9f2df`.
All ten public downloads match that candidate.
[Publication workflow](https://github.com/jonasthim/razinux/actions/runs/48746117068)

Six isolated Linux USB guest replays verified the packaged readouts. The
Viper Mini showed the observed sensitivity stages, device-wide polling and
logo brightness. The active Naga receiver showed battery, stored idle
timeout and low-battery threshold, five top-button assignments and the
stored profile 1 polling rate. The captured mouse returned the same reports
for both button-layer requests. Physical edits remain in development.

The exact packaged desktop replaced an idle published alpha.19 helper in a
private X11 session. The busy, different-workspace and other-location cases
preserved the saved workspace. The replay receipt has SHA-256
`a2ead1cfbd526fb401f58f19482a3127faabab9f632d34755bd5d9f3cddb4954`.
On disposable Arch, the rebuilt binary AUR package installed, opened an
ordinary-user X11 window and uninstalled. The public recipe fetched and
verified the released package from an empty source cache.
[Release notes and upgrades](releases/v0.1.0-alpha.21.md)


## Published Naga Pro side buttons and receiver status — 0.1.0-alpha.22

[Alpha.22](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.22)
reads the six side assignments on the wired Naga Pro with the measured
six-button plate and firmware 2.1. Gear places an inactive dongle under USB
receivers. A cabled mouse remains configurable through its own connection.
Assignment edits, other sideplates and association across two active
connections remain in development.

Source `97db9aa782fdd58e799129aa680633389d904f73` passed
[main CI](https://github.com/jonasthim/razinux/actions/runs/48751547953). All ten
public files match the accepted artifact bytes. Six Linux USB guest replays
preserved the previous receiver and Viper Mini readouts. The exact AUR recipe
built and installed in a clean Arch container, opened the desktop and removed
cleanly. The ordinary-user desktop also recovered an idle published alpha.21
helper with the same workspace.
[Publication run](https://github.com/jonasthim/razinux/actions/runs/48754509481)

[Release notes and upgrades](releases/v0.1.0-alpha.22.md) ·
[Wired sideplate measurements](research/naga-button-assignment.md#wired-six-button-sideplate) ·
[Receiver status](research/naga-connection-identity.md#gear-presentation)


## Published Naga Pro twelve-button sideplate — 0.1.0-alpha.23

[Alpha.23](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.23)
reads the twelve side-button assignments on the cabled Naga Pro with firmware
2.1 and the twelve-button plate. The Device page shows the reported firmware
after battery or on-board slot reads. Side-button editing, wireless plate
readback and the two-button plate remain in development.
[Release notes and upgrades](releases/v0.1.0-alpha.23.md)

Source `7d4e02cbcf53acbeac39c0ec4d0ac99f2e1ea1e4` passed main CI on attempt 2.
The first attempt's artifact upload failed after the package checks passed.
The accepted and published `SHA256SUMS` digest is
`e5f1126f55c8eb160d27944db218d60ff232a2e5de3046e4db3091dc7a0e9cf2`.
All ten fresh downloads match that candidate byte for byte. The public AUR
recipe fetched and verified the released Arch package.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48765153298) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48772307104)

The packaged CLI and isolated X11 window verified the twelve-button read on the
physical mouse. The first desktop attempt returned a correlation error. The
read-only CLI check and a fresh desktop run both succeeded. The cause of the
initial mismatched reply remains unknown. The upgrade replay verified idle,
busy and different-workspace alpha.22 residents with their saved data intact.
Six USB guest cases preserved the receiver and Viper Mini readouts. The rebuilt
binary AUR package installed, opened an ordinary-user X11 window and removed
cleanly in a disposable Arch environment.
[Wired sideplate measurements](research/naga-button-assignment.md#wired-twelve-button-sideplate)

## Published Naga Pro receiver readouts — 0.1.0-alpha.24

[Alpha.24](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.24)
reads the five mapped top buttons, all twelve side assignments and stored
brightness through a linked Naga Pro receiver with firmware 2.1 and the
twelve-button plate. The wired Lighting page also covers that plate. Gear
groups inactive receivers under **USB receivers**. The update can recover an
idle alpha.23 resident that owns the expected workspace.
[Release notes and upgrades](releases/v0.1.0-alpha.24.md)

Main CI built source `14e077c516ac3f587fb7100ecf40dee61181ef96`.
The accepted `SHA256SUMS` digest is
`c60e01428fa9aca844749d553670873fba404460f4055931de978b23cee35508`.
GitHub lists the accepted size and SHA-256 digest for all ten published
files. The rebuilt Arch recipe installed the package, opened an
ordinary-user X11 window and removed cleanly in a disposable Arch environment.
The retry used repository-verified cached dependencies after the initial
mirror timed out.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48777781298) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48781441101)

The source-built Rust CLI and desktop read assignments and brightness on the
physical receiver. The packaged desktop and isolated worker replayed all 74
captured report exchanges in a Linux USB guest. The release upgrade test
preserved the saved workspace with idle, busy and different-workspace
alpha.23 residents.
[Wireless button measurements](research/naga-button-assignment.md#twelve-button-sideplate-through-the-usb-receiver) ·
[Wireless lighting measurements](research/naga-lighting.md#brightness-through-the-usb-receiver)

## Published device catalogue and one-shot macros — 0.1.0-alpha.25

The **Devices** page lists 297 models and works with the device service
offline. The CLI runs a saved one-shot Linux macro in the focused window.
The service requests a fresh permission grant on KDE Wayland.
[Release notes and upgrades](releases/v0.1.0-alpha.25.md) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.25)

Main CI built source `b6e9f3529293ebfe6621b630e1831bfadf9cbf04`. The
accepted `SHA256SUMS` digest is
`a8c9688fc22289c01250ebb4544e23b5f981ad47f4f60d5695666b70978dbeb9`.
All ten public downloads match the accepted files. The public AUR recipe
verified the released package with `makepkg --verifysource`. That package
installed, opened an ordinary-user X11 window and removed in disposable Arch.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48785162604) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48787603749)

The exact packaged worker passed the four private KDE Wayland playback cases.
The packaged desktop replayed 74 captured Naga Pro receiver exchanges in a
Linux USB guest. The upgrade replay handled idle, busy and different-workspace
alpha.24 residents and preserved the saved workspace.
[Playback evidence](research/linux-output-bounds.md#resident-wayland-macro-playback) ·
[Receiver evidence](research/naga-button-assignment.md#twelve-button-sideplate-through-the-usb-receiver)

## Published desktop macro test — 0.1.0-alpha.26

**Macros → Test** runs a saved macro with Linux input steps once.
The three-second delay gives the user time to focus the target app.
**Stop test**, navigation and window close request cancellation.
[Release notes](releases/v0.1.0-alpha.26.md) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.26)

Main CI built source `eff1f44be9a27164ecea49cc0f9c703462c2936c`. The
accepted `SHA256SUMS` digest is
`8a4c47b8f75ff3292ff97a2cb5c678a33d52579d36354f665e576b3c23e54eac`.
All ten public downloads match the accepted files. The public binary AUR
recipe verified the released Arch package with `makepkg --verifysource`.
The package installed, opened an ordinary-user X11 window and removed in
disposable Arch.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48789332960) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48791862377)

The exact packaged desktop and resident passed ten KDE Wayland playback
cases, including a run through the published alpha.25 resident in the same
workspace. The receiver regression replayed 74 Naga Pro exchanges in a
Linux USB guest.
[Desktop playback evidence](research/linux-output-bounds.md#desktop-macro-test)

## Published Naga Pro sideplate refresh — 0.1.0-alpha.27

While **Buttons** has focus after the first read, the desktop checks the
plate every five seconds. It refreshes assignments when a supported plate
changes. An unchanged plate preserves the rows and their scroll position.
[Release notes](releases/v0.1.0-alpha.27.md) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.27)

Main CI built source `2a6f8bd6a4997c8d24be6d865b86f09fe5220b6f`. The accepted
`SHA256SUMS` digest is
`201965b25d6892a4a1c2c8a79d103cb6ee85cb4d2c6d3ecc3da774d9987789b9`.
All ten fresh public downloads match the accepted files. The staged binary
AUR package installed, opened an ordinary-user X11 window and removed in
disposable Arch.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48802807627) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48806784150)

The packaged 1280 × 800 X11 desktop preserved the six-button readout through
an unchanged plate check on the cabled Naga Pro with firmware 2.1. A separate
run retired an idle alpha.26 resident in a private workspace. The exact
packaged resident replayed 119 exchanges in a disposable Linux USB guest,
including a simulated twelve-to-six plate transition.

- Physical read and upgrade receipt SHA-256 `d048ff5990c822e58a306915d71e2e06cf4955056a82c5ced95fe9f189395790`
- Physical background probe receipt SHA-256 `0d0c77b4364368bda45247920b43bf6d4e172eb18649d165f504f8ab3f53030a`
- Linux USB replay receipt SHA-256 `cad8c21d20faf616d6411c8935fa33ef1d7f95487cda61d4d74061eb51c6c710`

## Published desktop login and Naga Pro power readback — 0.1.0-alpha.28

**Settings → Start Razinux when I log in** registers a per-user XDG autostart
entry. **Performance → Read power settings** shows the stored sleep timeout
and low-battery threshold for the measured, cabled Naga Pro. The release
keeps button assignment and power settings read-only.
[Release notes](releases/v0.1.0-alpha.28.md) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.28)

Main CI built `818263705911fe45c86ba376c3fd3076c2034e3c`. The accepted
`SHA256SUMS` digest is
`98c4c9e4777f52b380a3f78828e77250b035f4aa054aaf73e4c1e89c7362fb66`.
All ten public downloads matched the accepted build. The binary AUR recipe
staged the verified payload and the resulting package passed installation,
ordinary-user X11 launch and removal in disposable Arch.
[Main CI](https://github.com/jonasthim/razinux/actions/runs/48821512284) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48825986528)

The exact portable and AppImage builds passed login opt-in, systemd desktop
entry generation, GIO relaunch and opt-out on private X11. The native desktop
read 60 seconds and 5% from the real, cabled `1532:008f` Naga Pro with firmware
2.1. A separate disposable Linux USB replay used the release resident and
matched 119 request and reply pairs through a simulated sideplate change.

- Portable login receipt SHA-256 `20c8b70dce9bf215fdef78185d480ae1b914e47a13a0069cc8bcfe6cdd7b2857`
- AppImage login receipt SHA-256 `cf2342fdb8e41e0b01deb5f65381208957d1bc5974b044a931cc52e2767fd065`
- Physical wired power read receipt SHA-256 `7b0a952d7812d60edbd18778c9ee5bdbea308bb47a569c53e9e07f2f2d1e6d07`
- Simulated sideplate transition receipt SHA-256 `0c8c045b504a49002b758d39c428e3b15d33496269eb489358a2bd2d985b8153`

## Published tray, resident restart and X11 profile preview — 0.1.0-alpha.29

Main CI built the portable archive, native packages, AppImage and binary
AUR recipe from commit `24fa8bf20980a700827267a612381a9e0b908691`. All ten
published files match the accepted assets.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/48906338015) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.29) ·
[Release notes](releases/v0.1.0-alpha.29.md)

Private desktop tests replaced the published alpha.28 resident without changing
its saved workspace. A competing client held the resident open until it
disconnected. The AppImage recovered from an absent resident. The tray reopened
the window on X11 and KDE Wayland, and X11 profile lookup recovered after Fluxbox
restarted. A clean Arch container installed, launched and removed the package
built by the AUR recipe. Physical device settings remain read-only.

- Accepted `SHA256SUMS` SHA-256 `b8814b27859d3a41e1a0be072b907937ba0ffddba5587cd0890d005be0baad55`
- X11 desktop receipt SHA-256 `c4653d66b3ff446039e0531df6ffa5c4b82494f06bf77d4c83f33553b6ed539b`
- Resident upgrade receipt SHA-256 `1a40aefd4051654ebd813b36ed0686f366fb6ba34a3ec3c0afc41d1b39ad2ffc`
- AppImage restart receipt SHA-256 `bd843db3c67ae197072cf9ff88545ecf452d5c7e036535ecfdfeab5deb7c514f`

## Published wired Naga Pro effects and X11 window picker — 0.1.0-alpha.30

Main CI built the exact portable archive, native packages, AppImage and
binary AUR recipe at `f3e37a6b486c9c3be4d9cc1dce07b6c09b81b591`. All ten
public downloads matched the accepted build. The public AUR recipe fetched
and verified the advertised Arch package in a clean source directory.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/48957671034) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48959522461) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.30) ·
[Release notes](releases/v0.1.0-alpha.30.md)

The packaged desktop showed measured wired Naga effect replies from a
fixture resident at 1280 × 800. The exact packaged resident replayed all
18 measured report pairs in an isolated Linux USB guest. A changed mode
stopped the read after 16 pairs, and the receiver request sent none.
A separate X11 run picked window content and decorations, saved the
observed class and released input on Escape and close.

The portable build replaced an idle protocol 16 alpha.29 resident and
preserved the saved workspace. The AppImage restarted the resident and
recovered from its absence. The binary AUR recipe built a package that
installed, opened an ordinary-user X11 window and removed cleanly in
disposable Arch. Physical settings writes remain unverified.

- Accepted `SHA256SUMS` SHA-256 `094813c23ec8a392d6b38bd54c778803d1d22958db4ccf56b221a23d39395c60`
- Lighting desktop receipt SHA-256 `3be0123d8e711077184b50d03bc082d61788b067c5d9bbb4a76655903dd7927c`
- X11 window picker receipt SHA-256 `d727d247d8f0bc18440d5552989b8d8dc9b46d5ac9a7e33a1aca54197481bb32`
- Portable upgrade receipt SHA-256 `c49d43d36f6363f6132999dab583681eee75e627cd7afba91d8c84fb7bb0bda3`
- AppImage restart receipt SHA-256 `17db672f492e3c08ed5489cdee1ea8aa790668c54b4024332d8eb33df98250ca`
- Public AUR source verification log SHA-256 `723a3f731fb8a685356d9edd5aa0f2a4fe9bafe6f2d5f581074caf451d7bef0c`

## Published wired Naga Pro proximity sensor — 0.1.0-alpha.31

Main CI built the exact portable archive, native packages, AppImage and
binary AUR recipe at `ab5301dab61f7765d26ccfe7af27ce136950688c`. All ten
public downloads matched the accepted build. In a clean source directory,
the public AUR recipe fetched and verified its advertised Arch package.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/48961283475) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/48963006398) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.31) ·
[Release notes](releases/v0.1.0-alpha.31.md)

The exact packaged desktop and resident, in a private 1280 × 800 X11
session, read sensor ID 4, raw state 0 and eight zero configuration bytes
from the wired Naga Pro. The packaged CLI reported the same values. The
isolated Linux USB replay completed six report pairs in the normal case,
discarded the result after a mode change, stopped after four pairs on a
wrong selector and sent zero reports on the receiver path.

The binary AUR recipe built a package that installed, opened an
ordinary-user X11 window and removed cleanly in disposable Arch. The
release retains read-only physical settings. Wireless sensor reads and
Smart Tracking adjustment remain unverified.

- Accepted `SHA256SUMS` SHA-256 `7e51145581e1be1932d46e78bd81370729a50465c1f084a1bac4754ac052e6ed`
- Physical desktop receipt SHA-256 `24d910f315ada1a8aabe0492562c5274fd364693a9027f25854c45375dd1241c`
- Physical CLI receipt SHA-256 `19d655f03d281d4525891610f6a75657863631296977fe8132f0f44c20dbc3b7`
- Public AUR source verification log SHA-256 `85fea2ee66f82832811864b97cc9b2d82a40ea4aa48d74da66b59542ad3dfce6`

## Published BlackShark playback EQ — 0.1.0-alpha.32

The tag points to exact main commit `efc78b12063830908be168c8a4a48b3d077c273e`.
All ten public downloads matched the accepted CI build and the
non-publishing preview. The portable, Debian, Arch, RPM, AppImage and
rebuilt binary AUR payloads contained the same loadable stereo EQ library.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49006444347) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49008655276) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49009265214) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.32) ·
[Release notes](releases/v0.1.0-alpha.32.md)

The public AUR recipe downloaded its advertised Arch package and passed
source verification. The rebuilt package installed with its dependencies
in disposable Arch, reported the version and EQ help as an ordinary user,
and removed its binaries and EQ library on uninstall.

The staged portable installation, rebuilt AUR package and extracted AppImage
each reproduced 3,584 aligned Windows samples per channel at 48 kHz on a
private PipeWire graph. A fixed stereo monitor verified the channel links
before and after each capture. All three builds restored the original
route after normal and abrupt process exit. Removing the selected sink
removed its EQ nodes and preserved the unrelated playback stream.

The public AppImage also matched the audio when started with
`--appimage-extract-and-run`. Sending SIGTERM only to that outer wrapper
left the EQ child and its links alive. For foreground EQ with this release,
extract the AppImage with `--appimage-extract` and run the CLI through
`./squashfs-root/AppRun --razinux-cli`.

The release command applies playback EQ to one explicitly selected
stereo sink. The headset Audio page, physical audio output and physical
settings writes still require acceptance.

- Accepted `SHA256SUMS` SHA-256 `53e6ca7b956684f569dcb15c3409ac4c841cb3764b12d802d721ddc10fcff7bf`
- Packaged stereo EQ library SHA-256 `ff82ff5222c033ece0c5fbfe7d0eed015652f46a253af0f0ed564df05a5747e4`
- Expected aligned capture SHA-256 `a6105f2de1320f21249e15d03ca2c30502a541dcc7011e81a8815274889f59c1`

## Published playback routing and Naga connection diagnostics — 0.1.0-alpha.33

The release tag points to exact main commit `69b2bae5827d9c5c5fa8f5afe7fedfcd8922b68d`. All ten
public downloads matched the accepted CI build and the non-publishing
preview. The portable, Debian, Arch, RPM, AppImage and rebuilt binary
AUR payloads contained the same stereo EQ library.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49019617167) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49021769122) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49022002967) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.33) ·
[Release notes](releases/v0.1.0-alpha.33.md)

The staged portable installation, rebuilt AUR package and AppImage
launcher reproduced 3,584 aligned Windows samples per channel at 48 kHz on
isolated PipeWire graphs. The activated Linux listener trial reused the
socket and sink serial across a graph restart. The previous graph cookie
was rejected, and the old route exited. The packaged Naga diagnostic
reported the idle receiver on the attached wired-and-receiver setup.

The desktop Audio page, physical audio output, live Naga connection
grouping and physical remapping remain in development.

- Accepted `SHA256SUMS` SHA-256 `5a417dc418ba4bccd20863355368e9d57aa20d46cff33c8bb6da0b81d5d3036d`
- Expected aligned capture SHA-256 `a6105f2de1320f21249e15d03ca2c30502a541dcc7011e81a8815274889f59c1`

## Published Naga Pro grouping and readback — 0.1.0-alpha.34

The release tag points to exact main commit
`13ea4fb3cec7480e92fb1c59f714f1db98dc37b0`. All ten public downloads matched the
accepted main build and the non-publishing preview. The portable, Debian,
Arch, RPM, AppImage and rebuilt binary AUR payloads contained the same
stereo EQ plug-in.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49030977327) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49032574018) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49033242105) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.34) ·
[Release notes](releases/v0.1.0-alpha.34.md)

The packaged Naga Pro desktop read the wired mouse's numbered button
assignments and on-board profile IDs. The packaged CLI reported one
occupied profile, capacity five and an idle receiver. An active cable and
receiver pair was exercised separately with a simulated device.

The installed portable, binary AUR and AppImage builds reproduced 3,584
aligned Windows samples per channel at 48 kHz on isolated PipeWire graphs.
When the graph disconnected, the native EQ worker exited cleanly and a
stale graph cookie was refused after restarting the activated listener.
Physical remapping, profile selection and audio output remain in
development.

- Accepted `SHA256SUMS` SHA-256 `a7a5b1e86bc3425572161f23e76fd1500e6cf55372360d8988444b40f08baf0a`
- Expected aligned capture SHA-256 `a6105f2de1320f21249e15d03ca2c30502a541dcc7011e81a8815274889f59c1`

## Published resident profiles and receiver readback — 0.1.0-alpha.35

The annotated tag points to exact main commit
`f56eba6a28bef7cddf4972a2e2b393740771767b`. All ten public downloads
matched the accepted main build and the non-publishing preview. The
portable, Debian, Arch, RPM, AppImage and rebuilt binary AUR payloads
contained the same stereo EQ plug-in.
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49041472702) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49043440283) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49043567551) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.35) ·
[Release notes](releases/v0.1.0-alpha.35.md)

The exact portable GUI and resident agreed on X11 profile selections across
foreground changes and a window manager restart. The resident kept observing
after the GUI closed. The extracted AppImage's resident EQ reproduced all
3,584 aligned Windows reference frames per channel at 48 kHz on a private
PipeWire graph. The linked-receiver on-board readout passed replay of captured
reports. A new live receiver run, physical profile application and physical
headset output remain open.

- Accepted `SHA256SUMS` SHA-256 `4c7be68b31bf7fce257127b140f99ed0838249084d62e0ca30ef6e1f48d150de`
- Packaged X11 receipt SHA-256 `ad27c69a21fb357a18a2cb54ca4520c8cfc170859b16078309e9a1fb5299acad`
- AppImage resident EQ receipt SHA-256 `b02ff7b86bc57cf9a26ca6ebdc62e266613020290203d8fcdda06a2bb22b22c4`

## Published Synapse 4 wired profile import — 0.1.0-alpha.36

**Profiles → Import** previews and saves eligible wired Naga Pro DPI stages,
active stage and polling rate from a Synapse 4 export. Import uses the active
Razinux profile as a template. The portable package passed the isolated X11
import into a local workspace with devices disabled. Applying the imported
settings to hardware and importing macro actions remain in development for
this release.

The release also retains the requested 31-band curve when starting resident
EQ. The AppImage passed the comparison against the reference capture on an
isolated PipeWire graph. Physical headset output and desktop EQ editing
remain open.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.36) ·
[Release notes](releases/v0.1.0-alpha.36.md)

## Published Synapse 4 macro import and Naga Pro macro links — 0.1.0-alpha.37

The portable, Debian, Arch, RPM, AppImage and AUR recipe downloads come from
the accepted main build at `cfa46bcf7d0dcfbd82a0bbb379f90b09138279b6`.
All ten public downloads matched the accepted build byte for byte. The
downloadable AUR recipe also fetched and verified the published Arch
package. The alpha.36 to alpha.37 Fedora package upgrade and removal
passed with the workspace retained.

At 1280 × 800 on isolated X11, the packaged desktop imported a wired
Naga Pro profile and saved macro links using a local template. The same
assignments appeared after reopening the workspace. An active alpha.36
resident kept its equaliser route. Once idle, the old resident retired and
the packaged desktop reopened its workspace. The extracted AppImage also
passed the resident equaliser comparison on an isolated PipeWire graph.
Physical profile application, macro triggering on the mouse and physical
button remapping remain in development.

- Accepted `SHA256SUMS` SHA-256 `f741f28dc07fc0fb162bb317d489df7fb6f84a11ad364b38210fb49faa18deac`
- Packaged X11 receipt SHA-256 `7c1a99eafa7ca1599d44cc32d0521d01365e06f0b646557ec7089ac55f0ebf59`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.37) ·
[Release notes](releases/v0.1.0-alpha.37.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49059604708) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49061595638) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49061719441)

## Published wired Naga Pro profile assignment and readback — 0.1.0-alpha.38

The portable, Debian, Arch, RPM, AppImage and AUR recipe downloads come from
the accepted main build at `b1cb9e913f21e24b39a1cf3b54924e884f2259e7`.
All ten public downloads matched the accepted build byte for byte. The
downloadable AUR recipe fetched and verified the published Arch package.
The alpha.37 to alpha.38 upgrade and removal passed on disposable Fedora.

At 1280 × 800 on isolated X11, the packaged desktop opened the workspace
from an idle alpha.37 resident. It preserved an existing macro, imported a
wired Naga Pro profile without a template, and kept all four imported macro
links after reopening. The extracted AppImage passed the resident equaliser
comparison on an isolated PipeWire graph. Physical DPI writes and button
remapping remain in development.

- Accepted `SHA256SUMS` SHA-256 `d80ffca7fe20214753243c4bafe6f0bddabdd1b28908bf3c4b4cf73d35c54660`
- Packaged X11 receipt SHA-256 `47b70f3126464ac5024e94cd3c3ce72a8da2bbb0c77a295778d0703cd831052e`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.38) ·
[Release notes](releases/v0.1.0-alpha.38.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49065052182) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49066946023) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49067057122)

## Published saved Naga Pro button-to-key assignments — 0.1.0-alpha.39

All ten public downloads matched the accepted build at
`a668049712aaa40351f9ed784446d80bbc447e95` byte for byte. The downloadable
AUR recipe independently fetched and verified the published Arch package.
The alpha.38 to alpha.39 Fedora upgrade and removal preserved the workspace.

The exact packaged import produced the same nine assignments in the
portable, staged, Debian, Arch, RPM, rebuilt AUR and AppImage builds.
At 1280 × 800 on isolated X11, the desktop replaced an idle alpha.38
resident, preserved an existing macro and reopened the saved assignments
after restart. The extracted AppImage reproduced 3,584 aligned Windows
reference EQ frames per channel on an isolated PipeWire graph.
Physical profile Apply and button remapping remain in development.

- Accepted `SHA256SUMS` SHA-256 `5c2809707f5e69bf56cbdeabc10a7ec2349ca328113b2ed8f9055cf40f69686a`
- Packaged X11 receipt SHA-256 `c30094b227cb5f7027e7bcbd730b5a4249907a10f83cd315e5dab1dda51fc3fa`
- AppImage EQ receipt SHA-256 `cce01eb7df9512412dfcaed65def90f62b23cfecafe708675f8700b94293a634`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.39) ·
[Release notes](releases/v0.1.0-alpha.39.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49091020251) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49092985589) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49092982742) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49093257161)

## Published Huntsman V3 Pro actuation inspection — 0.1.0-alpha.40

The CLI command `razinux inspect-synapse4 PATH --huntsman-actuation`
shows saved Huntsman V3 Pro keys, layers and raw threshold values from
supported Synapse 4 exports. The seven package checks matched the complete
reference report, rejected a checksum-damaged profile independently of the
good record, and rejected another product. All seven produced the same
nine Naga Pro import assignments.

All ten public downloads matched the accepted build at
`1061bc7dbcefc5e1c4d620f2344e5618e819016b` byte for byte. The public
binary recipe downloaded the matching Arch package in an empty source cache.
The Fedora upgrade from alpha.39 and subsequent removal preserved the
saved workspace. Physical keyboard Apply and Naga Pro remapping remain
in development.

- Accepted `SHA256SUMS` SHA-256 `98ea9df7a03f071f554590c6d5e69eedd0b19e74898e2ed7f6def3a42bb06f87`
- Public asset verification receipt SHA-256 `c1cf7fab793e2f443a5647f5dd45addd53f487b911b2b0ad79676e2485839f26`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.40) ·
[Release notes](releases/v0.1.0-alpha.40.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49098177333) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49100819253) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49100817141) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49101157831)

## Published Naga Pro modifier chord import — 0.1.0-alpha.41

The desktop and CLI preserve supported Naga Pro chords from Synapse 4
exports, including modifier order and left/right identity. The seven
package checks matched the import and Huntsman V3 Pro inspection reports.
At 1280 × 800 on isolated X11, the desktop replaced an idle alpha.40
resident, preserved an existing macro and reopened the saved chords
after a restart.

All ten public downloads matched the accepted build at
`981a7c550a5bdd8e7dc5e30b0d1dab7019c10c48` byte for byte. The public
binary recipe verified the matching Arch package in an empty source cache.
The Fedora upgrade from alpha.40 and subsequent removal preserved the
saved workspace. Physical button remapping remains in development.

- Accepted `SHA256SUMS` SHA-256 `c3dc9ed289d0f9d5ebc9721623a00d0c8c84d1f59a7b919e4d4c75747a232e93`
- Packaged X11 receipt SHA-256 `9e37156e5e51f3517e213deeffdb132d6d9b1ea020f0a20ec325e85919f0a426`
- Public asset verification receipt SHA-256 `320a4b0eb440442c799cd80df8ab96d4551ec8a8aedb947ed7205b9f3cd9ebf6`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.41) ·
[Release notes](releases/v0.1.0-alpha.41.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49105053851) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49107393907) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49107391536) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49107951416)

## Published Naga Pro second-layer hold import — 0.1.0-alpha.42

The desktop and CLI preserve supported hold assignments from Synapse 4
exports for all three Naga Pro sideplates. Buttons labels plain A–Z
assignments. All seven package checks matched the hold import,
modifier-chord import and Huntsman V3 Pro inspection reports. At 1280 × 800
on isolated X11, the desktop replaced an idle alpha.41 resident,
preserved an existing macro and reopened all three saved hold assignments
after a restart.

All ten public downloads matched the accepted build at
`8ea18b653b162c2e99f4b2d06ce86bf9cd1c2a7d` byte for byte. The public
binary recipe verified the matching Arch package in an empty source cache.
The Fedora upgrade from alpha.41 and subsequent removal preserved the
saved workspace. Physical button remapping remains in development.

- Accepted `SHA256SUMS` SHA-256 `33131880d4c0cc19586833779154a8f5b81d29f2d049bd6ceafd3d00db299a41`
- Packaged X11 receipt SHA-256 `1881959cc1fa24c343d5561d0e54f4e68f56ec6c894668e47f5f760f3e77c1a7`
- Public asset verification receipt SHA-256 `4dda5fc9271fac07cf3e89aba01ee6d5404745641f1a2622dcbe904850ccb1db`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.42) ·
[Release notes](releases/v0.1.0-alpha.42.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49111494464) ·
[Preview](https://github.com/jonasthim/razinux/actions/runs/49113527316) ·
[Fedora upgrade check](https://github.com/jonasthim/razinux/actions/runs/49113524624) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49113896423)

## Published saved mouse assignment editing — 0.1.0-alpha.43

**Profiles → ⋯ → Edit saved settings → Buttons** changes the primary key
of an existing saved mouse assignment, even when the profile is inactive
or unassigned. Saving retains the button, layer, sideplate and modifier
order. Physical remapping and automatic device application still need
acceptance.

All ten public downloads matched the accepted build at
`029d84a20e316a392d03d6e6ba1358460f6e638a` byte for byte. The public binary
recipe fetched and verified the matching Arch package from an empty cache.
The respective packaged native desktop trials replaced idle alpha.40 and
alpha.42 residents, preserved an existing macro and reopened the edited
key after restart. The Arch alpha.40 upgrade and Fedora alpha.42 upgrade
both reopened and preserved their saved workspaces through removal. The
Arch package tests ran the installer hooks in a disposable container and
observed deferred udev activation there.

- Accepted `SHA256SUMS` SHA-256 `55909132cde596d0f4ddd772caba334e99a286abc0e93ffcac6564443d037916`
- Packaged X11 receipts for alpha.40 and alpha.42 upgrades SHA-256 `74da96640a219dbe3b1557ba92e0d7fbc6ef11a578251fe9787cd3ce723c5c91` and `c851db6aed47efa2b860d224edecdd6123895fcac5a59dc2c9c89c19b7919d43`
- Public asset verification receipt SHA-256 `84fc5eea666706fb12732f4ce1101cd1e2a4f922d8eba24f4f31407a7236401a`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.43) ·
[Release notes](releases/v0.1.0-alpha.43.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49123145165) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49125501725)

## Published saved mouse chords and macro links — 0.1.0-alpha.44

The saved Buttons editor changes sided modifiers and which macro an
existing assignment runs. The isolated desktop tests retired alpha.43
before saving a chord and alpha.40 before retargeting a Second-layer
macro link. Both edits survived a resident restart. The macro link kept
its repeat count of seven. Live device remapping and automatic
application remain in development.

All ten public downloads matched the accepted build at
`9ee21d9d26f5348c648312ee841ac39c3dce9b8c` byte for byte. Acceptance
covered the portable, Debian, Arch, RPM and AppImage builds and the
checksum-pinned binary AUR recipe. The alpha.40 to alpha.44 Arch upgrade
and alpha.43 to alpha.44 Fedora upgrade preserved the saved workspace
through removal.

- Accepted `SHA256SUMS` SHA-256 `7596ff56dc63715037a807c50e7d8850a8054070ad703f1dd817ce3f08bd3930`
- Chord and macro desktop receipts SHA-256 `72a7e4a7b4d176d1083c40bf1d7cd468060da7c97fdc869bab1a73d41a148cc7` and `1c54edbc7c625ffa03ae3df6a9575821f0a0acd9b0ec777f54e315fc66ed91f7`
- Package upgrade receipt manifest SHA-256 `03e331ceac04a1ba4f54ee85b15dd1ce2327f624620529d30cb37a5f05116dda`
- Public asset verification receipt SHA-256 `ad616ff94b501a99d58d2b0517d81ef2e7a90fdfeab7a6a279c6c864d6238697`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.44) ·
[Release notes](releases/v0.1.0-alpha.44.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49132056303) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49134902751)

## Published saved Naga Pro click and layer edits — 0.1.0-alpha.45

The saved Buttons editor changes click and Disabled assignments. It can
also turn a Base-layer Naga Pro sideplate key into a second-layer hold
and replace a hold with a chosen key. The isolated desktop tests
preserved the last left click, retained the destination row's turbo rate,
and recovered both kinds of edit after resident restart. Physical
remapping and turbo timing still need acceptance.

All ten public downloads matched the accepted build at
`d1c928f36098b2e8bc78ebebc9ed74b0cc7044a4` byte for byte. Acceptance
covered the portable, Debian, Arch, RPM and AppImage builds and the
checksum-pinned binary AUR recipe. On Arch and Fedora, the alpha.44
to alpha.45 upgrade preserved the workspace through package removal.

- Accepted `SHA256SUMS` SHA-256 `6335bef19aab90160537c43709ac95ca53041ad1cb462e64d56a163891b1f509`
- Click and hold desktop receipts SHA-256 `db8bfaa29b32841ec0889549fe277755805295bdc7d6881475401b021b235db3` and `b056044acf60adf26f60e2a96c4d1aeff36a04a51479f2bd0894fc35436e0a84`
- Package upgrade receipt manifest SHA-256 `410cb33ec6bd5ae7942f20e1b792e502d64829c81516242bbcd51aa05fb5f842`
- Public asset verification receipt SHA-256 `fce424110bf863b222f864daf3ec449f4709ae928fa50e588c17ffdf144f4f47`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.45) ·
[Release notes](releases/v0.1.0-alpha.45.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49140341265) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49144088530)

## Published saved Naga Pro action and shortcut edits — 0.1.0-alpha.46

The saved Buttons editor switches an existing Naga Pro assignment between
a mouse action and a keyboard key or shortcut on the original sideplate
and layer. It also offers Forward and Back. The importer keeps supported
clicks when a Synapse profile stores the turbo rate as numeric text.
The packaged desktop recovered both conversion directions after restarting
the resident. Physical remapping and turbo timing still need acceptance.

All ten public downloads matched the accepted build at
`bf74da6fdfb88b92e7c781dfc60d948187d508e1` byte for byte. Acceptance
covered the portable, Debian, Arch, RPM and AppImage builds and the
checksum-pinned binary AUR recipe. On Arch and Fedora, the alpha.45
to alpha.46 upgrade preserved the workspace through package removal.

- Accepted `SHA256SUMS` SHA-256 `6ecf510cffb945ec23d06c22cebfdc73055e8efdf31872842a299f6456cd8067`
- Key-to-action and action-to-key desktop receipts SHA-256 `2d6eba6f506cbac5698ed9a0afa3ad8fd139f686fb99c9d3bba318d98e377f18` and `6b28e3a357df6424ac4123dd370d7f42d24066a9bd2e4a2472c4dddd2e72b839`
- Package upgrade receipt manifest SHA-256 `cd03f25f24a3566fed5769196e6a7713b42dd3fff89e80af647f19e080ec821e`
- Public asset verification receipt SHA-256 `d40165a398107bb96173f948c3b94c1a19fd02effaa0a28babfdc84c663b9f37`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.46) ·
[Release notes](releases/v0.1.0-alpha.46.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49169822556) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49172769570)


## Published saved Naga Pro macro and media edits — 0.1.0-alpha.47

The saved Buttons editor assigns an existing Naga Pro sideplate key or
mouse action to a macro or media control. The desktop trials started
with workspace state from packaged alpha.46 and recovered the changes
after restarting the resident. Physical assignment and delivered input
still require acceptance.

All ten public downloads matched the accepted build at
`8c11a4975244afcaee6b1ea825192be52b4eeda7`. The portable, Debian,
Arch, RPM and AppImage builds passed local checks. The binary AUR recipe
rebuilt after fetching its pinned public Arch package. AppStream metadata validated in
the extracted trees.

- Accepted checksum manifest SHA-256 `2812c7e3802dcfd0d1285a4ebc21ee108b98c1df2a49933e3202111a3056169b`
- Macro and media desktop receipts SHA-256 `71e7f9e441eec25bdaac31f95f10c173f3d9b2af04f9784fe07aeb21fd328794` and `198a520906fb8b1d37be10e0496073728fc8c48d172b1d05204dbdf8d7bc1ddc`
- Public asset verification receipt SHA-256 `05d9372f55a9564f1c2af18f4b37f0fef6955f69564f81d03bf79b481cf769de`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.47) ·
[Release notes](releases/v0.1.0-alpha.47.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49180379624) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49185915247)


## Published saved Naga Pro repeat edits — 0.1.0-alpha.48

The saved Buttons editor changes the repeat rate on an existing click,
Forward or Back assignment. **Ctrl+K** opens that editor through profile
search. In X11, the packaged desktop saved four clicks per second, then
reopened that value after the resident restarted. The released Arch GUI
and resident matched the binaries from the six-gesture KDE Wayland resize
trial byte for byte.

The published wired Naga Pro getter observed firmware 2.1, mode 0/0,
slot 1 and the six-button sideplate. All eleven observed buttons returned
the same assignment for both requested layers. The getter made zero
setting changes. Physical remapping and repeat timing still need acceptance.

All ten public downloads matched the accepted build at
`122bdabb087dd2b011d0a7d7dd3be9f202a25172`. The portable, Debian, Arch, RPM and
AppImage builds passed local checks, including validation of AppStream
metadata in the extracted trees. The public binary AUR recipe downloaded
its pinned Arch package and rebuilt successfully.

- Accepted checksum manifest SHA-256 `ac8014174297bf82e67b0526f870f01dcf32d437bbf36f99f15f2f20b17b49a7`
- Saved repeat desktop receipt SHA-256 `87e9fa1190eb3c8833e868e74cc73ca1eefc29366441ac2647b372d0cd7fc89e`
- Read-only Naga Pro receipt SHA-256 `c47691bc124ab82fc437b8034049cf2762626c6f8ea6a4b73993a64ca3ec48df`
- Public asset verification receipt SHA-256 `7bf44af058bb66707d60ad86b3be56545f9023c523db15c1a4941b3abb6616f7`
- Public AUR rebuild receipt SHA-256 `4e02190495d9b3ba33e3c6306401de256b8d21158c5c135c2d51dd6249bf8215`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.48) ·
[Release notes](releases/v0.1.0-alpha.48.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49194162384) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49197191519)

## Published wired Naga Pro firmware and button banks — 0.1.0-alpha.49

The published Arch CLI read the four wired Naga Pro firmware fields as
\`2.1.0.0\` and observed mode \`0/0\`, slot 1 and the six-button plate.
It reproduced the physical baseline of 30 assignment rows in each onboard
bank. The diagnostics used getters only. Live assignment editing still
requires physical setting change, delivered input and restoration checks.
[Button bank evidence](research/naga-button-banks.md#physical-linux-observation)

All ten public downloads matched the accepted build at
\`0fcfae5458f93e37e8d2a3c30dcc8b7bbfa8e6c3\`. The portable, Debian, Arch,
RPM and AppImage builds passed local package and ordinary-user checks.
AppStream metadata validated in the extracted trees. The public binary
AUR recipe downloaded its pinned Arch package and rebuilt successfully.

- Accepted checksum manifest SHA-256 \`db5be8b66dc3b79873c15de88a3419e94b9bb9584c568244e3b84c93c2d1fd7f\`
- Physical wired diagnostic receipt SHA-256 \`66d29242734b0245de97cfc1de521d6e70e310f5af0187ec454042b64af19ced\`
- Public asset verification receipt SHA-256 \`0634a9416839ef4d5b0a85991885d36f481a8979ed128620b637968b62f6e9d2\`
- Public AUR rebuild manifest SHA-256 \`92a6bbef9c308f8fdd0a3fdb6dfea22a5911ab32f331e121cd5c71806aa7a4f1\`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.49) ·
[Release notes](releases/v0.1.0-alpha.49.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49204115018) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49206869896)

## Published wired Naga Pro desktop bank readback — 0.1.0-alpha.50

The packaged Arch desktop corroborated the displayed assignments for all
11 visible buttons in each layer on the wired six-button Naga Pro. The
physical read observed firmware `2.1.0.0`, mode `0/0`, slot 1 and 30 stored
rows per bank. The upgrade trial replaced an idle alpha.49 resident and
preserved the saved workspace. Physical assignment edits still require an
emitted-input and restoration test.
[Button bank evidence](research/naga-button-banks.md#wired-button-banks-in-the-desktop)

All ten public downloads matched the accepted build at
`96bb10c3d3c9385e59e8c0cf565b7c2387ae0f8f`. The portable, Debian, Arch,
RPM and AppImage builds passed local package and ordinary-user checks.
The public AUR recipe downloaded its checksum-pinned Arch package and
rebuilt it with `makepkg`.

- Accepted checksum manifest SHA-256 `87b0c4b10d000d558a930a617c9a12840810687a317a84ce2f008e5ab97222db`
- Packaged physical desktop receipt SHA-256 `af0acd8e8bc0479927a143aa5c4e74eb7ed27c1b00eadd7baa2ce3e90b6aa4a3`
- Workspace upgrade receipt SHA-256 `427cb80b2e898b803bf11c44d77e6d91b987282b928de46a95d7e05bb8c08be0`
- Public asset verification receipt SHA-256 `3e8e5aa84ababdbed4580de2ab7d606045c639cd5440aa833f63f5065b0cb290`
- Public AUR rebuild manifest SHA-256 `46f55c008817926af67f1c2b156b90d7a6ca5742c8a62cbe6a124793c564bcb5`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.50) ·
[Release notes](releases/v0.1.0-alpha.50.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49277522887) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49286752923)

## Published saved Naga Pro actions and onboard profile observation — 0.1.0-alpha.51

The saved Buttons editor adds sensitivity, wheel, double-click, Windows
shortcut and profile-switch actions. The packaged wired Naga Pro readback
shows wheel and underside profile-switch assignments for both layers on
firmware `2.1.0.0` with the six-button plate. The `naga-onboard-watch`
diagnostic samples the active slot. Physical remapping remains in development.
[Release notes](releases/v0.1.0-alpha.51.md)

The release used source `18f7e14a009f28fdaa5b9e0d6d5edd1d3989d7da`
and main CI run `49303509273`. Local acceptance verified all package
formats, the private alpha.50 workspace upgrade and unchanged wired
Naga assignment banks after the packaged desktop read. All ten public
assets matched the accepted candidate. The public binary AUR recipe
rebuilt from its pinned Arch package.
[Candidate CI](https://github.com/jonasthim/razinux/actions/runs/49303509273) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49316288278) ·
[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.51)

## Published saved Naga Pro Text Function and wired firmware display — 0.1.0-alpha.52

The packaged desktop imported, edited and reopened a saved Text Function
assignment. The CLI preserved 30 text assignments in five pinned exports.
The wired Naga Pro Device page showed `2.1.0.0` and both 30-row banks
were unchanged after the read. The previous resident stopped cleanly
and the newer session reopened its workspace. Live button remapping
and physical Text Function activation remain in development.

All ten public assets matched the accepted build at `03e1cf063315ba1da31af02c1d8cca8ccc2af105`. Package
validation covered the portable, Debian, Arch, RPM and AppImage builds.
The downloadable AUR recipe rebuilt from its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `784e796f5e78c32bd610a07d59aff1fc2c166df90731551266306036efa58a3a`
- Saved text desktop receipt SHA-256 `fe1bd67cae3955cb49a7162d37fc6e55477b0a0b0d89754297a79fa182fa1681`
- Wired firmware receipt manifest SHA-256 `be924ebcda496d8aae12b33def7f749b22cf0a2be49938b784c7448f7aebe762`
- Upgrade receipt SHA-256 `68c9bb7be394b2e7488475fbce91294eef8c7250783a5c94e85a580f72d04a68`
- Public assets receipt SHA-256 `ed830768534a09db1eb4486c5e5e6e676d78a25bc8c69254c69eb3e59c68b5b5`
- Public AUR rebuild manifest SHA-256 `d6edcfa0fbe3c859804aa429f4d2d91f8273cd2a59e49261696504c0de6e06cd`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.52) ·
[Release notes](releases/v0.1.0-alpha.52.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49347151134) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49362046245)

## Published mouse profile presets and idle receiver firmware — 0.1.0-alpha.53

The packaged desktop started unassigned profiles from Naga Pro and Viper
Mini defaults and reopened their saved button changes. The release includes
Viper Mini profile import and paired second-layer holds, and reports the
observed firmware version of an idle Naga Pro receiver. Physical remapping
remains in development.

All ten public downloads matched the accepted build at
`46c0014359cdf1289d0880242b7fb9a4eb931b19`. Package acceptance covered portable, Debian,
Arch, RPM and AppImage builds. The downloadable AUR recipe rebuilt from
its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `99ea3e745fdd46997bc14fc3f2088a36ccc7d91c013a64ce662f42c8ee493141`
- Saved mouse profiles SHA-256 `8dc082ef8428f999ec33f9c606353fd06a98afea41afaa15b9920f222ff6e5fc`
- Workspace upgrade SHA-256 `0b6d48549828817aed692b42345dc2aad6b2a4145c556b7e0b806a2a29492d58`
- Public asset verification receipt SHA-256 `eab25e1cb7596723fb751c8c60711cbc7bbe28fee8dd9ff36ebfd59008547f1e`
- Public AUR rebuild manifest SHA-256 `e9e68e3b65c76ec7e77b3130e8812c9a6642690d94377f17fd67222d8ed0d764`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.53) ·
[Release notes](releases/v0.1.0-alpha.53.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49369551607) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49380856568)

## Published Basilisk V3 saved profiles and resident upgrade recovery — 0.1.0-alpha.54

The packaged desktop imported Basilisk V3 performance, lighting and
wheel settings and reopened edits to the saved button assignments. The
private upgrade tests replaced idle alpha.52 and alpha.53 residents and
retained the same saved workspace. Applying assignments to a physical
mouse remains in development.

All ten public downloads matched the accepted build at
`3413f356100ab250b33fe15b93a34d5dff9a603a`. Package acceptance covered portable, Debian,
Arch, RPM and AppImage builds. The downloadable AUR recipe rebuilt from
its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `fc322b912c6f93f00630c887d9c9d559d4a1c35641670259c38b4e90f4b9751c`
- Basilisk V3 desktop SHA-256 `34791d42e31cc6ab2715397b43b0e068b94991a92e1657392bda0aced9fe9d74`
- Upgrade from alpha.52 SHA-256 `e35eda63851b15fa5b78ef43da14555d20a0392054d1d43956626ca5fe37182d`
- Upgrade from alpha.53 SHA-256 `57a5f6ba35cdf6732fd1538db926984621cfb1bee0b58c21b15bd86e17bc34c7`
- Public asset verification receipt SHA-256 `6688230626808209dfdcc50826bda0fe983aad270fb5d76c1f5bd419292707b9`
- Public AUR rebuild manifest SHA-256 `830d64b22f00f797e0247806db9e039fd11b8f01bd193c54ff0867d83f4bbca0`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.54) ·
[Release notes](releases/v0.1.0-alpha.54.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49393494740) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49403304503)

## Published Cobra Pro macro links and Huntsman V3 Pro actuation profiles — 0.1.0-alpha.55

The packaged desktop imported Cobra Pro settings, preserved an included
macro and reported a skipped link in the export without its macro record.
The Huntsman V3 Pro profile preserved eight threshold pairs across four
mapping rows. These private desktop checks used unassigned profiles with
devices disabled and reopened the same settings after a resident restart.
The packaged upgrade also replaced idle alpha.53 and alpha.54 residents
while preserving their workspace generations and document hashes.

All ten public downloads matched the accepted build at
`af66e37d6f0819cd154df01b8ba1d8da1b569617`. Package acceptance covered portable, Debian,
Arch, RPM and AppImage builds. The downloadable AUR recipe rebuilt from
its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `268aeadb3d9a45b7667b93182dafbe951e3a293f8584662183c4e590f36ce80f`
- Cobra Pro with macro SHA-256 `0dcaf99a5343b773cc4c9673c4710359b3dfe3d7feed97b652857363ed7cc654`
- Cobra Pro with macro excluded SHA-256 `7e6fd3005651f15b3108eff7696f1b76777dc4984aecf9842fd76792339f6d86`
- Huntsman V3 Pro desktop SHA-256 `dd5421ed947ff5b5ced6b90b365133df59e58e237773c0d1f8db89beb2df5398`
- Upgrade from alpha.53 SHA-256 `8ac59ff9eafe6ada0245b7feadde4ee7033b5617a371f6adbcc8d432f3390d4a`
- Upgrade from alpha.54 SHA-256 `3e20f35730b4c7c0b9e6b6dfd0d23f58a2ec68296f6810f23c52cfaf60bd7c0d`
- Public asset verification receipt SHA-256 `61292e3f8e6e58db443c5a1e2db189c2e23cea6e4238927fb5e39a84ce3ba68e`
- Public AUR rebuild manifest SHA-256 `3a5550f3c85dc8b19edd249acd2ddf8c632fdbbf7238ab1ddcbd50a479f6aaa3`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.55) ·
[Release notes](releases/v0.1.0-alpha.55.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49411140586) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49420050520)

## Published saved profile macro editing — 0.1.0-alpha.56

The packaged Arch desktop imported profiles with included and omitted macro
records for BlackWidow V4, Basilisk V3 and Viper Mini. It saved the edited
macro assignments, kept the Viper Mini's separate second-layer hold, and
reopened the saved changes after restarting its resident. These checks ran
with devices disabled. The packaged upgrade also replaced idle alpha.53
and alpha.55 residents and reopened their workspace generations.

All ten public downloads matched the accepted build at
`5cf774ac81ec4604320deea7aa5c4fc42b14c02e`. Package acceptance covered
portable, Debian, Arch, RPM and AppImage builds. The downloadable
`razinux-bin` recipe rebuilt from its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `16951d5d315684865b5a256c287183ad88140162c5cdf58c08ba3682f7e66ec2`
- Public asset verification receipt SHA-256 `b89e6555bd0af2cb88d5bba8d5456a56bb7182035b74fd78aebf6b506a72ae23`
- Public recipe rebuild manifest SHA-256 `d542dcbb7d31538ee98d522431bf5b448495fb2fae651530ce209f2b418ad1d7`
- Workspace upgrade from alpha.53 SHA-256 `16c146954ad156a0b1c237ce2d3168e901b3501fef8e589526f3751d14c18f4e`
- Workspace upgrade from alpha.55 SHA-256 `309ab8a82ca2dbe29b55228769ba7c209240ae4244722e7b4e2cacec73444773`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.56) ·
[Release notes](releases/v0.1.0-alpha.56.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49433379554) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49442299784)

## Published saved Huntsman V3 Pro actuation editing — 0.1.0-alpha.57

The packaged desktop added a first-stage output to a stock key, edited
or removed deeper assignments on both layers, and verified the paired
actuation adjustments, discard and persistence after a resident restart.
Those checks used unassigned profiles with devices disabled. The packaged
upgrade also replaced idle alpha.53 and alpha.56 residents while preserving
their workspace generations and documents.

All ten public downloads matched the accepted build at
`7c4a09a3b61dfc034ed9f1ea67bcd2bdab842d17`. Package acceptance covered portable, Debian,
Arch, RPM and AppImage builds. The downloadable `razinux-bin` recipe
rebuilt from its checksum-pinned Arch package.

- Accepted checksum manifest SHA-256 `bff9675c6e85477db9dbabdc412ca2e6725863fba45dd9df6bb50815fe9fec0f`
- Public asset verification receipt SHA-256 `bad5755399a370d060c8fd694835150685a587704f60a002422ebed26b2aa48b`
- Public recipe rebuild manifest SHA-256 `a25849f7a36037b35faea17f6665be872bda1126b98ce4b28f3aed0e9e6934a0`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.57) ·
[Release notes](releases/v0.1.0-alpha.57.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49452846142) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49462670768)

## Published saved Huntsman V3 Pro Game mode and Rapid Trigger — 0.1.0-alpha.58

The packaged Arch desktop edited and restored saved Game mode preferences,
changed and disabled an ordered Key priority pair, and saved Continuous
Rapid Trigger and bulk updates on the mapped US layout. The trials exercised
discard and reopening after restart with device access disabled. The
packaged upgrade replaced idle alpha.56 and alpha.57 residents and reopened
the same workspace generations and documents.

All ten public downloads matched the accepted CI build at `6187b1ce1f2f76415eaa714b0bdb0ba60d055737`.
The package checks covered portable, Debian, Arch, RPM, AppImage and the
checksum-pinned binary AUR recipe, which rebuilt from the public Arch asset.

- Accepted checksum manifest SHA-256 `5d22c198015181975510747e232737bd234c35d5f317af13efc1c201fe43a3b7`
- Public asset verification receipt SHA-256 `4c25e977c5035628b4bead1b4e38ef2c24396b07e8d41f96fd4a52da55459eba`
- Public recipe rebuild manifest SHA-256 `3c1c8cd108c88803191bdbb5866ae983cd953bc17cac40447d01ecbd4e1e7345`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.58) · [Release notes](releases/v0.1.0-alpha.58.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49468666389) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49476935041)

## Published saved mouse Performance and Lighting — 0.1.0-alpha.59

The packaged desktop verified the saved dual-rate Performance editor, Cobra
Pro lighting and smart dimming, Basilisk V3 wheel and brightness, Naga Pro
and Viper Mini brightness, and the long-profile-name title bar. It reopened
the earlier workspaces after replacing idle alpha.57 and alpha.58 residents.
The device settings tests used private storage with devices disabled.

All ten public downloads matched the accepted CI build at `6f1dd1025adcaf7eeed741af8a8d35f71ad50ab8`. Package
checks covered portable, Debian, Arch, RPM, AppImage and the checksum-pinned
binary AUR recipe, which rebuilt from the released Arch package.

- Accepted checksum manifest SHA-256 `ce85f416ecc85d5e5b9ef673a7828e898d10d3ede40e0f8febb6d1d225598b95`
- Saved-mouse and title-bar receipt SHA-256 `bac8a17cf3cb2d6fa21c4416015e0732b9661e76e80d2283c2c3baf90e3e5205`
- Public asset verification receipt SHA-256 `8be1e31b12b8f6f39aad7c2111c9f23798b3d3376cce2e2b1ddab5ad5838ba99`
- Public recipe rebuild manifest SHA-256 `69bb3d6d506f749e103ee7f4a32dddfc98caacb4d2119eec5e18a4a543cb44b0`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.59) · [Release notes](releases/v0.1.0-alpha.59.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49487433169) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49500841221)

## Published saved Naga Pro lighting effects — 0.1.0-alpha.60

The packaged desktop imported a Naga Pro profile, edited all six mapped
saved effects, discarded a draft and reopened the same saved settings after
restarting the resident. Private upgrade tests replaced idle alpha.58 and
alpha.59 residents and reopened their workspaces. Devices were disabled
for these desktop checks.

All ten public downloads matched the accepted CI build at `0376fde0fef3ff2b322a059abb3171bde7b7403f`.
Package acceptance covered portable, Debian, Arch, RPM, AppImage and the
checksum-pinned binary AUR recipe, which rebuilt from the released Arch
package.

- Accepted checksum manifest SHA-256 `e10c9c569869094c0adbcb104c565f551de13463ce1027c3e090ea6a4e221eb6`
- Saved effects desktop receipt SHA-256 `581e43d18b16964c4169164f524a221bb436c1053e3b3ee6224b946879f8a846`
- Public asset verification receipt SHA-256 `2fe0d9cee622f4f1b0966cacb0aa5830cc2a82dddbc857d4023fe6da0816e230`
- Public recipe rebuild manifest SHA-256 `2108f343b38b845ac42ea9195bcce9456f33d00c99b7e8c23814d800203b7aad`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.60) · [Release notes](releases/v0.1.0-alpha.60.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49519332167) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49526790876)

## Published saved mouse editors in Gear — 0.1.0-alpha.61

The release adds the saved button and lighting editors to Gear. The
source desktop test exercised saving a reassignment and saving or discarding
a lighting draft from Gear. The packaged desktop verified the existing
saved Naga Pro effects flow and persistence after restarting the resident. Private upgrade tests replaced idle alpha.59 and
alpha.60 residents and reopened their workspaces. Devices were disabled
for these desktop checks.

All ten public downloads matched the accepted CI build at `734909a5b6b8b8b297b0e4dd257f2a51424bf51f`.
Package acceptance covered portable, Debian, Arch, RPM, AppImage and the
checksum-pinned binary AUR recipe, which rebuilt from the released Arch
package.

- Accepted checksum manifest SHA-256 `b2d84f731ab152d3a88aebaed54ea303a98b88674e4b6e30dcf1ac8a443c1abe`
- Saved effects desktop receipt SHA-256 `9ac35400eabdf88abbeb3407ffb592bc43f94fba31ee9d037891a738b20fb81f`
- Public asset verification receipt SHA-256 `4185aeb41a94b0e724febeb5f44f9bf20a7d16656ccf2fff02d6264b7d8f5258`
- Public recipe rebuild manifest SHA-256 `b8b39f4f591a6b77f9bd68c541205c3f2b5c9ff9cd65db9dc85f9ef7dcfafce6`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.61) · [Release notes](releases/v0.1.0-alpha.61.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49540085418) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49645963203)

## Published Naga Pro repeat readout — 0.1.0-alpha.62

The release shows the stored repeat interval when a Naga Pro reports a
repeating left, right or middle click. The wired Naga Pro USB lab ran
all-zone brightness, Turbo and lighting preview restoration checks.
Physical application and restoration still need hardware verification.

The packaged desktop verified the saved effects editor and reopened populated
workspaces while replacing the previous two idle releases. All ten public
assets matched the accepted CI build at `65b900682a523ec57c24b9677e0465be054327b6`. The binary
AUR recipe rebuilt from the released Arch package.

- Accepted checksum manifest SHA-256 `9e19e6b5f7679c783c9852f0ac1780de9f80ee08f227835592fd0fde10924dbc`
- Saved effects desktop receipt SHA-256 `5a8a937a9f1a3b3c4ed22518eeafc00a3959d0b55e389dcde7d7b5de5d7cdb89`
- Public asset verification receipt SHA-256 `b227aafa4fb838bf9a925ecf227ae3f414fae4921a7be0925be6af831be378a5`
- Public recipe rebuild manifest SHA-256 `1ccec906a23df1fb5edd2ba63cc6feed68d502c2f53e488f9b5d5ec1f5f85a99`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.62) · [Release notes](releases/v0.1.0-alpha.62.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49660573204) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49664966122)

## Published Naga Pro saved lift-off settings — 0.1.0-alpha.63

The packaged desktop saved lift-off distance with asymmetric cut-off and
read it after a resident restart. It also reopened saved workspaces from
alpha.61 and alpha.62. The Viper Mini changes cover staged sensitivity,
polling and full raw stage-bank restoration in the USB lab. The BlackShark
V2 Pro CLI checks a selected USB playback device before starting EQ.
Physical application and output still need hardware verification.

All ten public assets matched the accepted CI build at
`68bb56a34aba05cf28fc856bacbe1ef17dae480a` and the nonpublishing preview. The public binary
AUR recipe rebuilt from the released Arch package.

- Accepted checksum manifest SHA-256 `2e3d2df554189928d87b22cdc81e4f2d3feb829c7d8998f064de9eeef274c170`
- Saved lift-off desktop receipt SHA-256 `5311035915c9a6722045c4133e39ec01104672612ede7cff47af21a2c4b75804`
- Public asset verification receipt SHA-256 `b551f4607385bbf87fb6f119d78ba1a4ae059e43f3a41d03335dbf9236161c92`
- Public recipe rebuild manifest SHA-256 `ab70ad447939e1f61e885a43799fe5b6450457f9e365f6df8003fd7a0fc41838`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.63) · [Release notes](releases/v0.1.0-alpha.63.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49677784241) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49681478061) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49681875075)

## Published BlackWidow V4 saved editors — 0.1.0-alpha.64

The packaged desktop saved BlackWidow V4 macro assignments, modifiers, repeat
and Game mode. The same package imported the Left Super shortcut and replaced
an idle alpha.63 resident in an isolated workspace. The BlackShark equaliser
worker checks its USB target at startup. Physical keyboard and headset output
require further verification.

All ten public assets matched the accepted CI build at
`a416e1f890d8b11bcfe1bf4fe3caba1f4158c295` and the nonpublishing preview. The public binary AUR recipe
rebuilt from the released Arch package.

- Accepted checksum manifest SHA-256 `60ab26298dd674e8d63999fa1b63764d5d3c55bdfc3a7c1e236133520670453e`
- Packaged feature receipt manifest SHA-256 `0109b8251fbbd7f85bc043a2e52c5bb8fd12f04cef7b69bdb7cbceae20598335`
- Public asset verification receipt SHA-256 `062f8ebfb9dc39343847525382e6f09608facf3127e700f2294ea6c0f100e163`
- Public Arch recipe rebuild manifest SHA-256 `d36751ca0aa7718a581aeaf4ac2e359ecf76035d89742976705e2500dccc3dce`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.64) · [Release notes](releases/v0.1.0-alpha.64.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49696513188) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49699855259) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49700415778)

## Published saved Viper V3 Pro and Naga Pro editors — 0.1.0-alpha.65

The packaged desktop verified the two Viper V3 Pro saved button flows,
Naga Pro paired macro reset and saved inter-device editing. An isolated
upgrade replaced an idle alpha.64 resident and reopened its populated
workspace. These checks exercised saved profiles with devices disabled.

All ten public assets matched the accepted CI build at
`4ac58529fb209596dbb7c296bbfb45a1f66a595e` and the nonpublishing preview.
The binary AUR recipe rebuilt from the released Arch package.

- Accepted checksum manifest SHA-256 `2deb838561c17be5e7bbaf080852b83716b9d65f17a6b2624fcc5d84a761d504`
- Packaged feature receipt manifest SHA-256 `23d272644fb5d1da054fbda9f6ffd1648503a39b55be6ff66940d24ac09a5e91`
- Public asset verification receipt SHA-256 `ca1e839deaf97c3305b3a76d4d9a66ab5e50df46d67eee24151c2bceed5e989d`
- Public Arch recipe rebuild manifest SHA-256 `78bfdb3058b805f49dd9bb30242aa64bbf97f8e91ccdec9e95c72d967593ff7b`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.65) ·
[Release notes](releases/v0.1.0-alpha.65.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49711156047) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49714636919) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49714881074)

## Published DeathAdder V3 HyperSpeed saved editors — 0.1.0-alpha.66

The packaged desktop edited imported DeathAdder V3 HyperSpeed button
assignments and in-game polling preferences. It also edited the active DPI
stage with cycling off and reopened a Viper V3 Pro custom sensitivity curve
after saving. An isolated upgrade replaced an idle alpha.65 resident and
reopened its populated workspace. Live device application, game detection
and firmware readback still need verification.

All ten public assets matched the accepted CI build at
`4daad5bcd9a6f7748b924950e9ce43bdd2f82782` and the nonpublishing preview.
The public binary AUR recipe fetched the released Arch package, verified
its digest and rebuilt the installable package.

- Accepted checksum manifest SHA-256 `d28bf6d0e4cccdb9edf7469c1c3cf6d88e9296106916660ae1d2297bde2003c5`
- Packaged feature receipt manifest SHA-256 `a28a0a995c5ae79181652cf84742750391b5427b9af440ba2010b086cc1e17f6`
- Public asset verification receipt SHA-256 `4f099eb522b9be9763301f100fbb23f6ac02877c1503d56544538957c5efd033`
- Public Arch recipe rebuild manifest SHA-256 `d0d0c4c6ecb332978a757c0383383fed95b7d7d7b2df0e0c13ad84024104fdcd`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.66) ·
[Release notes](releases/v0.1.0-alpha.66.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49727067073) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49731238329) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49731454258)

## Published Naga V2 Pro saved wheel editor — 0.1.0-alpha.67

The packaged desktop opened an imported Naga V2 Pro profile and edited
both directions of its independent custom curve. It verified that Discard
preserved the saved profile and that the curve reopened after restarting.
An isolated upgrade reopened the same workspace after the idle alpha.66
resident was stopped. Live wheel application still needs hardware
validation.

A separate read-only check used the accepted package on the wired Naga Pro
`1532:008f` with firmware `2.1.0.0` and the six-button plate. Each onboard
button bank returned 30 rows, and the two replies contained identical
assignments. All three zones reported 0% stored brightness on this device.

All ten public assets matched the accepted CI build at
`9cb01318eefef2ee1841cf442d71b9d53dce61bf` and the nonpublishing preview. The downloadable Arch recipe
fetched the released Arch package, verified its digest and rebuilt the
installable package. Separate Fedora and Arch container checks upgraded
alpha.66 to alpha.67 using the RPMs and the rebuilt `razinux-bin` packages.
Both reopened the saved workspace and preserved the database after removal.

- Accepted checksum manifest SHA-256 `57e75d012fbc2143013b74955fe4b556480a55156d926cdb6b24db0aa56e8786`
- Packaged feature receipt manifest SHA-256 `b9e39d7a7075aa618eedd5280d1b7fb7fa928628d354cf396b47e8ec19041878`
- Public asset verification receipt SHA-256 `96deeb85150d34aeac047c2c00c9ac8c1b02f5f9cdbd8f7b89f6b0db258eec24`
- Public Arch recipe rebuild manifest SHA-256 `f8f462f62d6f45b4a02673d125499d726b2ae224924ddc2bfe6e151251778405`
- Fedora RPM upgrade acceptance manifest SHA-256 `e674e5efc8778b0d602bd110c1c9354c72f79dd601d2039f7a466f0b48659fa5`
- Arch binary recipe upgrade acceptance manifest SHA-256 `9c63de73f908c782fde408f682025d2105ae6ea41ff768a42cb3c5f613125109`
- Wired Naga Pro readback manifest SHA-256 `cbefae9fb51823e1fd535113f40280ca91c998112c5b0cccd4ac1e3b662f0638`
- Wired Naga Pro effect and button bank readback manifest SHA-256 `83e76537cc2ef3e467cea529d8d0f25d14fcb6e37b3eaf40b1e334c36de32fae`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.0-alpha.67) ·
[Release notes](releases/v0.1.0-alpha.67.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/49742938237) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/49747164312) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/49747544764)

## Verified 0.1.9 release

The accepted package imported edited Synapse 4 keyboard profiles for the six new models. The packaged desktop exercised the 66-key BlackWidow V3 Mini HyperSpeed and 79-key BlackWidow V4 75% layouts, saved Game mode and restored one Base key assignment. The other keys, linked macro and saved workspace survived restarting the desktop and service. All checks used private, hardware-disabled sessions.

An isolated AppImage upgrade replaced the idle 0.1.8 protocol 73 resident with protocol 74. The binary AUR recipe rebuilt against the accepted Arch package and matched its payload.

All ten public downloads matched the accepted build of `d11a5409e6e7e052c949a572e165b0b21d8f0f66` and its nonpublishing preview. Main CI 50635065605, preview 50636909834 and publication 50637402438 completed successfully.

- Accepted checksum manifest SHA-256 `aaf6e5edad23df1b782091e25ea4f2ac26745ea4a329ff37591a25cd9a74ef2a`
- BlackWidow V3 Mini HyperSpeed desktop receipt SHA-256 `0c491a52d2ba3dc9555d7b5dedf5c9c1fcba5c584783a05800a81e144994105a`
- BlackWidow V4 75% desktop receipt SHA-256 `c2d6d3b56ab2e7f23c20807e27f2247dc391974b8eb3568730c4cdbc7fa92324`
- AppImage upgrade receipt manifest SHA-256 `253be84bebd85fc21bb4790ba8ea369874efa2357cd9d44f2486dc9e6bb1da98`
- Binary AUR rebuild receipt manifest SHA-256 `920a1929af8f3c272ff59610107c6b3018ba763d3585e1e31be468a4c52e9a89`
- Public download verification receipt SHA-256 `5b4d0346c2a4ed72ae2db919b367e8508f79568aa7e9803b3a9836ba3a4355cc`

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.9) · [Release notes](releases/v0.1.9.md)

## Verified 0.1.10 release

The packaged desktop imported original Viper Ultimate, DeathAdder V2 Pro and Viper V2 Pro assignments. In the isolated workspace it rebound Secondary click on the second layer from Forward to Back while retaining repeat, restored a paired Side front hold to Forward on both layers, and preserved the remaining assignments and macros after a resident restart.

The packaged desktop also imported the original edited BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4 equaliser profiles. All saved banks and the current preset survived restart. The five pinned Windows APO packages returned bit-exact reference outputs on the measured virtual route; the independent retained Linux mixed-EQ graph also matched. Physical endpoint application remains pending.

An AppImage upgrade replaced an idle protocol 74 resident with protocol 75. The binary AUR recipe rebuilt against the exact Arch package. All six main CI checks passed, and the ten public downloads matched the accepted build and nonpublishing preview.

| Evidence | SHA-256 |
| --- | --- |
| Accepted checksum manifest | `94c13d4c2d05ff0a581c9e82ec2a26b7bb0d11aff686b8057804d5977992e17a` |
| Public download verification receipt | `5263223f46169f31bc518f61d2defac8e03725350f06b3e26b5ff93d2331e1a6` |
| AppImage upgrade receipt | `f21fbc446fa201f495754be4ab8f04bb0bdc5967578dbfb2fbc6c16acd8b05e6` |
| AUR rebuild receipt | `7ebf53d0d1648ad82d46178dcf6c4d211da2edf710d65af7276f5ae48ee6c558` |
| Viper Ultimate desktop | `51dc33cda5927b06535f4e8ad3b400dfefe23e5e6e3909927c830b4569655b1e` |
| DeathAdder V2 Pro desktop | `23125485c86986fb96671dec5186efd1f8f14337130bbba2d584a6543f604883` |
| Viper V2 Pro desktop | `74a048a2d4a200b331f78c22104ab984312f4be19259f612a01ab493b961cd4a` |
| Kraken V4 desktop | `a2b5a905c2427fe93c05b5f9c6b31bdb0b0720c834ea63b564fe587c4e11c9e3` |
| BlackShark V2 HyperSpeed desktop | `c15366ad1f33ab6488c9dfa6405c9cb0557fa74fdc30d06d417f036aed926e5a` |
| Kraken V3 Pro desktop | `707042f42cef3096e52dd25a33257f39a3646de4f8c9dc95fdf7d1203961eaf9` |

The [product page](https://razinux.thim.dev/) matches GitHub Pages commit `6bfaa1ab08cbfec07abdffb542bcd7344cc33711` with live HTML SHA-256 `cbaa1b8df585c185ae3705fd44590f6d8ddc0e3a79a9ca2216c22c90519dc295`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.10) · [Release notes](releases/v0.1.10.md) · [Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50642027285) · [Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50643754593) · [Publication](https://github.com/jonasthim/razinux/actions/runs/50644182209)

Source commit `7f725f8031be4809bcfef5a655b7be12e535fc85`.


## Verified 0.1.11 release

The packaged desktop imported original Basilisk V3 Pro and Basilisk V3 X HyperSpeed button assignments. The isolated workspace rebound Secondary click on the second layer from Forward to Back while retaining repeat, restored paired Side front holds to Forward across both layers, and preserved the remaining assignments through a resident restart. V3 X also restored its dedicated Base-layer button to its measured default layer hold. Physical device application remains pending.

The AppImage upgrade replaced an idle protocol 75 resident with protocol 76. The AUR recipe rebuilt against the same Arch package. All six main CI checks passed, and the ten public downloads matched the accepted build and nonpublishing preview.

| Evidence | SHA-256 |
| --- | --- |
| Accepted checksum manifest | `06b9efea7557d35cf3f386493a1edacf4429ff8f33e33ae4fa899d811894de72` |
| Public download verification receipt | `0cec7fb0baef3955776a238f99e167a524dba25d0c8f7a92c7d2eeca731eb2f7` |
| AppImage upgrade receipt | `2a3070be9ce027edbb4544a616535e9fda50e0b9f23d7455de3244a171e4638d` |
| AUR rebuild receipt | `ca84a6cb96a5cd57623b747c1d5060c5b220bae2efdd00e07c7aa3e48a09c9d9` |
| Basilisk V3 Pro desktop | `c1ac09e8211355d9cde895d1b0ba801dd3b83a153ea263b54a6ec12fedbea1a2` |
| Basilisk V3 X HyperSpeed desktop | `0e76e7ac2a5bb11f361587abb49afddbec757b6de60122731bea4a9e58bdcf59` |

The [product page](https://razinux.thim.dev/) matches GitHub Pages commit `8f97b8dadb87622d4fc6120d103e939592fe9126` with live HTML SHA-256 `11f5c4b6c391a05c9c5010160411cd5c4c7d896bc7fd83e8197f537a6ad0acb9`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.11) · [Release notes](releases/v0.1.11.md) · [Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50644957971) · [Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50647227027) · [Publication](https://github.com/jonasthim/razinux/actions/runs/50647488635)

Source commit `5c649cb72f3afa64c29aacf57212a449aa1f4930`.

## Verified 0.1.12 release

The exact packaged desktop imported all sixty saved Naga Trinity assignment slots across both layers of the interchangeable two-, seven- and twelve-button sideplates. It edited independent positions on the seven- and twelve-button plates, preserved linked macros, restored a paired Side button 6 hold to Key 6 across both layers, and retained saved settings after resident restart. Physical application remains pending.

The AppImage upgrade replaced an idle protocol 76 resident with protocol 77. The binary AUR recipe rebuilt against the accepted Arch package. All six main CI checks passed, and the ten public downloads matched the accepted build and nonpublishing preview.

| Evidence | SHA-256 |
| --- | --- |
| Accepted checksum manifest | `bf70407a7b81129bae889ce9302684cc0f7b29bb0df54e162bb256dfc34b22fa` |
| Public download verification receipt | `345b36a3fa43e108647f658c82f18483b518fc00707bf7d7930d3359bdd53284` |
| AppImage upgrade receipt | `e69297f95f88cccb9fcc8d9f00e8a7e3e882bd42e3643b0a189fba0263eb3606` |
| AUR rebuild receipt | `ae0f7f7f73aff8ce92ce79dd8feb70b972be781f169ac0919371160044d14a99` |
| Trinity desktop | `71c77dd7f1895588de120ec0c856b1b6d66c7fa2a49c0864baf6b221a599e137` |

The [product page](https://razinux.thim.dev/) matches GitHub Pages commit `7a53c92a57661f06233b378176455a2706710551` with live HTML SHA-256 `e93a7b355ee57128b6562965e160f138fa9a8a9b19292d47e65d04702e424271`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.12) · [Release notes](releases/v0.1.12.md) · [Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50647770175) · [Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50649385693) · [Publication](https://github.com/jonasthim/razinux/actions/runs/50649775310)

Source commit `3a502fc77af368c2e319bb7b2d250161f356fddd`.

## Verified 0.1.13 release

The exact packaged desktop imported the original high-rate and advanced saved profiles for Viper 8Khz, Cobra, DeathAdder V3, Viper V3 HyperSpeed, DeathAdder V4 Pro and Viper V4 Pro. It staged and saved wired polling and active-stage changes, retained the other saved settings and restored the workspace after resident restart. Physical application remains pending.

The AppImage upgrade replaced an idle protocol 77 resident with protocol 78. The binary AUR recipe rebuilt against the accepted Arch package. All six main CI checks passed, and the ten public downloads matched the accepted build and nonpublishing preview.

| Evidence | SHA-256 |
| --- | --- |
| Accepted checksum manifest | `9370c00b69e2d337924d1dbd0a9e21e94287453b38d211a923e6d7b29c87fbf6` |
| Public download verification receipt | `835502e35337a2b6eaba0e127255611911a8833b35fc3aa61851a84e2b062f3d` |
| AppImage upgrade receipt | `31d5300f7ab0de29a4299e96feb2ad5becb31ee6883bccd8b12c96251b564401` |
| AUR rebuild receipt | `af257e895c61782c24e0f943d4e70b379a8cb7af54898ff06d2ae05db28f613f` |
| Viper 8Khz desktop | `01907147c7ad1b58a3624bcaaf058d654b212c01d7b2705f2883ed4cf3dda03b` |
| Cobra desktop | `c0d4acbd60501a1384e4afd50c3902c3b28c868070a76ed7a5dd6c34f5e9242c` |
| DeathAdder V3 desktop | `c186aaef2006358e50b5097c4d6eb8332eaee8e491ef040a37aa872fd123f38e` |
| Viper V3 HyperSpeed desktop | `f81cc990a5846e1627502fa75f41a68bb8e90637036c3f080fe718f3b8064765` |
| DeathAdder V4 Pro desktop | `240ad1f9e5617b5cd81d1138f4e4b8ebca33a251cbb9886f14cbdacbc8699768` |
| Viper V4 Pro desktop | `757b724b5822c5359398ae757f65a505efb5d0e0e9eaaaece69fb3b3d540f3a6` |

The [product page](https://razinux.thim.dev/) matches GitHub Pages commit `55eb05371a1e81794499a567cdfb864e9023378e` with live HTML SHA-256 `00535c407fba47fa4f813e83beb6db70ebabf7ebbc8ef7807432498b6059265a`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.13) · [Release notes](releases/v0.1.13.md) · [Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50650042970) · [Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50652118075) · [Publication](https://github.com/jonasthim/razinux/actions/runs/50652848257)

Source commit `139bf1031cd3950e3475f12de31d13d7ce6262c8`.

## Verified 0.1.14 release

The exact packaged desktop imported the original saved button profiles for Viper 8Khz, Cobra, DeathAdder V3, Viper V3 HyperSpeed, DeathAdder V4 Pro and Viper V4 Pro. It changed Secondary click from Forward to Back on the Second layer while retaining repeat, restored paired layer holds on both layers, and preserved the remaining assignments, linked macros and saved performance through a resident restart. Physical application remains pending.

The AppImage upgrade replaced an idle protocol 78 resident with protocol 79. The AUR recipe rebuilt against the accepted Arch package. All six main CI checks passed, and the ten public downloads matched the accepted build and nonpublishing preview.

| Evidence | SHA-256 |
| --- | --- |
| Accepted checksum manifest | `6a5dde7afb9aa1192f8e1a3c36c414a0745c13446c5c47ad51947c7bfe6e9110` |
| Public download verification receipt | `3aab911b012049766c338e4360900353b4757f69de658cec9aaed0b7be56af34` |
| AppImage upgrade receipt | `9c01368cdf5b7ab78986ae42326299dede07e429e5e258b2b5ddeec4b316da0a` |
| AUR rebuild receipt | `f2ce3cef242fd592edf78d6cc9477a067dbc379c2da860cc4b6d416de04e9b6a` |
| Viper 8Khz desktop | `a4b05293820b106a4de6b653a1362232ccafc3679bd9583374f18cbbd4deed77` |
| Cobra desktop | `d3b3bb34cbcb80913b915a6cb7f3377d89e098ee8bcdc7725059166685042cb8` |
| DeathAdder V3 desktop | `9a0c0e5b2f781175d02b689cd7eb3e86dd536190734653d28b5c6385bc10b004` |
| Viper V3 HyperSpeed desktop | `eb740e223e322120b40e2277abddf9d69e634f460fbaba504d28461a3c4cee7a` |
| DeathAdder V4 Pro desktop | `b60af242f7cca2eba11cac3f190a2f10bdf4555800b0c2d73448d253cd895abe` |
| Viper V4 Pro desktop | `3ae848711e8b73ff4bca1452c327eb99cba24676cff4bc68202e5820ee275683` |

The [product page](https://razinux.thim.dev/) matches GitHub Pages commit `ddd18f07a304a2f8d778bdd0791ae896c133f70d` with live HTML SHA-256 `a196893930959bba671c6c5a13848cac030cf5c1c4a338013428919206a8a646`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.14) · [Release notes](releases/v0.1.14.md) · [Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50653157217) · [Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50655747842) · [Publication](https://github.com/jonasthim/razinux/actions/runs/50656137050)

Source commit `de00556a5a147be1e9f5d7961b84e24355e05a11`.

## Verified 0.1.15 release

The exact packaged desktop edited the BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4 saved equaliser banks. The three isolated trials exercised preset selection, manual ten-band editing, restore defaults and flatten. They verified the original standard and available esports banks and the complete saved workspace after restarting. The profiles remained unassigned to local hardware. Physical endpoint application remains pending.

An isolated AppImage upgrade replaced an idle protocol 79 resident with protocol 80. The binary AUR recipe rebuilt against the accepted Arch package and matched its executables, setup utility and device-access policy payload.

All ten public downloads matched the accepted build of `f8a2a9b1eddfc530a93a986a93ee6a8e268a69e0` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `c34375edb007d5d756f7f4b368c768fcc78fed02c82718b08d792756a40791de`
- BlackShark V2 HyperSpeed desktop receipt SHA-256 `1959c5b86b95fa94c4c17b09f3a054c40b613f81b3b0866fb77c537828ca41dd`
- Kraken V3 Pro desktop receipt SHA-256 `54dcc577aa6b20ada129e9378cbdcca3d2bda024c0f0b710dfc2a39847b9772d`
- Kraken V4 desktop receipt SHA-256 `91e14add94f5a1491c0225bac492335088aaa367fc7d8be889bee7deaa94c365`
- AppImage upgrade receipt manifest SHA-256 `93c863ec4c646bb7d826d4f0d1e5b002802381653857613a08fd13fe86ffe015`
- Binary AUR rebuild receipt manifest SHA-256 `e25c23f0c8766f7fb8c7a81fabed805e537c5a37f0fd90b5cf072307363f5721`
- Public download verification receipt SHA-256 `35428d8ffd3d7575e72f3473b54c983d4d0952b84c54e24803b5d2fc132f54be`

The [product page](https://razinux.thim.dev/) matched GitHub Pages commit `5facb6dde0af63e6b31e2607f75010a39fb6808c` with live HTML SHA-256 `1659b533f05bd55c30c40a3ddf83168020793daa60d31f93a21caa5ec6402fc6`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.15) ·
[Release notes](releases/v0.1.15.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50658094734) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50659944213) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50660589373)

## Verified 0.1.16 release

The exact packaged desktop edited saved bass boost, sound normalisation and voice clarity for BlackShark V2 HyperSpeed, Kraken V3 Pro and Kraken V4. Three isolated desktop trials exercised the measured independent switches and the Kraken V4 mutually exclusive enhancement control, preserving other settings and confirming the saved workspace after restarting. The profiles remained unassigned to local hardware. Physical endpoint application remains pending.

An isolated AppImage upgrade replaced an idle protocol 80 resident with protocol 81. The binary AUR recipe rebuilt against the accepted Arch package and matched its executables, setup utility and device-access policy payload.

All ten public downloads matched the accepted build of `96120177f266dad3699d4bff80a29b1b141efdcb` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `d78d727ca14795e661b4bc958251827af1eaf8b643fa4200cf135d8afb1e19bc`
- BlackShark V2 HyperSpeed desktop receipt SHA-256 `7a455c164901ccacd0570878144713685ed91bf802c356e1947c2a8b54fb10ba`
- Kraken V3 Pro desktop receipt SHA-256 `97c64e8bfef5a6f35c62151e50545d4762b5087d09ddfea4e94c3117473a2048`
- Kraken V4 desktop receipt SHA-256 `c8b4b5dd84f71a4a9e8152ce0a282c822e5275edff12602304d8ade77dd08059`
- AppImage upgrade receipt manifest SHA-256 `2fff2de4776e608953148e1bd6e450ef8ed65be4740488068199bce08ebc8c16`
- Binary AUR rebuild receipt manifest SHA-256 `8297e828d28c7f27ca1ad84d87bbb115e482eb5b01259a143b200e58312614ee`
- Public download verification receipt SHA-256 `e79f027f69430586594dbbe15fbf9bb0dd8f3b6c850d3a824caae946d4317336`

The [product page](https://razinux.thim.dev/) matched deployed GitHub Pages commit `ec1b3b38dfea60abc4820439bbc3e3441ab04752` with live HTML SHA-256 `4e060a3a40eead016528aa1b9b6dc830dcb6cf195e3a01cfb82870a8f7ef59a3`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.16) ·
[Release notes](releases/v0.1.16.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50661422887) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50663405170) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50663797390)

## Verified 0.1.17 release

Ten exact packaged desktop trials edited the measured saved DPI stages and wired polling for the additional legacy wired mouse variants. The complete saved profiles were verified after restarting, including independent axes where exposed and variant-specific limits. Physical application remains pending.

The isolated AppImage upgrade replaced an idle protocol 81 resident with protocol 82. The binary AUR recipe rebuilt against the accepted Arch package and matched its packaged payload.

All ten public downloads matched the accepted build of `7a85bb2064f1f48a7fa5ec390a414bd6ca60ee51` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `0b353496fe204ed4a2266105df636f21cce3bc3f5725d8fdb9afcbbbae4286e1`
- Product 70 desktop receipt SHA-256 `96c37635f7b5cdf71c36ce683db11d8df1aec6937122366c4ab8a4124b39c537`
- Product 92 desktop receipt SHA-256 `45f890d4b14274e2d6a03c334d6247457cdfd9e91804bd5c37642e8906641fc4`
- Product 108 desktop receipt SHA-256 `86d91d922655847d29561aec2d495a4cdfad506080bb0af545f8b240ddec9e63`
- Product 110 desktop receipt SHA-256 `361cb2daa343e4b0c6a187ca553d159144530756738879e74e53c8009b742691`
- Product 113 desktop receipt SHA-256 `e5cbc99e80e828e2311baf545fc8cb0a5a526b9c9df9e50bf81d19e85b9594b2`
- Product 120 desktop receipt SHA-256 `36a50e1127a02109a24f5d67be8ef380d3c11e0e1afd99cbd98ed0631dbc2d8c`
- Product 132 desktop receipt SHA-256 `882c0d4f8fbdfb3f35b9a1b1d6c679a1b47491832fc713d8a862eda2dd83c0a7`
- Product 133 desktop receipt SHA-256 `43f24ad0ce6db952ca0a3ad04a4b034ad7ed849062cf5331e54b8a03f83adfcc`
- Product 150 desktop receipt SHA-256 `4dd6cbc2e0cce8d579e79da8b43524bc67782ea71509bd062564da9ad8bb35e7`
- Product 152 desktop receipt SHA-256 `359e464bba4716b13d0971ba4bd33abfda7eef64929f32d0b219c7935f0b2342`
- AppImage upgrade receipt manifest SHA-256 `900119d0d6252c4cfa646ae04bee8f642b245870ce18071c80cc2eb4f099def9`
- Binary AUR rebuild receipt manifest SHA-256 `cee6fd9bda45526bd490448766f99bc3ed5560e46fe3bbbd7d4b8033f3428623`
- Public download verification receipt SHA-256 `7624996cf4996fcfd6359ad178d093419a9e8e018517a4160f19a2dc7a898e03`

The [product page](https://razinux.thim.dev/) matched deployed GitHub Pages commit `414bbab00e13d60e82c52f509c2e04a9655b214a` with live HTML SHA-256 `51eceea9b8e9dc7db8a8af97fd56988b9795bfdea5a99847ea5243a37ba72533`.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.17) ·
[Release notes](releases/v0.1.17.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50665649755) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50667539729) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50668022806)

## Verified 0.1.18 release

Ten packaged desktop trials enabled and disabled individual saved sensitivity stages for the measured Mamba Elite, DeathAdder Elite, DeathAdder Essential, Viper, DeathAdder V2, Basilisk V2 and Naga X wired variants. Each trial preserved saved DPI values, the two-stage minimum and unrelated settings, then reopened the saved workspace. The trials used isolated devices-off sessions. Physical application remains pending.

The packaged AppImage retired an idle protocol 82 resident and started protocol 83. The binary AUR recipe rebuilt against the accepted Arch package and matched its executable and device-access payload. All ten public downloads matched the accepted build of `005b585469fde5a492cd6ec0487109370d0df55b` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `5712a8e48f7bb765f18d92b4b4c7f2944f9503dcf686c251df259b105f66b6c7`
- AppImage upgrade receipt manifest SHA-256 `a87ac9c8a51398453a6ec558503d894dc8349e3a655e05e826af17dcc088c678`
- Binary AUR rebuild receipt manifest SHA-256 `cbe7d2e9b0e5202d629337d57750abf8ffe302cc8e7416004a89704bf2f9764f`
- Public download verification receipt SHA-256 `3196a066ab67a7e7535ec6ee1f6f0a668c2ebac5be5ee91d986fcd107c6cf8de`

| Product | Packaged desktop receipt SHA-256 |
| --- | --- |
| 70 | `f6c086cc4dd6316d6be3670a669ebc62a8945699b3fc526826614175b067981e` |
| 92 | `cc2038376be7369987a8768dee7f93c907d971538ffc086c6252cfabe595f6ab` |
| 108 | `daec34bc5f8e6e3ded3d0da4a76a36788d084748fede1bc31e7ed2c35715b23b` |
| 110 | `58aa7687aabba93086cb8b74c25808da74b60a8a1fb19decc787dd913a26064c` |
| 113 | `4d92f0e52130b4a4d4bd8b1dd5278f8b78602a235b84ae5d62f83015d3aa330e` |
| 120 | `e45118fde4e95810a0820df8ea978f58dc2a802bda7f3f5cdde4be158c5dec6b` |
| 132 | `97dd22daf2927cbbb7c9ba54b3eae7cc16ebdd39f03cbdcdfaf668f0e1021774` |
| 133 | `f4fc291175bbc460bae388ef9bc393d50db0d7a520ad471912ea737328769a8d` |
| 150 | `62e0234456c73c2497fd0569b89ea0a2690353fff09e80a3aca8e904c40621ab` |
| 152 | `bc5848770d175d4fa7e944afce9b8c5d8ef1147e63cc2cbc2daf0ddaa520c8ef` |

The product page was deployed from Pages commit `4c7f0df34bc66d1a579e4c840d595e6f472caba0`. Live HTML SHA-256 `410ccdeae79f2c9ebb55fb84011f71f812f7c5f307d53d061aa18531b30c4e25` matched the deployed file.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.18) ·
[Release notes](releases/v0.1.18.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50670701443) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50672133872) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50672779232) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.33 release

The consolidated regular release incorporates the measured development milestones 0.1.19–0.1.32 and the 0.1.33 legacy keyboard Lighting implementation. Sixty-eight isolated packaged desktop trials checked the saved mouse, keyboard and headset editors and reopened their complete saved workspaces. The PR package executables and the exact main package executables had identical hashes. The AppImage upgrade retired an idle protocol 83 resident and opened the saved workspace using protocol 98. The AUR recipe rebuilt against the accepted Arch package and matched its executable and device-access payload. All ten public downloads matched the accepted build of `e1af183b6f63007cba6cf9900ae9a363a44a1e43` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `321e058ffc2e111db1ea192cc02205e6d77c2badc7e9f6e4f7357ddfb864613a`
- Packaged desktop receipt manifest SHA-256 `0d95d8fcc6bcff6106ef93f5b76081d982a195a11f14557f85ff6b37543b5f53`
- AppImage upgrade receipt manifest SHA-256 `6d0070a5f950ad6cd91f2408ea69e255de05b3735d2da00a02ac8efd1b8abae2`
- Binary AUR rebuild receipt manifest SHA-256 `9f197a73b0c06fc0bbbbc613d985b38bf5fbc5f23e7dbede3bcea47d50970b3e`
- Public download verification receipt SHA-256 `3203c110b5f4798b15ed9b59913ce5ad2f299580240d647b522cf2dfbd630429`

| Desktop acceptance group | Passing trials |
| --- | --- |
| Wired buttons | 10 |
| Wired brightness | 3 |
| Wired effects | 7 |
| Pro lighting | 4 |
| Modern lighting | 2 |
| Basilisk pro lighting | 1 |
| Digital keyboard effects | 6 |
| Extended keyboard effects | 2 |
| Headset microphone | 3 |
| Headset microphone eq | 3 |
| Expanded keyboard profiles | 6 |
| Expanded keyboard lighting | 6 |
| Legacy keyboard profiles | 8 |
| Legacy keyboard lighting | 7 |

The product page was deployed from Pages commit `af36d2f588b637cb72dd2d9dd8b25832fb11771d`. Live HTTPS HTML SHA-256 `0d7d1bb5cefdc24cd539f6ce74e70891e0f3aebea9d720174bd676d505f955b0` matched the source page. Physical application, per-key lighting, device-side macro execution and DSP equivalence remain pending for the affected models. Receiver effect readback is released for the mapped report format with positive active-link Rust hardware acceptance pending.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.33) ·
[Release notes](releases/v0.1.33.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50675611836) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50677605045) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50677998361) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.37 release

The regular release consolidates development milestones 0.1.34–0.1.36 and 0.1.37 saved Lighting for nine additional older wired mice. Thirty-six isolated packaged desktop trials checked their saved Performance, stage visibility, Buttons, sideplate layouts and Lighting editors. The PR package executables and exact main package executables had identical hashes. The AppImage upgrade retired an idle protocol 98 resident and reopened the saved workspace using protocol 102. The binary AUR recipe rebuilt against the accepted Arch package and matched its executable and device-access payload. All ten public downloads matched the accepted build of `9025faecedff6020c1dfeabe979d96e66af23f52` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `0474cc852cdd3a8359b4d1aee75550de3e937a5884b7fd03b954e57266614267`
- Packaged desktop receipt manifest SHA-256 `3eb6b44ab9fec425bde302cc08bfe2d6f266fa2cafa3369fadcbd0da21084787`
- AppImage upgrade receipt manifest SHA-256 `1508c303cbad21a5abdf8d908c3958eb441fe35f87f866d863b4b981875cdf9f`
- Binary AUR rebuild receipt manifest SHA-256 `403c10e5d4e73ad154117533e7ceb1380aef0f3bd0d1bfd0fb0a9877d6404df5`
- Public download verification receipt SHA-256 `c1e3cb3806189cf17232230a31adabd48cb559e1ae73eac8a7f009f5ab3cf4dc`

| Desktop acceptance group | Passing trials |
| --- | --- |
| Wired performance | 9 |
| Stage visibility | 9 |
| Wired buttons | 5 |
| Naga buttons | 4 |
| Wired lighting | 9 |

The product page was deployed from Pages commit `dcc1912ea9e5a4e61667d7bfaa41fe64a64bb61f`. Live HTTPS HTML SHA-256 `8991c2e2d449a7a512dbe0cd8874063b0ae97ffbb7bf069d9ecaa675eb51e50a` matched the source page, which contains 61 device cards. Physical application and firmware equivalence remain pending for the additional models.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.37) ·
[Release notes](releases/v0.1.37.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50680493847) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50681936325) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50682399152) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.41 release

The regular release consolidates development milestones 0.1.38–0.1.40 and 0.1.41 saved Performance across thirty additional mouse catalogue products. Sixty-eight isolated packaged desktop trials checked their saved Performance, stage visibility and model-specific polling controls. The exact PR and main packaged executables matched byte for byte. The AppImage upgrade retired an idle protocol 102 resident and reopened the workspace using protocol 106. The binary AUR recipe rebuilt against the accepted Arch package and matched its executable and device-access payload. All ten public downloads matched the accepted build of `04ee6beff5221cc8dda4f633dfac282e55ed8733` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `b261b806d3d36f3651887b317cacb82898738eef9cefa764c4118b0c97167b9e`.
- Exact packaged desktop acceptance SHA-256 `a48cd4d8d1af846178cc3fa8d445538f0d6c68a79ffda96303c27a0c2ff0c4e3`.
- AppImage upgrade receipt SHA-256 `e4911ddcdecf3f834faf1c1d65af0c9298c7c18f8825d70a0d95b1aafd2ade85`.
- AUR recipe receipt SHA-256 `7ec3fcf630f27ca451654f50abb94570592541d07f5842f174a3c05239bd93ec`.
- Public download verification SHA-256 `ced7b35abbe36bfad6c8d78bf217734ffe487db28d7ae4341516a4e6fbbf396e`.

The product page was deployed from Pages commit `0945877b7ff439c39bd5164e31d8b9996ba49599`. Live HTTPS HTML SHA-256 `a6cb4b7aedee2d924a4b9bd7f51aa85b0d3fd04268b730ded12de2ace4987f31` matched the source, which contains 91 device cards. Physical application, extra connection modes and the separate Pro Click V2 device-level settings remain pending.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.41) ·
[Release notes](releases/v0.1.41.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50688004637) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50689827061) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50690106815) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.43 release

The regular release adds saved Buttons and macro editing for twenty-five more mouse catalogue products, including four explicit wheel-mode editors. All twenty-nine exact packaged desktop trials passed and the PR and main packaged executables matched byte for byte. The AppImage upgrade retired the protocol 106 resident and reopened the workspace using protocol 108. The binary AUR recipe rebuilt against the accepted Arch package. All ten public downloads matched the accepted build of `dd2d22c7b7719d58b0d23a3a735b48bcf1720d3d`.

- Packaged desktop acceptance SHA-256 `3c7ce07c35b8bdab5606a5f740bc2061d02fa6b68b34193ead7b701666fd5d80`.
- AppImage upgrade receipt SHA-256 `445445c53e5c9e9b3b4677322ed9b95e2a858457e56509e80b27a14c4ffc36d9`.
- Public download verification SHA-256 `36b021582653a2422a90dbedd760d46f72fd268a9e02aa02b5ad513a55d54033`.

The product page was deployed from Pages commit `5171bfafa61f1fe536c52077cfebf80522863cb1`. Its live HTTPS HTML SHA-256 `783e98f30024b248fa96ae915bacdd7b494017ec07bc592d45c9c40023a42a8d` matched the source with 91 device cards. Physical application and firmware defaults remain pending.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.43) ·
[Release notes](releases/v0.1.43.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50690478882) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50692093955) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50692714999) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.46 release

The regular release consolidates seven more saved Buttons editors across milestones 0.1.44–0.1.46, including distinct Naga V3 Pro sideplate mappings and both Pro Click V2 application profiles. All thirty-six exact packaged desktop trials passed, covering those seven products and twenty-nine prior editor cases. The exact PR and main packaged executables matched byte for byte. The AppImage upgrade retired the protocol 108 resident and reopened the workspace using protocol 111. The binary AUR recipe rebuilt against the accepted Arch package. All ten public downloads matched the accepted build of `57c6fe2234a841edfc513d16a7dbcda5e97f0122` and its nonpublishing preview.

- Accepted checksum manifest SHA-256 `70dd1f7b9a96dd5dbbf175fd41977626f76e417d3ac9749a05a9e8892a00dc97`.
- Exact packaged desktop acceptance SHA-256 `931ffc10aa76a15afdd3c32e63d236bbe5c1ba0d4ccedd98a118eca51eab6b86`.
- AppImage upgrade receipt SHA-256 `d18d6dc466a6ad6aa2eadd1ee5eb858e5e961dfa1ef6ed81596df6263241f941`.
- AUR recipe receipt SHA-256 `078003f3aa8ff74b4a203d128acbdf5afc9475e7fb1b2566d92657d6549f9917`.
- Public download verification SHA-256 `e511bb9a50291200b13c497768dd4297d803616c0bebabdc758f722f966deb4d`.

GitHub Pages deployed commit `581f4e7d5f452e3656e81facee12ff600003660f`. The live HTTPS HTML SHA-256 `06a756631dfbc7fdbfe8d840ea8122fcf9859efcc167cf734c4ed27cb57cac18` matched the source, which contains 93 device cards. Physical application, live sideplate detection and advanced actions remain pending.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.46) ·
[Release notes](releases/v0.1.46.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50694766174) ·
[Nonpublishing preview](https://github.com/jonasthim/razinux/actions/runs/50696397411) ·
[Publication](https://github.com/jonasthim/razinux/actions/runs/50696684982) ·
[Product page](https://razinux.thim.dev/)

## Verified 0.1.50 release

The regular release consolidates saved Lighting for twenty-two more mouse products across milestones 0.1.47–0.1.50, including Naga V3 Pro, Krakoff quick effects and both Pro Click V2 application profiles. All twenty-two exact packaged desktop trials passed. The accepted main executables matched the PR package byte for byte. The AppImage upgrade retired the protocol 111 resident and reopened the workspace using protocol 115. The binary AUR recipe rebuilt against the accepted Arch package. All ten public downloads matched the accepted build of `2d297a382d8b6bdedc7a44eeaeb01a2a17ffd488` and the retained preview.

- Accepted checksum manifest SHA-256 `ccc0c410b40633b9d7c097d5be02aa784af5ab5e03ecf88d228de132faba226d`.
- Exact packaged desktop acceptance SHA-256 `4082489368202dfc68b2e589913488afa2cbcc9031f8b5aae1125737a7880794`.
- AppImage upgrade receipt SHA-256 `7f44e69fc5095b04578056b5de1aece7ebcdc897852ddd80b339d1d6fad08459`.
- AUR recipe receipt SHA-256 `e3ee69aada251dd04bad9c8db04398cc075f950df8a778faf3ac6559cde0937e`.
- Accepted preview verification SHA-256 `593455ea022d26b94d0eb58b5173bb0521bb8d4d0212f727473d8b101863fe46`.
- Public download verification SHA-256 `fafa352cc1b03e0c403081fdbbed6dc8f77b8cdd42bf4c03066463c149ed458b`.

The acceptance-record workflow published the reviewed exact-source candidate. The product page displays the additional Lighting controls across its 93 device cards. GitHub Pages commit `8b48a32b853b69fde7507cf87e57f2e2463ba1b1` matched the live HTTPS HTML SHA-256 `733118138fd24d4c726b0197539318617deacfc4f0406aee14ba642aebff1bf1`. Physical lighting application, device-level defaults for the Pro Click V2 models and other hardware validation remain pending in this release.

[Downloads](https://github.com/jonasthim/razinux/releases/tag/v0.1.50) ·
[Release notes](releases/v0.1.50.md) ·
[Exact main CI](https://github.com/jonasthim/razinux/actions/runs/50698231239) ·
[Acceptance record and publication](https://github.com/jonasthim/razinux/actions/runs/50702471325) ·
[Product page](https://razinux.thim.dev/)
