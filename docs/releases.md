# Releases before 1.0

The maintainer requested continuous development through 1.0 and prereleases along the way. Before 1.0, internal APIs, profile formats and storage schemas may change freely; there is no backward compatibility guarantee and no compatibility-adapter requirement. Keep errors explicit and preserve user files rather than silently deleting incompatible data.

A release version describes a tested artifact, not completeness. Alpha notes must state which workflows run against sample data, which hardware operations are physically accepted, and what remains in docs/parity.md. Only a verified full feature set may be labelled 1.0.

Release destination: github.com/jonasthim/razinux. Packaging and CI are developed alongside the handoff tasks; published binaries must exclude private .analysis artifacts and all vendor source/binaries/assets. Bundled fonts retain their OFL notices.

CI is defined in .github/workflows/ci.yml, with pinned action commits and a Rust 1.95.0 job for formatting, strict Clippy, workspace tests, build and an ordinary-user Xvfb native smoke test. These are source checks, not a released hardware-control product. Release packaging and tagged prerelease publication are still being implemented.

Device access is part of native system-package integration, with no root GUI or daemon. Existing OS permissions are reused when sufficient. Manual administrator rule installation is a development/repair fallback, not a mandatory normal-user onboarding step. Portable/user-local installs diagnose missing system access explicitly. Policies must cover the supported transports and whole device families rather than a single model.

Maintainer requirement (2026-12-08): the installer must install the required device-access policy for Razinux. System packages perform this through their normal privileged installation step; portable/user-local installation must provide an explicit installer integration step when system policy is absent. Reuse an adequate installed policy and keep application processes unprivileged. Do not rely on an unrelated application having installed permission rules. Test policy files and installer actions against a staging root; do not mutate the development workstation's live permissions during automated tests.
