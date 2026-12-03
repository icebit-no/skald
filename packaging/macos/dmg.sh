#!/bin/sh
# Packs a signed Skald.app as Skald-VERSION.dmg beside it: a compressed, read-only disk image that opens on a
# window with Skald.app and a link to /Applications to drag it onto (D-101). The window is plain, with no
# background picture and no layout of its own, so Finder shows the two icons as it shows any folder. Nothing from
# the bundle runs here, and no secret is read: packaging/macos/sign.sh signs the image, and notarize.sh notarizes
# and staples it.
#
#   packaging/macos/dmg.sh APP
#
# APP is the bundle as it ships, stapled on a release, so the copy in the image carries the signature and the
# ticket the zip's copy carries.
set -eu

usage="usage: packaging/macos/dmg.sh APP"

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

[ $# -eq 1 ] || fail "$usage"
[ "$(uname -s)" = Darwin ] || fail "the disk image is made on a Mac, with hdiutil"
app=$1
[ -f "$app/Contents/Info.plist" ] || fail "$app is not an app bundle; packaging/macos/bundle.sh builds one"
app=$(cd "$app" && pwd)
[ "$(basename "$app")" = Skald.app ] || fail "$app is not named Skald.app, the name the window shows"
version=$(plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist")
dmg="$(dirname "$app")/Skald-$version.dmg"

work=$(mktemp -d "${TMPDIR:-/tmp}/skald-dmg.XXXXXX")
mounted=""
cleanup() {
    status=$?
    if [ -n "$mounted" ]; then
        hdiutil detach "$mounted" -quiet 2>/dev/null || hdiutil detach "$mounted" -force -quiet 2>/dev/null || true
    fi
    rm -rf "$work"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

printf '\n== Lay out the window\n'
folder="$work/Skald"
mkdir "$folder"
# ditto keeps the signature, a stapled ticket and every extended attribute.
ditto "$app" "$folder/Skald.app"
ln -s /Applications "$folder/Applications"

printf '\n== Make the image\n'
rm -f "$dmg"
# HFS+ and zlib, which every macOS Skald runs on mounts. hdiutil on GitHub's runners now and then finds the new
# image busy, so it is asked again.
attempt=1
until hdiutil create -volname Skald -srcfolder "$folder" -fs HFS+ -format UDZO -imagekey zlib-level=9 \
    -nospotlight "$dmg"; do
    [ "$attempt" -lt 4 ] || fail "hdiutil could not make $dmg"
    echo "attempt $attempt failed; trying again"
    rm -f "$dmg"
    attempt=$((attempt + 1))
    sleep 10
done
hdiutil verify -quiet "$dmg"

printf '\n== Read it back\n'
mounted="$work/mounted"
mkdir "$mounted"
hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$mounted" "$dmg" > /dev/null
# The window shows what the volume holds at its top, apart from the files a volume keeps hidden.
held=$(cd "$mounted" && find . -mindepth 1 -maxdepth 1 ! -name '.*' | sed 's|^\./||' | sort | tr '\n' ' ')
[ "$held" = "Applications Skald.app " ] || fail "the image holds $held, not Skald.app and the link to /Applications"
[ "$(readlink "$mounted/Applications")" = /Applications ] || fail "Applications in the image does not lead to /Applications"
codesign --verify --strict --deep "$mounted/Skald.app"
cdhash() {
    codesign -dvvv "$1" 2>&1 | sed -n 's/^CDHash=//p'
}
[ "$(cdhash "$mounted/Skald.app")" = "$(cdhash "$app")" ] || fail "the image's Skald.app is not signed as the bundle it was made from"
if xcrun stapler validate -q "$app" 2>/dev/null; then
    xcrun stapler validate "$mounted/Skald.app"
fi
hdiutil detach "$mounted" -quiet
mounted=""

echo "$dmg"
echo "sha256 $(shasum -a 256 "$dmg" | cut -d' ' -f1)"
