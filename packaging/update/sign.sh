#!/usr/bin/env bash
# Signs a release's SHA256SUMS with the update signing key, so a Skald that updates itself can tell the release's
# files from any others (D-99), and checks the signature against the public keys Skald trusts before anything is
# published. The release workflow runs it in the job update-sign, and in update-rehearse for a dry run.
#
#   packaging/update/sign.sh DIR             signs DIR/SHA256SUMS with the key in UPDATE_SIGNING_KEY and writes
#                                            DIR/SHA256SUMS.sig
#   packaging/update/sign.sh --rehearse DIR  signs with a throwaway key made here and trusted for this run alone,
#                                            so the signing and the check are tried without the key; the keys
#                                            Skald trusts are read and checked all the same
#
# UPDATE_SIGNING_KEY holds the private half as packaging/update/new-key.sh made it: the 32-byte Ed25519 seed in
# base64, one line, so GitHub masks it whole in a log. It leaves the environment as the script starts, so no
# command inherits it, and reaches openssl only through the shell's own printf and a pipe, never as an argument or
# a path. The signature is the 64 bytes of Ed25519 over SHA256SUMS exactly as it is published, which
# packaging/RELEASING.md shows how to check by hand.
#
# The keys Skald trusts are the lines of crates/skald-release/update-keys.txt, each a raw 32-byte public key in
# base64. A release is signed with one of them or not at all. While the file holds none, or UPDATE_SIGNING_KEY is
# not set, nothing is signed and a notice says so, as for the deploy keys: the release goes out without
# SHA256SUMS.sig, and every Skald shows its notice of the new version instead of updating itself. A key that is
# set but not among the trusted ones stops the release here, since its signature would be refused everywhere.
set -euo pipefail

usage="usage: packaging/update/sign.sh [--rehearse] DIR"

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

# A line GitHub's runner shows as a notice and in the run's summary, and the same words anywhere else.
notice() {
    if [ "${GITHUB_ACTIONS:-}" = true ]; then
        printf '::notice title=%s::%s\n' "$1" "$2"
        if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
            printf '%s\n' "$2" >> "$GITHUB_STEP_SUMMARY"
        fi
    else
        printf '%s: %s\n' "$1" "$2"
    fi
}

rehearse=false
if [ "${1:-}" = --rehearse ]; then
    rehearse=true
    shift
fi
[ $# -eq 1 ] || fail "$usage"
dir=$1
sums="$dir/SHA256SUMS"
signature="$dir/SHA256SUMS.sig"
[ -s "$sums" ] || fail "$sums is missing or empty; the release writes it before it is signed"
rm -f "$signature"

root=$(cd "$(dirname "$0")/../.." && pwd)
trust="$root/crates/skald-release/update-keys.txt"

seed=${UPDATE_SIGNING_KEY:-}
unset UPDATE_SIGNING_KEY

"${OPENSSL:-openssl}" list -public-key-algorithms 2> /dev/null | grep -qi ed25519 ||
    fail "$(command -v "${OPENSSL:-openssl}") does not know Ed25519; it takes OpenSSL 3 or later (not LibreSSL)"
openssl() {
    command "${OPENSSL:-openssl}" "$@"
}

# The private half as openssl reads it: the 16-byte PKCS#8 prefix for an Ed25519 private key, then the seed.
private_half() {
    printf '\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20'
    printf '%s' "$seed" | base64 --decode
}

# The public half of the seed, as a raw 32-byte key in base64: the last 32 bytes of the public structure openssl
# writes.
public_of_seed() {
    private_half | openssl pkey -inform DER -pubout -outform DER 2> /dev/null | tail -c 32 | base64
}

# A raw public key in the shape openssl reads one: the 12-byte SubjectPublicKeyInfo prefix for Ed25519, then the
# key.
spki() {
    printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'
    printf '%s' "$1" | base64 --decode
}

# Every key Skald trusts has to be 32 bytes that openssl reads as an Ed25519 public key, or a release could be
# signed for a key that reads as nothing.
trusted=""
if [ -f "$trust" ]; then
    trusted=$(grep -v '^[[:space:]]*#' "$trust" | tr -d ' \t\r' | grep . || true)
fi
while IFS= read -r line; do
    [ -n "$line" ] || continue
    [ "$(printf '%s' "$line" | base64 --decode 2> /dev/null | wc -c | tr -d ' ')" = 32 ] &&
        spki "$line" | openssl pkey -pubin -inform DER -noout 2> /dev/null ||
        fail "$trust holds a line that is not a raw Ed25519 public key in base64: $line"
done <<< "$trusted"

if $rehearse; then
    [ -z "$seed" ] || fail "--rehearse makes its own key; UPDATE_SIGNING_KEY is not read in a rehearsal"
    committed=$(printf '%s\n' "$trusted" | grep -c . || true)
    seed=$(openssl rand 32 | base64)
    # The throwaway key's public half stands in for the trusted ones, which were checked above.
    trusted=$(public_of_seed)
    echo "A rehearsal: SHA256SUMS is signed with a throwaway key; the $committed key(s) Skald trusts were read and are Ed25519."
fi

if [ -z "$trusted" ]; then
    notice "Update signature" "Skald trusts no update signing key yet, so SHA256SUMS goes out unsigned and no Skald updates itself to this release. packaging/RELEASING.md says how the key is made."
    exit 0
fi
if [ -z "$seed" ]; then
    notice "Update signature" "UPDATE_SIGNING_KEY is not set in the environment release-keys, so SHA256SUMS goes out unsigned and no Skald updates itself to this release; each shows its notice of the new version instead. packaging/RELEASING.md says how the secret is set."
    exit 0
fi
[ "$(printf '%s' "$seed" | base64 --decode 2> /dev/null | wc -c | tr -d ' ')" = 32 ] ||
    fail "UPDATE_SIGNING_KEY is not a 32-byte seed in base64, which is what packaging/update/new-key.sh keeps in 1Password"

# The key's public half has to be one Skald trusts: openssl signs with any key it is given, and a key that matches
# none of them would make a signature every Skald refuses.
public=$(public_of_seed || true)
[ "${#public}" -eq 44 ] || fail "openssl could not read UPDATE_SIGNING_KEY as an Ed25519 private key"
printf '%s\n' "$trusted" | grep -qxF "$public" ||
    fail "UPDATE_SIGNING_KEY's public half is not among the keys in $trust, so no Skald would accept its signature. Its public half is $public."

openssl pkeyutl -sign -rawin -keyform DER -inkey <(private_half) -in "$sums" -out "$signature"
unset seed

size=$(wc -c < "$signature" | tr -d ' ')
[ "$size" = 64 ] || fail "the signature is $size bytes, not the 64 of Ed25519"
# Checked with the trusted key itself, as a Skald checks it.
openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey <(spki "$public") \
    -in "$sums" -sigfile "$signature" > /dev/null ||
    fail "the signature does not verify with the public key it was made for"
echo "Signed SHA256SUMS with the key whose public half is $public, and checked the signature with it."
