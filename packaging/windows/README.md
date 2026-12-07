# Skald for Windows

How Skald is packed for Windows: the zip, the setup made from it, and the manifests for Scoop and winget. Why it
is packed this way is in [D-51](../../docs/decisions.md) for the zip, D-103 for the setup and D-108 for winget's
manifests; how the release workflow publishes them is in [RELEASING.md](../RELEASING.md).

| File | Does |
|---|---|
| `package.ps1` | Builds `skald` and `skald-console` in release mode, packs `target\package\skald-<version>-windows-x86_64.zip`, checks it and writes its SHA-256 |
| `setup.ps1` | Compiles `skald.iss` with Inno Setup around the zip's files into `target\package\Skald-<version>-setup.exe` |
| `skald.iss` | The setup's script for Inno Setup 6 |
| `check-setup.ps1` | Installs the setup, installs it again over a running Skald and uninstalls it, checking each step; for CI and a test machine |
| `manifests.ps1` | Fills the Scoop and winget manifests from a version, the zip's SHA-256 and the setup's |
| `README.txt` | The README in the zip, for the user, in bokmål |
| `scoop/skald.json` | The Scoop manifest for `icebit-no/scoop-bucket` (D-14), which installs the zip, with placeholders |
| `winget/Icebit.Skald*.yaml` | The three winget manifests for `Icebit.Skald`, which install the setup, with placeholders |

The zip holds `skald.exe`, the one binary that is also the command line (D-25); `skald.com`, the small console
program a command typed as `skald` in PowerShell or cmd finds first, which runs `skald.exe` and waits for it, so
its output and exit code reach the terminal or the agent without a pipe (D-110); and beside them the DLLs
transcribe.cpp builds: `transcribe.dll`, `ggml.dll`, `ggml-base.dll`, one `ggml-cpu-*.dll` per instruction-set
tier and `ggml-vulkan.dll`, which Skald loads at run time (D-43). Then `README.txt`, `LICENSE.txt` and, once it
exists, `THIRD-PARTY-NOTICES.txt`. The files sit at the top of the zip. The exe carries Skald's icon, which the
binary's build script packs from the PNG files in [assets/icon](../../assets/icon/README.md) on every build, so no
`.ico` is kept in the repository.

## 1. Build the zip

Needs Windows 10 or 11 with:

