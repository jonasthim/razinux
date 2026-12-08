# Dependency licence provenance

`razinux-dist` collects licence/notice texts from Cargo's resolved target crates, including nested font notices. It conservatively includes resolved packages even where a particular code path is not linked. Package names, versions, original SPDX expressions, authors and public sources appear in the generated notice index; local registry/build paths do not.

Some published workspace crates omit their repository-root licence files. `upstream-sources.json` maps exact crate versions and their packaged `.cargo_vcs_info.json` revisions to unmodified upstream texts, with source URLs and SHA-256 hashes. The builder checks both the revision and hashes. Sources were fetched from the indicated commits through the public GitHub API; repository redirects were resolved to the current canonical owner.

For basic-udev0.1.3, both the published package and its pinned repository declare MIT OR Apache-2.0 without a licence text. The bundle chooses its Apache-2.0 alternative and includes the [canonical Apache-2.0 text](https://www.apache.org/licenses/LICENSE-2.0.txt), the original declaration, authors and source provenance. No source code or device protocol material was copied for this collection.

The first-party Inter, Space Grotesk and JetBrains Mono font notices remain alongside the application's MIT licence. Missing/unreviewed declarations, missing texts, altered pins or symlinked notice files fail release assembly. Dependency changes may require new mappings; do not silently omit notices.

The statically linked Rust standard library is outside Cargo's package graph. Each candidate also includes the actual build toolchain's `share/doc/rust/COPYRIGHT-library.html`, its SHA-256 hash and compiler identity under `rust-standard-library`. The [Rust1.95 copyright documentation](https://github.com/rust-lang/rust/blob/1.95.0/COPYRIGHT) describes that standard-library subset. Missing toolchain notices fail assembly.
