#!/usr/bin/env bash
# Slaxx-VideoCompressor – builds the slim FFmpeg that ships with the app.
# Done by IT-DUMMKOPFEN – GPL-3.0-or-later
#
#   ffmpeg/build.sh linux            on Linux x86_64
#   ffmpeg/build.sh windows          on Linux, cross compiled with mingw-w64
#   ffmpeg/build.sh macos            on a Mac, for the Mac's own processor
#
# Result: src-tauri/binaries/slaxxvc-ffmpeg-<triple>  and  slaxxvc-ffprobe-<triple>
# Every source is fetched from the version pinned below – this script is the
# "complete corresponding source" recipe for the bundled GPL binaries.
set -euo pipefail

OS="${1:?linux | windows | macos}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="${FF_WORK:-$ROOT/ffmpeg/work-$OS}"
OUT="$ROOT/src-tauri/binaries"
PREFIX="$WORK/prefix"
SRC="$WORK/src"
JOBS="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)"

# ── pinned versions ──────────────────────────────────────────────────────────
FFMPEG="https://github.com/FFmpeg/FFmpeg n8.1.4"
X264="https://github.com/mirror/x264 31e19f92f00c7003fa115047ce50978bc98c3a0d"
X265="https://github.com/Multicorewareinc/x265 4.1"
VPX="https://github.com/webmproject/libvpx v1.17.0"
OPUS="https://github.com/xiph/opus v1.6.1"
ZIMG="https://github.com/sekrit-twc/zimg release-3.0.6"
DAV1D="https://github.com/videolan/dav1d 1.5.5"
ZLIB="https://github.com/madler/zlib v1.3.2"
NVENC="https://github.com/FFmpeg/nv-codec-headers n13.0.19.1"
AMF="https://github.com/GPUOpen-LibrariesAndSDKs/AMF v1.5.0"
VPL="https://github.com/intel/libvpl v2.17.0"
IMPLIB="https://github.com/yugr/Implib.so a3e167cf978a5b8a38ec0f710d8c4331e8dcdd9a"

# ── target setup ─────────────────────────────────────────────────────────────
HOST=""; CROSS=""; EXE=""; PIC=""
case "$OS" in
  linux)   TRIPLE=x86_64-unknown-linux-gnu; ARCH=x86_64 ;;
  windows) TRIPLE=x86_64-pc-windows-msvc; ARCH=x86_64; HOST=x86_64-w64-mingw32; CROSS=$HOST-; EXE=.exe ;;
  macos)   ARCH="$(uname -m)"; export MACOSX_DEPLOYMENT_TARGET=11.0
           [[ $ARCH == arm64 ]] && TRIPLE=aarch64-apple-darwin || TRIPLE=x86_64-apple-darwin ;;
  *) echo "unknown target $OS" >&2; exit 1 ;;
esac
if [[ $OS == windows ]]; then
  # the posix-threads variant is needed for std::thread (x265, libvpl)
  mkdir -p "$WORK/bin"
  for t in gcc g++; do
    p="$(command -v $HOST-$t-posix || command -v $HOST-$t)"; ln -sf "$p" "$WORK/bin/$HOST-$t"
  done
  export PATH="$WORK/bin:$PATH"
fi
mkdir -p "$SRC" "$PREFIX/lib/pkgconfig" "$PREFIX/include" "$OUT"
export PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"
[[ $OS == linux ]] && PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"
export PKG_CONFIG_PATH=""
export CFLAGS="-O3 -fPIC" CXXFLAGS="-O3 -fPIC"
[[ $OS == windows ]] && export CFLAGS="-O3" CXXFLAGS="-O3"

