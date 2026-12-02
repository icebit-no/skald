# Skald

Push-to-talk dictation in Norwegian for macOS, Windows and Linux. Hold a key, speak, release, and the text is
inserted where the cursor is, in bokmål or nynorsk. Skald transcribes on your own machine with the speech models
of the National Library of Norway (Nasjonalbiblioteket), and nothing you say leaves it. It is written in Rust on
GPUI and runs the models with transcribe.cpp.

Skald uses the network for three things only: downloading a speech model you choose; once a day asking GitHub
whether a newer release is out, which Om in the settings window then tells you, with how to update; and
downloading that release where Skald updates itself. GitHub sees those requests and your IP address, and nothing
else is sent. «Se etter nye versjoner» in Om, or `skald config set check_for_new_versions false`, turns the
check off. Up to 0.1.0 Skald never downloads or installs a new version by itself. From the release after it, a
Skald you installed from the zip or the tarball downloads the new release, checks its signature, and installs it
when Skald quits, restarts or is idle, never during a dictation; «Oppdater Skald automatisk», or `skald config set
update_automatically false`, turns that off. Homebrew, Scoop, winget and the AUR package leave updating to the
package manager, and Skald only tells you of the release.

## Frå Thomas

Skald vart til for å løyse mitt eige behov, å tolke nynorsk tale med diverse innslag av utviklar-engelsk til tekst så
riktig som mogleg. På tvers av alle plattformane eg er på i dag (macOS, Windows, Linux), med minst mogleg oppsett og
knot, og 100% lokalt.

I starten testa eg ut forskjellige applikasjonar, plugins og diverse. Der er fleire gode alternativ, men mange er
knotete å sette opp, fungerer berre på ein plattform, eller klarer ikkje å forstå mi personlege blanding av nynorsk og
utviklar-engelsk. Undervegs så oppdaga eg talemodellane til Nasjonalbiblioteket, og dei gav gode resultat til mitt
bruk. Nasjonalbiblioteket AI Lab jobbar aktivt med desse modellane, og det vert spennande å følge med på arbeidet
deira framover.

Skald er laga 100% med AI (Claude Code). Talemodellane er utvikla av Nasjonalbiblioteket AI Lab.

Skald er gratis og blir verande gratis. Men eg seier aldri nei til ein kopp kaffi 😉☕️

Thomas Seljen Tvedt, 2. desember 2026

## Status

Built and tried on macOS, Omarchy and Windows 11; 0.1.0, the first release, follows its pre-releases on the
[releases page](https://github.com/icebit-no/skald/releases). On Windows a few points are still to be seen,
listed in [#57](https://github.com/icebit-no/skald/issues/57). [docs/plan.md](docs/plan.md) has the details.

## Build and run

Every system needs Rust through [rustup](https://rustup.rs), which installs the toolchain `rust-toolchain.toml`
pins on first use, and a C++ compiler and CMake, which build transcribe.cpp. The first start opens «Kom i gang
med Skald», which downloads NB-Whisper Large (3.1 GB) from the National Library's repository on Hugging Face,
checks its SHA-256 and lets you try a dictation.

### macOS

For Apple Silicon. Needs Xcode or its command line tools, and CMake (`brew install cmake`).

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

Skald's speech models are made by the National Library of Norway: NB-Whisper Large, the default, by its NoSTram
project, NB-ASR Bokfink by its NB-ASR project, and Nordlyd 1.7B, the December 2026 preview, by its Nordlyd
project. They are published under the Apache License 2.0; Skald downloads NB-Whisper from the National Library's
own repository on Hugging Face, as its `ggml-model.bin` or, as NB-Whisper Large Q5, its smaller
`ggml-model-q5_0.bin`, and Bokfink and Nordlyd as GGUFs converted from the National Library's weights,
from `icebit-app/nb-asr-bokfink02-gguf` and `icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf`; it carries none
of them in its program.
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
