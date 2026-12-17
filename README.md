<p align="center">
  <img src="assets/icon/app-icon-256.png" width="128" height="128" alt="Skald's icon: the rune ᚨ carved in granite">
</p>

# Skald

**Norwegian dictation that runs on your own machine.** Hold a key, speak, let go, and the text is inserted where
the cursor is, in bokmål or nynorsk. For macOS, Windows and Linux. Free and open source.

**[skald.icebit.app](https://skald.icebit.app)** shows Skald at work and has the download.

<p align="center">
  <img src="docs/media/take-nn.webp" width="496" alt="A take in Skald's Runepinne theme: the pill shows the recording with its time and sound, then carves runes while it transcribes, and the sentence appears in the text field above it">
</p>

## How it works

1. Hold right ⌘ on a Mac, or right Ctrl on Windows and Linux.
2. Speak. A small pill near the bottom of the screen shows that Skald is listening.
3. Let go. Skald transcribes what you said and inserts the text where the cursor is, in whichever app you are in.

- **Everything stays on the machine.** Skald transcribes locally with the speech models of the National Library
  of Norway (Nasjonalbiblioteket). Nothing you say is sent anywhere.
- **Good at Norwegian.** NB-Whisper Large, the model Skald uses by default, is trained on Norwegian speech. In
  the National Library's [measurement](https://arxiv.org/abs/2402.01917) on FLEURS it makes 6.6 word errors per
  100 words in Norwegian, against 10.4 for OpenAI's Whisper large-v3.
- **Bokmål or nynorsk**, for the text and for the app's own words. Your own words and names can be added, so
  Skald spells them right.
- **Mac, Windows and Linux**, Omarchy and Hyprland included. Skald can look like the system it runs on, or like
  one of the themes it comes with.
- **For AI agents too.** The `skald` command line and its MCP server let an agent read the latest text, add a
  word or start a take ([Command line](#command-line)).

## Install

The files are on the [releases page](https://github.com/icebit-no/skald/releases): for macOS a disk image and a
zip, for Windows a zip, and for Linux a tarball, with their checksums in `SHA256SUMS`.

| System | How |
|---|---|
| macOS 14.2 or later, Apple Silicon | `Skald-X.Y.Z.dmg` from the releases page: open it and drag Skald onto Applications. Or `brew install --cask icebit-no/tap/skald`, or the zip |
| Windows | From 0.1.1, `Skald-X.Y.Z-setup.exe` from the releases page: run it, and it installs Skald for you alone, with no administrator prompt. Or `scoop bucket add icebit https://github.com/icebit-no/scoop-bucket`, then `scoop install icebit/skald`, or the zip; winget comes later |
| Linux | The tarball from the releases page; the AUR package `skald-bin` comes later |

The Windows setup and zip are not signed yet, so Windows warns the first time: «Windows beskyttet PC-en». Click
«Mer informasjon», then «Kjør likevel» («More info» and «Run anyway» in English). The setup puts Skald in the Start
menu and in Settings › Apps, where it is uninstalled, and with «Legg skald til i PATH», ticked, puts the command
`skald` on your PATH. Uninstalling deletes the downloaded speech models, which take gigabytes, and keeps your
settings and history.

The first start opens «Kom i gang med Skald». It downloads the speech model (3.1 GB, or 1.1 GB for NB-Whisper
Large Q5), asks for the permissions Skald needs, and lets you try a dictation.

## Network and privacy

Skald uses the network for three things only: downloading a speech model you choose; once a day asking GitHub
whether a newer release is out, which Om in the settings window then tells you, with how to update; and
downloading that release where Skald updates itself. GitHub sees those requests and your IP address, and nothing
else is sent. Up to 0.1.0 Skald never downloads or installs a new version by itself. From the release after it, a
Skald you installed from the disk image, the Windows setup (by hand or with winget), the zip or the tarball
downloads the new release, checks its signature, and installs it when Skald quits, restarts or is idle, never
during a dictation. Om has one switch for this: «Oppdater Skald automatisk» where Skald updates itself, and «Se
etter nye versjoner» where Homebrew, Scoop or the AUR package installed it, since the package manager updates it
and Skald only tells you of the release. Turned off, Skald never goes on the network by itself; «Se etter ny
versjon nå» asks when you want, and «Oppdater nå» updates. `skald config set check_for_new_versions false` turns
it off on any install.

## Om Skald

Skald vart til for å løyse mitt eige behov, å tolke nynorsk tale med diverse innslag av utviklar-engelsk til tekst så
riktig som mogleg. På tvers av alle plattformane eg er på i dag (macOS, Windows, Linux), med minst mogleg oppsett og
knot, og 100% lokalt.

I starten testa eg ut forskjellige applikasjonar, plugins og diverse. Der er fleire gode alternativ, men mange er
knotete å sette opp, fungerer berre på ein plattform, eller klarer ikkje å forstå mi personlege blanding av nynorsk og
utviklar-engelsk.

Undervegs så oppdaga eg talemodellane til Nasjonalbiblioteket, og dei gav gode resultat til mitt bruk.
Nasjonalbiblioteket AI Lab jobbar aktivt med desse modellane, og det vert spennande å følge med på arbeidet deira
framover.

Skald er laga 100% med AI (Claude Code), og talemodellane kjem frå Nasjonalbiblioteket AI Lab og Klang.

Skald er gratis og blir verande gratis. Men eg seier aldri nei til [ein kopp kaffi](https://buymeacoffee.com/thomastvedt) 😉☕️

Helsing Thomas

## Status

0.1.0 is the first release, after five pre-releases. Thomas has dictated with Skald on macOS every day
since 28 November 2026, and it is tried on Omarchy 4.5 and on Windows 11 with an NVIDIA RTX GPU, where a few points
are still to be seen ([#57](https://github.com/icebit-no/skald/issues/57)). From the release after 0.1.0, Skald
updates itself where no package manager installed it ([D-99](docs/decisions.md)), and Windows gets an installer. [docs/plan.md](docs/plan.md)
has the details.

## Build from source

Every system needs Rust through [rustup](https://rustup.rs), which installs the toolchain `rust-toolchain.toml`
pins on first use, and a C++ compiler and CMake, which build transcribe.cpp. The first start opens «Kom i gang
med Skald», which downloads NB-Whisper Large (3.1 GB) from the National Library's repository on Hugging Face,
checks its SHA-256 and lets you try a dictation.

### macOS

For Apple Silicon, on macOS 14.2 or later. Needs Xcode or its command line tools, and CMake (`brew install cmake`).

```sh
git clone https://github.com/icebit-no/skald
cd skald
packaging/macos/bundle.sh
open target/release/Skald.app
```

`bundle.sh` builds the release binary into `target/release/Skald.app`, signed ad hoc
([packaging/macos](packaging/macos/README.md)). Skald asks for the microphone, and for Accessibility, which the
key and the insertion need; with an ad hoc signature macOS asks again after every build. Hold right ⌘ to talk.
`cargo run --release` runs the same program from a terminal, which then holds the permissions.

### Windows

Needs Visual Studio's C++ build tools, CMake and LunarG's Vulkan SDK (the version
[windows.yml](.github/workflows/windows.yml) installs), which ggml's Vulkan backend is built against. Check the
repository out without CRLF line endings, so the files Skald embeds keep the repository's bytes:

```powershell
git clone --config core.autocrlf=false https://github.com/icebit-no/skald
cd skald
cargo build --release
target\release\skald.exe
```

The build puts transcribe.cpp's and ggml's DLLs beside `skald.exe`, which needs them. A machine without a
Vulkan driver runs the model on the CPU. Hold right Ctrl to talk.

### Linux

For Wayland compositors, Hyprland first. On Arch and Omarchy:

```sh
sudo pacman -S --needed base-devel cmake alsa-lib wayland libxkbcommon-x11 libx11 fontconfig wtype \
  vulkan-headers vulkan-icd-loader spirv-headers shaderc
git clone https://github.com/icebit-no/skald
cd skald
cargo build --release
target/release/skald
```

Other distributions need the same libraries; the Debian and Ubuntu names are in
[linux.yml](.github/workflows/linux.yml). The model computes on the GPU through its Vulkan driver, or on the
CPU without one. Wayland gives the keyboard to no program, so Skald hears the key through the desktop's key
bindings. In Hyprland's configuration:

```ini
bindn = , Control_R, exec, skald start
bindrn = CTRL, Control_R, exec, skald stop
bind = CTRL SUPER, X, exec, skald toggle
```

On Omarchy, which configures Hyprland in Lua, at the end of `~/.config/hypr/bindings.lua`:

```lua
o.bind_hold("Control_R", "Start Skald (push-to-talk)", "skald start", "Stop Skald (push-to-talk)", "skald stop", { non_consuming = true })
o.rebind("SUPER + CTRL + X", "Toggle Skald (hands-free)", "skald toggle")
```

Hold right Ctrl to talk, and Ctrl+Super+X starts and stops a hands-free take. The settings window shows the
lines for another key. [packaging/linux](packaging/linux/README.md) says what the lines do, gives the rules
that float Skald's windows and blur the overlay, and says how to start Skald at login.

## Command line

The `skald` binary is also Skald's command line, for you and for an AI agent: `skald last` prints the latest
text, `skald fix add "mercha" "merget"` adds a correction, `skald vocab add merget` a word, and `skald config`,
`skald mic` and `skald model` change what the settings window does, and `skald start` and `skald stop` start
and stop a take from a launcher, a button or a script. It talks to the running app over a
connection only you can open, or writes the configuration file when Skald is not running, and every command
takes `--json`. `skald skill install` installs a Claude skill that teaches an agent the commands, and `skald mcp`
offers them as MCP tools. All of them are in [docs/design.md](docs/design.md#command-line).

## Credits

Most of Skald's speech models are made by the National Library of Norway: NB-Whisper Large, the default, by its
NoSTram project, NB-ASR Bokfink by its NB-ASR project, and Nordlyd 1.7B, the December 2026 preview, by its Nordlyd
project. They are published under the Apache License 2.0; Skald downloads NB-Whisper from the National Library's
own repository on Hugging Face, as its `ggml-model.bin` or, as NB-Whisper Large Q5, its smaller
`ggml-model-q5_0.bin`, and Bokfink and Nordlyd as GGUFs converted from the National Library's weights,
from `icebit-app/nb-asr-bokfink02-gguf` and `icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf`. Pianissimo is
made by [Klang](https://huggingface.co/KlangAI/pianissimo-no), trained further from NVIDIA's Parakeet TDT 0.6B
v3, and published under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); Skald downloads Klang's own
GGUF from `KlangAI/pianissimo-no-gguf`, unchanged. Skald carries none of the models in its program.
Skald transcribes with transcribe.cpp by handy-computer and ggml, finds speech with Silero VAD by the Silero
Team, and sets the overlay's text in Alegreya Sans. [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) credits all of
it, and every Rust crate in the program, with its licence.

## Documents

| File | Holds |
|---|---|
| [docs/design.md](docs/design.md) | How Skald behaves and looks |
| [docs/plan.md](docs/plan.md) | Milestones and what each contains |
| [docs/decisions.md](docs/decisions.md) | What was decided, when and why |
| [docs/research.md](docs/research.md) | Models, licences, existing tools, the stack |
| [docs/working-method.md](docs/working-method.md) | How the work is run |

## Licence

MIT, see [LICENSE](LICENSE). `python3 scripts/notices/notices.py` writes
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) from `Cargo.lock`; run it after changing a dependency, as CI checks
that the file is up to date.
