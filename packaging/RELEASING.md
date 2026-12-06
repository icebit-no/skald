# Releasing Skald

How a release is cut, and what has to be in place before the first one. The pipeline is
[.github/workflows/release.yml](../.github/workflows/release.yml); why it is built this way is D-58 and D-59 in
[decisions.md](../docs/decisions.md). Everything in this file is done by Thomas: creating the repositories, the
keys, the secrets and the tags, and approving each release.

## What a release does

An annotated tag `vX.Y.Z` pushed to GitHub starts the workflow:

1. **approval** waits until Thomas approves the release ([below](#approving-a-release)). Nothing runs before he
   does.
2. **version** requires the tag to be `v` and the workspace's version in `Cargo.toml`, and takes the release notes
   from the tag's annotation. A release with the wrong tag stops here, before any build.
3. **macos**, **windows** and **linux** build at once on GitHub's runners, with no secret: `packaging/macos/bundle.sh`
   (signed ad hoc); `packaging/windows/package.ps1`, `setup.ps1`, which compiles the setup from the zip with the
   runner's Inno Setup, `check-setup.ps1`, which installs, upgrades and uninstalls it on the runner, and
   `manifests.ps1`; and `packaging/linux/tarball.sh` with skald-bin built, installed and run on Arch by
   `packaging/arch/container.sh`.
4. **macos-sign** requires the five Mac secrets below, with a certificate that is team `Q4LJS2JYGD`'s Developer
   ID Application certificate and in date. Then it signs the bundle with the Developer ID in a keychain of its own
   (`packaging/macos/sign.sh`), and notarizes, staples and packs it (`notarize.sh`). Then it makes the disk image
   from the stapled bundle (`dmg.sh`), and signs, notarizes and staples the image too. It never runs cargo.
   **macos-cask** runs the signed `skald` from the zip and writes the cask (`cask.sh`), which Homebrew lints.
5. **checksums** writes `SHA256SUMS` over the disk image and the three archives. **update-sign** signs it with
   the update signing key (`packaging/update/sign.sh`) and checks the signature against the keys Skald trusts,
   which `crates/skald-release/update-keys.txt` lists (D-99). It receives `SHA256SUMS` alone and never runs cargo.
   Without the key, or while the file lists none, it signs nothing and says so in a notice.
   **release** creates the GitHub release as a draft with the files below and the notes, publishes it, and
   downloads every file back to compare it with what the run made.
6. **publish** commits the cask to `icebit-no/homebrew-tap` as `Casks/skald.rb`, the Scoop manifest to
   `icebit-no/scoop-bucket` as `bucket/skald.json`, and pushes `PKGBUILD` and `.SRCINFO` to the AUR's
   `skald-bin`. Each target whose key is not set is skipped with a notice, and the others go on.
7. The winget manifests, which install the setup (D-108), are the run's artifact `winget`, for a pull request to
   winget-pkgs by hand (below).

| Release file | Is |
|---|---|
| `Skald-X.Y.Z.dmg` | The same Skald.app in a disk image with a link to `/Applications`, itself signed, notarized and stapled; the site's download for the Mac (D-101) |
| `Skald-X.Y.Z.zip` | Skald.app for Apple Silicon, signed, notarized and stapled; the Homebrew cask and the updater (D-99) take it |
| `Skald-X.Y.Z-setup.exe` | The Windows setup made from the zip's files, for the user alone, with a Start menu shortcut and an uninstaller; the site's download for Windows (D-103), which winget installs (D-108), not signed until SignPath Foundation signs it |
| `skald-X.Y.Z-windows-x86_64.zip` | The Windows zip (D-51), not signed until SignPath Foundation signs it; Scoop and the updater (D-99) take it |
| `skald-X.Y.Z-windows-x86_64.zip.sha256` | Its SHA-256, which Scoop's `autoupdate` reads |
| `skald-X.Y.Z-linux-x86_64.tar.gz` | The Linux tarball (D-52), which skald-bin installs |
| `SHA256SUMS` | The SHA-256 of the disk image, the setup and the three archives |
| `SHA256SUMS.sig` | The Ed25519 signature of `SHA256SUMS`, which a Skald that updates itself checks (D-99); left out while `update-keys.txt` lists no key or `UPDATE_SIGNING_KEY` is not set |

A tag with a pre-release part, as `v0.2.0-rc.1`, becomes a GitHub pre-release and goes to no tap, bucket or AUR.
A version older than one already released, a fix on an older line, is not marked as the latest release and goes
to none of them either, so they keep the newer one.

## Who can start a release, and who can read the secrets

The secrets can sign any app with team `Q4LJS2JYGD`'s Developer ID and push to the tap, the bucket and the AUR. Skald's repository is public
and takes pull requests, so three settings on GitHub keep the secrets away from everything except a release that
Thomas has approved.

**The tag ruleset «Release tags».** Only an admin of the repository can create, move or delete a tag that starts
with `v`, and Thomas is the only admin. A `v` tag is what starts a release, so nobody else can start one or move
a released tag to other code. The ruleset is under Settings → Rules → Rulesets.

**The environment `release`.** A GitHub environment is a named set of rules, and of secrets if it has any, that a
job in a workflow can name. A job that names one waits until the rules are met. `release` has Thomas as its
required reviewer and admits only runs started by a `v` tag. It holds no secret. The job **approval** names it,
so every release waits for Thomas to approve it once, before anything is built.

**The environment `release-keys`.** It holds all nine secrets below. It admits only runs started by a `v` tag,
so a run on a branch or a pull request, even one that changes the workflow, cannot read them; and since they are
not repository secrets, a workflow that does not name `release-keys` gets nothing. It has no reviewer, so
**macos-sign**, **update-sign** and **publish**, the jobs that read the secrets, do not ask Thomas a second
time.

Both environments are under Settings → Environments. A dry run uses neither of them.

## Approving a release

After `git push origin vX.Y.Z`:

1. The run starts at once and stops at **approval**, which shows as *Waiting*. GitHub notifies Thomas that a
   deployment is waiting for his review.
2. Open the run: the repository's **Actions** tab, the workflow **release** on the left, then the newest run, which
   shows the tag under its title. A banner above the jobs says the run is waiting for review.
3. Click **Review deployments**, tick `release`, write a comment if you like, and click **Approve and deploy**.
4. The rest of the run goes on without asking again.

**Reject** instead stops the run before anything is built or published. A run that nobody approves fails after
30 days. «Re-run failed jobs» does not ask again, since **approval** has already passed; «Re-run all jobs» asks
again.

The same approval from a terminal, with the run's id from `gh run list -R icebit-no/skald -w release`:

```sh
gh api -X POST repos/icebit-no/skald/actions/runs/RUN_ID/pending_deployments \
  -F "environment_ids[]=$(gh api repos/icebit-no/skald/environments/release -q .id)" \
  -f state=approved -f comment='Release'
```

## The dry run

A dry run builds and packs everything a release would, rehearses the Mac signing of the bundle and the disk image
with a self-signed identity made on the runner and thrown away, signs `SHA256SUMS` with a key made the same way,
and keeps what a release would publish as the run's artifacts: `release` (the files above), `macos` (the zip, the
disk image and `homebrew/skald.rb`), `windows` (the setup, the zip and `manifests/scoop/skald.json`),
`winget`, `linux` (the tarball and `aur/`) and `notes`. It uses no environment, asks for no approval, reads no
secret, signs nothing with the Developer ID and publishes nothing. It runs on every pull request that changes the
packaging or the workflow, and by hand on any branch:

```sh
gh workflow run release.yml -R icebit-no/skald --ref main
```

## The secrets

All are secrets of the environment `release-keys` on `icebit-no/skald`, never of the repository: a repository
secret can be read by a workflow run on any branch. GitHub never gives a secret back, so each is kept in Thomas's
1Password (account `my.1password.com`, vault `icebit`) and set from there.

| Secret | Holds | Comes from | Needed for |
|---|---|---|---|
| `DEVELOPER_ID_P12_BASE64` | The *Developer ID Application* certificate of team `Q4LJS2JYGD` with its private key, exported from Keychain Access as a `.p12` file, in base64 | The team's Apple items | Every release |
| `DEVELOPER_ID_P12_PASSWORD` | The password the `.p12` file was exported with | The team's Apple items | Every release |
| `APPLE_API_KEY_P8` | An App Store Connect API key with the Developer role: the text of its `AuthKey_<id>.p8` file | The team's Apple items | Every release |
| `APPLE_API_KEY_ID` | That key's id, ten letters and digits | The team's Apple items | Every release |
| `APPLE_API_ISSUER_ID` | The issuer id shown above the team's keys, a UUID | The team's Apple items | Every release |
| `HOMEBREW_TAP_DEPLOY_KEY` | The private half of an SSH key whose public half is a deploy key with write access on `icebit-no/homebrew-tap` | New, tag `skald` | The cask |
| `SCOOP_BUCKET_DEPLOY_KEY` | The private half of an SSH key whose public half is a deploy key with write access on `icebit-no/scoop-bucket` | New, tag `skald` | The Scoop manifest |
| `AUR_SSH_KEY` | The private half of an SSH key whose public half is on the AUR account that maintains `skald-bin` | New, tag `skald` | skald-bin |
| `UPDATE_SIGNING_KEY` | The private half of the update signing key: a 32-byte Ed25519 seed in base64 | «Skald - Update signing key», tag `Skald`, made by `packaging/update/new-key.sh` | Every release once `update-keys.txt` lists a key; without it the release goes out unsigned, with a notice |

The five Apple secrets are the team's: the certificate and the key belong to team `Q4LJS2JYGD`, and every Skald release
has to be signed by that team (D-34). The workflow warns from 30 days before the certificate expires and stops once it
has; a renewed one is set the same way.

The names of the secrets that are set, without their values:

```sh
gh secret list --env release-keys -R icebit-no/skald
```

A secret set on the repository by mistake is deleted with `gh secret delete NAME -R icebit-no/skald` and set
again with `--env release-keys`.

### Setting the Apple secrets

Each command pipes the value from 1Password straight into `gh secret set`, so no secret touches a file or the
screen. The values are the team's Apple items in the vault `icebit`. Each item's `config key` field holds the
name of the secret it fills, so a search for that name in 1Password finds the item.

With `CERT`, `CERT_PASSWORD_FIELD`, `KEY`, `KEY_ID_FIELD` and `ISSUER_FIELD` replaced by those items' titles and
fields:

```sh
# The .p12 file, kept as a Document, in base64
OP_ACCOUNT=my.1password.com op document get 'CERT' --vault icebit | base64 | gh secret set DEVELOPER_ID_P12_BASE64 --env release-keys -R icebit-no/skald
OP_ACCOUNT=my.1password.com op read -n 'op://icebit/CERT/CERT_PASSWORD_FIELD' | gh secret set DEVELOPER_ID_P12_PASSWORD --env release-keys -R icebit-no/skald
# The .p8 file, kept as a Document, and the key's id and issuer
OP_ACCOUNT=my.1password.com op document get 'KEY' --vault icebit | gh secret set APPLE_API_KEY_P8 --env release-keys -R icebit-no/skald
OP_ACCOUNT=my.1password.com op read -n 'op://icebit/KEY/KEY_ID_FIELD' | gh secret set APPLE_API_KEY_ID --env release-keys -R icebit-no/skald
OP_ACCOUNT=my.1password.com op read -n 'op://icebit/KEY/ISSUER_FIELD' | gh secret set APPLE_API_ISSUER_ID --env release-keys -R icebit-no/skald
```

Where an item keeps the base64 text in a field rather than the `.p12` file, `op read -n 'op://icebit/CERT/FIELD'`
takes the place of `op document get … | base64`. `-n` leaves out the newline `op read` would print after a
value that is used as one word.

### Making the three SSH keys

Each key is made by 1Password, so its private half is never written to a disk or shown:

```sh
for name in homebrew-tap scoop-bucket aur; do
  OP_ACCOUNT=my.1password.com op item create --category ssh --ssh-generate-key=ed25519 \
    --vault icebit --tags skald --title "Skald - $name key" > /dev/null
done
```

The public halves, which are not secret:

```sh
gh repo deploy-key add <(OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - homebrew-tap key/public key') \
  -R icebit-no/homebrew-tap --allow-write --title 'skald release'
gh repo deploy-key add <(OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - scoop-bucket key/public key') \
  -R icebit-no/scoop-bucket --allow-write --title 'skald release'
OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - aur key/public key'
```

A deploy key that `gh` adds is tied to `gh`'s authorization and goes if that is revoked; pasted under the
repository's Settings → Deploy keys (with «Allow write access») it is not. The AUR key's public half goes under
My Account → SSH Public Key on aur.archlinux.org, on a line of its own beside any key already there.

The private halves, in OpenSSH's format:

```sh
OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - homebrew-tap key/private key?ssh-format=openssh' | gh secret set HOMEBREW_TAP_DEPLOY_KEY --env release-keys -R icebit-no/skald
OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - scoop-bucket key/private key?ssh-format=openssh' | gh secret set SCOOP_BUCKET_DEPLOY_KEY --env release-keys -R icebit-no/skald
OP_ACCOUNT=my.1password.com op read 'op://icebit/Skald - aur key/private key?ssh-format=openssh' | gh secret set AUR_SSH_KEY --env release-keys -R icebit-no/skald
```

### Making the update signing key

A Skald that updates itself installs a release only if `SHA256SUMS.sig` verifies with a key it was built with
(D-99). The pair is made once, after the pull request that brought `update-sign` is merged:

```sh
packaging/update/new-key.sh
```

It needs `op` signed in to `my.1password.com`, `gh` signed in as an admin of `icebit-no/skald`, and OpenSSL 3
(`brew install openssl@3`, ahead of `/usr/bin` on the `PATH`; macOS's own `openssl` is LibreSSL, which has no
Ed25519). Before it makes anything, it refuses if the item, the secret or a trusted key exists already. Then it:

1. makes the pair and proves that the public half verifies what the private half signs;
2. stores the private half in 1Password as «Skald - Update signing key» in the vault `icebit`, tagged `Skald`,
   with the text fields `config key` (`UPDATE_SIGNING_KEY`), `used in` (`icebit-no/skald, environment
   release-keys`) and `public key`, and reads it back;
3. adds the public half to `crates/skald-release/update-keys.txt`;
4. sets the secret from 1Password, as the other secrets are set.

The private half is never an argument, a file or text on the screen. Commit `update-keys.txt` in a pull request.
Until it is on main, `update-sign` signs nothing and a release goes out without `SHA256SUMS.sig`. The same
holds whenever the secret is not set, as for the deploy keys: `update-sign` is skipped with a notice, the release
goes on without `SHA256SUMS.sig`, and every Skald shows its notice of the new version instead of updating itself.
A secret whose key the file does not list stops the release at `update-sign`, since every Skald would refuse its
signature.

Should the secret ever need setting again:

```sh
OP_ACCOUNT=my.1password.com op read -n 'op://icebit/Skald - Update signing key/password' | gh secret set UPDATE_SIGNING_KEY --env release-keys -R icebit-no/skald
```

A release's signature, checked by hand with OpenSSL 3 and the newest key in the file:

```sh
key=$(grep -v '^#' crates/skald-release/update-keys.txt | grep . | tail -n 1)
openssl pkeyutl -verify -rawin -pubin -keyform DER -in SHA256SUMS -sigfile SHA256SUMS.sig \
  -inkey <({ printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; printf '%s' "$key" | base64 --decode; })
```

Replacing the key is not routine. Every installed Skald trusts only the keys it was built with. So the new
key's public half is added to `update-keys.txt` in one release, signed with the old key, and
`UPDATE_SIGNING_KEY` changes to the new key only once that release is out. `new-key.sh` makes the first pair
only.

## Before the first release

1. Create the tap and the bucket, shared by every icebit app (D-14), each with a `main` branch; a README is enough,
   and the workflow adds `Casks/` and `bucket/`:

   ```sh
   gh repo create icebit-no/homebrew-tap --public --add-readme --description 'Homebrew casks for icebit apps'
   gh repo create icebit-no/scoop-bucket --public --add-readme --description 'Scoop manifests for icebit apps'
   ```

   Homebrew loads casks only from a tap its user trusts, so users install with `brew tap icebit-no/tap`,
   `brew trust icebit-no/tap` and `brew install --cask icebit-no/tap/skald`; with Scoop,
   `scoop bucket add icebit https://github.com/icebit-no/scoop-bucket` and `scoop install icebit/skald`.
2. A rule in Cloudflare Email Routing that forwards `skald@icebit.no` to Thomas. skald-bin's PKGBUILD names it as
   the package's maintainer, so Arch users who write about the package reach him there.
3. An AUR account to maintain `skald-bin`, with the AUR key's public half; `skald@icebit.no` can be its email
   address. The name was free on 2026-11-28; the workflow's first push creates the package, with that account as
   its maintainer.
4. The secrets above, in `release-keys`. Without the five Apple ones no release runs; without a key its target is
   skipped.
5. A dry run of main, as above.
6. A pre-release, as below, to try the approval, the secrets, the signing and the notarization before a version
   goes to users.

## A first pre-release

A pre-release runs everything a release does up to the GitHub release, which it marks as a pre-release. It goes
to no tap, bucket or AUR, so no user's install changes. `v0.1.0-rc.1` is the first:

1. On a branch from main, set the version under `[workspace.package]` in `Cargo.toml` to `0.1.0-rc.1`, run
   `cargo build` so `Cargo.lock` follows, and open a pull request.
2. Before merging, try the version on the branch with a dry run, since a change to `Cargo.toml` alone does not
   start one:

   ```sh
   gh workflow run release.yml -R icebit-no/skald --ref BRANCH
   ```

3. Merge it, then tag main's commit and push the tag:

   ```sh
   git switch main && git pull --ff-only
   git tag -a v0.1.0-rc.1 -m 'Skald 0.1.0-rc.1' -m 'A pre-release to try the release pipeline.'
   git push origin v0.1.0-rc.1
   ```

4. Approve it, as above, and watch it with `gh run watch -R icebit-no/skald`.
5. Check the pre-release on https://github.com/icebit-no/skald/releases: every file in the table above is there,
   and the Mac's files pass the checks [below](#checking-the-macs-files).

A pre-release may stay on the releases page. If you delete it, delete the release only and keep the tag, since a
tag is never used twice. Then set the version to `0.1.0` and release it as below.

## Cutting a release

1. Set the version under `[workspace.package]` in `Cargo.toml`, run `cargo build` so `Cargo.lock` follows, and
   merge that to main through a pull request.
2. Write the release notes in Markdown. The tag's annotation is the release's notes on GitHub, and «Sagaen» on the
   site reads them from there.
3. Tag main's commit and push the tag:

   ```sh
   git switch main && git pull --ff-only
   git tag -a v0.1.0 -F notes.md
   git push origin v0.1.0
   ```

4. Approve the release ([above](#approving-a-release)).
5. Watch the run: `gh run watch -R icebit-no/skald` and pick the release run.
6. Check the Mac's files ([below](#checking-the-macs-files)) and the Windows setup
   ([below](#checking-the-windows-setup)).
7. Send the winget manifests (below).

A tag is never moved or used twice; the ruleset refuses both to everyone but an admin. A job that failed is run again with «Re-run
failed jobs»: the release step takes up a draft it left, and compares the files of a release already published
with the run's. A failure that needs a change to the repository is fixed on main and released as the next patch
version.

## Checking the Mac's files

Download both from the release's page with Safari, so they carry the quarantine a user's download does. The zip,
unpacked:

```sh
spctl -a -vv Skald.app        # accepted, source=Notarized Developer ID
```

The disk image, before it is opened, then the bundle inside it:

```sh
spctl -a -t open --context context:primary-signature -v Skald-X.Y.Z.dmg   # accepted, source=Notarized Developer ID
xcrun stapler validate Skald-X.Y.Z.dmg                                     # The validate action worked!
hdiutil attach -readonly Skald-X.Y.Z.dmg
spctl -a -vv /Volumes/Skald/Skald.app                                      # accepted, source=Notarized Developer ID
hdiutil detach /Volumes/Skald
```

Opened in Finder, the image shows a window with Skald.app and Applications and nothing else.

## Checking the Windows setup

The run has installed, upgraded and uninstalled the setup on its runner already. On a Windows machine, download
`Skald-X.Y.Z-setup.exe` from the release's page with Edge, so it carries the mark a user's download does, and run
it. SmartScreen shows «Windows beskyttet PC-en» while the setup is not signed: «Mer informasjon», then «Kjør
likevel». The setup asks for no administrator, installs into `%LOCALAPPDATA%\Programs\Skald`, and ends with
«Start Skald» ticked. Settings › Apps lists Skald with the version, and its uninstaller says that the settings,
the history and the models stay.

## winget

winget-pkgs takes a pull request from a person's account, so it is sent by hand once the release is out:

```sh
gh run download RUN_ID -R icebit-no/skald -n winget -D winget
```

The artifact holds `manifests/i/Icebit/Skald/X.Y.Z/`, laid out as in winget-pkgs. Its installer manifest names
the release's `Skald-X.Y.Z-setup.exe` by its address and SHA-256 (D-108), so it is sent only once the release is
published. On a Windows machine, `winget validate --manifest winget/manifests/i/Icebit/Skald/X.Y.Z` and
`winget install --manifest winget/manifests/i/Icebit/Skald/X.Y.Z` check it; the install runs the setup silently
for the user, as winget will for anyone, and Skald then shows in the Start menu, in Settings › Apps and in
`winget list Skald` with the release's version. Then copy the folder to the same path in a fork of
https://github.com/microsoft/winget-pkgs and open a pull request titled `New version: Icebit.Skald version X.Y.Z`
(`New package: …` the first time).