- Visual Studio 2022 or its Build Tools, with «Desktop development with C++», which brings MSVC and the Windows
  SDK (GPUI compiles its shaders with the SDK's `fxc.exe` in release builds);
- CMake;
- Rust through rustup (the toolchain in `rust-toolchain.toml` is installed on first use);
- [LunarG's Vulkan SDK](https://vulkan.lunarg.com/sdk/home#windows) 1.4.350.0, the version CI uses, for the
  shader compiler and the Vulkan headers.

```powershell
pwsh packaging/windows/package.ps1
```

It builds `skald` in release mode, checks that every DLL is there, packs the zip, unpacks it into a folder of its
own and starts `skald.exe --version` and `skald.com --version` there, so a DLL the zip lacks shows up here and not on a user's machine, and
writes `skald-<version>-windows-x86_64.zip.sha256` beside the zip. `-NoBuild` packs what `target\release`
already holds.

The exe and the DLLs need Microsoft's Visual C++ runtime (2015–2022, x64), which most Windows machines have.
It is not put in the zip, so the setup does not carry it either; winget installs it as a dependency, Scoop
suggests it, and the README says where to get it.

## 2. Build the setup

```powershell
pwsh packaging/windows/setup.ps1
```

It needs the zip from step 1 and Inno Setup 6.6 or newer, which GitHub's `windows-latest` image carries. The
script looks for `ISCC.exe` where Inno Setup's installer puts it, for the machine or for the user, and on the
PATH; `-Iscc` names another. It installs nothing: where Inno Setup is missing, it says so and stops. Elsewhere,
Inno Setup is at https://jrsoftware.org/isdl.php, or `winget install JRSoftware.InnoSetup`.

It unpacks the zip into `target\package\setup\files`, makes the setup's icon from the PNG files in
[assets/icon](../../assets/icon/README.md) as the exe's build script does, and compiles `skald.iss` around those
files into `target\package\Skald-<version>-setup.exe`. The setup holds what the zip holds and nothing more.

| The setup | Does |
|---|---|
| Where | `%LOCALAPPDATA%\Programs\Skald`, for the user alone, with no administrator prompt, and no folder to choose: the updater (D-99) needs one the user can write |
| Start menu | A shortcut «Skald»; a desktop shortcut only where the user ticks it; «Start Skald» ticked on the last page |
| PATH | «Legg skald til i PATH», ticked: the installed folder at the end of the user's PATH (`HKCU\Environment`), with `WM_SETTINGCHANGE` sent so a terminal opened afterwards finds `skald`. A newer setup with it unticked takes the folder out again |
| Settings › Apps | An entry named «Skald», under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}_is1`, with the version, Skald's icon and the uninstaller |
| A newer setup | Installs in place, by the fixed `AppId`. It closes a Skald that runs from the folder first, by Skald's own quit, deletes an update Skald has staged and the old version's ggml and transcribe.cpp DLLs, and installs the new files |
| Uninstalling | Closes Skald the same way; removes the folder, the shortcut, the entry, start at login where that names the installed exe, and the folder on the user's PATH, leaving the rest of the PATH as it stood. Deletes the speech models in `%LOCALAPPDATA%\Skald\models` and nothing beside them, removing a link there as a link without following it. Leaves the settings in `%APPDATA%\Skald` and the history and the state in `%LOCALAPPDATA%\Skald`, as it tells the user |
| Language | Inno Setup's own Norwegian, `Norwegian.isl`, which is bokmål; Inno Setup ships no nynorsk |
| Not signed | SmartScreen shows «Windows beskyttet PC-en» the first time: «Mer informasjon», then «Kjør likevel» («Run anyway» in English) |

Skald closes on the messages Windows' Restart Manager sends a program it closes to update it, `WM_QUERYENDSESSION`
and then `WM_ENDSESSION` with `ENDSESSION_CLOSEAPP`: GPUI quits the app on them, and Skald's quit stops the
dictation loop. The setup sends them to every window of each Skald that runs from the installed folder, and ends a
Skald by force that is still running 15 seconds later. Restart Manager, which the setup also runs, closes anything
else that holds a file. The uninstaller has no Restart Manager, so it relies on the messages alone.

A Skald the setup installed updates itself from the zip, as an unpacked one does (D-99). The swap touches only the
files the new build carries and the ggml and transcribe.cpp DLLs it no longer carries, so the uninstaller stays
beside them; the uninstaller removes the whole folder, files an update added included. At every start Skald writes
its version into the entry's `DisplayVersion` where another stands, so Settings › Apps and winget show the version
that runs (`crates/skald/src/windows/apps_entry.rs`).

```powershell
pwsh packaging/windows/check-setup.ps1 -Setup target\package\Skald-<version>-setup.exe `
  -Zip target\package\skald-<version>-windows-x86_64.zip -Version <version>
```

It installs the setup silently and checks the files, `skald.exe --version`, the entry, the shortcut and the folder
on the user's PATH. It lets Skald write its version into the entry, installs the setup again while Skald runs, and
uninstalls it while Skald runs, checking that Skald quit by itself each time, that the user's PATH is as it was
before, that the speech models are gone but a folder linked from theirs is left, and that the settings and the
history are left. The release's `windows` job runs it. It refuses where the setup's Skald is installed already, a
Skald runs, or `%LOCALAPPDATA%\Skald\models` exists, since it installs into the user's own folder and removes it
again, and its uninstall deletes the models.

Moving from the zip to the setup: quit the Skald from the zip, from «Avslutt» in its menu, before installing, and
delete its folder afterwards. The setup closes only a Skald in its own folder, and only one Skald takes dictation
at a time. Every Skald of the user shares the settings, the history and the models, so the setup's Skald finds the
model the zip's downloaded, and uninstalling the setup deletes the model for both.

## 3. Fill the manifests

```powershell
pwsh packaging/windows/manifests.ps1 -Version 0.1.0 -Sha256 <the zip's SHA-256> -SetupSha256 <the setup's SHA-256>
```

The zip's SHA-256 is the first word of its `.sha256` file; the setup's is
`(Get-FileHash -Algorithm SHA256 target\package\Skald-<version>-setup.exe).Hash`. The script writes
`target\package\manifests\scoop\skald.json` and the three winget manifests under
`target\package\manifests\winget\manifests\i\Icebit\Skald\<version>\`, laid out as
[winget-pkgs](https://github.com/microsoft/winget-pkgs) keeps them. The zip's and the setup's addresses are the
release's assets on GitHub unless `-Url` or `-SetupUrl` names another; the release date is today unless
`-ReleaseDate` names another. The script refuses a version, hash, date or address that is not one, and checks
that no placeholder is left.

- **Scoop** installs the zip, puts a shim for `skald` on PATH and a Skald shortcut in the Start menu. Its
  `autoupdate` reads the next version's hash from the `.sha256` file beside the zip, so the release uploads both.
- **winget** installs the setup (D-108), as an Inno Setup installer for the user alone, silently unless the user
  asks for the wizard with `winget install -i`. The setup's ticked defaults hold, so a winget install has the
  Start menu shortcut, the entry in Settings › Apps and `skald` on the user's PATH; «Start Skald» is skipped in
  a silent install. The manifest names the setup's entry by its `ProductCode`, Inno Setup's
  `{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}_is1`, so winget finds Skald there and reads its version from it, which
  Skald keeps true after it updates itself. `UpgradeBehavior: install` runs a newer setup over the installed one,
  which the setup upgrades in place. The Visual C++ runtime is a dependency, since the setup installs the zip's
  files. The manifests use schema 1.28.0 and the locale nb-NO, and were checked against winget's JSON schemas.
  Before they go to winget-pkgs, `winget validate` and a local `winget install --manifest` on a Windows machine
  are worth running.

The `windows-package` workflow runs `package.ps1`, `setup.ps1` and `manifests.ps1` for every change to main and
keeps the zip, its hash, the setup and the manifests as the run's artifact for two weeks, so the newest build can
be tried on a Windows machine without building it.

## 4. Sign (not yet)

Windows builds are to be signed through [SignPath Foundation](https://signpath.org) (D-14), which signs
open-source projects for free with a certificate issued to SignPath Foundation; Windows and SmartScreen then show
SignPath Foundation as the publisher. It needs an application by Thomas at https://signpath.org/apply.html, and
SignPath's conditions as they stood on 2026-11-28:

- An OSI-approved licence and a public repository: Skald is MIT, at github.com/icebit-no/skald.
- No proprietary component in what is signed. The zip holds only what is built from the repository's sources;
  the Visual C++ runtime stays out of it.
- A fully automated build from the repository on a build service SignPath can verify, here GitHub Actions, so
  the signed files come from the checked-in source. The release workflow (M6) builds the zip as
  `windows-package` does and hands it to SignPath's GitHub action before it is uploaded.
- Multi-factor authentication for everyone on the team, on GitHub and on SignPath.
- A code signing policy on the project's site or in the repository: who may commit, who reviews and who
  approves a signing, and the attribution «Free code signing provided by SignPath.io, certificate by SignPath
  Foundation». A privacy statement belongs there too: Skald sends nothing but a model download and a check for a
  new version.

Once the application is accepted, SignPath gives an organisation id, a project and a signing policy, and an API
token for CI. The token goes into 1Password and from there into the repository's secrets; the workflow signs
`skald.exe` and every DLL inside the zip before it is published, and a signed zip gets a new SHA-256, so the
manifests are filled after signing. The setup is then compiled from the signed files and signed itself, with its
uninstaller, through Inno Setup's `SignTool` directive.