fetch() { # fetch <name> <url> <ref>
  local d="$SRC/$1"
  [[ -d $d/.ok ]] && return
  rm -rf "$d"; mkdir -p "$d"; git -C "$d" init -q
  git -C "$d" remote add origin "$2"
  for try in 1 2 3; do
    git -C "$d" fetch -q --depth 1 origin "$3" && break || { [[ $try == 3 ]] && exit 1; sleep 5; }
  done
  git -C "$d" -c advice.detachedHead=false checkout -q FETCH_HEAD

  mkdir "$d/.ok"
}
step() { # step <name> <function>: runs once, keeps a log
  [[ -f $WORK/.done-$1 ]] && return
  echo "── $1"; local t=$SECONDS
  ( set -euo pipefail; "$2" ) > "$WORK/$1.log" 2>&1 &
  if ! wait $!; then tail -60 "$WORK/$1.log"; echo "FAILED: $1" >&2; exit 1; fi
  touch "$WORK/.done-$1"; echo "   ok ($((SECONDS - t)) s)"
}
CM=(-G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$PREFIX" -DCMAKE_INSTALL_LIBDIR=lib
    -DBUILD_SHARED_LIBS=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_POLICY_VERSION_MINIMUM=3.5)
[[ $OS == windows ]] && CM+=(-DCMAKE_SYSTEM_NAME=Windows -DCMAKE_SYSTEM_PROCESSOR=AMD64 -DCMAKE_C_COMPILER=$HOST-gcc
    -DCMAKE_CXX_COMPILER=$HOST-g++ -DCMAKE_RC_COMPILER=$HOST-windres -DCMAKE_FIND_ROOT_PATH="$PREFIX")

