#!/bin/bash
# Acceptance-only benign FUSE source mutation; run after relink-runtime.sh.
set -euo pipefail
[[ $(id -u) != 0 ]]
work=$(realpath "${1:?completed private build root required}")
sysroot="$work/sysroot"
[[ -f "$work/build-result.json" && ! -e "$work/relink-result.json" ]]
export TMPDIR="$work/tmp" PYTHONDONTWRITEBYTECODE=1 SOURCE_DATE_EPOCH=1792442129
export CC="$work/musl-clang"
cp "$work/runtime" "$work/runtime-original"
python3 - "$work" <<'PY'
import pathlib,sys
work=pathlib.Path(sys.argv[1]);p=work/'fuse-3.15.0/lib/fuse.c';s=p.read_text()
old='const char *fuse_pkgversion(void)\n{\n\treturn PACKAGE_VERSION;\n}'
assert s.count(old)==1
new='/* Source-relink acceptance fixture changed 2026-12-09; not a production library. */\nconst char *fuse_pkgversion(void)\n{\n\treturn "3.15.0-razinux-relink-proof";\n}'
p.write_text(s.replace(old,new))
PY
meson compile -C "$work/fuse-build" -j4 > "$work/logs/fuse-mutated-build.log" 2>&1
DESTDIR="$sysroot" meson install -C "$work/fuse-build" > "$work/logs/fuse-mutated-install.log" 2>&1
runtime="$work/type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/src/runtime"
(
 cd "$runtime"
 "$CC" -nostdlib "$sysroot/usr/lib/rcrt1.o" "$sysroot/usr/lib/crti.o" "$work/runtime.o" -T data_sections.ld -Wl,--gc-sections,-Map="$work/runtime-modified.map" -L"$sysroot/usr/lib" -lsquashfuse -lsquashfuse_ll -lzstd -lz -lfuse3 -lmimalloc -lc "$sysroot/usr/lib/crtn.o" -o "$work/runtime-modified"
 strip --strip-debug --strip-unneeded "$work/runtime-modified"
 printf 'AI\002' | dd of="$work/runtime-modified" bs=1 count=3 seek=8 conv=notrunc status=none
 "$work/runtime-modified" --appimage-version
 "$work/runtime-modified" --appimage-help
) > "$work/logs/runtime-modified.log" 2>&1
cat > "$work/fuse-version-probe.c" <<'C'
#include <stdio.h>
extern const char *fuse_pkgversion(void);
int main(void) { puts(fuse_pkgversion()); return 0; }
C
"$CC" -nostdlib "$sysroot/usr/lib/rcrt1.o" "$sysroot/usr/lib/crti.o" "$work/fuse-version-probe.c" -L"$sysroot/usr/lib" -lfuse3 -lc "$sysroot/usr/lib/crtn.o" -o "$work/fuse-version-probe"
[[ $("$work/fuse-version-probe") = 3.15.0-razinux-relink-proof ]]
python3 - "$work" <<'PY'
import pathlib,sys,hashlib,json
work=pathlib.Path(sys.argv[1]);sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
baseline=sha(work/'runtime-original');modified=sha(work/'runtime-modified');assert baseline!=modified
assert b'3.15.0-razinux-relink-proof' in (work/'runtime-modified').read_bytes()
source=work/'type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/src/runtime/runtime.c'
assert sha(source)=='e90a7685e1e11cd422bbc9cc0032c975ef9ca998e3c3708050c1c5134286f618'
loads=[x[5:].strip() for x in (work/'runtime-modified.map').read_text().splitlines() if x.startswith('LOAD ')]
assert len(loads)==11 and all(p.startswith(str(work)+'/') for p in loads),loads
result={'baseline_sha256':baseline,'modified_sha256':modified,'fuse_version_probe':'3.15.0-razinux-relink-proof','runtime_source_unchanged':True,'all_link_inputs_private':True,'modified_runtime_bytes':(work/'runtime-modified').stat().st_size}
(work/'relink-result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2))
PY
