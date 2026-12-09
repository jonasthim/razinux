# Razinux AppImage runtime source and relinking

This is the complete source/relink companion for the separate AppImage runtime.
It includes pinned runtime/library source archives, all applied patches, source
recipes, full licences and per-file notices. Razinux's Rust application has its
separate MIT licence. Runtime source is unchanged; the library modifications
and exact inputs are recorded in `inputs/runtime-inputs.json` and `NOTICE`.

Build as an ordinary user in a new private directory. Required tools are Bash,
GNU coreutils/tar/binutils (including GNU bfd), GCC, Clang with compiler-rt for
configuration probes, Python3.12+, Meson, Ninja, GNU make, Autoconf, Automake,
Libtool, pkg-config, patch, xz and Linux UAPI development headers. On Ubuntu24.04
these are supplied by build-essential, clang, libclang-rt-dev, binutils,
python3, meson, ninja-build, autoconf, automake, libtool, pkg-config,
linux-libc-dev, patch, xz-utils and file. Prepare build tools before disabling
network access. No build-tool binary or prepared host sysroot is supplied here.

From this extracted directory, choose a new absolute work path:

```sh
unshare --user --map-current-user --net \
  bash ./relink-runtime.sh "$PWD/inputs" "$PWD/rebuilt"
unshare --user --map-current-user --net \
  bash ./verify-fuse-relink.sh "$PWD/rebuilt"
```

An ordinary-user prepared container with `--network=none` is an alternative
when the host disables unprivileged user/network namespaces. The build installs
only into its new private sysroot. Original source checksums are verified first.
The baseline `rebuilt/runtime` uses only the six named source-built libraries
and musl startup objects; its map rejects implicit compiler runtime inputs.
Results and component logs are under the chosen work directory.

The second command is an acceptance fixture: it changes only a harmless FUSE
version string, rebuilds that library and relinks the unchanged runtime object.
It proves the changed library is actually linked, runs runtime version/help,
and records different output hashes. Use `runtime` for the production baseline;
`runtime-modified` is deliberately a test artifact. To make your own changes,
edit the extracted library source, rebuild/install it into the private sysroot
and repeat the documented link command in the recipe. No original relocatable
object is required: complete source is provided for both library and runtime.

The full source companion is also inside the AppImage's licence directory.
The release manifest records source/recipe/runtime hashes and actual build tool
versions. An independently rebuilt runtime need not match the official binary
or another toolchain byte for byte. Preserve the licence and modification
notices when redistributing your modified runtime.