# ── libraries ────────────────────────────────────────────────────────────────
b_zlib() {
  fetch zlib $ZLIB; cd "$SRC/zlib"
  if [[ $OS == windows ]]; then
    make -f win32/Makefile.gcc -j$JOBS PREFIX=$CROSS libz.a
    cp libz.a "$PREFIX/lib/"; cp zlib.h zconf.h "$PREFIX/include/"
    printf 'prefix=%s\nName: zlib\nDescription: zlib\nVersion: 1.3.2\nLibs: -L${prefix}/lib -lz\nCflags: -I${prefix}/include\n' "$PREFIX" > "$PREFIX/lib/pkgconfig/zlib.pc"
  else ./configure --static --prefix="$PREFIX"; make -j$JOBS libz.a; make install; fi
}
b_x264() {
  fetch x264 $X264; cd "$SRC/x264"
  ./configure --prefix="$PREFIX" --enable-static --enable-pic --disable-cli --disable-opencl --bit-depth=8 --chroma-format=420 \
    ${HOST:+--host=$HOST --cross-prefix=$CROSS}
  make -j$JOBS; make install
}
b_x265() {
  fetch x265 $X265; rm -rf "$SRC/x265/.git" "$SRC/x265/b"  # without .git the version comes from x265Version.txt
  mkdir -p "$SRC/x265/b"; cd "$SRC/x265/b"
  cmake ../source "${CM[@]}" -DENABLE_SHARED=OFF -DENABLE_CLI=OFF -DENABLE_LIBNUMA=OFF
  make -j$JOBS; make install
  [[ $OS == linux ]] && sed -i 's/-lstdc++/-l:libstdc++.a/; s/-lgcc_s//g' "$PREFIX/lib/pkgconfig/x265.pc"
  [[ $OS == windows ]] && sed -i 's/-lgcc_s//g' "$PREFIX/lib/pkgconfig/x265.pc"
  cat "$PREFIX/lib/pkgconfig/x265.pc"
}
b_vpx() {
  fetch vpx $VPX; cd "$SRC/vpx"
  local t=""; [[ $OS == windows ]] && t="--target=x86_64-win64-gcc"
  CROSS=$CROSS ./configure --prefix="$PREFIX" $t --enable-static --disable-shared --enable-pic --disable-vp8 --enable-vp9 \
    --disable-vp9-highbitdepth --disable-examples --disable-tools --disable-docs --disable-unit-tests --enable-runtime-cpu-detect
  make -j$JOBS; make install
}
b_opus() {
  fetch opus $OPUS; mkdir -p "$SRC/opus/b"; cd "$SRC/opus/b"
  cmake .. "${CM[@]}" -DOPUS_BUILD_PROGRAMS=OFF -DOPUS_BUILD_TESTING=OFF -DOPUS_STACK_PROTECTOR=OFF -DOPUS_FORTIFY_SOURCE=OFF
  make -j$JOBS; make install
}
b_zimg() {
  fetch zimg $ZIMG; cd "$SRC/zimg"
  if [[ $OS == macos ]]; then export STL_LIBS=-lc++; fi
  ./autogen.sh; ./configure --prefix="$PREFIX" --enable-static --disable-shared --with-pic ${HOST:+--host=$HOST}
  make -j$JOBS; make install
  [[ $OS == linux ]] && sed -i 's/-lstdc++/-l:libstdc++.a -lm/' "$PREFIX/lib/pkgconfig/zimg.pc"
  cat "$PREFIX/lib/pkgconfig/zimg.pc"
}
b_dav1d() {
  fetch dav1d $DAV1D; cd "$SRC/dav1d"
  local x=(); if [[ $OS == windows ]]; then x=(--cross-file package/crossfiles/x86_64-w64-mingw32.meson); fi
  meson setup b --prefix "$PREFIX" --libdir lib --buildtype release --default-library static -Denable_tools=false -Denable_tests=false ${x[@]+"${x[@]}"}
  ninja -C b install
}
b_nvenc() { fetch nvenc $NVENC; make -C "$SRC/nvenc" PREFIX="$PREFIX" install; }
b_amf() { fetch amf $AMF; mkdir -p "$PREFIX/include/AMF"; cp -r "$SRC/amf/amf/public/include/." "$PREFIX/include/AMF/"; }
b_vpl() {
  fetch vpl $VPL; mkdir -p "$SRC/vpl/b"; cd "$SRC/vpl/b"
  cmake .. "${CM[@]}" -DBUILD_TOOLS=OFF -DBUILD_EXAMPLES=OFF -DBUILD_TESTS=OFF -DINSTALL_EXAMPLES=OFF -DINSTALL_DEV=ON
  make -j$JOBS; make install
  echo "Libs.private: -lstdc++ -lole32 -luuid -lgdi32 -ladvapi32" >> "$PREFIX/lib/pkgconfig/vpl.pc"
  cat "$PREFIX/lib/pkgconfig/vpl.pc"
}
# Linux: VAAPI (Intel/AMD). Small stubs load libva/libdrm on first use, so FFmpeg
# also starts on systems that do not have these libraries.
b_va() {
  fetch implib $IMPLIB
  local d="$WORK/stubs"; mkdir -p "$d"; cd "$d"
  for l in libdrm.so.2 libva.so.2 libva-drm.so.2; do
    python3 "$SRC/implib/implib-gen.py" --target x86_64-linux-gnu "$(gcc -print-file-name=${l%.2} | xargs readlink -f)" --library-load-name $l -o .
  done
  ls
  for f in *.S *.c; do gcc -O2 -fPIC -c "$f" -o "$f.o"; done
  for n in drm va va-drm; do
    ar rcs "$PREFIX/lib/lib${n}stub.a" lib$n.so*.o
  done
  local v; v=$(PKG_CONFIG_LIBDIR=/usr/lib/x86_64-linux-gnu/pkgconfig pkg-config --modversion libva)
  mkdir -p "$PREFIX/include"; cp -r /usr/include/va "$PREFIX/include/"; cp -r /usr/include/libdrm "$PREFIX/include/"; cp /usr/include/xf86drm*.h "$PREFIX/include/" 
  printf 'prefix=%s\nName: libva\nDescription: x\nVersion: %s\nLibs: -L${prefix}/lib -lvastub -ldl\nCflags: -I${prefix}/include\n' "$PREFIX" "$v" > "$PREFIX/lib/pkgconfig/libva.pc"
  printf 'prefix=%s\nName: libva-drm\nDescription: x\nVersion: %s\nLibs: -L${prefix}/lib -lva-drmstub -lvastub -ldl\nCflags: -I${prefix}/include\n' "$PREFIX" "$v" > "$PREFIX/lib/pkgconfig/libva-drm.pc"
  printf 'prefix=%s\nName: libdrm\nDescription: x\nVersion: 2.4.110\nLibs: -L${prefix}/lib -ldrmstub -ldl\nCflags: -I${prefix}/include -I${prefix}/include/libdrm\n' "$PREFIX" > "$PREFIX/lib/pkgconfig/libdrm.pc"
}

