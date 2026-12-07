#!/bin/sh
# Packs Skald's Linux release tarball from this checkout: the release `skald`, which is also the command line
# (D-25), its desktop entry and icons, the Hyprland lines in Hyprland's own language and in Omarchy's Lua
# (D-84), the README, the licence and THIRD-PARTY-NOTICES. The tree inside is laid out as under /usr, so a
# package installs it as it is (packaging/arch).
#
#   packaging/linux/tarball.sh           builds skald in release mode first
#   packaging/linux/tarball.sh BINARY    packs BINARY, built for this checkout's version
#
# The tarball lands in target/dist/skald-VERSION-linux-ARCH.tar.gz, with its SHA-256 beside it in a .sha256 file.
set -eu

usage="usage: packaging/linux/tarball.sh [BINARY]"

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

[ $# -le 1 ] || fail "$usage"
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

version=$(sed -n '/^\[workspace\.package\]/,/^\[/ s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || fail "no version under [workspace.package] in Cargo.toml"

arch=$(uname -m)

# Left to itself, ggml in transcribe.cpp compiles its CPU code for the processor of the machine that builds it,
# and a release built on a runner with AVX-512 died with SIGILL on every processor without it (D-109). On x86_64
# the release is built for x86-64-v3 instead: AVX2, FMA, F16C and BMI2, no AVX-512. Arguments already in
# TRANSCRIBE_CMAKE_ARGS come after these, so they win.
if [ "$arch" = x86_64 ]; then
    floor="-DGGML_NATIVE=OFF -DGGML_SSE42=ON -DGGML_AVX=ON -DGGML_F16C=ON -DGGML_FMA=ON -DGGML_AVX2=ON"
    floor="$floor -DGGML_BMI2=ON -DGGML_AVX_VNNI=OFF -DGGML_AVX512=OFF -DGGML_AVX512_VBMI=OFF"
    floor="$floor -DGGML_AVX512_VNNI=OFF -DGGML_AVX512_BF16=OFF -DGGML_AMX_TILE=OFF -DGGML_AMX_INT8=OFF"
    floor="$floor -DGGML_AMX_BF16=OFF"
    TRANSCRIBE_CMAKE_ARGS="$floor ${TRANSCRIBE_CMAKE_ARGS:-}"
    export TRANSCRIBE_CMAKE_ARGS
fi

if [ $# -eq 1 ]; then
    binary=$1
else
    cargo build --release --locked -p skald
    binary=target/release/skald
fi
[ -x "$binary" ] || fail "$binary is not an executable"
said=$("$binary" --version)
[ "$said" = "skald $version" ] || fail "the binary says '$said', not 'skald $version'"

# The floor, checked in what is packed, whoever built it: no C or C++ function may use AVX-512's zmm registers.
# Rust functions are left out by their mangled names (v0 `_R…`, legacy `…17h<hash>E`). Rust emits AVX-512 only
# where a function enables it by name, which crc32fast does for a path it takes after asking the processor.
if [ "$arch" = x86_64 ]; then
    command -v objdump > /dev/null || fail "objdump (binutils) is needed to check the binary's instructions"
    zmm=$(objdump -d --no-show-raw-insn "$binary" | awk '
        /^[0-9a-f]+ <.*>:$/ { rust = ($2 ~ /^<_R/ || $2 ~ /17h[0-9a-f]+E>:$/) }
        /%zmm/ && !rust { n++ }
        END { print n + 0 }')
    [ "$zmm" -eq 0 ] ||
        fail "$binary has $zmm C or C++ instructions on AVX-512 registers, which a processor without AVX-512 cannot run (D-109)"
fi

name="skald-$version-linux-$arch"
dist="$root/target/dist"
stage="$dist/$name"
rm -rf "$stage" "$stage.tar.gz" "$stage.tar.gz.sha256"
mkdir -p "$stage"

install -Dm755 "$binary" "$stage/usr/bin/skald"
install -Dm644 packaging/linux/app.icebit.skald.desktop "$stage/usr/share/applications/app.icebit.skald.desktop"
for size in 16 32 64 128 256 512; do
    install -Dm644 "assets/icon/app-icon-$size.png" \
        "$stage/usr/share/icons/hicolor/${size}x${size}/apps/app.icebit.skald.png"
done
install -Dm644 packaging/linux/hyprland.conf "$stage/usr/share/skald/hyprland.conf"
install -Dm644 packaging/linux/hyprland.lua "$stage/usr/share/skald/hyprland.lua"
install -Dm644 packaging/linux/README.md "$stage/usr/share/doc/skald/README.md"
install -Dm644 LICENSE "$stage/usr/share/licenses/skald/LICENSE"
install -Dm644 THIRD-PARTY-NOTICES "$stage/usr/share/licenses/skald/THIRD-PARTY-NOTICES"

# The same tree packs to the same bytes: sorted names, one owner, and SOURCE_DATE_EPOCH or the last commit's
# time on every file.
mtime=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$mtime" \
    -C "$dist" -cf - "$name" | gzip -n -9 > "$stage.tar.gz"
(cd "$dist" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
rm -rf "$stage"
printf '%s\n' "$stage.tar.gz" "$(cut -d' ' -f1 "$stage.tar.gz.sha256")"
