# Self-update for installs no package manager made

M6, after D-98. Today Skald asks GitHub once a day for its newest release, and Om tells the user that a newer
version is out and how to update. It never downloads or installs anything (D-98). On 2026-12-02 Thomas asked for
real self-update, where no package manager installed Skald. 0.1.0 goes out with D-98's notice, and self-update
follows in a later release. This report is phase 1: what Skald ships today, the tools that could update it, what
must hold whichever is chosen, and a recommendation for Thomas to choose from. Nothing is built here. Checked on
2026-12-02; every claim about a tool links its source.

**In short.**

- **No ready-made updater fits all of Skald's packaging.** Sparkle fits the Mac zip well, and nothing else.
  WinSparkle needs an installer, which the portable Windows zip is not. Velopack replaces all three packages. On
  Linux it updates only an AppImage, and it checks a download against nothing but the hash in its own feed. The
  newer Rust crates (`self_update` 1.x, `gpui-updater`, `cargo-packager-updater`) each miss one of the three
  layouts: a folder of DLLs, a signed `.app` in a zip, or a tarball.
- **The hard parts are already in Skald's tree.** These are the Ed25519 signature check (ring, 0.17.14), TLS
  (rustls with the system's verifier), the Mac code-signature check (Security.framework through
  `security-framework` 3.7.0, already locked), and the check and the semver comparison (D-98's `skald-release`).
  What an updater adds on top is file handling: download, unpack with the system's own tool, swap, relaunch. It
  is tedious but well described by Apple and Microsoft.
- **Recommendation: a small updater of Skald's own, the same on all three systems.**
  - The release pipeline signs the `SHA256SUMS` it already writes, with an Ed25519 key kept in 1Password and in
    the environment `release-keys`.
  - Skald downloads `SHA256SUMS`, its signature and its own archive from the release's fixed URL on GitHub. It
    checks the signature against the public key built into it, and the archive against the signed checksum. On
    a Mac it also checks the Developer ID and the team.
  - It swaps the new build in when Skald quits or the user presses «Start på nytt», never during a take.
  - It adds no crate to `Cargo.lock`. Sparkle on the Mac is the alternative if Thomas would rather lean on a
    mature installer there; it costs a binary framework with WebKit in the bundle, a second update path beside
    Windows and Linux, and macOS 12 as the oldest system.
- **The grants survive an update, as far as macOS can be checked without full disk access.**
  - The designated requirement of the released bundles names the identifier and team Q4LJS2JYGD, not a
    certificate. rc.2 satisfies rc.1's requirement and rc.1 satisfies rc.2's; a requirement for another team
    fails.
  - Apple documents that a privacy grant is checked against the designated requirement stored with it, so a
    build that satisfies it keeps the grant.
  - TCC's database could not be read here, so the stored requirement itself is not checked.
- **One thing to act on regardless of self-update.** The Developer ID certificate that signs Skald was issued by
  Apple's original Developer ID Certification Authority, and it expires on 2027-02-01 with that authority. Apple
  asks for a replacement from the G2 authority. A G2 certificate of the same team still satisfies Skald's
  designated requirement, so the grants survive that change too.
- **Questions for Thomas** are at the end, before the draft of D-99.

## 1. How Skald is installed and released today

`.github/workflows/release.yml` (D-58, D-59) releases on an annotated tag `vX.Y.Z`, after one approval. It
builds on all three systems with no secret in reach. It signs the Mac bundle with the Developer ID in a job of
its own, then notarizes and staples it. It creates a GitHub release as a draft, with the three archives and
`SHA256SUMS`, publishes it, and downloads every file back to compare it with what the run made. Then it commits
the cask to `icebit-no/homebrew-tap` and the Scoop manifest to `icebit-no/scoop-bucket`, and pushes skald-bin to
the AUR, each skipped while its key is not set. The winget manifests are kept for a pull request by hand.

- A pre-release tag becomes a GitHub pre-release and goes nowhere else.
- A version older than one already released is not marked latest and goes nowhere else.
- A dry run builds and packs everything, and rehearses the signing with a throwaway identity.

The release of rc.2 holds, with sizes measured on GitHub:

| File | Size | Is |
|---|---|---|
| `Skald-0.1.0-rc.2.zip` | 14.4 MB | `Skald.app`, arm64, Developer ID-signed, notarized and stapled |
| `skald-0.1.0-rc.2-windows-x86_64.zip` | 29.2 MB | `skald.exe` with the DLLs beside it, unsigned (D-51) |
| `….zip.sha256` | 101 B | For Scoop's `autoupdate` |
| `skald-0.1.0-rc.2-linux-x86_64.tar.gz` | 35.9 MB | A tree laid out as under `/usr` (D-52) |
| `SHA256SUMS` | 292 B | The SHA-256 of the three archives |

| | macOS | Windows | Linux (Omarchy) |
|---|---|---|---|
| By hand | The zip, unpacked and `Skald.app` dragged to `/Applications` (or anywhere) | The zip, unpacked into any folder; Skald writes nothing beside itself (D-51) | The tarball; its README documents no install location. The binary is `skald-X-linux-x86_64/usr/bin/skald`, run where it lies or copied to `~/.local/bin` |
| Package manager | Homebrew cask from `icebit-no/homebrew-tap`; installs the same zip into `/Applications` | Scoop (`scoop\apps\skald`), winget portable (`WinGet\Packages\Icebit.Skald_…`), both from the same zip | skald-bin from the AUR into `/usr/bin`; waits on an AUR account |
| Signed | Developer ID, team Q4LJS2JYGD, hardened runtime, one entitlement (audio input) (D-34) | Not until SignPath Foundation | No |
| Told apart today (`Install::find`) | The cask by its Caskroom, `/opt/homebrew/Caskroom/skald` | Scoop and winget by their folders | Not at all: every install gets the release's page |

**Where self-update applies.** It applies to the Mac zip unpacked by hand, the Windows zip unpacked by hand, and
the Linux tarball unpacked by hand. It never applies to the cask, Scoop, winget or skald-bin, which keep D-98's
notice with their manager's command. The cask carries no `auto_updates true`, so `brew upgrade` goes on
upgrading it ([Cask Cookbook](https://docs.brew.sh/Cask-Cookbook#stanza-auto_updates)).

**How Skald tells them apart.** D-98's `Install` has three package managers and `Other`. `Other` holds the hand
installs, but also skald-bin and every build from source (`target/release/skald`, `cargo install`). Self-update
needs a finer test, and each of its conditions has to hold:

1. **The build came from the release pipeline.** `release.yml` sets a marker at compile time, for example
   `SKALD_RELEASE_BUILD=1` read with `option_env!`. A build from source, or the `windows-package` workflow's build
   of every commit, never updates itself. It is a flag, not a secret: it only keeps a developer's build from
   being replaced.
2. **No package manager installed it.** `Install::find` already answers this for the cask, Scoop and winget. On
   Linux, `/usr/bin` and `/usr/local/bin` are left alone, which is where skald-bin and a `sudo` install put the
   binary.
3. **The user can write where it lies.**
   - macOS: the bundle and the folder it is in.
   - Windows: the folder of `skald.exe`.
   - Linux: the files the tarball laid down under the binary's prefix.
   
   This also rules out a Mac bundle run from App Translocation's read-only copy (below), and a Windows folder
   under `Program Files`.
4. **On a Mac, Skald runs from a bundle**: `…/Skald.app/Contents/MacOS/skald`.

Where any of these fails, Om shows D-98's notice as it does today.

## 2. The candidates

### Sparkle 2 (macOS)

The standard updater for Mac apps outside the App Store, and what Ferric uses (story 1.18).

- **Release.** The newest is 2.10.1, of 2026-10-25, under an MIT-style licence that also covers bsdiff (BSD),
  sais-lite (MIT) and orlp/ed25519 (zlib), all of which would go in `THIRD-PARTY-NOTICES`
  ([release](https://github.com/sparkle-project/Sparkle/releases/tag/2.10.1),
  [LICENSE](https://github.com/sparkle-project/Sparkle/blob/2.x/LICENSE)).
- **Oldest macOS.** 2.10 needs macOS 12.0
  ([CHANGELOG](https://github.com/sparkle-project/Sparkle/blob/2.x/CHANGELOG)). Skald's bundle promises 11.0
  (`LSMinimumSystemVersion` in rc.2), so Sparkle would raise it.
- **What it adds to the bundle.**
  - The framework goes in `Contents/Frameworks`. It holds `Autoupdate` (the installer) and `Updater.app` (progress
    and relaunch), 2.9 MB unpacked
    ([Installation](https://github.com/sparkle-project/Sparkle/blob/2.x/Documentation/Installation.md)).
  - It also holds two XPC services, which only a sandboxed app needs. Skald is not sandboxed, so they can be
    removed ([Sandboxing](https://sparkle-project.org/documentation/sandboxing/)).
  - The shipped binary links WebKit for its release notes view. Only a build from source with
    `SPARKLE_BUILD_UI_BITS=0` leaves the standard interface out
    ([SUWKWebView.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SUWKWebView.m),
    [ConfigCommon.xcconfig](https://github.com/sparkle-project/Sparkle/blob/2.x/Configurations/ConfigCommon.xcconfig)).
    Whether that build drops the WebKit link was not checked.
  - Ferric's bundle carries the same unused WebKit (story 1.18, DW-210).
- **Embedding it in a bundle Skald builds itself.**
  - `bundle.sh` would download Sparkle's tarball at a pinned version and SHA-256, copy the framework with `ditto`,
    and give the binary an rpath, `-Wl,-rpath,@executable_path/../Frameworks`, through `cargo::rustc-link-arg-bins`
    in a build script, or `install_name_tool -add_rpath` after the build
    ([Sparkle docs](https://sparkle-project.org/documentation/),
    [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-link-arg),
    [CodexBar's package_app.sh](https://github.com/steipete/CodexBar/blob/main/Scripts/package_app.sh)).
  - `sign.sh` would sign `Autoupdate`, then `Updater.app`, then the framework, each with the Developer ID, `-o
    runtime` and a secure timestamp, without `--deep`, and then the app
    ([code signing](https://sparkle-project.org/documentation/sandboxing/#code-signing)). Sparkle's own commands
    leave out `--timestamp`, which notarization requires
    ([Apple](https://developer.apple.com/documentation/security/resolving-common-notarization-issues)).
  - `bundle.sh` checks today that the bundle carries only the microphone entitlement. It would learn the nested
    code.
- **Calling it from Rust.**
  - There is no `objc2-sparkle` crate.
  - `sparkle-updater` 0.2.0 (MIT) is objc2 bindings linked at build time
    ([crate](https://crates.io/crates/sparkle-updater),
    [README](https://github.com/ahonn/tauri-plugin-sparkle-updater/blob/master/crates/sparkle-updater/README.md)).
  - `gpui-updater-sparkle` 0.4.4 (MIT or Apache-2.0) loads the framework at run time and drives
    `SPUStandardUpdaterController` ([README](https://github.com/AprilNEA/gpui-updater/blob/master/crates/gpui-updater-sparkle/README.md)).
  - Either way every call runs on the main thread
    ([CHANGELOG, 2.8.0](https://github.com/sparkle-project/Sparkle/blob/2.x/CHANGELOG)). Delegates are held weakly,
    so Rust keeps them alive
    ([SPUStandardUpdaterController.h](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SPUStandardUpdaterController.h)).
- **Its windows do not speak Skald's language.**
  - The standard driver shows a permission prompt, an update alert with release notes, and progress
    ([SUUpdateAlert.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SUUpdateAlert.m)).
  - Its `nb` and `nn` translations cover about half of its strings, and not «Install on Quit»
    ([nb.lproj](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/nb.lproj/Sparkle.strings),
    [nn.lproj](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/nn.lproj/Sparkle.strings)). Skald writes
    every text as a bokmål and nynorsk pair (D-66), so it would show none of Sparkle's windows.
  - A custom `SPUUserDriver` has 16 required methods, and Sparkle says such a driver "must present a user
    interface" and points to `SUAutomaticallyUpdate` for silent installs
    ([SPUUserDriver.h](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SPUUserDriver.h),
    [custom interfaces](https://sparkle-project.org/documentation/custom-user-interfaces/)).
  - Ferric wrote its own driver that draws nothing (story 1.18), and its review found three ways the framework's
    defaults would have relaunched or stalled it. Each was found by reading Sparkle's source, not by running it.
- **What it does to a running app.** Sparkle "will always attempt to install the update when the app
  terminates" ([SPUUpdaterDelegate.h](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SPUUpdaterDelegate.h)).
  Answering «install» at «ready to install» installs at once and relaunches the app if it still runs
  ([SPUUserDriver.h](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SPUUserDriver.h)). Ferric answers
  «dismiss» there, so a fetched update lands at the next quit (story 1.18). A menu bar app that seldom quits can
  be offered a stale staged release, since the feed is not fetched again
  ([sparkle-updater's README](https://github.com/ahonn/tauri-plugin-sparkle-updater/blob/master/crates/sparkle-updater/README.md)).
- **Signing and keys.**
  - EdDSA (Ed25519) keys come from `generate_keys`, which keeps the private key in the login keychain and exports
    it with `-x`. `sign_update --ed-key-file -` reads the key from standard input
    ([docs](https://sparkle-project.org/documentation/),
    [sign_update](https://github.com/sparkle-project/Sparkle/blob/2.x/sign_update/main.swift)).
  - `SURequireSignedFeed` (since 2.9) requires `SUVerifyUpdateBeforeExtraction`
    ([customization](https://sparkle-project.org/documentation/customization/)). Ferric found that the framework
    refuses to start when the first is set without the second.
  - Sparkle also requires the new bundle to satisfy the old app's designated requirement
    ([SUCodeSigningVerifier.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Autoupdate/SUCodeSigningVerifier.m)).
    It accepts an update when either check passes, so one of the two can be rotated at a time
    ([SUUpdateValidator.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SUUpdateValidator.m)).
  - With verification before extraction, the EdDSA key can change only through a Developer ID-signed `.dmg`. With
    a zip, as Skald ships, it can never change
    ([rotating keys](https://sparkle-project.org/documentation/#rotating-signing-keys)).
  - In Ferric's pipeline, `generate_appcast` signed with a key that did not match the bundle's, wrote an unsigned
    enclosure, and exited 0 (story 1.19). A separate verify step was needed to catch it.
- **The feed and its host.**
  - An appcast is RSS with an enclosure per item, compared by `CFBundleVersion`; channels serve pre-releases
    ([publishing](https://sparkle-project.org/documentation/publishing/)).
  - It can be a release file at `https://github.com/icebit-no/skald/releases/latest/download/appcast.xml`, since
    "latest" leaves out drafts and pre-releases
    ([GitHub](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases)). No known
    issue with GitHub's redirects turned up.
  - Sparkle sends `User-Agent: Skald/<version> Sparkle/<version>` and a system profile only when it is turned on,
    which it is not by default
    ([SPUUserAgent+Private.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SPUUserAgent%2BPrivate.m),
    [system profiling](https://sparkle-project.org/documentation/system-profiling/)).
- **Writing to `/Applications`.** When the bundle or its folder is not writable, Sparkle asks for an
  administrator's password and runs its installer as root through launchd
  ([SUInstallerLauncher.m](https://github.com/sparkle-project/Sparkle/blob/2.x/InstallerLauncher/SUInstallerLauncher.m),
  [discussion 2362](https://github.com/sparkle-project/Sparkle/discussions/2362)). A silent driver cannot ask, so
  such an update waits for the interface ([customization](https://sparkle-project.org/documentation/customization/)).
- **Downgrades.** Sparkle 2 refuses them
  ([SUPlainInstaller.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Autoupdate/SUPlainInstaller.m)). It also
  refuses to update a translocated app ([SUErrors.h](https://github.com/sparkle-project/Sparkle/blob/2.x/Sparkle/SUErrors.h)).

**For Skald:** a mature installer for the Mac zip, at a price.

- Building the bundle and signing it get more involved.
- The bundle carries a binary framework with WebKit in it.
- objc2 bindings to keep alive on the main thread.
- A driver that draws nothing must still answer all 16 methods.
- macOS 12 becomes the oldest system.
- An appcast is written and signed beside `SHA256SUMS`.
- The EdDSA key can never be rotated while Skald ships a zip.
- Windows and Linux would need their own updater anyway.

### WinSparkle (Windows)

Sparkle's counterpart for Windows: v0.9.4, of 2026-07-21, MIT
([release](https://github.com/vslavik/winsparkle/releases/tag/v0.9.4),
[COPYING](https://github.com/vslavik/winsparkle/blob/master/COPYING)).

- **It runs an installer.** «Install update downloads the new version's installer and launches it», then asks
  the app to quit ([user experience](https://winsparkle.org/appendix/user-experience/),
  [ui.cpp](https://github.com/vslavik/winsparkle/blob/master/src/ui.cpp)). The enclosure is «typically some kind
  of installer: an MSI, Inno Setup installer, NSIS installer»
  ([publishing](https://winsparkle.org/guides/publishing-updates/)).
- **A zip only with Skald's own swap.** Since 0.8, `win_sparkle_set_user_run_installer_callback` hands the
  downloaded file to the app after the signature check instead of running it
  ([winsparkle.h](https://github.com/vslavik/winsparkle/blob/master/include/winsparkle.h),
  [updatedownloader.cpp](https://github.com/vslavik/winsparkle/blob/master/src/updatedownloader.cpp)). Skald
  would still write the swap of a folder of DLLs itself.
- **Signatures.** Ed25519, compatible with Sparkle, since 0.9.0. Without a key set it accepts unsigned updates and
  only logs it ([winsparkle.h](https://github.com/vslavik/winsparkle/blob/master/include/winsparkle.h),
  [updatedownloader.cpp](https://github.com/vslavik/winsparkle/blob/master/src/updatedownloader.cpp)).
- **Its interface.**
  - It is drawn with wxWidgets. Its translations have `nb` but no nynorsk
    ([translations](https://github.com/vslavik/winsparkle/tree/master/translations)).
  - `win_sparkle_check_update_without_ui` «is *not* completely UI-less», and an install is quiet only as far as
    the installer's own flags make it ([winsparkle.h](https://github.com/vslavik/winsparkle/blob/master/include/winsparkle.h),
    [publishing](https://winsparkle.org/guides/publishing-updates/)).
- **Rust.** No bindings on crates.io ([search](https://crates.io/search?q=winsparkle)).

**For Skald:** a poor fit.

- An installer would be a second artifact to sign and keep, which D-51 turned down. It would also move Skald
  from a folder the user chose to an installed location.
- Without an installer, WinSparkle downloads and checks the signature, and Skald does the rest.
- Its windows cannot speak nynorsk.

### Velopack (macOS, Windows, Linux)

One tool for all three systems: the `velopack` crate in the app, and `vpk` to pack.

- **Release.**
  - The newest stable crate is 1.2.161, of 2026-09-29; 1.3.39 is a pre-release. Both are MIT
    ([versions](https://crates.io/crates/velopack/versions),
    [LICENSE](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/LICENSE)).
  - `vpk` is a .NET tool and needs the .NET 8 SDK or later where it runs
    ([FAQ](https://docs.velopack.io/troubleshooting/faq)). Mac packages are packed on a Mac
    ([cross-compiling](https://docs.velopack.io/packaging/cross-compiling)).
- **The app side.**
  - `VelopackApp::build().run()` runs first in `main`. It applies an update already downloaded and restarts,
    unless that is turned off
    ([app.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/app.rs)).
  - `wait_exit_then_apply_updates` applies an update once the app has exited, so an update can wait for the
    user to quit
    ([manager.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/manager.rs#L582-L627)).
  - The crate brings ureq with its default features (bundled webpki-roots rather than the system's verifier),
    `zip`, `sha1`, `regex`, `uuid`, `rand`, `url`, `xml`, `glob` and more
    ([Cargo.toml](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/Cargo.toml)).
- **It changes every package.**
  - Windows gets `Setup.exe`, which installs into `%LocalAppData%\<id>` with `Update.exe` and a launcher stub,
    and a `Portable.zip` laid out the same way
    ([Windows](https://docs.velopack.io/packaging/operating-systems/windows),
    [packaging](https://docs.velopack.io/packaging/overview)).
  - macOS gets a `.pkg` and a zip. `vpk` adds `UpdateMac` to the bundle and signs it again, with `--deep` by
    default and its own entitlements unless given Skald's
    ([OsxPackCommandRunner.cs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/vpk/Velopack.Packaging.Unix/Commands/OsxPackCommandRunner.cs#L29-L157),
    [Velopack.entitlements](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/vendor/Velopack.entitlements)).
    The signing `sign.sh` does today would give way to `vpk`'s.
  - Linux gets an AppImage, and nothing else updates
    ([Linux](https://docs.velopack.io/packaging/operating-systems/linux),
    [locator.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/locator.rs#L476-L566)).
    The tarball and skald-bin are not covered.
- **No signature.** A package is checked by its size and SHA-256, both read from the same feed the app
  downloads. No key is built into the app, and no Authenticode or code signature is checked before applying
  ([manager.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/manager.rs#L553-L577)).
  The project says as much in [issue 975](https://github.com/velopack/velopack/issues/975).
- **Open security bugs.**
  - The stable crate joins the feed's file name to its folder unchecked, so a hostile feed can write elsewhere
    ([issue 1135](https://github.com/velopack/velopack/issues/1135)).
  - A package already on disk is used without a check
    ([manager.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/manager.rs#L425-L428),
    [issue 1175](https://github.com/velopack/velopack/issues/1175)).
- **What it sends.**
  - `HttpSource` sends a random install id kept on disk (`stagingId`) with every check
    ([http.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/sources/http.rs#L44-L46),
    [locator.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/locator.rs#L358-L374)).
  - `GithubSource` does not, but it reads the ten newest releases through the API
    ([github.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/sources/github.rs#L76-L88)).
  - Its client collects no telemetry ([FAQ](https://docs.velopack.io/troubleshooting/faq)).
- **Pre-releases.** They reach stable users unless they are kept in a channel of their own
  ([channels](https://docs.velopack.io/packaging/channels)).
- **Package managers.** A package manager's copy, without `Update.exe`, `UpdateMac` or the AppImage, is
  refused as not installed by Velopack
  ([locator.rs](https://github.com/velopack/velopack/blob/4d64df3b6af177f8779d8924c51e37cbfc09f3c3/src/lib-rust/src/locator.rs#L433-L443)).
  The cask, Scoop and winget could keep today's archives, at the cost of two kinds of archive per system.

**For Skald:** it fails one thing that must hold. It has no signature against a key built into Skald. It also
replaces the three packages D-34, D-51 and D-52 settled, brings .NET into the pipeline, re-signs the Mac bundle,
leaves the tarball out, and adds about a dozen crates.

### cargo-packager-updater

Tauri's updater, pulled out for any Rust app: 0.2.3, of 2025-07-21, Apache-2.0 or MIT
([crate](https://crates.io/crates/cargo-packager-updater)).

- **Formats.**
  - It takes a macOS `.app.tar.gz`, an AppImage, or an NSIS or MSI installer; there is no portable zip and no
    tarball ([README](https://github.com/crabnebula-dev/cargo-packager/blob/main/crates/updater/README.md)).
  - On a Mac it renames the old bundle away and the new one in, and falls back to `osascript … with administrator
    privileges` ([lib.rs](https://github.com/crabnebula-dev/cargo-packager/blob/main/crates/updater/src/lib.rs)).
    That route fails App Management on macOS 13 and later (section 3).
- **Signatures.** minisign. A version signed into the trusted comment, against downgrades, is still unreleased
  ([change note](https://github.com/crabnebula-dev/cargo-packager/blob/main/.changes/updater-require-signed-version.md)).
- **Dependencies.** reqwest ([dependencies](https://crates.io/crates/cargo-packager-updater/0.2.3/dependencies)).
- **Tauri's own updater.** `tauri-plugin-updater` needs Tauri itself
  ([Cargo.toml](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/Cargo.toml)).

**For Skald:** no. Two of its three formats are ones Skald does not ship, and it brings a second HTTP client.

### self_update 1.x and self-replace

- **`self_update`** 1.3.4, of 2026-12-01, MIT ([crate](https://crates.io/crates/self_update),
  [README](https://github.com/jaemk/self_update/blob/master/README.md),
  [CHANGELOG](https://github.com/jaemk/self_update/blob/master/CHANGELOG.md)).
  - It is no longer for one binary only. Since 1.0.0 it swaps a whole `.app`, rolls back on failure and detects
    App Translocation, and `MoveAll` installs several files with `rename`.
  - It can run on ureq with the system's verifier.
  - Its signatures are zipsign. zipsign prepends the signature to a zip, which macOS's Archive Utility and
    `ditto` then refuse ([zipsign](https://github.com/Kijewski/zipsign/blob/main/README.md)). That would break the
    zip Mac users open today; a `verify_archive` hook lets an app check its own signature instead.
  - On Windows its bundle swap «fails, and rolls back, if the process holds files inside the bundle open … (a DLL
    loaded from the bundle)», which is Skald's layout.
- **`self-replace`** 1.5.1, Apache-2.0, replaces one running executable
  ([crate](https://crates.io/crates/self-replace),
  [lib.rs](https://github.com/mitsuhiko/self-replace/blob/main/src/lib.rs)).
  - On Unix it renames over the old file.
  - On Windows it renames the running exe aside, and a copy of itself deletes it after the exit
    ([windows.rs](https://github.com/mitsuhiko/self-replace/blob/main/src/windows.rs)).
  - It does nothing for the DLLs beside it.

**For Skald:** the closest crate, but Skald would supply its own signature check and its own handling of the
loaded DLLs. What remains for the crate is the rename on a Mac and on Linux, which is a few lines. Worth keeping
in mind if the swap turns out harder than estimated.

### gpui-updater

A new updater made for GPUI apps: 0.4.4, of 2026-10-23, MIT or Apache-2.0
([repository](https://github.com/AprilNEA/gpui-updater),
[crate](https://crates.io/crates/gpui-updater-core)).

- **Checks.** It checks minisign, Sparkle's Ed25519, the Mac team and the Windows Authenticode publisher.
- **Package managers.** It detects installs made by Homebrew, Scoop and winget, and App Translocation.
- **Dependencies.** ureq with rustls and the system's verifier, and `minisign-verify`.
- **Formats.** It installs only a `.dmg` on a Mac and a bare `.exe` or `.msi` on Windows
  ([macos.rs](https://github.com/AprilNEA/gpui-updater/blob/master/crates/gpui-updater-core/src/install/macos.rs),
  [windows.rs](https://github.com/AprilNEA/gpui-updater/blob/master/crates/gpui-updater-core/src/install/windows.rs)).
- **Maturity.** It is three months old, with 25 stars.

**For Skald:** close in spirit, too young, and built for other archives. Worth reading for ideas (its Windows
`*.old.exe` with clean-up at start). Not worth taking on as a dependency now.

### Zed's updater, for reference

Zed, the GPUI app, updates itself with crates of its own.

- **How it works.** On a Mac it mounts `Zed.dmg` and copies it over the running bundle with `rsync -av --delete`.
  On Linux it unpacks a tarball and rsyncs it. On Windows it runs an Inno Setup installer, and a helper swaps the
  folders after the exit
  ([auto_update.rs](https://github.com/zed-industries/zed/blob/main/crates/auto_update/src/auto_update.rs),
  [updater.rs](https://github.com/zed-industries/zed/blob/main/crates/auto_update_helper/src/updater.rs)).
- **Checks.** Neither file checks a signature or a checksum beyond HTTPS.
- **What it sends.** Each check sends `metrics_id` and `system_id`.
- **Licence.** Both crates are GPL-3.0-or-later
  ([Cargo.toml](https://github.com/zed-industries/zed/blob/main/crates/auto_update/Cargo.toml)), so nothing is
  copied from them. GPUI itself is Apache-2.0 and offers `set_restart_path` and `restart`
  ([app.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/src/app.rs)).

### A small updater of Skald's own

`skald-release` grows from «is there a newer release» to «fetch it, check it, and swap it in at quit». Every
piece that has a specification comes from code already in the tree.

**What the pipeline adds.**

- A job `update-sign` beside the others, in the environment `release-keys`. It signs `SHA256SUMS` with an Ed25519
  key, verifies the signature against the public key committed in the repository, and hands
  `SHA256SUMS.sig` to `release`, which publishes it beside the archives.
  - It never runs cargo, and it has no `contents: write`.
  - The key reaches the one step that signs, through a pipe and never a file.
  - OpenSSL 3 on GitHub's Ubuntu runner signs with `openssl pkeyutl -sign -rawin`. The macOS system's
    `/usr/bin/openssl` is LibreSSL 3.3.6, which does not list Ed25519, while Homebrew's OpenSSL 4.1.0 does
    (checked here; Ferric's story 1.19 found the same).
  - The verify step catches a private key that does not match the committed public key, which Ferric's pipeline
    learned the hard way.
- A dry run rehearses it with a throwaway key made on the runner, as `macos-rehearse` rehearses the Mac signing.
- The release builds carry the compile-time marker of section 1.
- `SHA256SUMS` is 292 bytes and already names every archive by name and version. Signing it binds each archive's
  checksum and version to the key without a new manifest format. ring verifies Ed25519 over a whole slice in one
  call ([ring](https://docs.rs/ring/0.17.14/ring/signature/index.html)), which suits a small file.

**What Skald does.**

1. **Download.** When D-98's check finds a newer stable release and self-update applies (section 1), Skald
   downloads three files on a thread of its own:
   - `https://github.com/icebit-no/skald/releases/download/v<version>/SHA256SUMS`;
   - the same URL ending `SHA256SUMS.sig`;
   - its own archive.

   Each URL is built from the version read, as D-98 builds the page link, so it points into Skald's repository
   whatever the API answered. GitHub redirects each to a signed `release-assets.githubusercontent.com` URL
   (checked with curl); the redirect is followed over HTTPS only, as the model download does (D-26).
2. **Check.** Skald verifies the signature against the public key built into it. It then finds the line for
   exactly `Skald-<version>.zip` (or the Windows zip, or the tarball) in the signed file, and requires the
   archive's SHA-256 to match it, with the same ring that checks the models. A signed `SHA256SUMS` of another
   version names other files, so an old release cannot be passed off as a new one.
3. **Unpack, privately, with the system's own tool.**
   - macOS: `/usr/bin/ditto -x -k`, which keeps the bundle's symlinks and signature.
   - Windows: `%SystemRoot%\System32\tar.exe`, which Windows has had since build 17063
     ([Microsoft](https://devblogs.microsoft.com/commandline/tar-and-curl-come-to-windows/)) and which extracts
     `.zip` ([tar on Windows](https://learn.microsoft.com/en-us/windows/tar/)). Skald's winget manifest asks
     for build 17763; whether that build's `tar.exe` already reads a zip was not confirmed, and phase 2 checks it
     on the oldest Windows Skald supports. The `zip` crate is the fallback.
   - Linux: `tar -xzf`, or flate2 (already locked) with a small reader of the tar format.

   Skald runs programs already (`pw-play`, `wtype`), so no crate is needed.
4. **Check what was unpacked.**
   - On a Mac, Security.framework checks the whole bundle against `identifier "app.icebit.skald" and anchor
     apple generic and certificate leaf[subject.OU] = "Q4LJS2JYGD"`, with strict validation and all
     architectures. That is `SecStaticCode::from_path` and `check_validity` in `security-framework` 3.7.0, which
     rustls-platform-verifier already locks.
   - Its `CFBundleShortVersionString` must be the offered version.
   - On Windows and Linux the unpacked `skald --version` must say the offered version, as `bundle.sh` and the
     cask's job check today.
   - The update is now staged and waits.
5. **Swap it in when Skald quits**, from the app's quit hook (GPUI's `on_app_quit`, in `crates/skald/src/shell.rs`)
   after the dictation loop has stopped, or when the user presses «Start på nytt» and no take is running.
   - macOS: the staged bundle lies beside the installed one, so one `renamex_np(…, RENAME_SWAP)` exchanges them
     atomically ([rename(2)](https://keith.github.io/xcode-man-pages/rename.2.html)). Apple's guidance is to build
     a whole new bundle, check it, and move it into place, never to write into signed code in place
     ([Updating Mac software](https://developer.apple.com/documentation/security/updating-mac-software),
     [forum, Quinn](https://developer.apple.com/forums/thread/779326)).
   - Windows: each file in the folder is renamed to `.old` and the staged file renamed in. Windows lets a running
     exe and a loaded DLL be renamed on the same volume but not deleted
     ([DLL updates](https://learn.microsoft.com/en-us/windows/win32/Dlls/dynamic-link-library-updates)). The
     next start deletes the `.old` files. A short record of the renames lets a start that finds a swap cut
     short finish it or undo it.
   - Linux: each file the tarball carries is renamed over its old one under the binary's prefix, as
     `self-replace` does on Unix.
   - The quitting process does the swap itself. It still runs from the old files, which the system keeps for
     it, so no helper process has to wait for it to exit. A staged update that a crash, a kill or a shutdown left
     waiting is swapped in at the next start, before the model loads.
6. **Relaunch only when asked.** «Start på nytt» starts the new build and quits. A plain quit does not start
   Skald again. The old build is kept beside the new one until the new one has started once, and is then
   removed.

**For Skald:** every check that matters runs in code already in the tree. The packaging, the cask, Scoop,
winget, the tarball and skald-bin stay as they are, and the pipeline gains one small job. The cost is that Skald
owns the swap and its edge cases: an interrupted swap on Windows, a bundle on another volume, a full disk.
These are tested against a file system in a temporary folder; no test needs the network.

### Side by side

| | Mac zip | Windows folder with DLLs | Linux tarball | Signature against a key in Skald | Changes the packaging | Adds to `Cargo.lock` |
|---|---|---|---|---|---|---|
| Sparkle 2 | Yes | — | — | EdDSA, plus the designated requirement | Framework, nested signing, appcast; macOS 12 | objc2 bindings (own or a crate); a binary framework outside cargo |
| WinSparkle | — | Only with Skald's own swap | — | EdDSA | An installer, or Skald's own swap | A DLL, no Rust bindings |
| Velopack | Re-signs and repacks | Setup.exe or its Portable.zip | AppImage only | **None** (the feed's SHA-256) | All three | `velopack` and about a dozen more; .NET in CI |
| cargo-packager-updater | Yes (`.app.tar.gz`) | Installer only | AppImage only | minisign | Two of three | reqwest, minisign-verify, tar |
| self_update 1.x | Yes | Fails on loaded DLLs | Yes | zipsign, which breaks the Mac zip, or a hook | No | self_update and its archive crates |
| gpui-updater | `.dmg` only | `.exe`/`.msi` only | — | minisign, team, Authenticode | Yes | Several, young |
| Skald's own | Yes | Yes | Yes | Ed25519 through ring; the team through Security.framework | No | Nothing |

## 3. What must hold, whichever is chosen

**Dictation is never interrupted.**

- The download, the check and the unpacking run on a thread of their own while Skald works. Archives are 14 to
  36 MB.
- The swap happens only at quit, at the start after a quit that missed it, or on «Start på nytt», which waits
  until no take is running.
- Nothing restarts Skald by itself. An always-on menu bar app may run for weeks, so Om and the menu say a new
  version is ready and offer «Start på nytt» (section 4).
- Installing at quit also avoids the window in which the command line, a link into the same bundle or folder,
  would already be the new build while the app is still the old one. The control protocol answers that mismatch
  with `version` (`packaging/skills/skald/commands.md`), but it is better not to cause it.

**On a Mac the grants survive.** Checked here, on rc.1 and rc.2 from GitHub and on the copy in `/Applications`:

- **The designated requirement.** Every release has the same one:

  ```
  identifier "app.icebit.skald" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */
  and certificate leaf[field.1.2.840.113635.100.6.1.13] /* exists */ and certificate leaf[subject.OU] = Q4LJS2JYGD
  ```

- **Cross-checked.** `codesign --verify --strict -R=<rc.1's requirement>` accepts rc.2, `-R=<rc.2's>` accepts
  rc.1, and the installed copy's requirement accepts rc.2. A requirement naming another team fails with «code
  failed to satisfy specified code requirement(s)».
- **No certificate in it.** The requirement names no certificate hash or serial number.
- **What Apple documents.**
  - macOS stores the designated requirement with a privacy grant and checks the current code against it on each
    access, so that «a privilege, like microphone access, acquired by an existing version of your app is still
    available to a new version»
    ([TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)).
  - A changed team or identifier loses the grants
    ([forum, Quinn](https://developer.apple.com/forums/thread/749856)), and an ad hoc build, whose requirement is
    its hash, loses them at every build ([forum](https://developer.apple.com/forums/thread/795739)).
- **What could not be checked here.** TCC's databases need full disk access, which this session does not have,
  so the requirement stored with Skald's grants was not read. Phase 2 checks it end to end: install a build from
  the zip, grant it, let it update itself, and dictate.
- **A known oddity.** One Sparkle-updated app saw Accessibility report trusted while its calls failed until a
  relaunch ([forum, FB10014020](https://developer.apple.com/forums/thread/703188)). Installing at quit means the
  new build always starts fresh.
- **The certificate expires on 2027-02-01.** The certificate that signs Skald, serial `4E1AB7802CA3CBE3`, expires
  then, with Apple's original Developer ID Certification Authority. Already signed, notarized and timestamped
  software keeps working, but new releases must be signed with a certificate from the G2 authority, which lasts
  one year ([Apple](https://developer.apple.com/news?id=w4atic4c),
  [replacing Developer ID certificates](https://developer.apple.com/help/account/certificates/replace-developer-id-certificates)).
  The G2 intermediate carries the same Developer ID mark (`6.2.6`) and chains to the same root, so a G2
  certificate of team Q4LJS2JYGD still satisfies the requirement. This holds for the cask and the zip alike, with
  or without self-update. `release.yml` warns 30 days before the certificate expires.
- **App Management does not stand in the way.** Since macOS 13, Gatekeeper blocks one app from changing another's
  bundle, but «apps validly signed by the same developer account or team will continue to be able to update each
  other. This will just work.» ([WWDC22](https://developer.apple.com/videos/play/wwdc2022/10096/),
  [Sparkle's maintainer](https://github.com/sparkle-project/Sparkle/discussions/2154)). Two consequences:
  - Skald, and `ditto` run by Skald, update Skald's own bundle without a prompt.
  - Asking for an administrator through `osascript` runs Apple's `authtrampoline`, not Skald's team, and App
    Management refused it on macOS 13 and later ([Cmdr](https://github.com/vdavid/cmdr/pull/655)). So Skald never
    asks for a password. Where it cannot write, it shows D-98's notice.
- **Quarantine and Gatekeeper.**
  - Quarantine is set only by programs that ask for it ([forum, Quinn](https://developer.apple.com/forums/thread/730314),
    [LSFileQuarantineEnabled](https://developer.apple.com/documentation/bundleresources/information-property-list/lsfilequarantineenabled)),
    so a bundle Skald downloads with ureq carries none, and the user sees no «downloaded from the Internet»
    question.
  - Gatekeeper still checks the new bundle when it first opens, so it must be the notarized, stapled build
    ([Apple](https://support.apple.com/guide/security/gatekeeper-and-runtime-protection-sec5599b66df/web),
    [Eclectic Light](https://eclecticlight.co/2024/05/09/how-does-sonoma-check-an-app-before-launch/)). It is the
    very zip the release ships.
  - Sparkle runs `gktool scan` on macOS 14.4 and later so the first start shows no «Verifying …»
    ([SUPlainInstaller.m](https://github.com/sparkle-project/Sparkle/blob/2.x/Autoupdate/SUPlainInstaller.m));
    Skald can do the same.
- **App Translocation.** A Mac bundle run straight from Downloads, still quarantined, runs from a read-only copy
  and cannot update itself. Dragging it to `/Applications` clears that
  ([forum, Quinn](https://developer.apple.com/forums/thread/724969),
  [Eclectic Light](https://eclecticlight.co/2024/05/14/lost-in-translocation/)). There is no supported call to
  detect it, so the test is section 1's: the bundle's folder must be writable.
- **The login item.** «Start Skald ved innlogging» registers the bundle with `SMAppService.mainApp`
  (`crates/skald/src/login.rs`). Background Task Management records the item's team, identifier and location
  ([Eclectic Light](https://eclecticlight.co/2026/02/20/in-the-background-identification/)), so a bundle swapped
  in at the same path should keep it. No source confirms it; phase 2 compares `sfltool dumpbtm` before and after.

**An update is verified before it is used.**

- Skald checks the Ed25519 signature over `SHA256SUMS` against the public key built into it, then the archive's
  SHA-256 against the signed file. On a Mac it also checks the Developer ID, the team and the identifier through
  Security.framework, and the bundle's version.
- Nothing is unpacked into place, and nothing unpacked is started, before these checks pass.
- On Windows, once SignPath signs the exe, the Authenticode publisher can be checked the same way.
- Skald accepts a list of public keys, so a new key can be added in one release and used from the next. Sparkle
  with a zip could not rotate its key.

**No downgrade and no pre-release to a stable build.**

- D-98's rules decide what is offered:
  - the endpoint `releases/latest` leaves out drafts and pre-releases;
  - Skald refuses a tag that names a pre-release;
  - a release is offered only when it is newer by semver.
- So a 0.1.0-rc build is offered 0.1.0, and a 0.1.0 build never gets 0.1.1-rc.1.
- The signed `SHA256SUMS` must name the archive of exactly the offered version, and the unpacked build must say
  that version.
- The pipeline already keeps an older version, a fix released after a newer one, from being marked latest.

**Package-manager installs are never touched.** Section 1's four conditions decide. The cask, Scoop, winget and
skald-bin keep D-98's notice with their command, and Om shows no switch for self-update there.

**The switch.** A second setting is needed: «Oppdater Skald automatisk», the same words in nynorsk. It is on by
default and stands under «Se etter nye versjoner» in Om. It shows only where Skald can update itself, and it is
greyed while the check is off, since no update is found without it. Three reasons:

- **The check and the update are different acts with different costs.** The check is a small request. The update
  downloads up to 36 MB, and replaces the program the user runs, at a moment of Skald's choosing. Someone may want
  to hear of a release and choose when to take it.
- **D-98 made a promise.** Under D-98's switch, Om and the README promise that Skald never downloads or installs
  anything. Folding the download into the same switch would change what a user agreed to without a new choice.
- **Turning it off still leaves a way to update.** Om then says «Versjon 0.1.1 er ute.» with «Oppdater», which
  does the same download, check and staging on request.

`skald config set update_automatically` (the name to settle in phase 2) and MCP's `config_set` set it too, as
CLAUDE.md asks of every setting.

**What GitHub sees.**

- D-98's daily request, unchanged.
- For each update, the three downloads above, from github.com and the `release-assets.githubusercontent.com`
  URL it redirects to, each with `User-Agent: Skald/<version>` and the IP address, and nothing else: no
  identifier, no setting, no cookie.
- The release's public download count goes up by one per file, as it does for a download from the page.
- Unlike Velopack's `HttpSource` or Zed's updater, nothing identifies the machine.

**Writing where Skald lies.**

- **macOS.** `/Applications` is `root:admin` with mode 775 (checked here), so the first user of a Mac, an
  administrator, can replace a bundle there without a password, and a standard user cannot
  ([Apple Community](https://discussions.apple.com/thread/252901133)). A standard user's Skald, or one in any
  folder the user cannot write, shows D-98's notice.
- **Windows.** A folder the user unpacked into, in Downloads, Documents or `%LOCALAPPDATA%`, is the user's to
  write. A folder under `Program Files` is not, and shows the notice.
- **Linux.** A tarball unpacked in the home folder is writable. One copied to `/usr` or `/usr/local` is not, and
  shows the notice.

**The network rule.**

- **CLAUDE.md.** It allows the network for «downloading a model … and checking for a new release». It needs one
  more use: «downloading a new release where Skald updates itself (signature checked)».
- **design.md, New versions.** It says «Skald never downloads or installs a release». That sentence is
  rewritten, the second switch and the staged state are described in Om and the menu, and the help under the
  switch says that the download also goes to GitHub and that nothing else is sent.
- **The README's paragraph on the network** changes the same way.
- **The skill** gains the setting.
- **Windows: no SmartScreen check.** Mark-of-the-Web is added only by programs that set it
  ([Eric Lawrence](https://textslashplain.com/2016/04/04/downloads-and-the-mark-of-the-web/)), so an updated
  `skald.exe` is not checked by SmartScreen as a downloaded file would be. Its integrity rests on the Ed25519
  check until SignPath signs it.
- **Windows: Smart App Control is unknown.** Whether Smart App Control blocks an unsigned, unmarked exe was not
  confirmed ([Microsoft](https://support.microsoft.com/en-us/topic/what-is-smart-app-control-285ea03d-fa88-4d56-882e-6698afdb7003)).
  It is one more reason for SignPath.

## 4. Recommendation

**A small updater of Skald's own, on macOS, Windows and Linux alike, in `skald-release`.** Why:

- **It keeps the packaging as it is.** The tools that would do the work for Skald each want packaging Skald
  decided against (an installer, an AppImage, a `.dmg`, a re-signed bundle). The one that fits the Mac (Sparkle)
  would still leave Windows and Linux to Skald.
- **It meets every requirement with code already in the tree.** The signature check (ring) and the code-signature
  check (Security.framework) come from libraries already in it. What is left is file handling, which
  dependency-conventions counts as tedious rather than hard. Apple and Microsoft document it.
- **It is the smaller change to explain.** One request and three downloads to GitHub, which already hosts the
  release, and no other host and no identifier.

**The alternative, if Thomas prefers maturity on the Mac:** Sparkle on macOS, through objc2 (own bindings or
`sparkle-updater`), with a driver that draws nothing, as Ferric's does, and Skald's own updater on Windows and
Linux. Sparkle's EdDSA key is an Ed25519 key, so the one key could sign both the appcast and `SHA256SUMS`. It
costs the framework in the bundle (WebKit included), the nested signing, macOS 12 as the oldest system, an appcast
in the pipeline, a key that cannot rotate, and two update paths to keep. Velopack and WinSparkle are not
recommended (section 2).

**Dependencies it adds.** None to `Cargo.lock`:

| Need | From | In the tree |
|---|---|---|
| HTTPS download, redirects over HTTPS only | ureq, rustls, rustls-platform-verifier | Yes (D-26, D-98) |
| Ed25519 and SHA-256 | ring 0.17.14 | Yes |
| The Mac code signature and the team | security-framework 3.7.0 (`os::macos::code_signing`) | Yes, through rustls-platform-verifier; becomes a direct dependency of `skald-release` on macOS |
| `renamex_np`, file renames | libc 0.2.191, std | Yes |
| Unpacking | `ditto`, Windows' `tar.exe`, `tar`; or flate2 for the tarball | System tools; flate2 is in the tree |

If the Windows swap or the Linux unpacking proves troublesome, `self_update` 1.x with its `verify_archive` hook,
or the `tar` crate, are the fallbacks. Each would be justified in its pull request as dependency-conventions asks.

**The release pipeline.**

- **`update-sign`.** A new job in `release-keys`, without `contents: write`, after the three builds. It writes
  `SHA256SUMS` from their artifacts, signs it through a pipe, verifies the signature against the committed public
  key, and passes both to `release`. It needs about 60 lines.
- **`release`.** It publishes `SHA256SUMS.sig` beside the rest and reads it back with the other files.
- **The dry run.** It signs and verifies with a throwaway key made on the runner, and the files go into the
  `release` artifact.
- **The release builds.** They set the compile-time marker.
- **`RELEASING.md`.** It gains the key and the new secret.

**The key Thomas makes.** One Ed25519 key pair, made with Homebrew's OpenSSL, not `/usr/bin/openssl`. A script
in the repository, after Ferric's `new-update-key.sh`, makes it and stores it, so the private half never lands
on disk.

- The private half goes into 1Password (vault `icebit`, tag `Skald`, «Skald - Update signing key») and from there
  into the secret `UPDATE_SIGNING_KEY` of the environment `release-keys`, with `op … | gh secret set` as for the
  other secrets.
- The public half is committed, in `crates/skald-release`. It is not a secret, and a reviewer can see which key
  Skald trusts.
- Nothing is made in phase 1.

**Rough size.**

- The updater: about 1 000 lines of Rust in `skald-release`, covering the download, the check, unpacking,
  staging, the swap on three systems, clean-up and relaunch, with about as much again in tests that run against
  temporary folders and never the network.
- The app: about 400 lines: Om, the menu, the setting, the command line and MCP, the quit hook.
- The pipeline: about 100 lines of workflow, plus the key script.
- The docs: CLAUDE.md, design.md, the README, the skill, D-99.
- Three pull requests in this order:
  1. the signature in the pipeline, so releases carry `SHA256SUMS.sig` before any build reads it;
  2. the updater and the macOS swap with Om;
  3. Windows and Linux.

**Risks, plainly.**

- **Skald owns the swap.** A bug there can leave an install broken. The macOS swap is one atomic call. The
  Windows swap renames several files and must finish or undo a swap cut short. Neither has the years of use
  Sparkle's installer has. Phase 2 must test an interrupted swap, a full disk, a folder turned read-only midway,
  and a bundle on another volume.
- **The grants are checked by reasoning and by the requirement, not yet by TCC itself.** The end-to-end check
  (install from the zip, grant, update, dictate) is phase 2's first acceptance test.
- **One key signs every update for every hand install.** If it leaks, an attacker must still put files into
  `icebit-no/skald`'s releases, since Skald builds every URL itself, and on a Mac also sign with the Developer ID.
  If it is lost, hand installs fall back to D-98's notice until a release that trusts a new key is installed by
  hand. Keeping it in `release-keys` means anyone who can run a release can sign, the same trust the Developer ID
  has today.
- **Windows without SignPath.** Updates are checked by Ed25519 alone, and Smart App Control's verdict on an
  unsigned exe is unknown.
- **An always-on app may run an old build for weeks** if the user never quits it or presses «Start på nytt». That
  is the price of never interrupting a take; the menu entry keeps it visible.
- **The certificate.** The Developer ID certificate must be replaced from the G2 authority before 2027-02-01,
  whatever is chosen here. G2 certificates last one year, so this recurs yearly.

## 5. Questions for Thomas

1. **Which approach?** Skald's own updater on all three systems (recommended), Sparkle on macOS with Skald's own
   updater on Windows and Linux, or something else.
2. **The switch.** A second setting, «Oppdater Skald automatisk», on by default (recommended), or the one switch
   «Se etter nye versjoner» covering the download too?
3. **Restarting.** Install only at quit and on «Start på nytt» (recommended), or also restart by itself after a
   long idle while no take runs?
4. **Linux.** Self-update for the tarball now, with macOS and Windows, or later, given that skald-bin waits on the
   AUR and the tarball's users are few?
5. **The key.** May the pipeline sign with a key kept in `release-keys`, as the Developer ID is (recommended), or
   should each release be signed by hand from 1Password?
6. **The certificate.** The Developer ID certificate expires on 2027-02-01. It must be replaced from the G2
   authority before then. Should the lead track that as its own item?

## Draft D-99 — Skald updates itself where no package manager installed it, swapped in at quit

*The draft as the research left it. Thomas chose on 2026-12-02, and the decision as taken is D-99 in
[decisions.md](../decisions.md): Skald's own updater on all three systems, «Oppdater Skald automatisk» as a
setting of its own that downloads nothing when off, an update also when Skald is idle, and Linux with the rest.*

2026-12-??, Thomas (self-update, the approach, the switch); Claude (how), from
[research/self-update.md](self-update.md).

**Why.** D-98 tells a user that a newer release is out. Someone who unpacked the zip or the tarball must then
fetch it by hand, and many never will. Thomas asked on 2026-12-02 for Skald to update itself, where no package
manager installed it.

**What.**

- Skald's own updater, in `skald-release`, on macOS, Windows and Linux.
- The release pipeline signs `SHA256SUMS` with an Ed25519 key and publishes `SHA256SUMS.sig` beside it. The
  private key is in 1Password and in the environment `release-keys`, and the public key is committed.
- When D-98's check finds a newer stable release, Skald downloads `SHA256SUMS`, its signature and its own archive
  from `https://github.com/icebit-no/skald/releases/download/v<version>/`, a URL built from the version read. It
  verifies the signature with ring against the key built into it, and the archive against the signed checksum.
- It unpacks the archive privately with the system's own tool. On a Mac it checks the bundle's code signature
  against the identifier and team Q4LJS2JYGD through Security.framework.
- It requires the unpacked build to be the offered version. Then it stages the update.
- The update is swapped in when Skald quits, at the next start if a quit missed it, or on «Start på nytt», which
  waits until no take is running.
  - On a Mac it is one `renamex_np` swap of the bundle.
  - On Windows each file is renamed aside and the new one renamed in, with the old files removed at the next
    start.
  - On Linux the tarball's files are renamed over the old ones.
- No crate is added. Velopack was not chosen because it checks only its feed's hash and replaces all three
  packages. Sparkle was not chosen because it covers only the Mac and would bring a framework, WebKit and macOS 12
  with it. WinSparkle was not chosen because it needs an installer.

**Where.** A build updates itself only when all four hold:

- the release pipeline built it;
- no package manager installed it (D-98's `Install`, and on Linux nothing in `/usr`);
- the user can write where it lies;
- on a Mac, it runs from a bundle.

The cask, Scoop, winget, skald-bin, builds from source, and installs the user cannot write keep D-98's notice.
Skald never asks for a password.

**The switch.** «Oppdater Skald automatisk», on by default, under «Se etter nye versjoner» in Om, shown only
where Skald can update itself and greyed while the check is off. `skald config set update_automatically` sets it.
Turned off, Om offers «Oppdater» for the release it found.

**What is sent.** D-98's request, and for an update three downloads from GitHub, each with `User-Agent:
Skald/<version>` and nothing else. CLAUDE.md's network rule gains «downloading a new release where Skald updates
itself (signature checked)».

Changed: CLAUDE.md, [design.md](../design.md) (Menu, Settings, New versions, Command line),
[plan.md](../plan.md) M6, the README, the skill in `packaging/skills/skald`, `.github/workflows/release.yml`,
`packaging/RELEASING.md`. Evidence: the tests in `crates/skald-release`, which run against temporary folders and
never the network, a dry run of the release workflow, and the end-to-end check on a Mac: a build installed from
the zip, granted, updated by itself, and dictating with its grants intact.
