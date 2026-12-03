#!/usr/bin/env bash
#
# Makes the Ed25519 key pair a release signs SHA256SUMS with (D-99). The private half goes into 1Password and from
# there into the secret UPDATE_SIGNING_KEY of the environment release-keys; the public half is added to
# crates/skald-release/update-keys.txt, the keys Skald trusts, to be committed.
#
#     packaging/update/new-key.sh
#
# The private half is a 32-byte seed in base64. It is held in a shell variable and handed on only through the
# shell's own printf and pipes, so it is never an argument another process can be seen holding, never a file and
# never on the screen. 1Password receives it inside an item template on standard input, and the secret is set from
# 1Password with `op read | gh secret set`, as packaging/RELEASING.md sets every other secret.
#
# The item is in the account my.1password.com, vault icebit, tagged Skald and titled «Skald - Update signing key»:
# the seed in its password field, and the text fields config key (UPDATE_SIGNING_KEY), used in (icebit-no/skald,
# environment release-keys) and public key.
#
# It makes the first key only, and refuses while the item, the secret or a trusted key exists. A key that replaces
# it has to be trusted by a release before any release is signed with it (packaging/RELEASING.md).
set -euo pipefail

repository=icebit-no/skald
environment=release-keys
secret=UPDATE_SIGNING_KEY
vault=icebit
tag=Skald
title='Skald - Update signing key'
reference="op://$vault/$title/password"
export OP_ACCOUNT=my.1password.com

root=$(cd "$(dirname "$0")/../.." && pwd)
trust="$root/crates/skald-release/update-keys.txt"

for tool in op gh openssl base64; do
    if ! command -v "$tool" > /dev/null 2>&1; then
        echo "$tool is not on the PATH. This script needs op to keep the key, gh to set the secret and openssl to make the key, and it refuses to do half the job."
        exit 1
    fi
done

# LibreSSL, which is what /usr/bin/openssl is on macOS, does not know the algorithm.
if ! openssl list -public-key-algorithms 2> /dev/null | grep -qi ed25519; then
    echo "$(command -v openssl) cannot make an Ed25519 key, so no key was made and nothing was stored."
    echo "Install a build that can, for example openssl@3 from Homebrew, and put it ahead of /usr/bin on the PATH."
    exit 1
fi

# Everything that can refuse is asked before the seed exists. A seed made and then not stored is lost.
if [ ! -w "$trust" ]; then
    echo "$trust is missing or cannot be written, so the public half would have nowhere to go. No key was made."
    exit 1
fi

if grep -v '^[[:space:]]*#' "$trust" | grep -q '[^[:space:]]'; then
    echo "$trust already trusts a key, and no key was made."
    echo "This script makes the first key only. packaging/RELEASING.md says how a key is replaced."
    exit 1
fi

if ! op vault get "$vault" > /dev/null 2>&1; then
    echo "op cannot open the vault $vault in $OP_ACCOUNT, so nothing could be stored and no key was made."
    echo "Unlock 1Password, turn on its command line integration, and try again."
    exit 1
fi

if op item get "$title" --vault "$vault" > /dev/null 2>&1; then
    echo "1Password already holds «${title}» in $vault, and no key was made."
    echo "Releases may be signed with it already. If that item is not in use, archive it deliberately and run this again."
    exit 1
fi

if ! gh auth status > /dev/null 2>&1; then
    echo "gh is not signed in to GitHub, so the secret could not be set and no key was made."
    echo "Run gh auth login and try again."
    exit 1
fi

if ! gh api "repos/$repository/environments/$environment" > /dev/null 2>&1; then
    echo "The environment $environment on $repository cannot be reached with the account gh is signed in as, so the secret could not be set and no key was made."
    exit 1
fi

if gh secret list --env "$environment" -R "$repository" 2> /dev/null | grep -q "^$secret[[:space:]]"; then
    echo "$environment on $repository already holds $secret, and no key was made."
    echo "Releases may be signed with it already. Delete the secret deliberately if that is what you mean to do."
    exit 1
fi

seed=$(openssl rand 32 | base64)

# The 16-byte PKCS#8 prefix for an Ed25519 private key, which turns a seed into something openssl reads.
pkcs8_prefix() {
    printf '\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20'
}

# The public half of a seed read from standard input, as a raw 32-byte key in base64: the last 32 bytes of the
# public structure openssl writes.
public_of() {
    { pkcs8_prefix; base64 --decode; } | openssl pkey -inform DER -pubout -outform DER 2> /dev/null | tail -c 32 | base64
}

public=$(printf '%s' "$seed" | public_of || true)
if [ "${#public}" -ne 44 ]; then
    echo "openssl did not derive a public key from the seed, so no key was made and nothing was stored."
    exit 1
fi

# The pair proved rather than assumed: a scratch message signed with one half has to verify with the other. Both
# halves reach openssl through process substitution, so neither is ever a path. The message and the signature are
# files, since OpenSSL 3.2 and later map a raw input into memory and refuse a pipe; neither is secret.
work=$(mktemp -d)
trap 'status=$?; rm -f "$work/message" "$work/signature"; rmdir "$work"; exit $status' EXIT
printf 'skald update signing key, round trip' > "$work/message"
private_half() {
    pkcs8_prefix
    printf '%s' "$seed" | base64 --decode
}
public_half() {
    printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'
    printf '%s' "$public" | base64 --decode
}
if ! openssl pkeyutl -sign -rawin -keyform DER -inkey <(private_half) -in "$work/message" -out "$work/signature" ||
    ! openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey <(public_half) -in "$work/message" \
        -sigfile "$work/signature" > /dev/null 2>&1; then
    echo "The public half does not verify a signature the private half made, so the pair is not a pair and nothing was stored."
    exit 1
fi

# The item as a template on standard input. Every value is either fixed text or base64, so none needs escaping.
printf '{"title":"%s","category":"PASSWORD","fields":[{"id":"password","type":"CONCEALED","purpose":"PASSWORD","label":"password","value":"%s"},{"type":"STRING","label":"config key","value":"%s"},{"type":"STRING","label":"used in","value":"%s, environment %s"},{"type":"STRING","label":"public key","value":"%s"}]}' \
    "$title" "$seed" "$secret" "$repository" "$environment" "$public" |
    op item create --vault "$vault" --tags "$tag" - > /dev/null
unset seed

# What 1Password gives back has to be the same pair, or the secret would be set to something no Skald trusts.
stored=$(op read -n "$reference" | public_of || true)
if [ "$stored" != "$public" ]; then
    echo "1Password holds «${title}» now, but its password field is not the key that was made, so the secret was not set."
    echo "Archive the item in 1Password and run this again."
    exit 1
fi

{
    echo
    echo "# Made $(date -u +%Y-%m-%d) by packaging/update/new-key.sh; the private half is «${title}» in 1Password."
    echo "$public"
} >> "$trust"

if ! op read -n "$reference" | gh secret set "$secret" --env "$environment" -R "$repository"; then
    echo "The key is in 1Password and in $trust, but the secret could not be set. Set it with:"
    echo
    echo "    OP_ACCOUNT=$OP_ACCOUNT op read -n '$reference' | gh secret set $secret --env $environment -R $repository"
    exit 1
fi

echo "The public half of the update signing key:"
echo
echo "    $public"
echo
echo "The private half is «${title}» in 1Password ($OP_ACCOUNT, vault $vault) and the secret $secret of $environment on $repository, and nowhere else."
echo "The public half is added to $trust. Commit it in a pull request: until it is on main a release goes out unsigned, and from then on every release is signed."
