#!/bin/bash
# Pinned source-only runtime rebuild/relink; never installs on the host. Invoke in an
# ordinary-user private network namespace after fetching all pinned inputs.
set -euo pipefail
[[ $(id -u) != 0 ]] || { echo 'ordinary user required' >&2; exit 1; }
inputs=$(realpath "${1:?input source cache required}")
work=${2:?new absolute private work directory required}
[[ $work = /* && ! -e $work ]]
for tool in clang gcc ld.bfd make ar ranlib strip readelf objcopy autoconf automake aclocal autoreconf libtoolize pkg-config meson ninja python3 patch tar file; do command -v "$tool" >/dev/null || { echo "Missing build prerequisite: $tool" >&2; exit 1; }; done
mkdir -m 700 "$work"
mkdir -m 700 "$work/logs" "$work/tmp"
export TMPDIR="$work/tmp" PYTHONDONTWRITEBYTECODE=1
unset CC CXX CFLAGS CPPFLAGS LDFLAGS LIBS CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH LIBRARY_PATH PKG_CONFIG_PATH
export SOURCE_DATE_EPOCH=1792442129
printf "UID=%s\n" "$(id -u)"
cat /proc/net/route
/usr/bin/clang --version
/usr/bin/gcc --version | head -1
/usr/bin/ld.bfd --version | head -1
python3 - "$inputs" "$work" <<'PY'
import sys,pathlib,tarfile,hashlib,json,re,subprocess
inputs,work=map(pathlib.Path,sys.argv[1:])
manifest=json.loads((inputs/'runtime-inputs.json').read_text())
assert manifest['schema']==1
for x in manifest['entries']:
 p=inputs/x['path'];assert len(p.read_bytes())==x['size'] and hashlib.sha256(p.read_bytes()).hexdigest()==x['sha256'],x['path']
for name in ['musl-1.2.5.tar.gz','fuse-3.15.0.tar.xz','squashfuse-0.5.2.tar.gz','mimalloc-2.1.7.tar.gz','zstd-1.5.6.tar.gz','zlib-1.3.2.tar.gz','type2-runtime-fedfad51.tar.gz']:
 p=inputs/name
 with tarfile.open(p) as t:t.extractall(work,filter='data')
for origin,folder in [('main/musl','musl-1.2.5'),('main/zlib','zlib-1.3.2'),('community/mimalloc2','mimalloc-2.1.7')]:
 recipe=(inputs/'aports'/origin/'APKBUILD').read_text()
 for sha,name in re.findall(r'^([0-9a-f]{128})\s+([^\n]+)$',recipe,re.M):
  if not name.endswith('.patch'):continue
  patch=inputs/'aports'/origin/name;assert hashlib.sha512(patch.read_bytes()).hexdigest()==sha,name
  subprocess.run(['patch','-p1','-i',str(patch)],cwd=work/folder,stdout=subprocess.DEVNULL,check=True)
patch=inputs/'patches/libfuse/mount.c.diff';assert hashlib.sha256(patch.read_bytes()).hexdigest()=='1c7fd9e26717545a476b226b083a9f9d05676c180edbd71a04bbd8a73599dc44'
subprocess.run(['patch','-p1','-i',str(patch)],cwd=work/'fuse-3.15.0',stdout=subprocess.DEVNULL,check=True)
changed=work/'fuse-3.15.0/lib/mount.c'
changed.write_text('/* Modified 2026-12-09 for the Razinux runtime build: apply the pinned AppImage mount patch. See the supplied source/relink companion. */\n'+changed.read_text())

PY
sysroot="$work/sysroot"
mkdir -p "$sysroot/usr/include" "$sysroot/usr/lib"
(
 cd "$work/musl-1.2.5"
 ./configure --prefix=/usr --syslibdir=/lib --disable-shared --disable-wrapper
 make -j4
 make DESTDIR="$sysroot" install
) > "$work/logs/musl.log" 2>&1
# Linux UAPI is a normal compiler prerequisite, read-only host headers; no
# glibc include tree or host native libraries enter the private musl sysroot.
for name in linux asm-generic; do
 test -d "/usr/include/$name"
 ln -s "/usr/include/$name" "$sysroot/usr/include/$name"
done
# Debian/Ubuntu split architecture UAPI into the multiarch include directory.
asm_headers=/usr/include/asm
if [ ! -d "$asm_headers" ]; then
 multiarch=$(/usr/bin/gcc -print-multiarch)
 asm_headers="/usr/include/$multiarch/asm"
fi
test -d "$asm_headers"
ln -s "$asm_headers" "$sysroot/usr/include/asm"
python3 - "$work" <<'PY'
import pathlib,sys,shlex
work=pathlib.Path(sys.argv[1]);sysroot=work/'sysroot'
p=work/'musl-clang'
p.write_text('#!/bin/sh\nexec /usr/bin/clang --target=x86_64-linux-musl --sysroot='+shlex.quote(str(sysroot))+' -fuse-ld=bfd -rtlib=compiler-rt -unwindlib=none -static-pie -Wno-unused-command-line-argument "$@"\n');p.chmod(0o700)
PY
export CC="$work/musl-clang" AR=/usr/bin/ar RANLIB=/usr/bin/ranlib
export PKG_CONFIG_LIBDIR="$sysroot/usr/lib/pkgconfig" PKG_CONFIG_SYSROOT_DIR="$sysroot"

(
 export CFLAGS="-fPIC -ffile-prefix-map=$work=."
 meson setup "$work/fuse-build" "$work/fuse-3.15.0" --prefix=/usr --libdir=lib --default-library=static --wrap-mode=nodownload -Dexamples=false -Dtests=false -Dutils=false -Duseroot=false -Dinitscriptdir=
 meson compile -C "$work/fuse-build" -j4
 DESTDIR="$sysroot" meson install -C "$work/fuse-build"
) > "$work/logs/fuse.log" 2>&1
export CFLAGS="-Os -fPIC -ffunction-sections -fdata-sections -ffile-prefix-map=$work=."
(
 cd "$work/zlib-1.3.2"
 ./configure --static --prefix=/usr
 make -j4
 make DESTDIR="$sysroot" install
) > "$work/logs/zlib.log" 2>&1
(
 cd "$work/zstd-1.5.6/lib"
 make -j4 libzstd.a
 cp libzstd.a "$sysroot/usr/lib/"
 cp zstd.h zdict.h zstd_errors.h "$sysroot/usr/include/"
) > "$work/logs/zstd.log" 2>&1
(
 cd "$work/mimalloc-2.1.7"
 "$CC" -std=gnu11 $CFLAGS -DNDEBUG -D_GNU_SOURCE -D__USE_ISOC11 -DMI_SECURE=4 -DMI_STATIC_LIB -DMI_MALLOC_OVERRIDE -DMI_LIBC_MUSL -Iinclude -c src/static.c -o mimalloc.o
 "$AR" rcs "$sysroot/usr/lib/libmimalloc.a" mimalloc.o
) > "$work/logs/mimalloc.log" 2>&1
(
 cd "$work/squashfuse-0.5.2"
 ./autogen.sh
 ./configure --prefix=/usr --disable-shared --enable-static --disable-demo --with-zlib="$sysroot/usr" --with-zstd="$sysroot/usr" --without-xz --without-lzo --without-lz4
 make -j4
 make DESTDIR="$sysroot" install
 mkdir -p "$sysroot/usr/include/squashfuse"
 cp ./*.h "$sysroot/usr/include/squashfuse/"
) > "$work/logs/squashfuse.log" 2>&1
runtime="$work/type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/src/runtime"
(
 cd "$runtime"
 "$CC" -std=gnu99 -Os -D_FILE_OFFSET_BITS=64 '-DGIT_COMMIT="https://github.com/AppImage/type2-runtime/commit/fedfad5"' -ffunction-sections -fdata-sections -Wall -Werror -I"$sysroot/usr/include/squashfuse" -I"$sysroot/usr/include/fuse3" -c runtime.c -o "$work/runtime.o"
 "$CC" -nostdlib "$sysroot/usr/lib/rcrt1.o" "$sysroot/usr/lib/crti.o" "$work/runtime.o" -T data_sections.ld -Wl,--gc-sections,-Map="$work/runtime.map" -L"$sysroot/usr/lib" -lsquashfuse -lsquashfuse_ll -lzstd -lz -lfuse3 -lmimalloc -lc "$sysroot/usr/lib/crtn.o" -o "$work/runtime"
 strip --strip-debug --strip-unneeded "$work/runtime"
 printf 'AI\002' | dd of="$work/runtime" bs=1 count=3 seek=8 conv=notrunc status=none
 "$work/runtime" --appimage-version
 "$work/runtime" --appimage-help
 file "$work/runtime"
 readelf -d "$work/runtime"
) > "$work/logs/runtime.log" 2>&1
printf 'Ordinary-user source build completed: %s\n' "$work/runtime"

python3 - "$work" <<'PYEND'
import pathlib,sys,hashlib,json,re,subprocess
work=pathlib.Path(sys.argv[1]);lines=(work/'runtime.map').read_text().splitlines();loads=[]
for line in lines:
 if not line.startswith('LOAD '):continue
 path=line[5:].strip();assert path.startswith(str(work)+'/'),path;loads.append(path)
assert len(loads)==11,loads
source=work/'type2-runtime-fedfad51acc2860b2916a1eef32ba4a500ff31ef/src/runtime/runtime.c'
assert hashlib.sha256(source.read_bytes()).hexdigest()=='e90a7685e1e11cd422bbc9cc0032c975ef9ca998e3c3708050c1c5134286f618'
tools={name.rsplit('/',1)[-1]:subprocess.check_output([name,'--version'],text=True).splitlines()[0] for name in ['/usr/bin/clang','/usr/bin/gcc','/usr/bin/ld.bfd','meson','ninja','python3']}
report={'runtime_sha256':hashlib.sha256((work/'runtime').read_bytes()).hexdigest(),'runtime_bytes':(work/'runtime').stat().st_size,'runtime_source_unchanged':True,'link_inputs':loads,'build_tools':tools}
(work/'build-result.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
PYEND