# ── FFmpeg ───────────────────────────────────────────────────────────────────
COMMON=(--prefix="$WORK/ff" --disable-autodetect --disable-debug --disable-doc --disable-network --disable-shared --enable-static
  --disable-encoders --disable-muxers --disable-filters --disable-devices --disable-protocols --disable-hwaccels
  --enable-protocol=file,pipe --enable-gpl --enable-version3 --enable-zlib --pkg-config=pkg-config --pkg-config-flags=--static
  --extra-cflags="-I$PREFIX/include")
LD="-L$PREFIX/lib"
case "$OS" in
  linux)   LD="$LD -static-libgcc" ;;
  windows) COMMON+=(--enable-cross-compile --cross-prefix=$CROSS --arch=x86_64 --target-os=mingw32); LD="$LD -static -static-libgcc -static-libstdc++" ;;
  macos)   COMMON+=(--cc=clang --extra-cflags=-mmacosx-version-min=11.0); LD="$LD -mmacosx-version-min=11.0" ;;
esac
COMMON+=(--extra-ldflags="$LD")

ENC=libx264,libx265,libvpx_vp9,libopus,aac,ac3,mjpeg,pcm_s16le,wrapped_avframe
HW=()
case "$OS" in
  linux)   ENC+=,h264_nvenc,hevc_nvenc,h264_vaapi,hevc_vaapi; HW=(--enable-ffnvcodec --enable-nvenc --enable-vaapi --enable-libdrm) ;;
  windows) ENC+=,h264_nvenc,hevc_nvenc,h264_amf,hevc_amf,h264_qsv,hevc_qsv; HW=(--enable-ffnvcodec --enable-nvenc --enable-amf --enable-libvpl) ;;
  macos)   ENC+=,h264_videotoolbox,hevc_videotoolbox; HW=(--enable-videotoolbox --enable-hwaccel=h264_videotoolbox,hevc_videotoolbox,prores_videotoolbox,vp9_videotoolbox) ;;
esac
b_ffmpeg() {
  fetch ffmpeg $FFMPEG; rm -rf "$WORK/bf"; mkdir -p "$WORK/bf"; cd "$WORK/bf"
  "$SRC/ffmpeg/configure" "${COMMON[@]}" "${HW[@]}" --disable-ffplay --disable-ffprobe \
    --enable-libx264 --enable-libx265 --enable-libvpx --enable-libopus --enable-libzimg --enable-libdav1d \
    --enable-encoder=$ENC \
    --enable-muxer=mp4,mov,matroska,webm,avi,mpegts,image2,image2pipe,mjpeg,null \
    --enable-indev=lavfi \
    --enable-filter=scale,format,noformat,crop,zscale,tonemap,bwdif,setsar,setparams,fps,null,anull,copy,aresample,aformat,anoisesrc,trim,atrim,setpts,asetpts,transpose,hflip,vflip,rotate,hwupload,testsrc2,color,sine \
    || { tail -40 ffbuild/config.log; exit 1; }
  make -j$JOBS ffmpeg$EXE
}
# ffprobe only reads files: built without the encoder libraries it stays small
b_ffprobe() {
  rm -rf "$WORK/bp"; mkdir -p "$WORK/bp"; cd "$WORK/bp"
  "$SRC/ffmpeg/configure" "${COMMON[@]}" --disable-ffplay --disable-ffmpeg --disable-bsfs \
    || { tail -40 ffbuild/config.log; exit 1; }
  make -j$JOBS ffprobe$EXE
}

step zlib b_zlib; step x264 b_x264; step x265 b_x265; step vpx b_vpx; step opus b_opus; step zimg b_zimg; step dav1d b_dav1d
case "$OS" in
  linux)   step nvenc b_nvenc; step va b_va ;;
  windows) step nvenc b_nvenc; step amf b_amf; step vpl b_vpl ;;
esac
step ffmpeg b_ffmpeg
step ffprobe b_ffprobe
STRIP=${CROSS}strip
for t in ffmpeg:bf ffprobe:bp; do
  n=${t%%:*}; cp "$WORK/${t#*:}/$n$EXE" "$OUT/slaxxvc-$n-$TRIPLE$EXE"; $STRIP "$OUT/slaxxvc-$n-$TRIPLE$EXE"
done
[[ $OS == macos ]] && codesign --force -s - "$OUT"/slaxxvc-*
ls -la "$OUT"
