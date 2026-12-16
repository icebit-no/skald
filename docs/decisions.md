# Decisions

The log of what was decided and why, newest first. An entry is written in the pull request that makes the
decision, and that pull request also edits the page where the rule lives ([design.md](design.md),
[plan.md](plan.md)). Those pages say what holds; this one says when and why it came to hold. A later decision
that undoes one adds an entry of its own, and the earlier entry gets one line naming it.

## D-117 — A model is chosen once it is downloaded, and what a model has on disk can be deleted

2026-12-15, Thomas (wanted to free the space a downloaded model takes, and what a stopped download left; found it
odd that a model not downloaded could be chosen and then offered «Last ned og bruk»: its radio button should take
no click until the model is here, and the user downloads first and chooses after); Claude (the question before
deleting, which rows offer «Slett», keeping the model in use).

**What.** In Talemodell's «Modell» a model's radio button takes a click only once the model is downloaded and
checked; until then it is dimmed, and its row offers «Last ned», «Fortsett» or «Sjekk filen». «Last ned og bruk»,
the row's «Må lastes ned først» and «… · brukes når den er klar», and the model the window held as wanted while its
download ran are gone. Every row with something of its model on disk, a downloaded file, a stopped download, a file
never checked or another file under the model's name, has «Slett». The first click asks «Slett nå?» with «Avbryt»,
as «Tøm historikken» does, and the second deletes what Skald wrote in the model's folder, and the folder when
nothing else is left in it; a file the user put there under another name stays. The terminal says «NB-ASR Bokfink
er slettet fra maskinen.», or why it was not. The model the configuration names, or one being loaded, has no
«Slett», nor has a model while it downloads, and the app refuses the action for them whatever the window showed.

**Why.** Choosing a model that was not here did two things at once, and its row had to say both: that the choice
waited, and that the download was for it. Downloading first and choosing after is one click more, but each click
does one thing, and the radio group only ever names a model that can run. The models take from 0.74 to 3.1 GB
each, and trying all five fills a small disk; the only way to get the space back was to find the models folder.
The question comes first because a slip costs a download of gigabytes. The model in use stays because deleting it
would leave the configuration naming a model that is not here, which the next start meets with the first run, and
on Windows a file the engine holds open cannot be deleted.

`skald` has no command to delete a model, as it has none to download one: both are work on the models folder, not
a setting the window and the configuration share.

Evidence: the tests in `crates/skald-settings/src/speech_model.rs` (only a downloaded model can be chosen; what
can be deleted, and never the chosen model's), `crates/skald/src/screen.rs` and `say.rs`; what deleting takes and
keeps was already tested in `crates/skald-models/src/status.rs`.

**Changed:** [design.md](design.md) (Settings), [plan.md](plan.md).

## D-116 — Settings describes each model with the word errors, the time and the memory Skald measured

2026-12-15, Thomas (the row's words were too plain; one or two sentences per model, with our own word errors,
the speed and the memory); Claude (the words, where they stand, the note under the list).

**What.** Under each model's name in Talemodell's «Modell» stands one or two sentences, in the window's
standard: what the model is best or weakest at, how many words of 100 it wrote wrong, how long it takes for ten
seconds of speech and how much memory it takes. The quiet line under it gives the size and the state, «3,1 GB ·
lastet ned», and no longer a word of its own. Under the list one line says where the numbers come from: «Tallene
er fra Skalds egen test: 180 opptak på nynorsk, én stemme og tre mikrofoner, på en Mac med M4 Pro. På andre
maskiner går det raskere eller saktere.» The sentences are the registry's, beside each model's credit, so a new
model brings its own.

| Model | Word errors | 10 s of speech | Memory |
|---|---:|---:|---:|
| NB-Whisper Large | 13 of 100 | 1.5 s | 3.7 GB |
| NB-Whisper Large Q5 | 13 of 100 | 1.4 s | 1.6 GB |
| NB-ASR Bokfink | 11 of 100 | 0.3 s | 1.0 GB |
| Nordlyd 1.7B | 9 of 100 | 0.6 s | 2.4 GB |
| Pianissimo | 9 of 100 | 0.1 s | 0.7 GB |

From one run of the five on the nynorsk set ([research/pianissimo.md](research/pianissimo.md)). The memory is the
GPU's while the model transcribes, which is what Talemodell's memory bar shows (D-111); the download size stays in
the line under it. The first sentence says what sets the model apart, and the second gives the three numbers in
the same order for every model, so the rows read as a table: «Best på engelske lånord som «pushet». 13 av 100 ord
feil, 1,5 sekunder per 10 sekunder tale, 3,7 GB minne.» Bokfink is «svak på engelske lånord», Nordlyd «best når du
snakker langt fra mikrofonen», and Pianissimo «raskest og minst, så den passer godt for eldre maskiner og svakere
skjermkort» (Thomas). No weaker card was measured; the claim rests on its taking a fifth of NB-Whisper's memory and
a sixteenth of its time.

**Why.** «under halve minnet», «rask» and «best på avstand» said what set a model apart, but not how far, and a
user choosing between five models wants the numbers. D-104 kept numbers out of the first run because one voice on
one Mac reads as a promise. Here the note under the list says whose voice and which machine, once, and the
measurement is Skald's own, the one place all five were run the same way. The first run keeps its short words:
with five models, two sentences each push its download button below the window's edge.

**Changed:** [design.md](design.md) (Settings).

## D-115 — Klang's Pianissimo is a beta beside Bokfink and Nordlyd, downloaded unchanged from Klang; NB-Whisper Large stays the default

2026-12-15, Thomas (offer it as a choice, not as the default; check the licence); Claude (the measurements, the
licence, how).

**What.** Pianissimo, Klang's Parakeet model for Norwegian, joins «Modell» as «Pianissimo» marked beta, after
Nordlyd. Skald downloads Klang's own `pianissimo-no-Q8_0.gguf` from
[KlangAI/pianissimo-no-gguf](https://huggingface.co/KlangAI/pianissimo-no-gguf), pinned at commit
`5ed9d63ae367a4e9d8e0136452d63882c1bbecf8`: 744 256 224 bytes, SHA-256
`e33a1bf0a7d833e8abb83e734437962f9e8799785f1d4f7af8dc1bd86cb12f66`, the file
[research/pianissimo.md](research/pianissimo.md) measured. Everything D-74 built for Bokfink holds for it:
choosing it downloads it, `skald model use` and MCP's `model_use` switch to it once it is here, and the first run
offers it. Its row reads «0,74 GB · raskest og minst», and Bokfink's «raskest» becomes «rask». The engine loads a
Parakeet model as a third family: the language is the GGUF's `nb` or `nn`, Kenningar's words go in as terms its
decoder is drawn towards, and they are counted in words, since transcribe.cpp gives no token count for it. Bokfink
stays.

**Why.** On the nynorsk set it made the fewest word errors of the five, 8.5 % against 8.8 % for Nordlyd, 10.8 % for
Bokfink and 13.0 % for NB-Whisper Large, and it is level with Nordlyd take by take. It is also the smallest and by
far the fastest: 9 ms per second of audio against 29 for Bokfink and 146 for NB-Whisper Large, and 0.70 GB of the
GPU's memory against 3.69 GB. At about 1 m it is behind Nordlyd (14.3 % against 12.2 %), so Nordlyd keeps «best på
avstand». NB-Whisper Large stays the default: Pianissimo is new, measured on one voice in nynorsk, writes a more
conservative nynorsk («Om» for «Viss»), and Kenningar's words did not help it. Bokfink is no longer ahead of it on
anything measured, but stays until it has been asked whether anyone uses it, since a model taken out of the list
leaves its users' configuration naming a model Skald no longer offers.

**The licence.** The model, its GGUF repository and NVIDIA's Parakeet v3 under it are CC BY 4.0 and not gated. It
allows any use, asks for credit, a link to the licence and no implied endorsement, and puts no condition on Skald's
own licence. Skald downloads Klang's file unchanged and hosts nothing. Om and the first run credit «Klang» and
NVIDIA's Parakeet from the registry, with the licence as `CC-BY-4.0`; `THIRD-PARTY-NOTICES` names the licence with
its link and says that Klang neither made nor endorses Skald. Its opening no longer says that every model is the
National Library's.

**Changed:** [design.md](design.md) (Settings, First run, Silence, Vocabulary and corrections),
[research.md](research.md) (Models, Licences), [plan.md](plan.md) M3, `README.md`, the skill.

Changed by D-116: in Settings the row gives its size and state, and a description under the name says how it did.

## D-114 — NB-Whisper decodes with segment timestamps, and the segments after the speech are taken out

2026-12-15, Thomas (noticed «Det er greitt.» at the end of his dictations; chose this fix over cutting the
tail, before the numbers, and asked for it built once they held); Claude (the cause, the measurements, the rule).

**What.** `Engine::take` asks NB-Whisper for its text in segments with their times. Whisper then decodes with
timestamps instead of `<|notimestamps|>`, and starts each 30-second window where its last whole segment ended
instead of 30 seconds on. Each segment that starts at or after the end of the last speech VAD found, in the audio
the model was given, is taken out of the text before the silence gate's checks of the text. The second kept
after the speech stays (D-73). The terminal's line for a take says how many segments were taken out. Bokfink and
Nordlyd give no segments, and nothing changes for them. `skald bench` does the same by default; `no-segments`
measures the engine as it was.

**Why.** Without timestamps, the windows are fixed. A take whose speech ends in the last second of a window
spills the kept second into a window of its own, which holds only room tone. NB-Whisper writes a closing phrase
there, such as «Det er greitt.», «Det er fint.» or «Takk for invitasjonen!», and its no-speech probability
stays near 0, so nothing stopped it. Short takes never open such a window, which is why measurements.md did not
see it. On 35 takes of about 31 seconds joined from the nynorsk set ([research/tail.md](research/tail.md)), 13
ended in such a phrase with F16 and 13 with Q5. With the segments after the speech taken out, none did. Word
errors on those takes fell from 13.5 % to 10.7 % (F16) and from 15.0 % to 10.8 % (Q5). On the 180 short takes
they held or fell a little. The segments taken out started 0.08 to 0.88 s after the speech, and every last
segment kept started more than a second before its end. It costs about 15 % more model time on a 31-second take
(0.3 s), and nothing measurable on a short one. Cutting the tail at the window's end also stopped the phrases.
It was not chosen, because it covers only a window opened by the tail, and keeps the windows cut in the middle
of a word. A shorter tail made the phrases rarer, 2 and 1 of 35 with 300 ms, but did not stop them.

**Changed:** [design.md](design.md#silence) (Silence, Audio in), [plan.md](plan.md) M3.

## D-113 — «Kopier siste tekst» stands at the top level of the menu

2026-12-15, Thomas (copies the newest text often, and it took three clicks: the menu, «Siste tekster», the text;
asked for it one level up); Claude (the place, ⌘C, the tooltip).

**What.** Under «Frigjør minnet», first in the group with «Mikrofon», «Siste tekster» and «Skriftspråk», the
menu has «Kopier siste tekst», the same words in nynorsk. It copies the newest of «Siste tekster» whole, as
choosing that text in the submenu does. Its tooltip is the text it copies, it is greyed while «Siste tekster» is
empty, and on a Mac ⌘C chooses it while the menu is open.

**Why.** The text wanted again is nearly always the newest: one that was not inserted, or one to put somewhere
else as well. The entry's title does not show the text, so it keeps one width and one place as texts come, and
the tooltip says what it copies. ⌘C is the key a Mac user copies with. It sends the same action as the submenu's
entry, so the app does nothing new.
Changed: [design.md](design.md) (History, Menu), [plan.md](plan.md).

## D-112 — Skald for macOS needs macOS 14.2 or later

2026-12-15, Thomas (asked for 14.2 as the oldest macOS); Claude (found that no release starts on an older one).

**What.** Skald is built for macOS 14.2: `.cargo/config.toml` sets `MACOSX_DEPLOYMENT_TARGET`, which rustc and the
C++ build of transcribe.cpp read, so `packaging/macos/bundle.sh` writes 14.2 into Info.plist as
`LSMinimumSystemVersion`, and the Homebrew cask asks for Sonoma. On an older Mac, macOS says that Skald needs a
newer system rather than Skald failing as it starts.

**Why.** cpal 0.18.2, the audio crate Skald has used since its first audio pull request (#7), calls Core Audio's
`AudioHardwareCreateProcessTap` and `AudioHardwareDestroyProcessTap` for its loopback recording. Both came with
macOS 14.2, and the binary imports them as required (`dyld_info -imports` on 0.1.7's), so the system's loader
refuses Skald on macOS 11 to 14.1, though every Info.plist so far has said 11.0. Skald does not use the loopback.
Linking Core Audio weakly would let it start there again, but no Skald has ever run on those systems, so 14.2 takes
nothing from anyone and says what holds. Homebrew names a macOS only by its release, so the cask admits Sonoma 14.0
and 14.1, where macOS refuses to open the app. Changed: `README.md`, `packaging/macos/cask.sh`.

## D-111 — The model leaves memory after an hour unused, or when the user says so, and the next take loads it

2026-12-13, Thomas (saw Skald keep the model on his RTX 5080; asked to see how much it takes, to free it from
the menu, and for it to leave by itself after a time of his choosing; chose a section of its own in Talemodell
and «Frigjør minnet» in the menu from sketches); Claude (the measurements, what the pill says, the numbers).

**What.** The model still loads at start and stays between takes. It leaves memory when «Frigjør minnet» is
chosen, in the menu or in Talemodell, or with `skald model free`, and by itself after `free_memory_after` minutes
without a take: 15, 30, 60, 240 or 0 for never, 60 the default. The hold key works as before. A model out of
memory is loaded again from the moment a take starts, while the user speaks, and a take that ends first waits
with «laster modellen …» on the pill. Talemodell shows the memory the model computes in as one bar, Skald's part,
other programs' and what is free, and the menu has Skald's part in words. A card's own memory is «Minnet på
skjermkortet»; a Mac's, which the processor shares, is «Minnet i maskinen».

**Why.** Loaded, NB-Whisper Large takes 3.2 GiB of the card's memory, 20 % of 16 GB, whether the user dictates or
not, and a game or a local language model wants that room. Measured on an M4 Pro, all of it came back when the
model was dropped:

| Model | GPU memory | Loaded again |
|---|---|---|
| NB-Whisper Large | 3.2 GiB | 0.6 s, 1.2 s when the file is no longer in the system's cache |
| NB-Whisper Large Q5 | 1.3 GiB | 0.2 s |
| NB-ASR Bokfink | 1.0 GiB | not measured |
| Nordlyd 1.7B | 2.3 GiB | 0.1 s |

A take of a few seconds outlasts that, so loading from its start seldom makes anyone wait. Loading it for every
take is still wrong for the reason it was in the prototype: 2.2 s against 1.1 s for 9 s of speech. An hour is
long enough that a working day's pauses do not unload it, and short enough that an evening's game has the card.

It is called «Frigjør minnet» and not «Pause». A paused Skald would be one whose key does nothing, and this one's
key works. The icon is dimmed while the model is out of memory, so it can be told from the menu bar.

Nothing in transcribe.cpp or Vulkan says what a process holds across a card, so each system is asked: on Windows
the performance counters Task Manager shows, on a Mac Metal and the kernel, on Linux the Vulkan driver. Where the
system does not say, the menu and the window say that the model lies in memory and leave the numbers out.
Changed: [design.md](design.md) (Overlay, Menu, Settings, Command line), [plan.md](plan.md), `CLAUDE.md`.

## D-110 — On Windows, `skald.com` beside `skald.exe` runs a typed command and waits for it

2026-12-08, Thomas (found it: `skald skill install` said nothing to an agent in PowerShell); Claude (the cause,
the console program).

**What.** The Windows zip, and so the setup and Scoop, carries `skald.com` beside `skald.exe`: the crate
`skald-console`, a console program of about 230 KB. PATHEXT puts `.COM` before `.EXE`, so `skald …` typed in
PowerShell or cmd runs it. It starts `skald.exe` from its own folder with the same arguments and standard
handles, ignores Ctrl-C so that `skald.exe` gets it, waits, and ends with `skald.exe`'s exit code. Started as the
app, with no command, `--terminal`, help or version, it does not wait, so the terminal is not held while Skald
runs. The Start menu, the desktop shortcut and start at login keep opening `skald.exe`.

**Why.** `skald.exe` is a windowed program so that no console opens beside the app (D-49). PowerShell and cmd
start a windowed program without waiting for it and, unless its output is piped, without its output or exit
code. In a terminal the lines came after the next prompt, and `$LASTEXITCODE` stayed empty. An agent's
PowerShell has no console, so `skald skill install`, `skald last` and the rest gave it nothing at all, and the
skill teaches exactly those calls. A pipe (`| Out-String`) and Git Bash already got everything, which is why
`package.ps1` pipes. A console `skald.exe` that hides its console as the app would flash a window at every start
from the Start menu; a second full build of `skald.exe` as a console program would double the zip. Visual
Studio's `devenv.com` beside `devenv.exe` is the same arrangement. Scoop's shim is a console program already, so
Scoop installs needed none of this, but it does no harm there. The folder update adds every file of the zip
(D-99), so an installed Skald gets `skald.com` with its next update.

## D-109 — The Linux release is built for x86-64-v3, not for the processor of the runner that builds it

2026-12-07, Thomas (found the crash: Skald 0.1.4 from the install script died at start on an i7-7700K);
Claude (the cause, the floor, the check).

**What.** `packaging/linux/tarball.sh` builds ggml's CPU code in transcribe.cpp for x86-64-v3 on x86_64:
`GGML_NATIVE` off, SSE4.2, AVX, AVX2, FMA, F16C and BMI2 on, and every AVX-512, AVX-VNNI and AMX flag off. It
sets them through transcribe-cpp-sys's `TRANSCRIBE_CMAKE_ARGS`. Before it packs a binary, whether it built the
binary or was handed it, it disassembles it and refuses one where a C or C++ function uses AVX-512's zmm
registers.

**Why.** On Linux, transcribe.cpp is a static library with the Vulkan backend linked in (D-50), and nothing set
`GGML_NATIVE`, which ggml turns on by default. So ggml's CPU code was compiled with `-march=native` for
whichever runner GitHub gave the release job. 0.1.0 and 0.1.4 were built on runners with AVX-512, and each
carries 15,179 AVX-512 instructions in ggml. 0.1.1 to 0.1.3 were built on runners without it and carry none.
ggml runs some of that code as its CPU backend registers: `ggml_cpu_init` fills a table. So on every
processor without AVX-512 (most of Intel's consumer processors, and AMD's before Zen 4), Skald died with
SIGILL seconds after it started, as the pipeline thread loaded the model. That was seen with 0.1.4 on an
i7-7700K: the core dump stops in `ggml_cpu_init`, at an EVEX `vmovdqa32` into `zmm0`. The Mac build already
has its floor in transcribe-cpp-sys's `build.rs`, and the Windows build picks a CPU module at run time (D-43),
so only Linux was affected.

x86-64-v3, because AVX2 and FMA carry ggml's fast paths on x86. On a machine without a Vulkan driver the CPU
computes everything (D-50). Every Intel Core since Haswell (2013), every AMD processor since Excavator (2015)
and every Ryzen has them. Older processors, and the Pentium, Celeron and Atom models without AVX2, would still
die with SIGILL. Building as on Windows, with one ggml CPU module per processor level chosen at run time
(`GGML_CPU_ALL_VARIANTS`), would run on all of them and use AVX-512 where it is. It needs transcribe.cpp as
shared libraries with modules beside the binary, which D-50 chose against. It stays the way forward if older
processors are to run Skald.

In `tarball.sh` rather than in `build.rs`: transcribe-cpp-sys leaves a source build tuned to its own machine
on purpose, and that suits someone who builds Skald for themselves. A third patch to the copy would also put
off dropping it (D-23). `tarball.sh` is where the release workflow builds the Linux binary, so the floor goes
there.

The check, because the runner lottery hid the fault in three releases, and a lost or overridden flag would be
just as quiet. Rust functions are left out by their mangled names: Rust emits AVX-512 only where a function
enables it by name. crc32fast does that for a path it takes only after asking the processor, and those are the
26 zmm instructions in every release. Changed: `packaging/linux/tarball.sh`,
[packaging/linux/README.md](../packaging/linux/README.md#the-release-tarball).

## D-108 — winget installs the Windows setup, not the zip

2026-12-07, Thomas (winget installs `Skald-X.Y.Z-setup.exe` in place of the zip as a portable package); Claude
(the manifest's fields, the script's and the release's part), from the lead's brief.

**What.** The winget manifests for `Icebit.Skald` install the setup, `Skald-X.Y.Z-setup.exe` (D-103), as an Inno
Setup installer for the user alone. D-51 had them install the zip as a portable package. The zip stays for Scoop
and for the updater (D-99).

**Why.** winget's portable install gives no Start menu shortcut and no entry in Settings › Apps, and a dictation
app is one people start by hand. The setup gives both, puts `skald` on the PATH with its ticked task «Legg skald
til i PATH», and installs where the user can write, so a Skald winget installed updates itself as any the setup
installed does (D-99). The manifests have never been sent to winget-pkgs, so no user has the portable install and
nobody has to move.

**The manifest.** `InstallerType: inno`, `Scope: user`, the install modes interactive, silent and silent with
progress, and `UpgradeBehavior: install`, since a newer setup upgrades the installed one in place by its fixed
`AppId`. `ProductCode` and the one entry under `AppsAndFeaturesEntries` name Inno Setup's key under the user's
Uninstall key, `{D25FBA40-26D9-4E42-A5FF-06EAE068CAA5}_is1`, with the name `Skald` and the publisher `icebit` the
setup writes there. winget reads the installed version from that key, and Skald writes its own version into it at
every start (D-103), so after Skald has updated itself winget sees the version that runs. The Visual C++ runtime
stays a dependency, since the setup installs the zip's files; the oldest Windows, the release date and schema
1.28.0 are kept. winget installs silently unless the user asks for the wizard with `winget install -i`: the
setup's ticked defaults hold, and «Start Skald», which the setup skips when silent, does not run, so the user
starts Skald from the Start menu.

**Skald.** A winget install lies in the setup's folder, `%LOCALAPPDATA%\Programs\Skald`, and Skald treats it as
the setup's. So `Install` has no kind for winget, and Om never offers `winget upgrade`. Homebrew's cask, Scoop,
skald-bin, builds from source and installs the user cannot write keep D-98's notice.

**The release.** `manifests.ps1` takes the setup's SHA-256 (`-SetupSha256`, required) and its address
(`-SetupUrl`, the release's asset unless given) beside the zip's, which the Scoop manifest keeps. The release's
`windows` job and `windows-package` hash the setup `setup.ps1` built and pass it on. The pull request to
winget-pkgs is still sent by hand (D-58, packaging/RELEASING.md).

Evidence: `cargo test -p skald-release`; the three manifests `manifests.ps1` filled with made-up hashes pass
winget's JSON schemas for 1.28.0 (installer, defaultLocale, version), a copy with a wrong `InstallerType` and
`Scope` fails them, and the script refuses a setup hash or address that is not one. `winget validate` and
`winget install --manifest` are still to be run on Windows against a release's setup, before the pull request to
winget-pkgs, as packaging/RELEASING.md says. Changed: [design.md](design.md) (New versions, Updating itself, the
Windows setup), [plan.md](plan.md) M4, [README.md](../README.md),
[packaging/RELEASING.md](../packaging/RELEASING.md), [packaging/windows/README.md](../packaging/windows/README.md),
the README in the zip and the skill.

## D-107 — Om has one switch for new versions: «Oppdater Skald automatisk» where Skald updates itself

2026-12-04, Thomas (one switch and the button in place of two switches; off means Skald never goes on the network
by itself; «Oppdater nå» for a release found by hand); Claude (how the two keys map onto one switch, the help
texts, the command line's answer), from the lead's brief.

**What.** «Nye versjoner» in Om had «Se etter nye versjoner», «Oppdater Skald automatisk» under it where Skald
updates itself, and «Se etter ny versjon nå». Thomas found two switches too many. It now has one switch and the
button:

- **Where Skald updates itself** (D-99: the disk image, the Windows setup, the zip or the tarball by hand), the
  switch is «Oppdater Skald automatisk», on by default. On, Skald asks GitHub once a day and downloads, checks and
  swaps in a newer release, as before. Off, Skald never goes on the network by itself. «Se etter ny versjon nå»
  asks when the user wants; a newer release then stands under the version as «Versjon 0.1.1 er ute.» with
  «Oppdater nå» («Oppdater no»), which downloads it, checks the signature and stages it, and then offers «Start på
  nytt» as before.
- **Where a package manager installed Skald**, or Skald cannot replace itself, the switch is «Se etter nye
  versjoner». On, it gives the daily check and the notice with the command or the page, as before. The button
  stays.

Under the switch, in the quiet colour of help, Om says what goes on the network and when, for each kind, in
bokmål and nynorsk ([design.md](design.md), New versions). The heading's help line goes, since the switch's own
says it.

**The configuration.** Both keys stay, and each switch writes its own:

- a Skald that updates itself checks daily while `update_automatically` is on;
- any other Skald checks daily while `check_for_new_versions` is on.

Updating by itself needs the check, so the keys move together one way: `update_automatically` on turns
`check_for_new_versions` on, `check_for_new_versions` off turns `update_automatically` off, and a file read with the
check off has updating off. The window, `skald config set`, MCP's `config_set` and a hand-edited file all go
through that rule, in `Config`.

Why this mapping:

- **Each key reads as the window shows.** `skald config get update_automatically` says what the switch says where
  Skald updates itself, and `check_for_new_versions` says it elsewhere. An agent never reads a key that is on
  while the switch it rules is off.
- **No one starts going on the network.** Someone who turned «Se etter nye versjoner» off before this release has
  `check_for_new_versions = false` and, as the file was written then, `update_automatically = true`. Read now, that
  file has updating off, so a Skald that updates itself shows its switch off and asks nothing, as before. The rule
  that does this is the one that runs every day, so no marker or one-time step is needed, and an older Skald
  reading the file afterwards still sees the check off.
- **One command per wish, on every install.** `check_for_new_versions false` keeps any Skald off the network.
  `update_automatically true` turns the daily check on everywhere, and updating where Skald can. `update_automatically
  false` stops a Skald that updates itself from going on the network by itself, and changes nothing where a
  package manager updates it.

The rejected alternative was a rule over both keys with nothing tying them, `check && update` where Skald updates
itself: it needs no step at reading, but then `update_automatically` could read `true` beside a switch that shows
off.

**What it changes in D-98.** «Se etter nye versjoner» is shown only where Skald does not update itself. Where it
does, «Oppdater Skald automatisk» rules the daily check. Turning the switch off still makes the line, the dots and
the menu's entry for a release the daily check found go at once.

**What it changes in D-99.** «Oppdater Skald automatisk» no longer stands under «Se etter nye versjoner», greyed
while the check is off; it is the one switch, and off it stops the daily check too, not only the download. The
earlier mix, a daily notice with the page and no download, is no longer offered where Skald updates itself: the
help text tells the user what off means, and «Oppdater nå» updates when asked. A download asked for with «Oppdater
nå» goes on when the switch is turned on and off; one the switch started stops and is deleted when it is turned
off, as before. A failed download is retried by the next daily check, or with the switch off by the next check by
hand after «Oppdater nå».

**What it changes in D-105.** The button stands under one switch, and a release it finds with the switch off gets
«Oppdater nå» where Skald updates itself, in place of the release's page. `skald version check` says so in bokmål,
«Versjon 0.1.1 er ute. Trykk «Oppdater nå» under Om i innstillingene, eller last ned fra GitHub:» with the page,
and `--json` gives `update` as `{"how": "button"}`. There is no command for «Oppdater nå» itself: it is an action,
as «Start på nytt» is, not a setting.

**Network.** Nothing new goes out. CLAUDE.md's three uses stand: «Oppdater nå» is D-99's download, asked for by
hand.

Evidence: the tests in `crates/skald-core/src/config.rs` (the rule per install, the keys moving together, the
file from before with the check off), `crates/skald-settings/src/about.rs` (the switch and its help per install,
«Oppdater nå» and what follows it), `crates/skald/src/screen.rs` (the daily check per install, a release kept
by hand, «Oppdater nå» with the switch off and through a turn of it), `crates/skald/src/check.rs` and
`crates/skald-control` (`button`, its text, `config set` through the rule). The example `cargo run -p
skald-settings --example settings -- --tab om --updating idle --switch-off` shows Om with the switch off and
«Oppdater nå». No test touches the network. Changed: [design.md](design.md) (Settings, New versions, Command
line), [plan.md](plan.md) M6, the skill, the README.

## D-106 — Skald shows the settings window when the user starts it, and stays quiet when the system does

2026-12-04, Thomas (on Windows he started Skald from the Start menu and «nothing happened»: only the tray icon
came, and he did not see it; the user's start should show, the system's start at login should not, a second
start should bring the window forward, and «Start på nytt» should come back on Om); Claude (how each system's
start is told, the arguments, the second start's hand-over), from the lead's brief.

**What.** The user's start opens the settings window on Generelt as the item appears: the Start menu, a
shortcut, Finder, Launchpad, Spotlight, a launcher, `skald` in a terminal without `--terminal`, and the Windows
setup's «Start Skald». The first-run window, when that start needs it, opens in the settings window's place and
is not followed by it. The system's start at login shows only the item, as before. Started again while it runs,
the running Skald opens its settings window, or brings it forward on the tab it shows, or brings the first-run
window forward while that is open; the second process ends with exit status 0. A Mac does the same when Skald.app
is opened while it runs. After «Start på nytt» Skald comes back on Om; after the restart it makes by itself when
idle it comes back quiet. A start that cannot be told counts as the user's. This is how Dropbox, Slack and
Discord behave on Windows, and most menu bar apps on a Mac.

**Telling the system's start.**

- *Windows.* Skald writes its own Run value, so it gives itself an argument there: `"…\skald.exe" --login`.
  At every start the loop compares the value with the one it would write and writes it again when they differ
  (already so for an exe that moved), so a value 0.1.x wrote without the argument gets it at the first start of
  this version while start at login is on, and a login start before that shows the window once. The setup
  (D-103) writes no Run value: start at login is Skald's setting alone. Its uninstaller deleted the value only
  when it named the installed exe exactly, so it now takes the value with or without ` --login`, and
  `check-setup.ps1` plants the new form.
- *Linux.* The autostart entry's `Exec` ends in ` --login`, and an entry written before is rewritten at start
  the same way. The README gives `exec-once = skald --login` and `o.launch_on_start("skald --login")` for a
  compositor that ignores autostart. A user who wrote those lines before has no argument there and sees the
  window at login until they add it; Skald does not edit the compositor's configuration.
- *macOS.* SMAppService's `mainAppService` registers the app itself and takes no arguments, and a LaunchAgent
  would put Skald under «Allow in the Background» instead of «Open at Login». macOS opens a login item with an
  open-application Apple event whose `keyAEPropData` parameter is the enumeration `keyAELaunchedAsLogInItem`
  (AERegistry.h); Finder, the Dock, Spotlight and `open` send the event without it. GPUI runs Skald's start inside
  `applicationDidFinishLaunching:`, where that event is still the current one: measured on this Mac (macOS 26)
  with a probe app opened by `open`, whose current event there was `aevt`/`oapp` with no property. Whether a
  login launch through `SMAppService.mainApp` carries the mark is reported both ways. RoamRun checked it by hand
  with a real logout and login on 2026-11-25 (https://github.com/mh-mobile/RoamRun/pull/270) and found the mark;
  TokenTracker's report of no event at all (https://github.com/xiufengsun/TokenTracker/issues/989) read the mark
  as an attribute (`attributeDescriptor(forKeyword:)`), where it is a parameter, so its check never matched any
  launch. Skald reads the parameter. No login item was registered on this Mac to try it; Thomas's first login
  with this build tells, and if the mark is missing, Skald shows the window at login, the side the brief chose
  for a start it cannot tell.

**Skald's own restart.** It gives the new build its own arguments without how the old one was started, and adds
`--updated` after «Start på nytt», which opens Om, or `--restarted` after an idle restart, which shows nothing. A
staged build that a quit missed and that takes this one's place at start is given this start's own: `--login`
stays a login start. On a Mac such a start has not read its launch event yet (that comes once AppKit runs), so a
login start that swaps a missed update at start comes back showing Generelt, once; it needs a quit that failed
to swap and a login before the next start. The three arguments are left out of `skald --help`, as Skald's own.

**The second start.** The instance lock says another Skald runs. The second process then sends one new request on
the socket, `{"command":"show"}`, and ends; no command or MCP tool sends it, since showing a window is not a
setting. The running app shows its window on the main thread. `skald --terminal` has no window, so it answers
`not_running` and the second start says «Skald kjører allerede …» as before, with exit status 1; so does a
Skald running 0.1.x, which does not know the request, and one whose socket is not up yet in the first second of
its start. A quiet second start, `--login` or `--restarted`, asks nothing. On Windows the foreground belongs to
the process the user just started, so the second process calls `AllowSetForegroundWindow(ASFW_ANY)` before it
asks; GPUI's own activation then brings the window forward. On a Mac opening Skald.app while it runs does not
start a second process: LaunchServices sends the running one a reopen event, which GPUI passes on while no
window of the app shows. A probe app measured that the menu bar item's own windows do not count there
(`hasVisibleWindows` false with two `NSStatusBarWindow`s showing), and the overlay removes its window between
takes, so a reopen with no settings window open reaches Skald.

**Left as it was.** While the first-run window is open and its test has not started the loop, neither the
instance lock nor the socket is held, so a second start then opens a second first-run window, as before this
change.

Evidence: the tests in `crates/skald/src/start.rs` (what each start shows, the arguments a restart gives),
`cli.rs` (the arguments read, and kept out of the help), `login.rs` (an open event built with and without the mark,
a service item and a reopen event), `windows/login.rs` and `linux/login.rs` (`--login` written, a 0.1.x entry
written again), `app.rs` (the second start shows the running Skald's window through its socket, a quiet start
asks nothing, a Skald in the terminal or gone refuses), `shell.rs` (the tab each start opens) and
`crates/skald-control/src/protocol.rs` (the request's line). On this Mac with a test Skald in a folder of its
own: a start from the terminal opened Generelt, `--login` opened nothing, a second start opened the window and
brought it in front of another app's, `--updated` opened Om, and a test bundle opened with `open` read as the
user's start and showed the first-run window alone; screenshots in `~/skald-sketches/2026-12-04/start/`.
Changed: [design.md](design.md) (Menu, Updating itself, the Windows setup), [plan.md](plan.md) M2,
`packaging/linux/README.md`, `packaging/windows/skald.iss` and `check-setup.ps1`.

## D-105 — «Se etter ny versjon nå» asks GitHub at once, with the switch off too; the settings window opens taller

2026-12-03, Thomas (a button in Om that checks for a new version at once and says what came of it; the settings
window scrolling on some tabs); Claude (where the answer stands, the words, the command, how the window's height
was chosen), from the lead's brief.

**What.** Om gets a button under «Nye versjoner»'s switches, «Se etter ny versjon nå», «Sjå etter ny versjon no»
in nynorsk. It sends D-98's request at once. While it asks, it is greyed and «Spør GitHub …» stands beside it.
Then one quiet line stands there until the window closes:

- «Du har den nyeste versjonen.» («Du har den nyaste versjonen.») when GitHub names no release newer than this
  build;
- «Versjon 0.1.1 er ute.» for a newer one. It also gets everything the daily check gives it: the notice under the
  version, the gold dot on Om's tab, the menu's entry, and where Skald updates itself, the download (D-99);
- «Fikk ikke svar fra GitHub. Prøv igjen senere.» («Fekk ikkje svar frå GitHub. Prøv igjen seinare.») for no
  answer, an error status such as GitHub's limit per address, or an answer Skald cannot read. The reason goes
  to the terminal as the daily check's does.

Nothing pops up and nothing sounds.

**Beside the button, not under the version.** The brief put the answer under the version, where the daily check's
notice stands. It stands beside the button instead. Om was taller than the 792 pt window by up to 113 pt while
a release was known and Skald updated itself, and it still is on a screen that opens the window shorter (the
measurements below), so at the button the version is scrolled out of sight. A click whose answer is out of sight
looks like a click that did nothing. A newer release still gets its notice under the version, so the line beside
the button only names it.

**The switch off.** The button asks all the same. The user asked this once, by hand, and «Se etter nye
versjoner» keeps meaning the daily check alone. A newer release found this way is shown, the dot and the menu's
entry with it, until Skald quits or the switch is turned on and off again, as any release goes when the switch is
turned off; other changes leave it. Nothing is downloaded for it: D-99 greys «Oppdater Skald automatisk» while the check is off, and a
click on a button that only asks should not fetch an archive the user turned off. So where Skald could update
itself, the notice links the release's page, as D-99's does with updating off. Turned on, the switch makes Skald
download the release it knows of at once (D-99).

**The schedule.** A check by hand counts as the day's: the daily check comes a day after it, so the two never
ask one after the other. A click while a check is already under way, daily or by hand, waits for that check's
answer rather than sending a second request. GitHub's API allows 60 requests an hour per address without a
token, and the button is greyed while it asks, so a user cannot reach that by clicking.

**The same request.** `GET https://api.github.com/repos/icebit-no/skald/releases/latest` with D-98's three
headers, sent by the same `Checker`. CLAUDE.md's network rule does not change: this is the release check, asked
for by hand.

**For agents.** `skald version check`, the MCP tool `version_check`, and a line in the skill. The command follows
the command line's grammar, a noun and a verb, as `skald model use` and `skald history clear` do; «version» is
what Om's section is about. While Skald runs, the command goes over the socket to the running Skald, which
checks as the button does: Om and the menu show what it finds, it counts as the day's check, a check under way
answers it, and the download starts where Skald updates itself. `skald --terminal` has no Om or menu, so it asks
GitHub itself and only answers. While no Skald runs, the command asks GitHub itself with the same request and
downloads nothing. That changes D-98's «the commands never ask»: a command still never asks by itself, but
this one is the user asking. It prints Om's answer in bokmål: «Du har den nyeste versjonen.», the notice's line
with the package manager's command or the release's page, «Versjon 0.1.1 er ute og lastes ned …» or «… er klar
og installeres når Skald starter på nytt.». A failure is the `failed` error, «Fikk ikke svar fra GitHub. Prøv
igjen senere.», with the reason in brackets, since an agent has no other terminal to read it in. `--json` gives
`{"running", "version", "newer"}`, with `newer` null or `{"version", "page", "update"}`. `update` is
`{"how": "command", "manager", "command"}`, `{"how": "page"}`, `{"how": "downloading"}` or `{"how": "ready"}`.
The tool is the only one that reaches beyond the machine, so it is the only one marked `openWorldHint`.

**The window's height.** Measured on the Mac with the settings example, 720 pt wide: each tab's content, from its
scroll area, in pt.

| Tab | Bokmål | Nynorsk |
| --- | --- | --- |
| Generelt, the sample's four microphones | 560 | 560 |
| Generelt as on Linux, the hold key's lines folded | 673 | 673 |
| Talemodell | 627.5 | 627.5 |
| Agenter | 554.5 | 538.5 |
| Historikk | 426 | 426 |
| Om, with «Se etter ny versjon nå» | 680.5 | 696.5 |
| Om, a release known, by Homebrew | 759 | 775 |
| Om, where Skald updates itself, with a release known | 812.5 | 828.5 |
| Om, a release downloaded, with «Start på nytt» | 827 | 843 |

The band above the tab takes 62 pt. At 792 pt the tab had 730: every tab fit as it opens, but Om scrolled while
a release was known and while Skald updated itself, by up to 113 pt. The window now opens 905 pt tall, 843 for the
tab, so every tab shows whole at its tallest, in both standards. With the Mac's 28 pt title bar that is 933 pt,
inside the 1,021 pt a 16-inch MacBook Pro leaves under the menu bar and the Dock. The opening height stays the
minimum, as D-77 made it. A screen that leaves less opens the window shorter, and that is then its minimum: a
13-inch MacBook Air, with about 840 pt (D-77), opens it 800 pt tall, so Om scrolls there only while a release is
known.

**A small screen.** GPUI fits the window's size to what the screen leaves, but not its frame: the Mac's title bar
was left out, and on Windows GPUI places the title bar and borders, 39 pt at any scale, half above the window and
half below, so a window as tall as the work area put half its title bar off the screen. The window now opens at
most 40 pt shorter than what the screen leaves. On Windows, from the code:

- 1366×768 at 100 %: Windows 11's 48 pt taskbar leaves 720, the window opens 680 tall and the tab has 618.
  Generelt fits, as do Agenter and Historikk; Talemodell scrolls by 10 pt. Om cannot fit: it needs 681 pt in
  bokmål and 697 in nynorsk before any release is known, 743 and 759 with the band, more than the screen leaves.
  Its height is the credits, four models and three parts of the engine with who made them and their licences,
  which must stand in Om; it scrolls.
- 1920×1080 at 125 %: 1536×864 pt, 816 left, a window 776 tall and 714 for the tab. Every tab fits as it opens;
  Om scrolls while a release is known and while Skald updates itself.
- 1920×1080 at 150 %: 1280×720 pt, 672 left, a window 632 tall and 570 for the tab. Generelt fits with 10 pt to
  spare, as do Agenter and Historikk; Talemodell and Om scroll.

Windows draws the same fonts through DirectWrite, which may set a line a point taller or shorter than the Mac
does, so these are the Mac's heights in the screen's room.

Evidence: the tests in `crates/skald-release/src/schedule.rs` (a check by hand counts as the day's),
`crates/skald-settings/src/about.rs` (the button's words, its answers in both standards, greyed while it asks, a
release found by hand with the switch off), `crates/skald-settings/src/ui/mod.rs` (the opening height),
`crates/skald/src/screen.rs` (the release kept, the answer and what the command line hears),
`crates/skald/src/check.rs`, `crates/skald/src/control.rs` (the check through the app over the socket), and
`crates/skald-control` (the command, its text and JSON, the MCP tool and its hints). The example
`cargo run -p skald-settings --example settings -- --tab om --check asking|newest|newer|failed` shows each answer,
and a click pretends to ask. No test touches the network. Changed: [design.md](design.md) (Settings, New
versions, Command line), [plan.md](plan.md) M6, [the skill](../packaging/skills/skald/commands.md).

D-107 puts the button under one switch, and where Skald updates itself, a release it finds with the switch off gets
«Oppdater nå» in place of the page.

## D-104 — The first run lets a new user choose Skriftspråk, start at login and the model; login is ticked there

2026-12-03, Thomas (choosing the model, bokmål or nynorsk and start at login in the first run, after installing
0.1.1 on Windows); Claude (the welcome step, who sees it, when its choices are written, the login box ticked in the
window only, the model list's words, and how the system's language is read), from the lead's brief.

**What.** The first-run window gets a step before «Talemodell», «Velkommen», with «Skriftspråk» (Bokmål, Nynorsk)
and «Start Skald ved innlogging». «Talemodell» lists the four models Settings lists, in its order, so a user can
take a smaller one before anything downloads. NB-Whisper Large stays chosen unless the configuration names another.
Each row gives the size and a plain word for speed and one for how the model hears. Choosing one writes `model`,
and «Last ned» fetches it.

**Who sees the welcome.** Only a user who has never run Skald: no configuration file, and nothing of any model in
the models folder, whole, partial or unchecked. Anyone upgrading has one or the other, so they see the three
steps as before and are not asked what they already set. The check is made at start, before the window opens; it
needs no marker file of its own.

**When the welcome's choices are written.** When the user goes on from the step, by «Neste» or by another step in
the band, both are written in one write, through the same code `skald config set` runs while no Skald runs
(`skald_control::Offline`). Once the test has started the loop, they go through the running Skald as Generelt's
do. Until then they are the window's: the window's words switch to the language picked at once. Each click is
not written as it comes, as Settings writes it:

- the box is ticked by default, so the window would otherwise show a choice the file did not hold until the user
  touched it;
- a user who quits on the first step has chosen nothing, and leaves nothing behind;
- the step is a page in a sequence, and going on is where a choice is made.

The model is written as it is chosen, since what the step shows and «Last ned» fetches follow from it. Going back
to the welcome and on again writes it again. Choices equal to what the file holds write nothing (D-19), so a user
who keeps bokmål and unticks the box may meet the welcome once more if they quit before any model is on disk.

**Start at login, ticked in the window only.** Someone who installs a dictation tool and goes through its setup
wants it there when they log in, so the box is ticked. A user who never sees the window, because they set Skald up
through `skald` or a file, keeps the configuration's default, off, so nothing registers a login item without a
person having seen the choice. The setting takes effect as Generelt's does: the loop applies `start_at_login` when
it starts, which is when the test asks for it or the window is done. On a Mac that registers Skald.app as its own
login item (SMAppService), and a `skald` outside an app bundle says it cannot. On Windows it writes the Run key,
and on Linux its autostart entry.

**Which language is proposed.** Nynorsk when the system's preferred languages name Norwegian Nynorsk (`nn`) before
any other Norwegian (`nb`, `no`), bokmål otherwise. Norwegian is all Skald writes, so a Mac set to English with
nynorsk further down its list gets nynorsk. The list comes from `sys-locale` 0.3.2, one call (`get_locales`). It
reads CoreFoundation's preferred languages on a Mac, `GetUserPreferredUILanguages` on Windows and the locale
variables on Linux, and needs only libc. It was in the tree on Linux already through GPUI's text layout. On macOS
and Windows it is the one crate added. Reading the three systems by hand would have meant two new sets of
bindings for one list.

**The model list's words.** The site and Settings have Skald's measurement of all four models on one nynorsk set:

| Model | ms per second of speech, M4 Pro | Word errors | Download |
|---|---|---|---|
| NB-Whisper Large | 147 | 12.8 % | 3.1 GB |
| NB-Whisper Large Q5 | 137 | 12.8 % | 1.1 GB |
| NB-ASR Bokfink | 29 | 10.8 % | 0.85 GB |
| Nordlyd 1.7B | 56 | 8.8 % | 2.19 GB |

The download is the same on every machine, so it is shown as a number, «3,1 GB», as Settings and the site give it.
The milliseconds were measured on one Mac's graphics card. A PC on its processor may take ten times as long, so
only their order is said: «tar lengst tid», «raskest», «rask». No processor has been measured. The order is the one
to expect there too, since Bokfink is the smallest model and NB-Whisper works through a whole 30-second window for
every take. The word errors do not depend on the machine, but they are one person's voice through three
microphones. A user who reads «12,8 %» beside the default reads a promise, so they are said in words that claim
no more than Settings and the decisions do. NB-Whisper Large is «best på engelske lånord» (D-95), Q5 «hører like
godt» (D-97), Bokfink «hører godt» (fewer word errors than NB-Whisper on the set) and Nordlyd «best på avstand»
(D-95). Nordlyd's overall lead is not claimed, as Settings does not claim it.

**The window.** It is 680 pt wide, from 620, so the band holds the wordmark and four steps; it can be made no
narrower than 640. The list is a radio group with Settings' behaviour: the arrow keys move the choice, Tab stops
at the chosen row, and a screen reader reads each row by its name and its line. While a download runs no other
model can be chosen, and a line under the list says to stop the download first, so nothing is fetched for a model
no longer chosen. The welcome's segments and checkbox are the settings window's controls. Every text is a bokmål
and nynorsk pair (D-66).

Evidence: the tests in `crates/skald-firstrun/src/welcome.rs`, `model_list.rs`, `model.rs`, `steps.rs`,
`format.rs` and `ui/controls.rs`, `crates/skald/src/app.rs` (who is welcomed, and what the list says is on disk)
and `shell.rs` (the welcome's choices written as `skald config set` writes them, and nothing for the defaults). The
example `cargo run -p skald-firstrun --example firstrun` shows the welcome, and `--welcomed`, `--upgrade` and
`--downloaded` the other steps. A debug Skald in a scratch folder with only `hold_key = "f13"` in its
configuration opened on «Talemodell» with three steps and the list. Changed: [design.md](design.md) (First run),
[plan.md](plan.md) M2.

## D-103 — Skald for Windows also ships as a setup, the site's download for Windows; the zip stays

2026-12-03, Thomas (a setup, `Skald-X.Y.Z-setup.exe`, from 0.1.1, beside the zip, which stays for Scoop, winget and
the updater; the folder on the PATH, offered ticked; an uninstall that deletes the speech models and keeps the
settings and the history); Claude (Inno Setup, what the setup installs and where, how it closes Skald, the version
in Settings › Apps).

**What held before.** D-51 shipped Windows as one zip and found an installer a second artifact to keep for no gain.
The gain is the user's first minutes. A Windows user expects one file that puts Skald in the Start menu and in
Settings › Apps, with an uninstaller. The zip leaves Skald wherever it was unpacked, often in Downloads, with no
shortcut, and with no way to remove it but deleting the folder.

**Why the zip stays.** Scoop and winget install the zip portable (D-51). The updater (D-99) downloads the zip and
swaps its files in, also in the folder the setup made. Every release already out has only the zip.

**Which tool.** Inno Setup 6. GitHub's `windows-latest` image carries it (6.7), so CI downloads nothing for it, and
`setup.ps1` fails with a plain message where it is missing. It is free, with its source public. Its licence asks
that its copyright notices stay where they are, and the setup's About box carries them. `THIRD-PARTY-NOTICES` lists
what Skald's program is built from, and the setup's own program is Inno Setup's, so it is not listed there.

- **An MSI** (WiX) owns the files it installed: a repair, which Windows can start by itself, would put back the
  files the updater replaced. A per-user MSI is also the awkward case of Windows Installer.
- **NSIS** works too, but has no Restart Manager of its own, and its scripts are harder to read than Inno's.
- **MSIX** installs read-only files, so Skald could not update itself, and it needs a signature to install at all.
- **Velopack** brings its own update model, which D-99 chose against.

Inno Setup installs plain files, keeps a log of them for its uninstaller, and closes the programs that use them.

**What it installs, and where.** The setup is compiled from the unpacked zip, so it installs exactly the zip's
files. It installs them for the user alone, in `%LOCALAPPDATA%\Programs\Skald`, with no administrator prompt.

- The user can write that folder, so Skald updates itself there as from an unpacked zip.
- The setup asks no folder: the updater needs one the user can write.
- It adds a shortcut «Skald» in the user's Start menu, and a desktop shortcut only where the user ticks it.
- The last page has «Start Skald», ticked.
- It adds an entry in Settings › Apps, named «Skald» with no version in the name, with Skald's icon and an
  uninstaller.
- It offers «Legg skald til i PATH», ticked. The installed folder then goes at the end of the user's PATH
  (`HKCU\Environment`), and running programs are told, so a terminal or an AI agent started afterwards finds
  `skald`, as winget's portable install does. A newer setup with it unticked takes the folder out again.

**The language.** Inno Setup ships one Norwegian translation, `Norwegian.isl`, in bokmål. Its nynorsk translation
is unofficial and does not come with it. So the setup speaks bokmål whatever Skriftspråk says, as the command line
does. Its own words are «Start Skald», «Legg skald til i PATH» and what the uninstaller says of the user's files.

**A newer setup.** A newer setup installs in place, since its `AppId` is fixed. It first closes a Skald that runs
from the installed folder, by Skald's own quit:

- it sends each of that Skald's windows `WM_QUERYENDSESSION` and then `WM_ENDSESSION` with `ENDSESSION_CLOSEAPP`,
  as Windows' Restart Manager does when it closes a program to update it;
- GPUI quits the app on that, and Skald's quit stops the dictation loop;
- a Skald that has not ended after 15 seconds is ended by force;
- Restart Manager, which the setup also runs, closes anything else that still holds a file.

A Skald from anywhere else is left alone. Before it installs the new files, the setup deletes an update Skald has
staged and the old version's ggml and transcribe.cpp DLLs, since ggml loads every CPU module beside the exe and a
newer version may carry fewer.

**Uninstalling.** Inno's uninstaller has no Restart Manager, so it closes Skald the same way first. Then it removes
the whole folder, which is Skald's alone, so the files an update replaced or added go too, though its log does not
name them. It also removes the Start menu shortcut, the entry in Settings › Apps, start at login where that names
the installed exe (D-53), and each entry of the user's PATH that is the installed folder, leaving the rest of the
PATH as it stood. It deletes the speech models Skald downloaded, which take gigabytes: the folder `models` in
`%LOCALAPPDATA%\Skald` and nothing beside it. A link within that folder is removed as a link and never followed, so
nothing outside it is touched. Every Skald of the user shares that folder, so a Skald from Scoop or a zip downloads
its model again after the uninstall. It leaves the settings in `%APPDATA%\Skald` and the history and the state in
`%LOCALAPPDATA%\Skald`. It says so when it asks, and again when it is done.

**Updating itself (D-99).** No package manager installed a Skald the setup put there, and the user can write its
folder, so it updates itself from the zip as an unpacked one does. The swap touches only the files the new build
carries and the ggml and transcribe.cpp DLLs it no longer carries, so the uninstaller beside them stays and the
entry still uninstalls the updated Skald. Settings › Apps shows the entry's version, and winget reads it to tell
which version is installed. The setup wrote its own version there, so after an update the entry would name the old
one. So at every start Skald on Windows writes its own version into the setup's entry when the entry names Skald's
folder and shows another version. A Skald from a zip, Scoop or winget finds no entry naming its folder and writes
nothing. A setup run later writes its own version too. Scoop and winget still leave updating to themselves.

**Not signed.** The setup is not signed, as the zip's exe is not. The first time it runs, SmartScreen shows
«Windows beskyttet PC-en»: «Mer informasjon» shows «Kjør likevel» («Run anyway» in English). SignPath Foundation is
to sign the setup with the exe once Thomas's application is accepted (packaging/windows/README.md).

**The release.** The `windows` job builds the setup after the zip, from the zip. Then it installs it on the runner,
lets Skald write its version into the entry, installs it again while Skald runs, and uninstalls it while Skald
runs, checking each step, the PATH and the speech models included. The release publishes the setup beside the zip
and lists it in `SHA256SUMS`, which D-99's signature covers. The dry run builds and tries it on every pull request
that changes the release's files, and `windows-package` keeps it with the zip. The site offers the setup for
Windows where a release has one, and the zip otherwise, as it offers the disk image for the Mac (D-101).

Changed: [design.md](design.md), [plan.md](plan.md), [README.md](../README.md),
[packaging/RELEASING.md](../packaging/RELEASING.md), [packaging/windows/README.md](../packaging/windows/README.md).

D-108 has winget install this setup, not the zip, which stays for Scoop and the updater.

## D-102 — A setting takes effect at once, after the take under way; a file that does not parse changes nothing

2026-12-02, Thomas (a change through `skald config set` must not wait for a restart; it may wait for the take
under way); Claude (where each setting takes effect, how the file is watched, and what a broken file shows).

**What held before.** No setting waited for a restart. The running Skald answered `skald config set`, MCP, the
menu and the settings window by writing the file and telling its loop, which took the file in within a tenth of
a second, and the loop looked at the file's modification time and length once a second for an edit by hand.
Three things were wrong: the loop took a change in whenever it came, so a take could start with one sound set or
language and end with another; it knew a change only by that stamp, which a file system that keeps whole
seconds can leave the same for an edit of the same length; and a file that did not parse was one line in the
terminal and nothing in the window.

**What holds.** Every setting takes effect at once, wherever the change comes from: the command line, MCP, the
menu, the settings window or an edit of the file. While a take runs the loop leaves the file alone, and takes
the change in as soon as the take has ended, so one take runs with one set of settings from start to end. The
settings window and the menu show a change they made themselves at once, also during a take. Once taken in:

| Key | Takes effect in |
|---|---|
| `hold_key` | the key listener, started again on the new key, and the overlay's hint and the menu |
| `language` | the overlay, the menu and the windows, and the next take's language |
| `overlay_theme` | the overlay |
| `copy_to_clipboard` | the next take |
| `start_at_login` | the login item |
| `sound_set` | the next take's sounds |
| `history_size` | the history, cut at once to the new size |
| `check_for_new_versions` | the release check, started or stopped (D-98) |

The model, the microphones, Kenningar and the corrections, which have commands of their own, follow the same
way; a model loads in place of the one in use as before (D-74). A test walks every key `skald config get` lists
through the running Skald's socket and the file to the part that uses it, so a new key must say where it takes
effect.

**How the file is watched.** No crate in the tree tells Skald when a file changes, and one that does would watch
FSEvents, inotify and ReadDirectoryChangesW for one small file Skald can look at itself. Between takes the loop
asks for the file's modification time and length once a second, and reads the file only when they have
changed. After a change Skald wrote itself, it reads the file whatever the stamp says.

**A file that does not parse.** It changes nothing: Skald keeps the settings it has, says in the terminal what is
wrong and where, and the settings window says above every tab, while it is open, that the file cannot be read,
on which line, and that the settings from before hold until it is mended. A command that changes a setting
refuses while the file is broken, as before, so it never writes over what the user is in the middle of. At
start a broken file still stops Skald, since there are no settings from before to keep.

**The finding in #57**, that `skald config set` did not reach `config.toml` on Windows while the app ran, is not
explained by the code: the command goes over the pipe to the app, which writes the file with the same code as
the menu, whose changes were saved in that test, and without the pipe the command writes the file itself.
`config.toml` is in `%APPDATA%\Skald`, while the models, the state and the pipe's folder are in
`%LOCALAPPDATA%\Skald`; and `skald.exe` is a windowed program, so PowerShell does not wait for it, and its
answer or an error can be lost, unless its output is piped, as with `| Out-Host`. It is to be tried again on the
PC.

Changed: [design.md](design.md), [the skill](../packaging/skills/skald/commands.md).

## D-101 — Skald for macOS also ships as a DMG, the site's download for the Mac; the zip stays

2026-12-02, Thomas (a DMG from `v0.1.0-rc.4`, the site's Mac download, the zip kept); Claude (what the image holds,
how it is signed, and the plain window).

**Why a DMG.** A Mac user expects to open a disk image and drag the app onto Applications. A zip leaves Skald.app
in Downloads, and an app started there before it is moved runs from a read-only copy macOS makes (App
Translocation), where it cannot update itself (D-99). The image's window shows Skald.app beside a link to
`/Applications`, so the first thing the user does is put it where it belongs.

**Why the zip stays.** The Homebrew cask installs from the zip, and the updater (D-99) downloads the zip and
unpacks it with `ditto`, with no volume to mount. Both keep working for every release already out, rc.1 to rc.3
included, which have no image.

**What the image holds.** `Skald-X.Y.Z.dmg`, made by `packaging/macos/dmg.sh` with `hdiutil`, which comes with
macOS: a compressed, read-only HFS+ volume named Skald with the same stapled Skald.app as the zip and a link to
`/Applications`, nothing else. The window is plain, with no background picture and no stored layout: those need
Finder scripted on the runner or a tool such as create-dmg, and the two icons are clear without them. The image
is signed with the Developer ID, notarized and stapled itself, after the bundle in it is, so Gatekeeper opens it
without a network and without a warning. It is published beside the zip and listed in `SHA256SUMS`. The dry run
makes the image and signs it with its throwaway identity, as it signs the bundle; nothing is notarized there.

A Skald dragged from the image to Applications updates itself as one unpacked from the zip does. One started
from the mounted image lies on a read-only volume, so it shows the notice of a new version instead (D-98).

Changed: [design.md](design.md), [plan.md](plan.md), [README.md](../README.md),
[packaging/RELEASING.md](../packaging/RELEASING.md).

## D-100 — Dependabot proposes updates monthly; main takes a pull request whose checks pass

2026-12-02, Thomas (every crate and action up to date before rc.4, Dependabot for Cargo and GitHub Actions, main
only through a pull request with green CI); Claude (how the checks start on every pull request).

**Dependabot.** `.github/dependabot.yml` follows skald-site's: monthly, only releases at least 3 days old, so a bad
or compromised release has time to be pulled first, and the minor and patch updates of each ecosystem in one
pull request. Cargo covers the workspace from its root. transcribe-cpp and transcribe-cpp-sys are left out: Skald
builds the sys crate from its patched copy (D-23), and a version bump alone would build the crates.io crate
without the patches while the build still succeeds. A new transcribe.cpp release goes through
`third_party/vendor-transcribe-cpp-sys.sh`. ashpd is held below 0.14, since GPUI at the pinned gpui-kit revision
needs 0.13 and Skald takes the version GPUI has; the hold goes when gpui-kit moves (the lead).

**Required checks.** `check (macOS)`, `check (Linux)`, `check (Windows)` and `notices`. A required check whose
workflow never starts holds a pull request for good, so rust, linux, windows and notices start on every pull
request. Their first job, `changes.yml`, compares the pull request's merge commit with its base by `git diff`;
the workflow's own job is skipped, which counts as passed, when only Markdown and `docs/` changed, and runs if
that first job fails. A push to main that changes only Markdown and `docs/` starts none of them. The jobs carry
the system in their names because the release dry run has jobs called linux and windows.

Changed: [CONTRIBUTING.md](../CONTRIBUTING.md).

## D-99 — Skald updates itself where no package manager installed it: at quit, on «Start på nytt», or when idle

2026-12-02, Thomas (Skald's own updater on all three systems, a setting of its own, an update at quit, on «Start
på nytt» and when idle, Linux with the rest, the key in `release-keys`); Claude (how, and what idle means), from
[research/self-update.md](research/self-update.md).

**Why.** D-98 tells a user that a newer release is out. Someone who unpacked the zip or the tarball must then
fetch each release by hand, and many never will. Thomas asked for Skald to update itself, where no package
manager installed it. It ships in the release after 0.1.0.

**Which updater.** Skald's own, in `skald-release`, on macOS, Windows and Linux.

- **Sparkle** fits only the Mac zip. It would bring a binary framework with WebKit into the bundle, raise the
  oldest macOS from 11 to 12, and its key could never be rotated while Skald ships a zip. Windows and Linux would
  need an updater of their own anyway.
- **Velopack** checks a download only against the SHA-256 in its own feed, with no key in the app. It replaces all
  three packages, and on Linux it updates only an AppImage.
- **WinSparkle** runs an installer, which the portable zip is not (D-51).

Every check that matters runs in code already in the tree: Ed25519 and SHA-256 in ring, TLS in rustls with the
system's verifier, the Mac's code signature in Security.framework. No crate is added.

**What is signed.** The release pipeline signs the `SHA256SUMS` it already writes with an Ed25519 key, and
publishes `SHA256SUMS.sig` beside it.

- **The job.** The signing is done in a job of its own, `update-sign`, which names `release-keys`, never runs
  cargo and cannot write to the repository.
- **Checked before publishing.** The signature is checked against the public key committed in the repository.
- **The key.** A script in the repository makes it. The private half is kept in 1Password and in the secret
  `UPDATE_SIGNING_KEY`, and never touches a disk or a screen. The lead runs the script once the pipeline's pull
  request is merged.
- **The dry run.** It signs with a throwaway key made on the runner.

The signed file names each archive by its name and version, so an older release cannot be passed off as a newer
one.

**What Skald checks.**

1. When D-98's check finds a newer stable release, Skald downloads `SHA256SUMS`, `SHA256SUMS.sig` and its own
   archive from `https://github.com/icebit-no/skald/releases/download/v<version>/`. The URL is built from the
   version read, and redirects are followed over HTTPS only.
2. It checks the signature against the public keys built into it. They are a list, so a new key can be added in
   one release and used from the next.
3. It finds the line for exactly its own archive of that version, and requires the archive's SHA-256 to match.
4. It unpacks the archive privately with the system's own tool: `ditto`, Windows' `tar.exe`, or `tar`.
5. On a Mac it checks the whole bundle through Security.framework against `identifier "app.icebit.skald" and
   anchor apple generic and certificate leaf[subject.OU] = "Q4LJS2JYGD"`.
6. The unpacked build must say the offered version. Only then is the update staged. Nothing unpacked is started
   before that.

**Where.** A build updates itself only when all four hold:

- the release pipeline built it, which it marks at compile time;
- no package manager installed it: D-98's `Install`, and on Linux nothing under `/usr`;
- the user can write where it lies;
- on a Mac, it runs from a bundle.

The cask, Scoop, winget, skald-bin, builds from source, and installs the user cannot write to keep D-98's notice.
D-103's Windows setup installs for the user alone, where the user can write, so a Skald it installed updates
itself.
Skald never asks for a password: on macOS 13 and later an administrator prompt through `osascript` runs Apple's
own tool, which App Management refuses.

**When it lands.** The staged update is swapped in:

- when Skald quits;
- at the next start, before the model loads, when a quit missed it (a crash, a kill, a shutdown);
- on «Start på nytt» in Om or the menu, which waits for a take to end;
- by itself when Skald is idle.

How it is swapped in:

- **macOS.** The staged bundle lies beside the installed one, and one `renamex_np` swap exchanges them.
- **Windows.** Each file is renamed aside and the new one renamed in. A record of the renames lets a start finish
  or undo a swap cut short, and the old files are deleted at the next start. A ggml or transcribe module the new
  build no longer carries is renamed aside too, since ggml loads every CPU module it finds beside the exe.
- **Linux.** The same, under the prefix the binary lies in: `~/.local` for `~/.local/bin/skald`, the tarball's
  own `usr` where it is run in place. A file of the tarball takes part only where the prefix has it already, the
  binary always, so a binary copied alone into `~/.local/bin` stays alone and nothing is added to the user's
  `~/.local/share`.

The old build is kept until the new one has started once. Windows and Linux stage the update inside the
installed folder, the one place the user is known to write; macOS stages it beside the bundle, which must hold
only its own signed files.

**Idle.** Skald restarts by itself into a staged update when all of these hold:

- No take has run for 30 minutes, whether held, hands-free, or started by `skald start` or `skald toggle`, and
  the hold key is not down.
- The machine has had no keyboard or mouse input for 10 minutes, as the system reports it: CGEventSource on macOS,
  `GetLastInputInfo` on Windows, and ext-idle-notify on Wayland. A Linux desktop without ext-idle-notify gets no
  idle restart, only quit and «Start på nytt».
- No Skald window is open (the settings window, the first-run window), no model is downloading or loading, and the
  overlay is not showing.

The time of day does not count. Machines sleep at night, so a rule that waited for night would hold a laptop's
update back for days, and ten minutes away from the keyboard is the better sign that a restart disturbs no one.
A restart takes about as long as loading the model, and a key pressed in that time is not heard. Skald restarts
by itself once per staged update. The three numbers are Claude's proposal, listed for Thomas in the pull request.

**After a restart** Skald comes back as it was:

- its item in the menu bar or the notification area;
- no window that was not open: none is, for an idle restart, and «Start på nytt» opens none;
- start at login unchanged: SMAppService and the Run key (D-53) name the same bundle or exe, at the same path.

It also gets the arguments the old one had. The old Skald holds the instance lock until it has ended, so on
macOS a shell waits for it and then opens the bundle, and on Windows and Linux the new build is started at once
and waits for the lock itself.

**The setting.** «Oppdater Skald automatisk», the same words in nynorsk. It is on by default and stands under «Se
etter nye versjoner» in Om. It is shown only where Skald can update itself, and greyed while the check is off.

- Turned off, Skald shows D-98's notice and downloads nothing. With the check off, nothing is downloaded either.
- In the configuration it is `update_automatically`. `skald config set update_automatically`, MCP's `config_set`
  and the skill set it.

**What is shown.** While the update downloads, Om's line reads «Versjon 0.1.1 er ute og lastes ned …». Once it is
staged it reads «Versjon 0.1.1 er klar og installeres når Skald starter på nytt.», with «Start på nytt». The menu
then has «Start på nytt med versjon 0.1.1» in place of D-98's entry.

- A download or check that fails is one line in the terminal saying why, and Om shows D-98's notice with the
  release's page. The next daily check tries again.
- Nothing pops up, and nothing sounds.

**What is sent.** D-98's request, and for an update three downloads from GitHub, each with `User-Agent:
Skald/<version>` and nothing else: no identifier, no setting, no cookie. GitHub sees the requests and the IP
address, and counts the downloads as it counts any. CLAUDE.md's network rule gains a third use: downloading a
signed Skald update where the user allows it.

**The order.** Four pull requests:

1. this decision;
2. the signature in the release pipeline;
3. the updater with the macOS swap and Skald's side: Om, the menu, «Start på nytt», the setting, the idle
   restart, `skald config`, MCP;
4. Windows and Linux.

Tests never touch the network. The swap is tested against temporary folders, including a swap cut short, a full
disk, a folder turned read-only midway, and a bundle on another volume. Thomas runs the end-to-end checks:
installing from the zip, granting, updating and dictating on his Mac, and the same on the RTX PC and on Omarchy.

Changed: CLAUDE.md, [design.md](design.md) (Menu, Settings, New versions, Command line), [plan.md](plan.md) M6,
the README.

D-107 makes «Oppdater Skald automatisk» the one switch where Skald updates itself: it rules the daily check too,
and «Oppdater nå» downloads a release found by hand while it is off. D-108 has winget install the Windows setup, so
a Skald winget installed updates itself.

## D-98 — Skald asks GitHub for a newer release once a day and tells of it in Om; self-update comes after 0.1.0

2026-12-02, Thomas (0.1.0 gets a release check and a notice; self-update later); Claude (how), from the lead's
brief.

**Why.** Homebrew and Scoop update the Skald they installed, but someone who downloaded the zip or the tarball for
0.1.0 would never hear of 0.1.1. A check and a notice close that gap. Real self-updating means replacing a
signed and notarized app bundle, a portable Windows folder and the Linux files in place, each with its signature
checked and a way back when it fails. That is a project of its own, to be researched first (Velopack, or Sparkle
and WinSparkle), and 0.1.0 does not wait for it. So Skald never downloads or installs a release itself.
CLAUDE.md already counts the check among the network's two uses.

**What is checked.** `GET https://api.github.com/repos/icebit-no/skald/releases/latest`, which leaves out drafts
and pre-releases. Skald reads three fields of the answer: the tag, the draft flag and the pre-release flag. It
refuses a draft, a pre-release, or a tag that names a pre-release, and compares the tag with this build by
semver's precedence. So a pre-release build hears of the release of its own number (0.1.0-rc.2 hears of 0.1.0),
and a build of the same version or newer never hears of one. The comparison is written out in the new crate
`skald-release`. It takes about a hundred lines, so the `semver` crate is not added. The link to the release's page
is built from the version read, `https://github.com/icebit-no/skald/releases/tag/v<version>`, so it points into
Skald's repository whatever the answer held.

**What is sent.** `User-Agent: Skald/<version>`, which GitHub requires, and two headers its documentation asks
every client for: `Accept: application/vnd.github+json` and `X-GitHub-Api-Version: 2022-11-28`. The version
header also pins the answer's format. The HTTP client adds `Host`, and nothing else is sent: no identifier, no
setting, no cookie. GitHub sees the request and the IP address it comes from. The client is the model
download's, ureq over rustls with the system's certificate verifier and ring. `skald-release` uses only packages
already in `Cargo.lock` (ureq, rustls, serde, serde_json), so no dependency is added and `THIRD-PARTY-NOTICES`
does not change.

**When.** The first check comes 30 seconds after the app starts, so it never delays the start. After that, one
check a day while the app runs, counted by the wall clock: a GPUI timer stands still while the machine sleeps, so
a timer looks at the clock every 15 minutes, and a machine that slept through the day checks when it wakes. A
failed check is one line in the terminal and nothing in the windows. The next check also waits a day, so a
machine that is offline logs one line a day. Only the app with its menu bar item checks; `--terminal` has nowhere
to show the notice, and the commands never ask.

**What is shown.** A release newer than this build puts a line under «Versjon X» in Om, after a gold dot. Where
Skald can tell which package manager installed it, the line names that manager, and the command stands in a box
with «Kopier»: Homebrew's cask (`brew upgrade --cask skald`), Scoop (`scoop update skald`) or winget (`winget
upgrade --id Icebit.Skald`). Elsewhere the line links the release's page. Om's tab carries a gold dot, and the
menu gets «Versjon Y er ute …», which opens Om. The menu bar item itself gets no dot, since its gold dot means
transcribing. Nothing pops up and nothing sounds, and a take is never interrupted. The terminal prints «Skald Y
er ute: <page>» once per release found.

**How Skald tells how it was installed.** Homebrew's cask puts Skald.app in the Applications folder, where the
zip unpacked by hand would also put it, so the cask is told by its Caskroom (`/opt/homebrew/Caskroom/skald`, or
`/usr/local` on an Intel Mac). Scoop is told by `scoop\apps\skald` in the program's path. winget installs the zip
portable into `WinGet\Packages\Icebit.Skald_…`, so it can be told by its folder too. On Linux every install
gets the page: the tarball and skald-bin both lie in `/usr/bin`, and the command that updates an AUR package
differs by helper.

**The switch.** «Se etter nye versjoner» («Sjå etter nye versjonar»), on by default, is `check_for_new_versions`
in the configuration, and `skald config set check_for_new_versions` and MCP's `config_set` set it too. It
stands at the foot of Om, under «Nye versjoner», beside the version it is about. It is not in Generelt, which
must show whole without scrolling and has a few points to spare (D-77, D-94). Under the switch, Om says in the
quiet colour of help that GitHub sees the request and the IP address and that nothing else is sent. Turned off,
Skald makes no request for it, and the line, the dots and the menu's entry go at once. Turned on, Skald checks
at once when a day has passed since the last check.

Changed: [design.md](design.md) (Menu, Settings, Command line), [plan.md](plan.md) M6, the README, and the skill
in `packaging/skills/skald`. Evidence: the tests in `crates/skald-release` (the comparison, pre-releases
included; reading GitHub's answer; how Skald was installed; the schedule and the switch; the request's headers),
`crates/skald-core/src/config.rs`, `crates/skald-control/src/commands.rs` and its tests,
`crates/skald-settings/src/about.rs`, `crates/skald-tray/src/menu.rs` and `crates/skald/src/screen.rs`. No test
touches the network.

D-99 lets Skald download and install a newer release itself, where no package manager installed it. D-105 adds
«Se etter ny versjon nå» and `skald version check`, which ask when the user does, with the switch off too.
D-107 shows this switch only where Skald does not update itself; there «Oppdater Skald automatisk» rules the
daily check. D-108 has winget install the Windows setup, so Skald no longer tells winget by its folder and Om
never offers `winget upgrade`.

## D-97 — NB-Whisper Large Q5, NbAiLab's own Q5_0 file, is a choice beside the F16 file, which stays the default

2026-12-02, Thomas (offer NbAiLab's Q5_0 file as a choice, keep the F16 file as the default, download nothing
again for those who have it, ship it before 0.1.0; the name, the row and no beta mark, from Claude's proposal);
Claude (how), from the lead's brief and the measurements in
[research/nb-whisper-quant.md](research/nb-whisper-quant.md).

**What.** «Modell» lists «NB-Whisper Large Q5» under NB-Whisper Large: the same model in NbAiLab's own
`ggml-model-q5_0.bin`. On the nynorsk set it made as many word errors as the F16 `ggml-model.bin` (242 against
243 of 1 893 words, 12.8 % each), from a third of the download (1.08 GB against 3.10 GB), in under half the memory
(a peak footprint of 1.72 GB against 3.84 GB on an M4 Pro). It is not better: it changed 38 of the 180 texts, 11
for the better and 12 for the worse, and on the USB microphone 1 better and 5 worse (p = 0.22). So the default
stays the file it was measured against, and nothing changes for a user who keeps it. The F16 file keeps the id
`nb-whisper-large`, and Q5_0 has a new one, `nb-whisper-large-q5`: a configuration that names the default still
means the F16 file, and a user who has it downloads nothing and can switch. It is not marked beta, since it is
NbAiLab's own release of the default model, offered on its card, neither a preview nor a conversion. Its row reads
«1,1 GB · under halve minnet», the same in nynorsk: the size says the download, and the memory is what sets it
apart from the row above. Thomas chose this name, this row and no beta mark over the alternative of «1,1 GB ·
samme modell, mindre fil», which claims nothing measured.

**The file.** `ggml-model-q5_0.bin` in
[NbAiLab/nb-whisper-large](https://huggingface.co/NbAiLab/nb-whisper-large) at the revision Skald already pins,
`8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac`: 1 081 140 203 bytes, SHA-256
`feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2`, made by NbAiLab with whisper.cpp 1.5.1's
`quantize`, the file nb-whisper-quant.md measured. Skald hosts nothing; it fetches the file from NbAiLab as it does
the F16 file. The credit and the card are the F16 file's. The file is in the card's repository, so Om names no
file for it, as for the F16 file (D-74), and the first run's line names that repository with the file's own hash.
`THIRD-PARTY-NOTICES` says, under NB-Whisper Large, that Skald offers this file and where it downloads it from.

**In the app.** Everything D-74 built holds for it: choosing it when downloaded switches at once, choosing it when
missing offers «Last ned og bruk», `skald model use` and MCP's `model_use` switch to it once it is downloaded, and
the first run asks for it when it is chosen and missing. The engine needed nothing new. The file is in whisper.cpp's
legacy ggml format, as the F16 file is, and transcribe.cpp's loader reads it. Kenningar goes as the sentence and the
words, as for the F16 file, with the same tokenizer.

Evidence: the tests in `crates/skald-models/src/registry.rs`, `crates/skald-settings/src/speech_model.rs` and
`about.rs`, `crates/skald-firstrun/src/model.rs`, and `crates/skald/src/app.rs`, `control.rs`, `models.rs` and
`screen.rs`. The Whisper tests in `crates/skald-engine/tests/model.rs` pass with the Q5_0 file as
`SKALD_TEST_WHISPER`: the engine check's text, prompt tokens counted as 67 and 213 as with the F16 file, a prompt
over the budget losing its front, takes without speech heard as nothing, takes with speech inserted, the silence
cut, and the long take with a full ordskatt (14.2 % and 9.8 % word errors, against 15.0 % and 9.8 % for the F16
file). `skald bench` on the engine check's eight vocabulary takes, with its ordskatt as the sentence: Q5_0 wrote
«pull-requesten», «secret», «branchen», «merget» and «commiten» where the F16 file did, 22 word errors of 67
against 21; without the sentence, 28 against 30. On an M4 Pro the file was downloaded through the pinned URL with
Skald's downloader and checked. A Skald in a scratch folder, with its hold key on F13, started on Q5_0 (loaded in
292 ms), switched to the F16 file through `skald model use` (1.3 s) and back through MCP's `model_use` (279 ms),
transcribed a take with each; its resident memory was 3.6 GB with the F16 file and 1.2 to 1.7 GB with Q5_0. Changed:
[design.md](design.md) (Settings, First run, Site), [research.md](research.md),
[research/nb-whisper-quant.md](research/nb-whisper-quant.md), [plan.md](plan.md) M3, `THIRD-PARTY-NOTICES`,
`README.md`, packaging/skills/skald and the bug report template.

Changed by D-116: «under halve minnet» gives way to a description with the memory each model takes.

## D-96 — The site is served by Cloudflare Pages, deployed from GitHub Actions

2026-12-02, Thomas (Cloudflare Pages, not a self-hosted server and not GitHub Pages); Claude (the setup).

**What.** skald.icebit.app is the Cloudflare Pages project `skald-site`. The workflow in
[icebit-no/skald-site](https://github.com/icebit-no/skald-site) builds and checks the site on every pull request
and push to main; on main, once a day and by hand it uploads the checked `dist/` with Wrangler (Direct Upload).
The daily run lets «Sagaen» and the download button pick up a new Skald release.

**Why.** The site is static and its source is public, so it needs no server of ours to update or watch. Pages,
unlike GitHub Pages, sends the headers the site's own `_headers` file lists, so the content security policy and
the other headers go out as HTTP headers; GitHub Pages can carry a policy only as a meta tag, which cannot
hold `frame-ancestors`. Thomas also had trouble with GitHub Pages before. The free plan serves static files
without a limit on requests or bandwidth, behind Cloudflare's edge, which fronts the other icebit sites.

**Secrets.** The deploy job runs in the environment `cloudflare-pages`, which admits only main, so a run on a
pull request or another branch, even one that changes the workflow, cannot read the token. The token is
account-scoped with only Cloudflare Pages: Edit: it can change Pages projects and nothing else, no DNS and no
other product. The job checks out only `deploy/`, whose lock file pins Wrangler, installs it without install
scripts, and runs none of the site's code: it uploads what the build job made. The token is kept in
1Password; the site's README says how it was set up.

Cloudflare now points new static sites to Workers Static Assets. Pages does all the site needs, so it stays
until it lacks something. Changed: [plan.md](plan.md) M6 and Waiting on Thomas, [design.md](design.md#site).

## D-95 — Nordlyd 1.7B is a beta beside Bokfink, as a Q8_0 GGUF Skald hosts; NB-Whisper Large stays the default

2026-12-02, Thomas (offer it now, beside Bokfink, hosted by Skald without asking NbAiLab first); Claude (how),
from the lead's brief and the measurements in [research/nordlyd.md](research/nordlyd.md).

**What.** Nordlyd Qwen 1.7B, the National Library's December 2026 preview, joins «Modell» as «Nordlyd 1.7B»
marked beta, beside NB-ASR Bokfink rather than in its place: it made the fewest word errors on the nynorsk set
(8.8 % as Q8_0, against 12.8 % for NB-Whisper Large and 10.8 % for Bokfink) and far fewer at about 1 m (12.2 %
against 22.2 % and 19.0 %), while Bokfink stays the choice where 2 GB or twice the time per take matters.
NB-Whisper Large stays the default: it writes English stems with Norwegian endings best, and Nordlyd is a
preview. The 0.6B is not offered; it made more errors than Bokfink on 46 takes and fewer on 27. NbAiLab was not
asked first: the licence is plain Apache 2.0, and the card's advice against public-facing applications on the
preview is, in its own words, advisory and does not restrict it. The greyed «Nordlyd» row that pointed at the
November 0.6B preview is gone; the id stays `nordlyd`, since no configuration could have chosen it. A model whose
maker has not opened it would still be listed greyed; none is now.

**The file.** `nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf` in
[icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf](https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf),
pinned at commit `b8f155b7722c212677903207dfa5d0f035a7f769`: 2 185 030 880 bytes, SHA-256
`0df54b4b0b27108316e71a55c28b5f594997dbccfb72698e5d8d5228ffffcdb4`, the file research/nordlyd.md measured as
`nordlyd-1.7b-dec26-Q8_0.gguf`, converted from NbAiLab's weights at revision
`14bf91870be4e6439c727a57246f351ee313d1e9`. The repository is laid out as Bokfink's: a card that credits the
National Library in the words NbAiLab's card asks for («Nordlyd Qwen 1.7B — December 2026 preview, National
Library of Norway», with the repository and revision), links NbAiLab's gated repository and how the file was
converted and checked, and repeats the card's caveats on the preview; the licence text; the Q8_0 file and the
BF16 file it was quantized from, in four commits. Hugging Face answers the pinned URL with that commit, size and
hash. The credit in Om and the first run is the National Library's and names the preview, the card stays
NbAiLab's, and Om says where the file comes from as it does for Bokfink. `THIRD-PARTY-NOTICES` says how the file
was made, that it is not the National Library's release, and what the National Library calls it.

**In the app.** Everything D-74 built for Bokfink holds for Nordlyd: choosing a downloaded model switches to it,
one that is not offers «Last ned og bruk», `skald model use` and MCP's `model_use` switch to a downloaded one,
and the first run asks for it when it is chosen and missing. Its row reads «2,2 GB · best på avstand»: the
distance is where its lead is plain, while overall the margin over Bokfink is smaller (46 takes better, 29
worse) and on borrowed English words NB-Whisper is ahead, so the row claims only the distance. The engine needed
nothing new, as research/nordlyd.md found: the family comes from the GGUF, the language prefixes are Bokfink's,
Kenningar goes as terms (D-75), the language markers it may write (`<lang_no>`) are control tags like
Bokfink's, and the whole take runs in one call. In silence it writes nothing for digital silence or noise and
«Ja.» or «Takk.» for room tone in nynorsk, both known phrases already; the gate stopped all 40 silent takes
before the model. Like Bokfink it copies a listed word in the form it is listed, so design.md and the skill say
to give these models a word in the form it is said.

Evidence: the tests in `crates/skald-models/src/registry.rs`, `crates/skald-settings/src/speech_model.rs` and
`about.rs`, `crates/skald-firstrun/src/model.rs`, `crates/skald/src/app.rs`, `control.rs`, `models.rs` and
`screen.rs`, `crates/skald-engine/src/text.rs`, and the Nordlyd tests in `crates/skald-engine/tests/model.rs`
(the language prefixes, the words as terms, digital silence, each passing with the Q8_0 file). On an M4 Pro the
file was downloaded through the pinned URL with Skald's downloader and checked. A Skald in a scratch folder
switched among all three models through `skald model use`, MCP's `model_use` and the file, each way, and
transcribed test-set takes with each: Nordlyd loaded in 107 to 408 ms, the process held 565 MB with it against
3.6 GB with NB-Whisper, a take of 93 s came back whole, the ten takes without speech heard nothing, and with
«merga» and «pull-requesten» in Kenningar it wrote usb-03 as said. `skald bench` on twelve takes gave the same
twelve texts as the measured file did in research/nordlyd.md. Changed: [design.md](design.md) (Silence, Vocabulary and corrections, Settings, First run,
Site), [research.md](research.md), [plan.md](plan.md) M3 and Waiting on Thomas, `THIRD-PARTY-NOTICES`,
`README.md`, packaging/skills/skald and the bug report template.

Changed by D-116: «best på avstand» opens Nordlyd's description in Settings.

## D-94 — Generelt scrolls when it does not fit; on Linux the hold key's lines fold behind «Vis linjene»

2026-12-02, the lead for Thomas (scrolling on every system, the lines folded behind a plain button, the window's
size kept, #107); Claude («Kopier» beside the lines, the scroll bar's look, «Gøym linjene» in nynorsk, how the
example shows the Linux page).

On Linux, Generelt ran past the window (#107). The hold key's field showed the Hyprland lines that hold the key,
two `bindn` and `bindrn` lines or Omarchy's `o.bind_hold` over four (D-84), and with four microphones listed the
second row of theme tiles fell below the 792 pt window. A machine with many microphones runs past it on any
system. The tab area already scrolled with a wheel or a trackpad, but showed nothing that said so, and the tiles
looked cut off.

Three ways were open: a scrolling page, the lines folded behind a button, or a taller window on Linux. The lead
chose the first two together and kept the window as it is: 792 pt already fills what a 13-inch MacBook Air
leaves (D-77), and a taller window would only move the limit.

**Generelt scrolls** when it is taller than the window, on every system. gpui-kit's headless scroll bar lies over
the tab's right edge, thin and in the colour of a control's edge, and shows only while the tab is taller than the
window. While the tab fits there is none, and nothing else moves: on macOS in dark mode, with the example's four
microphones, Generelt and the other tabs are drawn pixel for pixel as before. The scroll area is the window's, so
every tab scrolls this way when it does not fit, and a tab opens at its top rather than where the one before was
scrolled to. The bar lies beside the scroll area, not inside it, where it would add a window's height to what
scrolls.

**The lines fold.** On Linux «Vis linjene» stands under the sentence that says where the lines go, and the lines
are folded when the window opens, so Generelt fits: folded, eight microphones fit. Shown, the button says «Skjul
linjene» and stays where it was, so the lines open under the pointer that asked for them, and «Kopier» stands
beside it. GPUI's text cannot be selected, so the lines had no way onto the clipboard before; «Kopier» puts them
there as they go into the configuration, Omarchy's as four lines that Lua reads as the one line packaging/linux
gives, and then says «Kopiert», as Agenter's buttons do. Shown, Hyprland's two lines still fit with four
microphones; Omarchy's four make the tab scroll. In nynorsk the buttons say «Vis linjene», «Gøym linjene» and
«Kopier»: «gøyme» is the plainer nynorsk word for hiding.

`SettingsModel` gains `desktop_holds_key`, which the app sets on Linux, in place of the field asking
`cfg!(target_os = "linux")` itself. So the tests check the Linux field on every system, and the settings example
draws it on a Mac with `--linux`, for right Ctrl as on Linux; `--microphones <n>` lists more microphones.
Changed: [design.md](design.md#settings) (Settings), `crates/skald-settings/src/`,
`crates/skald-settings/examples/settings.rs`, `crates/skald/src/screen.rs`, packaging/linux/README.md.

D-105 opens the window 905 pt tall, so every tab shows whole where the screen has room.

## D-93 — System on macOS is a capsule of Liquid Glass, carving in the accent colour

2026-12-02, Thomas (the look, from the sketch «System på macOS», #99; carving in the user's accent colour and
not the gold; `system` meaning the new look); Claude for how the glass is put behind the pill, its regular
style, the colours taken from macOS 26, the caps' measures and the tile's flattened glass.

[[#D-87]] made System each system's own look and left macOS drawing it as Rund, so on a Mac Rund and System
were the same look until now. On macOS 26 System is a capsule of Liquid Glass, macOS 26's material, clearer
than Rund's HUD: SF Pro Text at 13 pt medium as before, the system's label colours, the dot in `systemRed`, bars
3 pt wide with rounded ends in the secondary label colour, and the hint's keys in small filled caps, «slipp
[⌘]» and «[⌃⌘X] stopper», ⌘ and ⌃ drawn as Rund draws them. Rund keeps today's look, unchanged.

System carves in the user's accent colour, `NSColor.controlAccentColor`, and not in the Viking gold [[#D-68]]
kept: the chisel line, the bars it has passed and the hands-free padlock take it, so Graphite, Purple or
Orange chosen in System Settings shows in the pill. D-68 took the accent out because it was the one colour in
the pill that was not Skald's; System is now the system's look, as on Omarchy ([[#D-87]]) and Windows
([[#D-92]]), and there the accent belongs. An accent the glass would swallow, such as yellow on light glass, is
moved toward the words until it stands 3:1, as on Windows. Rund keeps D-68's gold. `system` in an existing
configuration means the new look and the old one is `rund`, as [[#D-87]] settled, so whoever chose System on
a Mac sees the glass after updating.

GPUI knows no Liquid Glass, so the overlay puts an `NSGlassEffectView` of its own into the window's content
view, under GPUI's view, in the pill's frame with half the pill's height as its corner radius, on a clear
window; GPUI draws the pill over it, and AppKit draws the glass, its rim and its light and dark mode. It is
the regular style, not the clear one: tried on this Mac over a bright wallpaper, the clear glass let so much
through that white words would be lost over a light window, and Apple keeps clear glass for media under a
dimming layer. The glass is the window's, so GPUI's opacity cannot fade it; the whole window fades with the
pill instead (`NSWindow.alphaValue`), as on Windows. Choosing another theme while the pill shows takes the
glass away. Before macOS 26 there is no `NSGlassEffectView`; its class is looked up when it is used, and
System draws as Rund there, so nothing changes on older Macs.

The accent is read from AppKit at most once a second and resolved in the dark and the light appearance (the
default blue is #007AFF in both on macOS 26), so a pill on screen and the settings window's tile follow a
change; the mode comes from the window's appearance each frame. The label colours and `systemRed` are macOS
26's own (the red #FF4245 dark and #FF383C light, as AppKit resolves it), written in, since System's macOS look
exists only from macOS 26. The secondary label colour stands at 3.9:1 on light glass, as on macOS's own light
windows, and is kept, since the look takes the system's label colours. The tile shows the glass flattened to
one colour (#2C2C2E dark, #F2F2F4 light) with a hairline edge, a light rim along its top and a shadow, as D-68
flattened the HUD material. Changed: [design.md](design.md#overlay) (Overlay), `crates/skald-overlay`.

## D-92 — System on Windows is a Windows 11 flyout in acrylic, carving in the accent colour

2026-12-02, Thomas (the look, from the sketch «System på Windows 11», #98; carving in the system's accent and
not the gold); Claude for how the acrylic is drawn, from trying it on Thomas's Windows PC with its RTX GPU.

[[#D-87]] made System each system's own look and left Windows drawing it as Rund. On Windows it is now a
flyout as Windows 11 draws one: acrylic, 8 px corners, a hairline stroke, Segoe UI Variable Text, Fluent's
text colours, its critical red for the dot, the hint's keys as key caps and an info icon before a message.
System carves in the system's accent colour, its lighter shade on a dark plate and its darker on a light one
(Light 2 and Dark 1 of `AccentPalette`, what `UISettings` hands out), as it carves in the theme's accent on
Omarchy, and not in the Viking gold [[#D-68]] kept; an accent that would not be seen on the plate, such as a
pale yellow, is moved toward the text until it stands 3:1. Rund keeps the gold. `system` in an existing
configuration means the new look, as [[#D-87]] settled.

The issue asked first whether the system's own backdrop could come back without the frame [[#D-81]] took off.
It cannot on GPUI's pop-up: with `DWMWA_SYSTEMBACKDROP_TYPE` = `DWMSBT_TRANSIENTWINDOW`, the frame extended
into the client area and the window sent `WM_NCACTIVATE`, layered or not, DWM drew only a flat white in light
mode and black in dark, never the acrylic. What does work is the acrylic GPUI already asks for with
`ACCENT_ENABLE_ACRYLICBLURBEHIND` on a window that is the pill's own size: it still fills the window's
rectangle, which [[#D-90]] found it could not be cut from, but that rectangle is now the plate, and
`DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_ROUND` rounds it to Windows' 8 px. GPUI's blur takes no tint, so
the pill paints the acrylic's tint and its stroke over it; DWM's border is drawn in no colour, since its
colour has no alpha.

The window holds no room around the pill, so the pill draws no shadow, and Windows gives a pop-up none: a
shadow would need `CS_DROPSHADOW` on GPUI's one window class, which every Skald window shares. The settings
window's tile, which stands on another window, draws the flyout's shadow. The acrylic is the window's, so
GPUI's opacity cannot fade it; the whole window fades with the pill instead, through the layered style
`let_clicks_through` already gives it (`SetLayeredWindowAttributes` with `LWA_ALPHA`), which works with
GPUI's DirectComposition drawing. A theme whose window is another size closes the window, and the pill opens
again in its own. The accent colour is read from the registry at most once a second, so a pill on screen and
the tile follow a change; the mode comes from GPUI, which follows the app mode. Changed:
[design.md](design.md#overlay) (Overlay), [plan.md](plan.md#m4-windows), `crates/skald-overlay`.

## D-91 — Talemodell is a tab of its own, with Kenningar in it; the card's work is a badge, not a dot

2026-12-02, Thomas (the tab order, moving the model out of Generelt, the tab's name, Generelt tidied, the card's
work said as good news, «Kenningar …» out of the menu); Claude (the name kept for Kenningar, the badge's words and look, the columns of
Generelt, Metal and Vulkan named in Om).

Thomas uses Skald every day now, and the settings window read wrong in three places. Generelt held the model
among the things a user sets once, while Kenningar, the tab that fits that model to the user, stood apart from
it. Agenter, which a user sets up once, stood after Historikk, which they open often. And the line under the
model, «Reknar på skjermkortet med Vulkan» with a gold dot ([[#D-83]]), sounded odd and technical: «Vulkan»
means nothing to most users, and a small gold dot reads as a warning light, when using the graphics card is
good news.

So the tabs are now Generelt, Talemodell, Agenter, Historikk and Om, each rune following its tab. Talemodell
holds the choice of model under «Modell», then Kenningar and the corrections: first you choose the model, then
you fit it to your words. Thomas suggested the name; «Modell» alone could mean anything. «Kenningar» stays, as
the heading over the sentence and the words, because `skald vocab`, the MCP tools, the terminal, the skill and the
site all call the context that. The tab opens with one short line, «Velg talemodellen, og form den etter deg. Du
kan også be en AI-agent om å gjøre tilpasninger. Se Agenter.», and nothing stands under it: the longer intro and
the note at the bottom about asking an agent said the same twice. That line, and Agenter's opening text with it,
are in the quiet colour of help, so the two tabs open alike.

The menu loses «Kenningar …»: with Kenningar in Talemodell, «Innstillinger …» is enough to reach it, and the
menu is shorter for it.

What the model computes on is a badge at the end of «Modell»'s heading, where it is seen at a glance: «✓
Akselerert av skjermkortet» with a tick in the colour of what is done, «Bruker prosessoren» quiet without one, and
«Ikke lastet ennå» before a model has loaded. The tick, not the colour, makes it read as good news, so it holds in
the Omarchy themes too. «Akselerert» is the word users know from «maskinvareakselerasjon» in browsers and from
«GPU acceleration» in programs like Photoshop, and the badge reads the same in bokmål and nynorsk. It names no
interface; Om names it under «Motoren» («Akselerert av skjermkortet gjennom Metal.»), for whoever wants to know. On
Windows and Linux without a driver for the card, a line under the list says that a Vulkan driver makes it faster,
as the terminal and the first-run window already do.

With the model gone, Generelt's right column was nearly empty, so the columns are rearranged: the hold key,
Skriftspråk and the three switches on the left, the microphones on the right, the theme tiles across as before.
Both columns are now shorter than the old left one, so the window keeps its 792 pt ([[#D-77]]), which Generelt on
Linux, with the Hyprland lines in the hold key's field, still uses.

The model rows and the badge are built in `speech_model.rs` as `SpeechModels`, tested without a screen like the
other tabs, and drawn in `ui/speech_model.rs`. Changed: `crates/skald-settings/src/speech_model.rs`,
`crates/skald-settings/src/general.rs`, `crates/skald-settings/src/about.rs`, `crates/skald-settings/src/ui/`,
`crates/skald-settings/examples/settings.rs`, `crates/skald-tray/src/`, `crates/skald/src/shell.rs`,
`crates/skald/src/screen.rs`, `docs/design.md`, `packaging/skills/skald/commands.md`.

## D-90 — Rund draws a flat material capsule on Windows, not a blurred backdrop

2026-12-01, Claude, from testing Skald on Thomas's Windows PC with its RTX GPU (#57).

On the Rund theme the material filled the whole overlay rectangle instead of the pill's capsule. GPUI draws a
blurred window with `SetWindowCompositionAttribute` and `ACCENT_ENABLE_ACRYLICBLURBEHIND`, and that acrylic
fills the window's rectangle and ignores the window region. `shape_material` cut the window to the pill with
`SetWindowRgn` to shape the acrylic, but the acrylic never respected it, so the blur stood as a rectangle
around the pill. Windows has no way to hold that acrylic to a capsule (the region is ignored, and the accent
blur takes no mask).

So on Windows the Rund theme no longer asks for a blurred window. It draws its material as a flat capsule on a
see-through window — the `Behind::Window` path the theme already uses where it stands on another window and in
the settings preview — so the shape is the pill's own drawing, correct and with its shadow, and nothing spills.
The trade is that Rund no longer blurs what is behind it on Windows; it shows the material's colour instead.
macOS is unchanged: it masks a real material view to the pill. `shape_material` is now a no-op on Windows. The
new System theme falls back to Rund on Windows (no desktop look there), so this fixes System there too.

With the material no longer a rectangle, a second thing showed: the pill's shadow was cut off straight across a
little above the taskbar. The window held only `SHADOW_ROOM` (24 pt) below the pill, but the shadow reaches
about 30 pt down (its offset and blur together), and the pill sits `ABOVE_BOTTOM` (32 pt) above the screen's
edge. So `SHADOW_ROOM` is now 32 pt, the same as that gap: the window reaches the screen's edge and the shadow
fades out within it instead of being clipped. The pill does not move, as it stays anchored to `ABOVE_BOTTOM`.
Changed: `crates/skald-overlay/src/overlay.rs`, `crates/skald-overlay/src/native/windows.rs`,
`crates/skald-overlay/src/draw.rs`, `crates/skald-overlay/src/native.rs`,
`crates/skald-overlay/src/geometry.rs`. System on Windows no longer draws as Rund: [[#D-92]].

## D-89 — The GlobalShortcuts portal gets a connection of its own and the desktop entry, and a refusal is said

2026-12-01, Claude, from testing Skald on Thomas's Omarchy (#40).

On Omarchy 4.5, with Hyprland 0.56 and xdg-desktop-portal 1.22.1, `hyprctl globalshortcuts` listed no shortcut of
Skald's, and the terminal said nothing about the portal, since every error on the way was dropped ([[#D-39]]).
xdg-desktop-portal 1.21 and later keeps shortcuts per program and refuses a session to a program without an app ID
(«An app id is required»). A program started outside a sandbox gives its ID through the portal's host registry
(1.20 and later), which takes it only as a D-Bus connection's first call to the portal («Connection already
associated with an application ID» after any other) and only for an ID with a desktop entry where GIO looks for
them («App info not found for 'app.icebit.skald'»). Skald registered on ashpd's shared connection, which GPUI's
Settings reads and the overlay's watch on reduced motion ([[#D-47]]) use from the start, and Thomas's Skald, built
and installed to `~/.local/bin`, had no desktop entry.

So the shortcuts get a D-Bus connection of their own, on which Skald gives its name before it asks anything else.
The desktop entry stays the installer's: the Arch package and the tarball put it in `/usr/share/applications`
([[#D-52]]), and the Linux README gives the line that installs it for a build of one's own; Skald does not write
it itself. What came of the registration reaches the terminal through the listener. A portal that turns the
shortcuts down is said always, in bokmål with the portal's reason, whether it took the name, the desktop entry
when none is in the data folders, and that the key bindings still hold the key. Registered, or no portal to
register with, is said with `--verbose` only, since the bindings are the way in there.

In Hyprland's Lua configuration a `global` binding is a Lua function, and Hyprland sends its release only when the
modifiers are those it was bound with, unlike a `global` line in its own language. The hold key is a modifier by
the time it comes up, so its binding needs `ignore_mods = true` for the release to reach Skald; the README gives
the lines. With `Super_R` sent with its modifier by a virtual keyboard, the press came without it and the release
never did; with it both came, and a take armed and ended. Changed: [design.md](design.md#recording) (Recording),
`packaging/linux/README.md`.

## D-88 — On Linux the microphones come from PulseAudio's server, by the names the desktop gives them

2026-12-01, Claude, from Thomas's run on Omarchy (#40).

Under PipeWire the terminal named the microphone «Default ALSA Output (currently PipeWire Media Server)» at
start and for every take, and the overlay's «lyttet på …», the menu's «Mikrofon» and «Mikrofoner» showed the
same names. cpal's ALSA host lists every PCM in ALSA's hints: pipewire-alsa's `default`, whose one description
(`99-pipewire-default.conf`) serves both directions and names an output, and beside it the null device, three
rate converters, JACK, OSS, Speex, upmix and downmix, two `usbstream` outputs, and the sound card four times
over (`sysdefault`, `front`, `hw`, `plughw`, all «HDA Intel PCH, CS8409/CS42L83 Analog», which open the card
past PipeWire). On the iMac, with one microphone, that made 19. The order matches by name, so choosing the
card chose whichever of its four came first, and no other entry was a microphone at all.

So on Linux Skald asks PulseAudio's server for the microphones, which PipeWire desktops run as pipewire-pulse,
through the pulseaudio crate (0.3.2, MIT, the protocol written in Rust; no libpulse). The microphones are the
server's sources, each named by its description, the name the desktop's sound settings, `pactl` and `wpctl`
show («Built-in Audio Analog Stereo» on the iMac), and the server's default source is the system's default
input. A monitor, which records what an output plays, is left out. A take records from the chosen source by
its index, at the source's own rate and channels as 32-bit floats in pieces of 20 ms, and Skald mixes to mono
and resamples as on every system. The connection calls itself «Skald», so the desktop's mixer shows Skald with
its icon and the take as «Opptak», and WirePlumber keeps one volume entry for it. A microphone's id is
`pulseaudio:` and the source's name, as cpal writes its own. Where no server answers, as with ALSA alone or
PipeWire without pipewire-pulse, the microphones come from ALSA through cpal as before.

cpal 0.18.2 has a PulseAudio host of its own on the same crate, behind the feature `pulseaudio`, and it was
tried first. A stream at its default buffer started two seconds after the press: the server sends a record
stream two seconds at a time unless asked for less, and cpal's `play` returns only when the first piece has
come. With a fixed buffer it still waited for the first piece, about 90 to 140 ms against 25 to 45 ms here, and
would wait without end for a source that never sends. It asks the server for the latency after every piece,
so closing a stream waits on an answer in flight, and the pulseaudio crate reads each message into a fresh
megabyte, which in a debug build kept those answers back for seconds. And it names every program
`cpal-pulseaudio-<pid>`: the mixer showed that for Skald, and WirePlumber kept a new volume entry at every
start. Asking `pactl` or `wpctl` instead would mean a process every few seconds and a text format to read, and
cpal's ALSA host could still not record from the source chosen: it opens only the PCMs it lists.

The pulseaudio crate's connection thread sees that its connection was dropped only when the next message
comes, so a connection made for each listing or take left a thread and a socket behind for about one listing
in three and one take in eight. Skald keeps two connections while it runs instead, one for listing and one
for takes, so a take's audio never holds a listing up.

Not changed: a microphone unplugged during a take is not noticed on Linux. The server moves the take to its
default source, as it did through pipewire-alsa's `default`, rather than ending it as design.md says. Changed:
[design.md](design.md#microphones), [research.md](research.md#stack), `packaging/arch`, `packaging/linux`,
`crates/skald-audio`.

## D-87 — System is each system's own look, on Omarchy a box in the theme; its old look is Rund

2026-12-01, Thomas (the rename, System per system, the look on Omarchy from the sketch, #40); the lead for the
accent in place of the gold; Claude for how the box is drawn and where Omarchy's colours fall short.

Thomas tried Skald on Omarchy. The overlay's System theme was macOS's HUD capsule wherever it ran, so on
Omarchy it looked like a Mac and not like the desktop around it ([[#D-86]] makes the windows take the theme's
colours). He kept the capsule, renamed **Rund**, and made **System** each system's own look: on Omarchy the
sketch round «System-overlayen per operativsystem», on Windows and macOS #98 and #99. Until those are built,
System draws as Rund on macOS, on Windows and on Linux without an Omarchy theme Skald can read, so nobody's
overlay changes there. Rund can be chosen on every system.

The configuration writes `rund`, and `system` now means the new System. `kjedelig`, System's name before
[[#D-68]], is read as `rund`, since the capsule is what it named; an older Skald reads `rund` as a theme it does
not know and draws Runepinne, keeping the word as written ([[#D-19]]). The settings window gets a tile for Rund
before System's, and the five tiles stand three to a row: two rows of three are 22 pt shorter than the two
rows of two were, so Generelt keeps within the window's 792 pt on macOS, where [[#D-77]] measured it, and a
third row of two would not; a pill 200 pt wide still shows its runes. On Linux the Hyprland lines under the
hold key already make Generelt taller than that, with or without this. System's tile shows the look System has
on this system.

On Omarchy System is a box, as Hyprland draws a window: corners as Hyprland's `decoration:rounding`, asked over
Hyprland's socket when the theme changes and as a take starts, since a theme can set its own; a 2 pt border in
the theme's accent; the theme's background at 92 %, so Hyprland's blur for the `skald` layer shows behind it;
and «skald» set into the top border at the left, as btop titles a panel, which still reads at 9 pt. The words
are in the font fontconfig gives for `monospace` (asked once with `fc-match`, since GPUI takes a family's name
and not fontconfig's aliases), as the bar and the terminals are. The level is block characters, square bars on
one line in eight heights; the take is carved behind a block cursor that steps from bar to bar; a message's
border goes muted. The overlay takes the theme from the windows' watch, so one watch serves both.

System carves in the theme's accent, not the Viking gold. [[#D-68]] kept gold so the one colour in the pill
that was not Skald's, macOS's blue accent, went away; on Omarchy the theme is the point, and gold on Tokyo
Night's blue-grey would be the one colour that is not the desktop's. Rund keeps D-68's gold. The theme's
colours are held to what a pill must show: the words 4.5:1 on the background (the theme's dark foreground, a
comment grey at about 2.5:1 in most themes, is raised toward the foreground until it reads), and the border,
the carved bars, the cursor, the dot and the padlock 3:1, tested for every theme Omarchy ships with a palette.
Changed: `crates/skald-overlay` (theme, draw, overlay, preview, native), `crates/skald-core/src/config.rs`,
`crates/skald-control`, `crates/skald-settings`, `crates/skald-ui/src/desktop.rs`, `crates/skald/src/shell.rs`,
[design.md](design.md) (Overlay, Settings), [plan.md](plan.md), `packaging/`. Windows got its own look:
[[#D-92]], and macOS: [[#D-93]].

## D-86 — On Omarchy the settings and first-run windows take the current theme's colours

2026-12-01, Thomas (the middle ground, after trying Skald on Omarchy, #40); Claude for how each role maps
and the contrast it is held to.

On Omarchy the user chooses a theme and the desktop follows it: the bar, the terminal, the editors and
Omarchy's own apps. Skald's windows in soot and gold stood apart from all of it. Thomas weighed keeping
Skald's look everywhere ([[#D-62]]), a separate look for Omarchy, and a middle ground: Linosnitt's type,
rules, runes and controls as they are, in the colours of the current Omarchy theme. He chose the middle
ground for the settings window and the first-run window. The overlay follows in a pull request of its own:
its System theme is renamed Rund and kept, and a new System takes each system's own look, on Omarchy the
theme's.

Omarchy keeps the current theme's palette in `~/.local/state/omarchy/current/theme/colors.toml`; `omarchy
theme set` replaces the folder and then writes `theme.generation` and `theme.name` beside it. skald-core
reads the palette (`omarchy::Theme`), and a key the file lacks takes the nearest one it has, as in a theme
older than the named keys, whose palette Omarchy writes from its Alacritty colours as `color0` to `color15`.
The folder is under `$HOME/.local/state` whatever `XDG_STATE_HOME` says, since Omarchy's scripts write it
there. skald-ui reads it as the first window is set up, then looks at the three files' times and lengths
each second, as the loop looks at Skald's configuration, and redraws the windows when the palette has
changed; a palette gone between the old folder's removal and the new one's arrival keeps the colours in
use. The theme's `mode` makes the windows dark or light, not the system's appearance, since the theme is
what the user chose to see. On macOS and Windows, on Linux without Omarchy, and when the file is missing or
cannot be read, nothing changes: the identity's colours, following the system's mode. That is the case on
Thomas's machine today: Omarchy 4.5 no longer ships Osaka Jade, and the theme left in use has its
backgrounds and no palette.

Each role takes the theme's colour for it where that colour holds the role's contrast, and is moved only as
far as it must otherwise ([design.md](design.md#identity) has the table). Omarchy's themes are drawn for
terminals and editors, where a comment grey at 2:1 is a choice; in Skald's windows that grey would be the
help under every heading. Gold, Skald's buttons, chosen tabs and tiles, rune echo and focus, becomes the
theme's accent, so the theme's one colour plays the part gold plays in Skald's own. Ochre, Skald's warning
and the paint in the chosen tab's rune, takes the theme's orange, the nearest most themes have to red
ochre, and what is done takes green. A test holds every theme Omarchy ships with a palette to the palette's
rules, and three of them written into it, so CI checks them without Omarchy. Changed:
`crates/skald-core/src/omarchy.rs`, `crates/skald-core/src/color.rs`, `crates/skald-ui/src/palette.rs`,
`crates/skald-ui/src/desktop.rs`, [design.md](design.md) (Settings, First run, Identity).

## D-85 — On Omarchy, «Systemets» inserts the text to a short tick

2026-12-01, Thomas (that the end sound must change, on Omarchy); Claude for the sound.

Thomas tried Skald on Omarchy (#40) and found the system set's end sound irritating. On Linux «Systemets» plays the
freedesktop sound theme ([[#D-47]]): «audio-volume-change» as a take arms, 0.07 s, and «complete» as its text
is inserted, which lasts 1.09 s and peaks at −3 dB, nearly full scale. That is far past what Skald asks of its
own sounds (the end under 400 ms, well below full scale, [[#D-64]]), and it plays after every take. Omarchy has
no sounds of its own to use instead; the freedesktop theme is there only as libcanberra's dependency.

So on Omarchy the text is inserted to the theme's «dialog-information», a tick of 0.06 s that peaks at −13.5 dB,
and the take still arms to «audio-volume-change»: two short ticks of different timbre. Of the theme's sounds under
400 ms it is the shortest and among the quietest; «message» (0.31 s) peaks at −5.9 dB and «bell» is sharper.
Thomas asked for the change on Omarchy only, so other Linux desktops keep «complete». Skald knows it runs on
Omarchy by `OMARCHY_PATH`, which Omarchy's session sets for every program it starts, or by `/usr/share/omarchy`,
where its package lives.

## D-84 — Omarchy's Lua lines beside Hyprland's own; `skald --help` names the key set and where the lines are

2026-12-01, Thomas, after trying Skald on Omarchy (#40); the fix to `skald --help` set by the lead's brief;
Claude for the details. D-94 folds the lines in the settings window behind «Vis linjene».

Omarchy 4.5 with Hyprland 0.56 configures Hyprland in Lua: `~/.config/hypr/hyprland.lua`, `bindings.lua` and the
files beside them, with helpers Omarchy defines (`o.bind`, `o.rebind`, `o.bind_hold`, `o.window`), and no
`bindings.conf`. The `bindn` and `bindrn` lines Skald gave ([[#D-39]]) have no place there. Thomas held right ⌘
on his Mac keyboard on Omarchy with Omarchy's own push-to-talk helper, `o.bind_hold("Super_R", …, "skald
start", …, "skald stop", { non_consuming = true })`, took Ctrl+Super+X with `o.rebind`, floated Skald's windows
with `o.window` and blurred the overlay with `hl.layer_rule`, and decided that Skald gives these Lua lines for
Omarchy wherever it gives Hyprland's own: the Linux README and the README, the release, and the settings
window.

`o.bind_hold` suits the hold key better than a press and a release binding: its release half is transparent,
ignores the modifiers and runs only after its own press, so it names no modifier as `bindrn` must, and it still
runs after another key was let go during the hold, where Hyprland skips a plain release binding.
`non_consuming` lets the key through to the app in front, as the n in `bindn` does. The chord takes `o.rebind`,
not `o.bind`, because an Omarchy migration keeps Ctrl+Super+X bound to Omarchy's own dictation for those who
used it before, and a second binding would start both. The lines give `Control_R`, the default key, as the
hyprlang lines do, though right Ctrl has not been tried with them on a real keyboard; the README says so, and
what to try if its press starts nothing. The descriptions are in English, as Thomas wrote them and as
Omarchy's keybinding menu, which shows them, is.

The release carries the lines as `share/skald/hyprland.lua` beside `share/skald/hyprland.conf`, and a `dofile`
at the end of `hyprland.lua` loads them. Under «Tasten du holder inne for å snakke» the settings window shows
the `o.bind_hold` for the key set where Omarchy's Lua is found, broken over four lines to fit the field, and
the two hyprlang lines elsewhere. Omarchy's Lua is found by the file that defines the helpers the line calls,
`default/hypr/helpers.lua` in the folder `OMARCHY_PATH` names, or in Omarchy's default `/usr/share/omarchy`
when the variable is unset or empty, as Omarchy's own `hyprland.lua` finds it. The variable alone would not do:
an Omarchy from before its Lua configuration sets it too, and its configuration takes the hyprlang lines. The
app looks once, at start, and hands the answer to the settings window, which still touches no file. A test
holds both READMEs and the release's two files to the lines the window shows for right Ctrl.

`skald --help` said «hold høyre Ctrl» on Linux and Windows and «hold høyre ⌘» on a Mac whatever key was set,
and on Linux that the Hyprland lines are in `packaging/linux`, a folder of the repository an installed skald
does not have. The help now names the key set in the configuration, read as the commands read it, from the
folder `--dir` names when it comes before `--help`, or the system's own key when the file cannot be read or
names a key Skald cannot listen for, on every system. On Linux it says that the settings window shows the hold
key's lines and that all of them are in `share/skald` beside skald (`/usr/share/skald` for skald-bin), or in
the Linux README on GitHub for a skald that came without them, as one built from the source. Its paragraph is
wrapped to 80 columns, since a key's name changes its length. Changed: [design.md](design.md#recording)
(Recording, Settings, Command line), [plan.md](plan.md) M5, packaging/linux/README.md, README.md,
packaging/arch/README.md, packaging/skills/skald/commands.md.

## D-83 — Whether the model computes on the graphics card or the processor is shown under Talemodell

2026-12-01, Thomas and Claude. Changed by D-91: a badge on Talemodell's «Modell», with Metal and Vulkan named in
Om.

Skald already knew what the loaded model computes on ([[#D-50]], the Vulkan build), and it tells the user when
it matters most: the first-run window and the terminal say so when the model loads, and fall back to the
processor without a Vulkan driver. But once Skald is running there was no standing answer; [design.md](design.md)
had placed one in Om under «Motoren», and the field (`SettingsModel::compute`) was carried there but never drawn.
Thomas asked, while planning the Omarchy test ([[#D-7]], #40), for it to be visible and explicit at all times,
as information and not a choice: a user on an AMD iMac wants to confirm the card is doing the work and not the
processor.

So the line moves to Generelt, under «Talemodell», where the user looks at the model anyway. One line with a
small dot sits beneath the model list: «Regner på skjermkortet med Metal», «… med Vulkan» or «Regner på
prosessoren», and «Talemodellen er ikke lastet ennå» before a model has loaded. The dot is gold while the card
is used and quiet otherwise, so the state reads at a glance. It is shown always and cannot be set, and Om no
longer carries it. The wording follows the terminal's and the first-run window's, so the three agree. The data
is built in `general.rs` as `ComputeLine`, tested without a screen like the rest of the tab. Changed:
`crates/skald-settings/src/general.rs`, `crates/skald-settings/src/ui/general.rs`,
`crates/skald-settings/src/model.rs`, `docs/design.md`.

## D-81 — The overlay window carries no DWM frame or backdrop on Windows's painted themes

2026-11-30, Claude, from testing Skald on Thomas's Windows PC with its RTX GPU (#57).

On the Runepinne theme a frame showed about a centimetre out from the pill, around the edge of the overlay
window, and the rectangle behind it carried a faint wash with a lighter line along its top. The window is a
see-through rectangle a little larger than the pill — `SHADOW_ROOM` (24 pt) of room all round for the pill's
drop shadow — and Windows 11 gives every top-level window a hairline border, rounded corners, a Mica system
backdrop and a lit top edge. The System theme cuts the window down to the pill's shape (`shape_material`), so
these follow the pill, but the painted themes leave the rectangle whole, so they drew out around the pill. The
shadow rules out simply cutting the painted window down to the pill: that room is there to hold it.

So on Windows the overlay tells DWM, through `DwmSetWindowAttribute`, to draw the border in no colour
(`DWMWA_BORDER_COLOR` = `DWMWA_COLOR_NONE`, `0xFFFFFFFE`) and keep the corners square
(`DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_DONOTROUND`) for every theme, and for a see-through (painted) theme
it also turns the system backdrop off (`DWMWA_SYSTEMBACKDROP_TYPE` = `DWMSBT_NONE`), which takes the wash and
the top line with it, and turns off DWM's drawing of the non-client area (`DWMWA_NCRENDERING_POLICY` =
`DWMNCRP_DISABLED`). It is set each time the window is dressed, so a theme change reasserts it. The other
platforms have nothing to take off: the macOS panel and the Linux surface carry no such frame.

Not yet solved: on the System theme the acrylic fills the whole rectangle instead of the pill — GPUI's
blurred backdrop is not held to the window region on this machine's Windows 11. That is a separate matter from
the painted themes fixed here. Changed: `crates/skald-overlay/src/native/windows.rs`,
`crates/skald-overlay/src/native.rs`, `crates/skald-overlay/src/native/linux/mod.rs`,
`crates/skald-overlay/src/overlay.rs`, `crates/skald-overlay/Cargo.toml`.

The macOS panel did carry a frame: GPUI opens a window without a title bar as a titled one, and AppKit drew a
light hairline along its top, above the pill in every theme. It is made borderless for every theme (#115).

## D-80 — On Windows the hold key's state comes from the key events, not GetAsyncKeyState

2026-11-30, Claude, from testing Skald on Thomas's Windows PC with its RTX GPU (#57).

The hold key did nothing on Windows: holding it started no take, whatever key it was set to. With `--verbose`
the listener's traces showed why. handy-keys delivered every press and release correctly, but `sample` read the
key's state with `GetAsyncKeyState`, and that state did not match the event in hand. For a modifier it lagged a
transition: a press was read as up and a release as down, so the machine saw each press as a release and never
armed. For a function key the hook holds back from apps, `GetAsyncKeyState` never updated at all and read the key
as down forever, so a release was never seen and the machine stuck in `WaitingForRelease`, dead to every later
press. The hands-free chord worked throughout because it does not go through `sample`.

So on Windows `sample` now reads the hold key's state from the events, like macOS already does for a function key
(which has no hardware flag there either): `held`, the modifiers by side as the latest event had them, for a
modifier hold key, and `key_down`, the function key's own events' word, for a function key. This drops the
hardware's guard against a release the events miss, which `GetAsyncKeyState` was meant to give but on this machine
never did; a release the events miss then ends the take at the 120-second cap, as it does for a function key on
macOS. Right Alt is AltGr on Windows and arrives with a left Ctrl, so that left Ctrl is not counted as another
modifier while right Option is the hold key. Changed: `crates/skald-input/src/windows/keyboard.rs`.

## D-79 — The history keeps none, 3, 5 or 10 texts, and can be emptied

2026-11-30, Thomas (the number as a setting, its four choices, a button that empties the history); Claude
(where a text not inserted goes with «Ingen», how the button guards against a slip, the key and the commands).

Thomas changed his mind on D-9's fixed five. «Tekster Skald tar vare på» at the top of Historikk is a row of
segments, Ingen, 3, 5 and 10, five the default; the configuration writes it as `history_size`, an integer, which a
file older than the key reads as 5, and `skald config set history_size` takes 0, 3, 5, 10 or `ingen`. Lowering
it lets the oldest texts go at once, from memory and from the state file, whoever lowers it: the pipeline's
thread, which holds the history, is told whenever the running Skald reads a changed configuration; `skald
history` cuts what it reads to the number set, so it shows the shorter list before the thread has written; a
command run while Skald is not running cuts the state file itself; and a Skald started after an edit by hand
cuts it at start. Raising it brings nothing back. A number the window does not offer, from a newer Skald or an
editor, is kept as written (D-19), and Skald keeps that many texts, at most 10, the most this version keeps; the
row then chooses none of the four, or 10 for a larger number, and says what is set and what is kept. A
negative number or a word is a mistake in the file, and loading fails with the key.

**With «Ingen».** Nothing reaches the state file, and Historikk and «Siste tekster» are empty. A text that
could not be inserted (Ikke satt inn, Administratorvindu) is the exception: it stays in the history in memory
only, never written, until the next take's text takes its place or the history is emptied, and Historikk says
«Teksten ble ikke satt inn, så den ligger her til neste opptak.» So the overlay's «ligger i Siste tekster» stays
true and keeps its words. Putting such a text on the clipboard instead was weighed and left: it would override
D-9's choice of what the clipboard holds and overwrite what the user had copied, it cannot help when the
clipboard refused the text, which is one of the ways an insertion fails, and on Windows Skald leaves the
clipboard alone for an administrator's window on purpose. A newest text not inserted also stays when Ingen is
chosen after it, so changing the setting never loses a text the overlay has just pointed to.

**Emptying.** «Tøm historikken» asks once in place, as the window has no system dialogs: it becomes «Tøm nå?»
with «Avbryt» beside it, and only that second click empties the history; «Avbryt» or another tab puts it back,
and a double click on the first lands on «Avbryt». It is greyed while there is nothing to empty. `skald history
clear` and the MCP tool `history_clear` do the same and answer with how many texts went: a running Skald empties
it on the pipeline's thread, after the take that thread may be working on, and answers once the file is
written; with Skald not running the command empties the file. How often each correction applied stays.
Evidence: the tests in `crates/skald-core/src/history.rs` and `config.rs`, `crates/skald/src/pipeline.rs` and
`control.rs`, `crates/skald-settings/src/history.rs`, and skald-control's tests of the command line and the
tools. Changed: [design.md](design.md#history) (History, Menu, Settings, Command line), [plan.md](plan.md) M2,
the skill's `commands.md`.

## D-78 — `skald start`, `skald stop` and `skald toggle` start and stop a take on every system

2026-11-30, Thomas (the commands on every system, so a launcher, a Stream Deck button, a script or an agent can
drive dictation; the text given back with `--print`); Claude (how a command's take meets the keys, the answers,
and that `start --print` waits for its take).

On macOS and Windows the three commands answered `invalid`, since Skald hears the keyboard itself there (D-39).
They start and stop a take there too, with the overlay, the sounds and the menu bar item's dots as for any
take, and they are MCP tools: D-39 kept them from agents as having no reason to hold the key, and Thomas
wants an agent to be able to drive dictation.

**A command's take is hands-free.** No key is held behind a command, so the two rules that tell a take from a
right-⌘ shortcut, the 200 ms before arming and another key cancelling, have nothing to guard: the take starts at
once, and while it runs the hold key starts nothing and other keys cancel nothing, so the user can type and
use shortcuts. The overlay shows Håndfritt, the padlock and «⌃⌘X stopper», which holds: ⌃⌘X stops it, as it
stops any hands-free take, and `skald stop` stops one ⌃⌘X started. The held take's «slipp ⌘» would name a
key no one holds, and a third hint naming the command was not made. `start` while a hands-free take runs and
`stop` while none does change nothing. A `start` with no `stop` ends at the 120 s cap, and its text is
inserted, as a hands-free take's is; the watchdog reads the hold key's real state, which says nothing of a
command.

**A take held with the key is the key's.** While the hold key is down alone, armed or arming, `start`, `stop`
and `toggle` leave the take alone and answer that the key holds one, and the release ends it. The hand on the
key is the user's own, at that moment; a command may come from a script that cannot know it. A hold a
shortcut spoiled holds no take while its key stays down, so a command may start one beside it, as the chord
does.

**Where.** The commands go to skald-input's hold machine, which already settles the hold key against the chord
(D-36), so the rules between keys and commands live in one place and are tested on the fake clock. On macOS
and Windows the listener's thread waits on the keyboard, which nothing else can wake, so a command handed to
it could wait half a second; the socket's thread changes the machine itself, under the lock the listener's
thread takes for each key, and every event is sent under that lock, so the events arrive in the machine's
order. On Linux the desktop's key bindings run `start` and `stop` for the hold key, and Skald cannot tell a
binding from a script, so there they stay the key's press and release, with the 200 ms, and `toggle` stays the
chord, as D-39 has them.

**Answers.** Each answers `take`, the take running afterwards (`none`, `held` or `hands_free`), and `changed`,
false when the command found the take as it asks; either way it exits with 0, as `vocab add` of a word already
there does. They replace the bare `pressed`, `released` and `toggled`. The requests are unchanged, so the
protocol stays at version 1: a running Skald from before this carries out every request, and only its answer
to these three, on Linux, is not understood by a newer `skald`. An MCP tool says whether a second call changes
nothing more, which `toggle`'s does.

**The text back.** With `--print`, the command that starts or stops a take waits for the take's text and
answers with it, and the text is not inserted: `transcription` as `skald transcribe` gives a file, the text
after the corrections, the model's text, the rules that applied and why it heard nothing, if it did; a take
that gives no text (cancelled, no microphone, a microphone that would not open, the model failing) answers
`failed` with the reason. The take otherwise runs as any: the overlay, the start sound and the end sound as
the text is ready, the corrections applied and counted, and the text kept in the history as `history_size`
says, as an inserted text is (D-79): it has arrived where it was going, so with «Ingen» nothing keeps it. The clipboard is left alone, even with «copy to clipboard» on, since that setting keeps an
inserted text there.

`start --print` waits for the take it starts, so one call takes the user's dictation: the user speaks and
ends the take with ⌃⌘X, or `skald stop` or the cap ends it, and the text is the answer. That is what an agent
asking to take dictation needs, since it cannot know when the user is done; the alternative, `--print` only
on `stop`, would leave the agent guessing when to stop. The take knows from its start that its text goes to
the command, so it is not inserted whoever ends it, and a `stop --print` that ends it gets the text too. The
overlay shows it as any hands-free take: «⌃⌘X stopper» holds, and the end carves the runes and leaves as for
any take, which never says the text was inserted, so it needed no new state; a hint saying where the text
goes was not made. A `start --print` while a take runs answers at once, with no transcription, and leaves that
take's text where it was going: the take is the user's, or another command's.

Each command that waits is given a tag. skald-input passes the tag back with the event its press made, the
loop hands the command to the take that event starts or stops, and the command travels with the take's job
to the pipeline, which gives it the text in place of inserting it. A take that ends without text tells the
command why, or lets it go, which the command reports. On Linux a `start --print` is the key's press, and the
take that arms 200 ms later carries the command. The command line waits up to ten minutes for these answers,
as it does for a transcription.

Evidence: the tests in `crates/skald-input/src/hold.rs`, `listener.rs` and `linux/listener.rs`,
`crates/skald-control/tests/cli.rs` and `mcp.rs`, and `crates/skald/src/dictation.rs`, `pipeline.rs` and
`control.rs`. Skald
was not run beside the user's own for this: a second Skald on the same Mac would hear the same keys and
insert into the same window. Changed: [design.md](design.md#recording) (Recording, Overlay, Command line),
[plan.md](plan.md) M2, packaging/skills/skald.

## D-77 — Generelt fits with five microphones; the sounds are a switch; a choice is never bold; Agenter names no agent

2026-11-30, Thomas (the window's height, one weight for every option, the sounds as a switch that brings back
its set, the models' sizes in gigabytes, Agenter not tied to Claude Code, Om without the wordmark); Claude (the height, how the file keeps the set, what the model line says, Claude Code's line kept as
an example, Om's layout). Changed by D-91: the model moves to Talemodell, and Generelt's columns are
rearranged.

**The height.** On Thomas's Mac the theme tiles at the bottom of Generelt were cut off. The settings example,
with three microphones, needed 699 pt of the window's 704; his Mac had four input devices connected, and each
microphone row takes 45 pt, so the tab needed 744. The window opens 792 pt tall, which holds Generelt with five
microphones listed (789 pt), the sounds on and Talemodell as it is (NB-Whisper downloaded, Bokfink with «Last
ned», Nordlyd), in bokmål and nynorsk, light and dark. With its title bar that is 824 pt, inside the about 840 pt
a 13-inch MacBook Air's 956 pt screen leaves under the menu bar and the Dock. It is the minimum height too, so
making the window shorter cannot cut Generelt; on a screen that leaves less, the window opens as tall as the
screen allows and that is its minimum. Agenter needs 628 pt and Om 470, measured as Generelt was: with a marker
at the end of the tab's content in the example.

**One weight.** The chosen theme tile's name, sound set, model and Skriftspråk segment were bold, so choosing one
widened it and moved the options beside it. Every option keeps the regular weight; the gold edge, the radio
mark or the segment's gold says which is chosen. The microphone in use stays bold: the list is no choice, its
rows do not move, and «brukes nå» says it as well.

**The sounds are a switch.** «Lyd når opptaket starter og slutter», with «Av» among the sets, becomes a switch
row like the other two, «Spill av lyd når opptaket starter og slutter» («Spel av lyd når opptaket startar og
sluttar»), first of the three. While it is on, the four sets stand under it inside its rule and play as they are
chosen (D-69); off hides them and plays nothing; on again brings back the set chosen before and plays it. The
file keeps D-64's keys: off is still `sound_set = "off"` with `sounds = false`, so every Skald plays nothing,
whether it reads `sound_set` or only `sounds`, and `skald config get sound_set` says `off` as the file does. The
set to bring back is kept in a new key, `last_sound_set`, written only while the sounds are off. Making `sounds`
the switch and leaving the set in `sound_set` needs no new key, but a Skald from D-64 on reads the set and not
`sounds`, so it would play what the user had turned off, and `skald config get sound_set` would no longer say
what the file says. `skald config set sound_set off` keeps the set the same way, so the switch brings back what
an agent turned off; a file without the key, as every file before this one, brings back «Systemets».

**Talemodell.** Each model's quiet line starts with its size in gigabytes, «3,1 GB» and «0,85 GB», says «lastet
ned» once it is here, and Bokfink's ends with «raskest», four to five times faster than NB-Whisper in M3 (D-73).
«Ikke lastet ned» goes, since «Last ned» beside the row says it, and the progress is in gigabytes too, «0,43 av
0,85 GB». How fast a model runs on this machine is left out: the window would need the app to time a take and
hand it over, which it does not.

**Agenter.** A skill is a format, Agent Skills with its SKILL.md, that several agents read, so the section is
«Skillen» and says it teaches an AI agent Skald's commands in that format, and still where it is installed.
«MCP-verktøy» gives `skald mcp`, the server any MCP client starts. Claude Code's `claude mcp add` line stays as a
second box under «Eksempel for Claude Code:»: it sets the server up in one paste for the agent the skill's folder
belongs to, and labelled as one example it leaves the section general. The intro says what an AI agent can do
with `skald`, the skill or the MCP tools, naming none.

**Om** drops its wordmark, which the band above already shows. «Skald 0.1.0» becomes «Versjon 0.1.0», the same in
nynorsk, centred with the licence and the source link over the line in runes, as a colophon, so the tab opens on
a shape that is meant rather than a block left at one side. Changed: [design.md](design.md#settings) (Settings,
Sounds).

D-105 opens the window 905 pt tall, so Om fits too while a release is known.

Changed by D-116: the row's line gives the size and the state; what sets a model apart is its description.

## D-76 — Numbers, dates and abbreviations stay as the model writes them

2026-11-30, Thomas.

In M3 a third of NB-Whisper's word errors on the USB microphone came from how it writes numbers: «3.12.» for «3.
desember», «20.1.2027», «pga» for «på grunn av» ([research/bokfink-bench.md](research/bokfink-bench.md)). Thomas
dictates mostly as input to AI agents, where shorter text and less of it is better, so these are not errors for
him. Skald inserts numbers, dates and abbreviations as the model writes them and rewrites none of them; a
correction in Kenningar can still change a form the user wants otherwise. Word error rates in docs/research count
them as errors; read the comparisons with that in mind. Changed: [design.md](design.md#insertion).

## D-75 — Bokfink gets Kenningar's words as terms, the most important first; its silence and tags are handled

2026-11-30, Claude, from the lead's brief for items 4 to 7 of what Skald needs in
[research/bokfink-gguf.md](research/bokfink-gguf.md) and the measurements in
[research/bokfink-kenningar.md](research/bokfink-kenningar.md).

Bokfink is given Kenningar's words and names as terms of keyword context, each word or name one term so a name of
several words stays whole, joined by spaces in the system message, as NbAiLab's card asks; the sentence is
Whisper's and is not sent, and with no words nothing is sent, since the card prefers no context when there is no
vocabulary. The terms go in reverse: Bokfink heeds the front of its list (with four keywords at the front of 60 to
199 terms all four took effect, at the end one or none), while Whisper keeps the end of its prompt, so Kenningar
keeps its one rule, the most important word last, for either model. The list is fitted to 223 tokens, the same as
Whisper's prompt, by dropping the least important words: the context would hold tens of thousands, but the card asks
for a short list, a full 223 tokens already adds 80 to 100 ms to a take, a list of 551 tokens measured no better,
and a list fitted for one model then fits the other. The token meter counts what the model in use is sent, in its
form and against its limit, and Kenningar says when the model in use gets the words alone.

Bokfink has no no-speech probability, so the level and VAD must stop a silent take before it runs; they stopped
all 40 silent and noisy takes. Without that, Bokfink writes nothing in bokmål, but «Det er.», «Ja.» or «Takk.» in
nynorsk, and given words it may write one of them. «takk» joins the known phrases, and a text that is wholly one
of the words or names the model was given counts as a known phrase too, under the same 350 ms of speech. A
configuration file keeps the known phrases it was written with, so «takk» reaches new ones only. transcribe.cpp
leaves the control tags Bokfink may write (`<laughter>`, `<inaudible>`) in its text, since its Qwen3-ASR family
ignores `keep_special_tags`; `skald-engine` takes them out. Bokfink runs the whole take in one call, so nothing of
Whisper's 30-second windows applies to it: a take of 103 s came back complete in 2.6 s. `skald bench --words`
gives both models the words as Skald does, so the two can be measured with Kenningar.

Evidence: [research/bokfink-kenningar.md](research/bokfink-kenningar.md), the tests in
`crates/skald-core/src/vocabulary.rs`, `silence.rs` and `silence_gate.rs`, `crates/skald-engine/src/text.rs`, and
the Bokfink tests in `crates/skald-engine/tests/model.rs`. Changed: [design.md](design.md#vocabulary-and-corrections)
and [Silence](design.md#silence), [plan.md](plan.md) M3, [research/bokfink-gguf.md](research/bokfink-gguf.md), the
default known phrases, packaging/skills/skald.

## D-74 — Bokfink can be chosen as a beta, and a model chosen while Skald runs loads without a restart

2026-11-30, the lead's brief, from Thomas's decision in D-73 to offer Bokfink as a beta beside NB-Whisper, the
default; Claude (how a model is chosen, downloaded and switched to).

**The file.** The Q8_0 GGUF is `nb-asr-bokfink02-Q8_0.gguf` in
[icebit-app/nb-asr-bokfink02-gguf](https://huggingface.co/icebit-app/nb-asr-bokfink02-gguf), pinned at commit
`4fa57900dfb7cfd5139a7241ec990fcb89d569fa`: 850 423 648 bytes, SHA-256
`b074bc30068368f6aece078d75c01efc306fbc4a6702bfc2762e4d98694e907e`, Apache-2.0, converted from NbAiLab's weights at
revision `71292119b4505ab54c8a48a0ffcd2784b25f1c71` (docs/research/bokfink-gguf.md); the account is `icebit-app`,
not the `icebit-no` D-73 names. Hugging Face answers the pinned URL with that commit, size and hash, and the file
was fetched through it in two runs with a resume, checked, and found the same as the one M3 measured. The credit
stays the NB-ASR project's and the model card NbAiLab's; where the file comes from is named where the interface
says where a model comes from: in Om, as «Filen:» under the card, for a model whose file is not in its card's
repository, and in the first run's line on what the file is checked against, for every model.
`THIRD-PARTY-NOTICES` says how the file was made and that it is not the National Library's release.

**Choosing.** In Generelt a downloaded model is chosen at once. One that is not downloaded offers its download,
«Last ned og bruk», and the model in use stays chosen until that download is checked; then the configuration
names the new one. Writing the configuration at the click would leave it naming a model that may never arrive,
and the next start would open the first run asking for it, which has no way back to the other model. For the same
reason `skald model use` still refuses a model that is not downloaded; `skald model list` marks the beta.

**Switching.** Skald loads the configuration's model whoever changed it, the settings window, `skald model use`
or the file, once it is downloaded and checked; a file of the pinned size never checked is checked first, on the
pipeline's thread, so no key waits for it. That thread drops the model in use and then loads the new one, so the
two are never in memory together: on an M4 Pro the process went from 3160 MB with NB-Whisper to 467 MB with Bokfink
(216 ms to load), and back. The load takes its turn among the takes: a take that ended before is transcribed by
the model before, one that ends after waits for the new one, and the terminal says so («Opptaket venter til
NB-ASR Bokfink er lastet.»). The running Skald asks for the model as it writes the change, before it answers, so
`skald transcribe` sent right after `skald model use` waits for the new model rather than slipping in ahead of the
loop's next look at the file, which it did in the first try. The settings window says «Lastes inn …» on the chosen
row meanwhile, and Kenningar's meter counts again with the new model's tokenizer once it has loaded. The overlay
says nothing of a switch: a take waiting for it carves a little longer. A model named in the file that is not
downloaded leaves the one in use, said once, and is loaded when its file arrives. A model that will not load
brings the one before back, and the configuration names that one again, so the window shows what runs and the
next start does not fail.

**First run.** The window opens on «Talemodell» for the chosen model whenever it is missing at start, Bokfink as
well as NB-Whisper; only the line on where the file comes from is new. Evidence: the tests in
`crates/skald/src/pipeline.rs` (the worker loads in its turn, drops first, goes back), `app.rs`, `control.rs`,
`crates/skald-settings/src/general.rs` and `crates/skald-models/src/registry.rs`; and a Skald run in a scratch
folder that switched both ways through the file and the socket, fell back from a broken file, waited for a missing
one and loaded it the moment it arrived. Changed: [design.md](design.md#settings) (Settings, First run, Command
line), [plan.md](plan.md) M3 and Waiting on Thomas.

Changed by D-117: a model not downloaded cannot be chosen in the settings window; it is downloaded first, and
«Last ned og bruk» is gone.

## D-73 — A second of audio around the speech; no filters, no beam search

2026-11-30, the lead, from the measurements Thomas asked for in D-71.

M3 measured Thomas's nynorsk test set (D-72) in [research/measurements.md](research/measurements.md),
[research/beam-search.md](research/beam-search.md) and [research/bokfink-bench.md](research/bokfink-bench.md). No
configuration made a single spacing error, at any distance; the errors at 1 m are misheard words. Keeping more of
the audio around the speech helped on every microphone (13.6 % to 12.8 % word errors with the silence not cut), so
Skald cuts the silence with a margin of 1000 ms instead of 500 ms: on these takes that gives exactly what not
cutting gives, and a long pause before or after the speech, where Whisper is likeliest to write what was not said,
is still cut. Beam 5 through whisper.cpp removes 20 errors with the 500 ms cut but 4 with the silence kept, so the
margin gets almost all of it at no cost, and beam search is not built into transcribe.cpp; D-71's condition is not
met. RNNoise made it worse everywhere (six points at 1 m); the 80 Hz high-pass and level normalisation moved the
rate by less than a point and not the same way on every microphone, and together on top of the kept silence did
not beat it alone. All three stay out. Bokfink beat NB-Whisper on every microphone and is four to five times
faster; Thomas decided that NB-Whisper stays the default until Bokfink is given Kenningar's words and both are
measured with them, and that the converted Bokfink is published on Hugging Face under his `icebit-no` account.
Changed: [design.md](design.md#audio-in), [plan.md](plan.md) M3 and Waiting on Thomas.

## D-72 — The test set in nynorsk; one folder holds one written standard

2026-11-29, Thomas (a nynorsk version of the test set); Claude (the sentences, how a folder records its
standard, and refusing to mix the two in one folder).

Thomas dictates with Skriftspråk set to nynorsk and speaks close to it, so reading the bokmål set would measure
something he never does. `research/test-set/sentences-nn.txt` holds the same 60 sentences in nynorsk, line for
line, and keeps what each one provokes; where a trap exists only in bokmål, the line has another of the same
kind. The sentences avoid forms nynorsk allows two ways, checked against Nynorskordboka, and the two left
(«så», and «prosent» after a number) are named in [the test set's README](../research/test-set/README.md).

`skald bench record --nynorsk` reads them, as `--sentences` reads a file, and before the first take writes
`language = "nynorsk"` at the top of the folder's `manifest.toml`, above the tables, where a line belongs to
none. `skald bench` transcribes a folder whose manifest says so to nynorsk without being told; without the line
a folder is bokmål, as before, and `--nynorsk` still transcribes any folder to nynorsk.

Bokmål and nynorsk takes in one folder are refused, not reported apart: `record` says plainly that the folder
holds the other standard and to record into another. A run transcribes every take to one standard, a take is
named by its microphone and number alone, so `usb-07` in both would be the same file, and M3 compares
configurations within a set, not one set against the other. Evidence: the tests in
`crates/skald-bench/src/record/folder.rs`, `record/mod.rs` and `set.rs`. Changed: [plan.md](plan.md) M3,
[research/test-set/README.md](../research/test-set/README.md).

## D-71 — Greedy decoding until M3 measures beam search

2026-11-29, Thomas.

D-16 gave Skald beam search 5 from the start, but transcribe.cpp decodes Whisper greedily only, and the engine
check ([engine-check.md](research/engine-check.md#beam-search-three-ways-and-the-one-recommended)) found that
beam 5 wrote the same text as greedy on 20 clean clips and changed 5 of 20 noisy ones, three for the better, at
about 13 % more time. Thomas sees no spacing errors with a good USB microphone within half a metre; they came
with the Mac's own microphone about a metre away and unclear speech. So Skald decodes greedily, and M3 compares
greedy and beam 5 on his own recordings (the beam column from whisper.cpp, which writes the same text greedily).
If beam 5 helps there, it goes into transcribe.cpp's Whisper decoder as a pull request upstream (option a), not
through a second engine. The test set's distance run moves to about a metre, where the errors were seen.
Changed: [plan.md](plan.md) M1b and M3, [design.md](design.md#audio-in),
[research/test-set/README.md](../research/test-set/README.md).

## D-70 — Om drops the promise box; Agenter shows how to set up `skald`, the skill and MCP

2026-11-29, Thomas (the box gone, Om's layout, a tab for the command line and agents and what it holds); the
lead (the name «Agenter» with ᛅ, the window's width); Claude (how `skald` is found and which line puts it on
the PATH). D-77 takes the wordmark out of Om and makes Agenter name no agent but in Claude Code's example.

Om no longer shows the box «Ingenting sendes fra maskinen» with «Nettet brukes bare til …». The wordmark stays
at the left, and «Skald» with the version, the licence and the source link moves to the right edge, where the
box stood. The rule stands in CLAUDE.md, and the reason macOS shows when it asks for the microphone still says
it.

A new tab before Om shows what `skald` and the Claude skill let the user and an agent do, and how to set up
`skald` on the PATH, the skill and the MCP tools, each command with «Kopier». The brief named it «Kommandolinje»
if that fitted the band; it needs about 150 pt there, and the band had 98 pt free at 680 pt, so it is
«Agenter», which needs about 100. Its rune is ᛅ, the overlay's rune for its first letter, as ᚴ and ᚼ are for
Generelt and Historikk, and unlike every other tab's. The window opens at 720 × 704 pt, the size D-69 gives it
so Generelt fits, which holds Agenter without scrolling too, and is at least 680 pt wide rather than 560: the
wordmark and five tabs took 680 pt while the vocabulary tab was «Skaldens ord», about 657 with «Kenningar»
(D-67), and at 560 the last two tabs were cut off and could not be clicked (Om was already cut at 560
before). Each command stands on one line in its box; one too long for it, as a link to a
program deep in the home folder, is cut in the middle on screen, and «Kopier» copies all of it.

An app started from the Dock, Finder or at login on macOS runs with a PATH of only /usr/bin, /bin, /usr/sbin and
/sbin, so the tab looks for `skald` there and also in the folders every terminal on macOS has: those
/etc/paths and /etc/paths.d list, which path_helper reads, and Homebrew's. On macOS and Linux it looks in
`~/.local/bin` and `~/bin` too, which a shell's profile puts on the PATH when they are used. Asking the user's
shell for its PATH was left out: that runs the user's shell profile from inside Skald, which can hang, and on
macOS can make the system ask whether Skald may open the folders the profile touches.

When `skald` is not found, the line depends on how this Skald was installed. Homebrew's cask, skald-bin and the
Linux tarball put it on the PATH, so the tab normally just shows where. The program inside Skald.app, from the
release's zip, and one built from the source are linked, not copied, so the command stays the same build as
the app (packaging/macos/README.md): into `~/.local/bin` when that is on the PATH Skald runs with, and else
into /usr/local/bin with `sudo`, which every terminal's PATH holds on macOS (/etc/paths) and Linux with no change
to a shell profile; `~/.local/bin` is not on macOS's PATH unless a profile adds it. Scoop makes its shim again
with `scoop reset skald`. Any other copy on Windows, winget's or a zip unpacked by hand, adds its folder to the
user's own Path with one line of PowerShell.

«Installer skillen» does what `skald skill install` does, through skald-control's skill module, whose `dir` and
`install` are now public with a new `installed`, which reads what the folder holds: nothing, this version's
skill, another version's (which an install replaces) or another skill (which it leaves alone). The window does
this itself, as it puts text on the clipboard and opens links, so the app hands it nothing new; skald-settings
now depends on skald-control, which brings no crate the app lacks. Nothing on the tab is a setting: an agent
already does all of it through `skald`, so the configuration is unchanged. Changed:
[design.md](design.md#settings) (Settings, Command line).

## D-69 — Generelt fits without scrolling; the themes are tiles, a chosen sound set plays, Lur goes

2026-11-29, Thomas (Lur out, the radio button playing in place of «Spill av», tiles for the themes in their
order, no scrolling); Claude (the layout and the window's height, `lur` read by D-19, the arrow keys, a newer
preview taking over). D-77 opens the window 792 pt tall, takes the bold off the chosen tile's name and makes
the sounds a switch with the sets under it. D-94 lets Generelt scroll when it is taller than the window all the
same.

Thomas tried Skald and asked for four things in Generelt. **Lur** is gone from the sets: its files, its voice
in `scripts/sounds/sounds.py`, the value `lur` and the help that lists it. A file that still says `lur` is read
by D-19 like a set from a newer Skald: kept as written, so an older Skald that has Lur still plays it, while
this one plays the system's sounds, as `sounds` is true, and the settings window shows «Systemets» chosen with
«Satt til «lur», som denne versjonen ikke kjenner.» under it. Choosing a set writes it in place. Reading `lur`
as another of Skald's sets would choose for the user, and an older Skald would then lose the word.
`skald config set sound_set lur` is refused, as any word it does not know.

**Choosing a set plays it**, its start and then its end, so the radio button is the preview and «Spill av» is
gone. It plays only when the choice changes, by mouse or keyboard, and «Av» plays nothing. The arrow keys can
walk through the sets faster than a preview lasts, so a set chosen while another's preview waits for its end
takes over, «Av» too, and the earlier end is not played.

**Generelt fits the window** as it opens, in light and dark mode: it needed about 760 pt in a window 520 pt
tall. The hold key, Skriftspråk and the microphones stand on the left, the talemodell, the sound set and the
two switches on the right, and «Overleggets utseende» runs across the window under both. The sound sets stand
side by side in two lines instead of one under the other, and the line under Usynlig goes, since its tile shows
that nothing is drawn. The window opens 704 pt tall, from 520, and 720 pt wide as D-70 sets it; with its title
bar that is 736 pt, inside the about 800 pt a 13-inch MacBook Air's 1440 × 900 screen leaves under the menu
bar and the Dock.

**The themes are tiles**, in the order Usynlig, Runepinne (standard), Smidd jern, System (the names of D-68).
Each tile has the pill drawn by skald-overlay's own code and the name under it; Usynlig's is an empty frame. Two
tiles stand to a row: a pill 140 pt wide is 19 pt tall, too small to read its runes, and 260 pt gives 35 pt.
The chosen tile has a gold edge and its name in bold. gpui-kit's headless radio takes a click, Space and Enter
but not the arrows, so the window adds them: an arrow moves the choice and the focus to the next option or the
previous, round from the last, and Tab stops only at the chosen option, so a group is one stop. The sound sets
behave the same way. VoiceOver reads each group as a radio group named by its heading, and each option by its
name. Changed: [design.md](design.md#settings) (Settings, Sounds, Command line), packaging/skills/skald.

## D-68 — Kjedelig is called System and Gjennomsiktig Usynlig; System carves in gold; each theme has a preview

2026-11-29, Thomas (the names, the gold and the preview); Claude for the gold on a light panel, the moment
the preview shows and what stands in for System's material there.

Thomas tried Skald and asked for two of the overlay's themes to be renamed: Kjedelig is called System and
Gjennomsiktig Usynlig, which nynorsk calls Usynleg once the interface follows Skriftspråk (D-66). The
configuration writes `system` and `usynlig`. The old words `kjedelig` and `gjennomsiktig`, and `usynleg`, are
read as the same themes, in the file and by `skald config set overlay_theme`; the file holds the new word the
next time a setting changes and it is written, since it is never written for nothing (D-19). An older Skald
reads `system` and `usynlig` as a theme it does not know and draws Runepinne, keeping the word as written
(D-19). Usynlig behaves as D-65 says.

System carved in the system's accent colour, so on macOS the bars behind the chisel turned blue, the one
colour in the pill that was not Skald's. It now carves in the Viking themes' gold: the chisel line and the
bars it has passed are the identity's `#f0c674` on the dark panel, as in Smidd jern. On the light panel that
gold stands at 1.4:1 and can hardly be seen, so there it is `#8a6417`, the gold the settings window draws a
line or a dot in on its light ground, at 4.7:1. Everything else in System stays the system's: its material,
type and label colours. Nothing else drew the accent colour, so the overlay no longer reads it on macOS,
Windows or Linux; the Settings portal is still asked about reduced motion.

The settings window shows each theme as a small picture of the pill. skald-overlay's `ThemePreview` draws a
still miniature with the overlay's own drawing code at a smaller scale, so what the settings window shows is
what the overlay looks like. It shows the moment just after the text has arrived, with the chisel halfway:
runes cut behind it, the bars still to come in front of it, and «rister …». That is where the themes differ
most: the plate, the cut, the chisel and the gold. The take is a fixed sample and the runes spell «Du snakker,
skalden skriver». System's material is the system's blur behind the overlay's own window and cannot be drawn
inside another window, so the preview flattens it to one colour per appearance under the same tint, rim and
edge. Usynlig has no pill to show. Changed: [design.md](design.md#overlay) (Overlay), [plan.md](plan.md) M2.

System's look is called Rund, and System is each system's own, carving in its accent on Omarchy: D-87.
On macOS too System carves in the accent colour: [[#D-93]].

## D-67 — The vocabulary is called «Kenningar»

2026-11-29, Thomas; the tab's rune and the wording around the name by Claude. Changed by D-91: the tab is
Talemodell, Kenningar a heading in it, and the menu entry is gone.

The sentence and the words and names sent to the model before each take are called «Kenningar», after the
skalds' kennings, wherever a user or an agent reads it, in place of «Skaldens ord» (D-63): the settings tab, the
menu entry «Kenningar …», the command line's help and messages, the MCP tools' titles and descriptions, the
Claude skill, the Windows README and the token count in the verbose log. The word is the same in bokmål and
nynorsk, so it needs no second form. It takes the place of «Skaldens ord» among the few Viking words D-13
allows. Norwegian verbs do not change with number, so most sentences keep their shape with the plural name:
«står allerede i Kenningar», «Ta et ord ut av Kenningar». Historikk's button reads «Legg til "merget" i
Kenningar», and English text says «the sentence at the start of Kenningar» rather than give the name a
pronoun.

The tab keeps ᛋ. Kenningar's own first rune, ᚴ, already marks Generelt, since g and k share it in the overlay's
table, and two tabs with one rune would not tell them apart. ᛋ opens «skald», and kennings are the skalds'
craft, so it still belongs to the tab. As with D-63, the command stays `skald vocab`, the MCP tools stay `vocab_*` and the
configuration keeps `[vocabulary]`; the settings example opens the tab with `--tab kenningar`. Changed:
[design.md](design.md#vocabulary-and-corrections), CLAUDE.md, [plan.md](plan.md), packaging/skills/skald and
packaging/windows/README.txt.

## D-66 — The app's words follow Skriftspråk: nynorsk when the text is nynorsk

2026-11-29, Thomas; the scope and the mechanism set by the lead's brief; the nynorsk words by Claude, after
the site's and checked against Nynorskordboka.

Skald wrote nynorsk but spoke bokmål, so a user who had chosen nynorsk for the text read «navn» and «ikke»
everywhere else. The one choice, `language` in the configuration («Skriftspråk»), now sets both: the settings
window, the first-run window, the menu (in the menu bar, the notification area on Windows, Waybar on Linux)
and the overlay are in nynorsk when it is nynorsk, and in bokmål otherwise. There is still no third language
(D-6). Changed in the settings window, the menu or with `skald config set language`, it redraws the open
windows and the menu at once, and the overlay draws its words in it from its next frame. This pull request
turns the first-run window, the menu and the overlay; the settings window follows in one of its own, once the
texts the other pull requests of this round change in it have settled.

Some words stay bokmål. The terminal's lines (`skald --terminal`), the command line's and the MCP tools'
output and the Claude skill are read in terminals and by agents, not in the app, and an agent's commands and
answers stay the same whatever the user chose. Info.plist's reason for the microphone is read by macOS before
Skald runs, so it cannot follow a setting. When the first-run window says why the dictation loop stopped, it
shows the terminal's line for it as it is. macOS's own settings, «Systeminnstillinger», «Personvern og
sikkerhet», «Tilgjengelighet», are named as macOS names them, which is bokmål, in nynorsk text too.

Every text a window, the menu or the overlay shows is written as a pair where it is used, with skald-core's
`Language::pick`: `language.pick("Innstillinger …", "Innstillingar …")`. A text built from parts picks whole
sentences with the parts set in, since word order and endings differ. No i18n crate and no catalogue read at
run time: a missing nynorsk form shows as half a pair in review, and nothing more is loaded or shipped. The
first-run window words the test dictation's failures itself from what the app found, rather than showing the
terminal's line, so they follow its language. The models' credits gain a nynorsk form in skald-models.

The nynorsk is standard modern nynorsk with the site's word choices: namn, ikkje, berre, høyrde, opptak,
innstillingar, tilgangar, rettingar. «Sett inn» replaces «satt inn», «høgre ⌘» «høyre ⌘» (in nynorsk «høyre»
is to hear), «Hald» and «slepp» «Hold» and «slipp», «kjenner att» «gjenkjenner», which nynorsk does not have,
and «vindauge» «vindu». «Rister» stays, since Nynorskordboka has both «ristar» and «rister». Names stay as they
are (Runepinne, Smidd jern, System, Kenningar, Sagaen), except «Usynlig», which is «Usynleg»; skald-core's
`OverlayTheme::label_in` names the themes for the settings window and the overlay's previews, which carve the
site's tagline in the interface's language. Changed:
CLAUDE.md, [design.md](design.md), [plan.md](plan.md).

The settings window followed in a pull request of its own. «Systemets» is «Frå systemet» in nynorsk, which
does not put an s-genitive on a word like «systemet», and «Overleggets utseende» is «Utsjånaden på
overlegget», the site's phrase. The tabs are Generelt, Kenningar, Historikk, Agentar and Om. A message the
window wrote in the other language, as a word refused, is cleared when the language changes. When Agenter cannot
read Claude Code's skills folder or install the skill, it shows skald-control's reason as the command line words
it, in bokmål. The tests check every text a tab shows in nynorsk against a list of bokmål words, kept in
skald-core behind the feature `test-support` for the crates that draw the app's words.

## D-65 — The overlay leaves once the text is inserted; Gjennomsiktig shows nothing

2026-11-28, Thomas; keeping the rune row's stand and drawing the choice as radio buttons by Claude, both
settled by the lead in review, who also gave the line under Gjennomsiktig. D-69 draws the themes as tiles in
place of the radio buttons and drops the line under Gjennomsiktig.

Satt inn showed a gold tick and the start of the text for about 1.5 s after the carving, while the text was
already being inserted at the cursor, where the user is looking. Once the text is inserted Skald is done, so
the pill leaves then. The row of runes still stands 0.4 s after the chisel's run-out before the pill fades: the
runes only show once the text has arrived, so without the stand they would be seen only through the 150 ms
run-out and the fade. The pill takes no focus and lets clicks through, so the stand costs the user nothing,
and the pill is gone about 0.7 s after the text arrives instead of 2.2 s. Every theme keeps the same timing. A
text that arrives with no carving on screen shows nothing. Nothing in the app or the first run waited on Satt
inn; the first-run window's «Satt inn.» under its test field is the window's own word and stays.

Gjennomsiktig, a fourth choice under «Overleggets utseende», shows nothing at all; the sounds and the menu bar
item's dots still tell the state. The configuration writes it `gjennomsiktig`, which `skald config set
overlay_theme` takes; an older Skald keeps the word as written and draws its default (D-19). While it is
chosen skald-overlay keeps the pill hidden, so its window never opens; choosing it closes a window on screen
at once, and another theme shows from the next take on. Four themes do not fit a row of segments in the
settings window's column, where three already take 304 of its 307 pt, so the themes are radio buttons one
under the other, gpui-kit's headless radio in the window's look. Under Gjennomsiktig a quiet line says what it
means: «Ingenting vises på skjermen. Lyden og prikken i menylinjen viser hva Skald gjør.», naming the
notification area («systemfeltet») on Windows and the panel on Linux. Changed: [design.md](design.md#overlay)
(Overlay, Settings).

Gjennomsiktig is called Usynlig, and written `usynlig`: D-68.

## D-64 — Sound sets to choose between: Skald's own four, the system's, or none

2026-11-28, Thomas (the sets and what each sounds like); the lead in review (the muted sound for «Hørte
ingenting» alone, Windows' «Systemets», `sound_set` before `sounds`); Claude (the files, the key and the
players). D-69 removes Lur and plays a set as it is chosen in place of «Spill av». D-77 makes off a switch and
keeps the set chosen before it in `last_sound_set`.

The system's Tink and Pop say nothing of Skald, and the overlay and the settings window already carry the
Viking identity. Skald now has four sets of its own, Runepinne, Smidd jern, Lur and Tromme, beside
«Systemets», which plays what Skald played before and stays the default, and «Av». Each of Skald's sets has a
third, muted sound for «Hørte ingenting»: the start sound has promised a take, and without an end the user
cannot tell a take heard as silence from a slow one. A take cancelled by another key plays nothing more: a
right-⌘ shortcut held a moment past 200 ms is common, and a second sound after each would be noise.
«Systemets» keeps its two sounds, since the systems have no muted one to match. In the settings window the
set is a choice of six with «Spill av», which plays the chosen set's start and, half a second later, its end.

The sounds are synthesized by `scripts/sounds/sounds.py` from sines, damped resonators and a seeded noise
generator, with Python's standard library alone, so they render to the same bytes each time; CI renders them
twice and compares both runs with the files in `assets/sounds`. They are Skald's own work under its MIT licence,
so THIRD-PARTY-NOTICES has nothing to add. Loudness is set as the loudest 50 ms through BS.1770's
K-weighting: the start at -22 LUFS, a little under Tink's -18.7, the end at -24, near Pop's -25.4, and the
muted sound at -30, with no peak above -9 dBFS, a fade over the first millisecond and the last 30 ms, the start
under 200 ms and the end under 400 ms.

The configuration names the set in a new key, `sound_set`, rather than changing the type of `sounds` (D-19).
`sound_set` decides; a file without it, as an older Skald wrote, has «Systemets», or «Av» where `sounds` is
false. `sounds` is still written, false only for «Av», so an older Skald honours off; a set this version does not
know is kept as written and plays as `sounds` says. `skald config` takes `sound_set` in place of `sounds`, and
names `sound_set` when asked for `sounds`.

One player plays every set on a thread of its own, as D-29 asks. macOS's afplay and Linux's pw-play and paplay
read files, so Skald writes its own sounds into its runtime folder, `$XDG_RUNTIME_DIR/skald/sounds` on Linux
and Application Support on macOS, and rewrites one that differs from the binary's. Windows plays them from the
binary's memory with winmm's PlaySoundW. Windows had no sounds before, since it has no afplay; its «Systemets» is
«Speech On» and «Speech Off» from Windows' Media folder, the sounds it gives speech input, and silent where
they are missing. Changed: [design.md](design.md#sounds), [design.md](design.md#recording),
[design.md](design.md#settings), [design.md](design.md#command-line), packaging/skills/skald, packaging/linux,
packaging/arch.

## D-63 — The vocabulary is called «Skaldens ord»

2026-11-28, Thomas.

The sentence and the words and names sent to the model before each take are called «Skaldens ord» wherever a
user or an agent reads it, in place of «Ordskatt»: the settings tab, the menu entry «Skaldens ord …», the
command line's help and messages, the MCP tools' titles and descriptions, the Claude skill, and the token count
in the verbose log. Thomas chose it over «Mine ord», «Ordbank» and «Ord og navn». It is still one of the few
Viking words D-13 allows (design.md, Identity). The command stays `skald vocab`, the MCP tools stay `vocab_*`
and the configuration keeps `[vocabulary]`, so scripts, agents and files written before go on working. The
settings window's tab follows in a pull request of its own, after the window's new look (D-62). Changed:
[design.md](design.md#vocabulary-and-corrections), CLAUDE.md, [plan.md](plan.md), packaging/skills/skald and
packaging/windows/README.txt.

«Skaldens ord» is called «Kenningar»: D-67.

## D-62 — The settings window takes the site's linocut look

2026-11-28, Thomas.

The first settings window, in the system's UI font and plain controls (D-33), read as too plain beside the overlay
and the site. Three directions were sketched: Linosnitt (the site's flat print with Eczar headings and rune
echoes), Runepinne (tabs cut in the overlay's oak stick) and Smidd jern (a riveted iron rail, dark only). Thomas
chose Linosnitt. It applies to the settings window and the first-run window on every system, in light and dark
mode; the overlay keeps its own themes (D-24). Labels stay plain (CLAUDE.md). Changed:
[design.md](design.md#settings).

On Omarchy the two windows take the current theme's colours: D-86.

## D-61 — The hold key is any modifier alone, fn or a function key, chosen by pressing it

2026-11-28, Claude; Thomas's wish, the keys and the warnings set by the lead's brief.

Right ⌘ suits most Macs, but not every keyboard and hand. The hold key can be a modifier alone, by side (⌘,
Control, ⇧ and ⌥ on a Mac; the Windows or Super key, Ctrl, Shift and Alt on a PC), fn on a Mac, or a function
key from F1 to F19. Letters, digits and other keys that type are left out, since holding one would type it.
The arming rules hold for every key: 200 ms, any other key cancels, the watchdog.

The settings window takes the key by having the user press it: the key listener, which tells the sides apart
by each event's key code as #64 does, reports the next modifier pressed and let go alone, or the next function
key, and starts no take meanwhile. The window warns, without refusing, for right ⌥, which Norwegian text needs
for @, brackets, braces and |, for left ⌘, left Control and left ⇧, which shortcuts and typing use, so a
pause on one starts a take that the next key cancels, and for fn, whose Globe key also does what macOS's
keyboard settings give it unless that is set to «Gjør ingenting». A function key held is kept from the app in front, as
the hands-free chord is, since F5 in a browser reloads; a function key has no modifier flag, so its own events
say whether it is down, and a release they miss ends at the cap.

The configuration keeps the key's words, `right-command` and `right-control` as before and `right-shift`,
`left-option`, `fn`, `f13` and the rest for the new keys; a name this version does not know is kept as written
(D-19). On Linux the desktop's key binding holds the key, so the field shows the Hyprland lines for the key set,
and `skald config set hold_key` names it for the hint and the menu. Changed: [design.md](design.md#recording),
[design.md](design.md#settings), packaging/linux/README.md, packaging/skills/skald/commands.md.
On Omarchy the field shows the key's line in Omarchy's Lua: D-84.

## D-59 — A release waits for one approval, and its secrets are in an environment that only `v` tags reach

2026-11-28, Claude; the two environments, the one approval and the tag ruleset set by the lead's brief, in answer
to the questions on #58; the maintainer's address set by Thomas.

Skald's repository is public and takes pull requests. A repository secret can be read by a workflow run on any
branch, and a pull request can change the workflow, so the release's secrets are not repository secrets. They
are secrets of the GitHub environment `release-keys`, which admits only runs started by a `v*` tag and has no
reviewer. The tag ruleset «Release tags» lets only the repository's admins create, move or delete a `v*` tag. A
secret is therefore read only by a run that an admin started from a tag. `macos-sign` and `publish`, the jobs
that read secrets, name `release-keys`.

Every release waits for Thomas's approval once, before anything is built. The job `approval` names the
environment `release`, which has him as its required reviewer, admits only `v*` tags and holds no secret, and
every other job of a release comes after it. The approval is kept apart from the secrets. A reviewer on
`release-keys` would ask once for every job that names it: `macos-sign` and each of the three `publish` jobs.

A dry run names neither environment. GitHub's documentation does not say what an empty environment name does,
so the dry run does not get past the approval through an expression that names `release` on a tag and nothing
otherwise. Instead `approval` is a job of its own that a dry run skips. For the same reason the dry run's
rehearsal of the signing is a job of its own, `macos-rehearse`, beside `macos-sign`, and `macos-cask` runs the
signed `skald` and writes the cask from whichever of the two ran. GitHub skips every job after a skipped one
unless the job's condition says otherwise, so each job names the jobs it needs to have succeeded. The Mac's
secrets are required in `macos-sign`, the first job that can read them. A release that lacks one stops after the
builds, before anything is signed or published.

skald-bin's PKGBUILD names `icebit <skald@icebit.no>` as its maintainer, an address that Cloudflare Email Routing
forwards to Thomas. Changed: [plan.md](plan.md) M6; the steps for Thomas are in `packaging/RELEASING.md`.

## D-58 — A tag releases to GitHub, the tap, the bucket and the AUR; the Mac bundle is signed apart from its build

2026-11-28, Claude; GitHub's own runners, the secrets from 1Password and winget by hand set by the lead's brief.

`.github/workflows/release.yml` releases on an annotated tag `vX.Y.Z` that matches the workspace's version, and
the tag's annotation is the release's notes, which «Sagaen» on the site reads (design.md, Site). The downloads
are the GitHub release's files: the notarized `Skald-X.Y.Z.zip`, the Windows zip with its `.sha256` for Scoop's
`autoupdate`, the Linux tarball, and `SHA256SUMS`. The cask, the Scoop manifest and skald-bin name those files and
their checksums, so the release is made as a draft, published once every file is on it, and read back before any
of them is committed. Every job runs on GitHub's own runners, since the repository is public.

The Mac bundle is built in one job, signed ad hoc and with no secret in reach of the dependencies' build scripts,
and signed with the Developer ID in another, which never runs cargo, on a runner of its own. `packaging/macos/sign.sh`
imports the certificate into a keychain made for the run and deleted however it ends; `notarize.sh` notarizes,
staples and packs. The five Apple secrets hold the team's certificate and App Store Connect key, since every
release is signed by team `Q4LJS2JYGD` (D-34); a release stops before it builds when one is missing, its
certificate is another team's, or it has expired.

The cask goes to `icebit-no/homebrew-tap` and the manifest to `icebit-no/scoop-bucket` (D-14), each committed
with a deploy key that reaches that one repository, and skald-bin to the AUR with an SSH key of its own; each is
skipped with a notice while its key is not set, so the first release need not wait on all three. The PKGBUILD
goes only after skald-bin has been built, installed and run from the tarball in an Arch container. winget-pkgs
takes pull requests from a person's account, so its manifests are kept as the run's artifact for Thomas to send.
A pre-release tag (`v0.2.0-rc.1`) becomes a GitHub pre-release and goes nowhere else, since pacman takes no
hyphen in a version and the tap and the bucket have no channel for one; a version older than one released is not
marked latest and goes nowhere else either, so no user is moved back.

A dry run, by hand or on a pull request that changes the packaging, builds and packs all of it, rehearses the
signing with a self-signed identity made on the runner, and keeps the files as artifacts, so the pipeline is tried
before a tag. Changed: [plan.md](plan.md) M6; the steps for Thomas are in `packaging/RELEASING.md`.

D-59 puts one approval before every release and keeps the secrets in an environment that only `v` tags reach.

## D-57 — THIRD-PARTY-NOTICES is written from Cargo.lock and checked in CI

2026-11-28, Claude; a script of Python's standard library, checked in CI, set by the lead's brief; what is left
out and the MPL crate settled by the lead in review.

`THIRD-PARTY-NOTICES` credits what Skald's program carries and what it downloads: the National Library's models,
with the attribution their cards give and the note that Skald downloads them and does not redistribute them;
transcribe.cpp with ggml, the code it takes from whisper.cpp and llama.cpp, miniz, the code ggml carries from
llamafile and YaRN, and on Windows and Linux the Khronos Group's Vulkan and SPIR-V headers its Vulkan backend is
compiled with; Silero VAD; Alegreya Sans with the font licence; and every Rust crate compiled into `skald` for
`aarch64-apple-darwin`, `x86_64-pc-windows-msvc` and `x86_64-unknown-linux-gnu`. Those are the normal
dependencies of `skald` that `cargo metadata` resolves for each target.

`scripts/notices/notices.py` writes the file and the notices workflow fails when it is out of date. A crate's
licence text comes from its package, or from its repository's root for a crate taken from git. Where a crate
offers a choice, Skald takes MIT, then Apache 2.0, then the others, preferring one whose text the package ships;
for a crate that ships none, the Apache 2.0 text kept beside the script, which needs no copyright line, before
the MIT one. Texts in the standard wording of MIT and Apache 2.0 are printed once, with each crate's copyright
lines listed beside it; any other text is printed as the crate ships it, once for the crates that ship it alike.
Public-domain dedications are listed without a text. The script fails on a crate offered only under a copyleft
licence, on a licence it can take no text for, on a model in `skald-models`' registry or a font or model file in
the repository it does not credit, and on a copyright line copied by hand that its source no longer has. The
macOS bundle carries `LICENSE` and the notices in `Contents/Resources`, and the Windows zip as `.txt` files
(D-51).

Decided by the lead: build dependencies, procedural macros and test-only crates are left out, since they run
while Skald is built and are not part of the program. `option-ext`, which `dirs` brings in on macOS and Linux,
is under the MPL 2.0 and is accepted: its copyleft covers its own files, which Skald does not change, and its
source stays on crates.io; its text is in the notices. Changed: [plan.md](plan.md) M6.

## D-56 — The tray menu gives the focus back; the overlay lets clicks through without an opacity

2026-11-28, Claude; both risks found by the lead in review.

The tray menu needs Skald's hidden window in front, or it would not close when the user clicks elsewhere
(D-48), and the hidden window kept the focus after a choice, so the next take's paste went nowhere. Before the
menu opens Skald notes the window to return to: the one in front, or, when the click on the icon put the
taskbar in front, the app window highest in the z-order, as Alt+Tab would list it. After the menu, if the
hidden window is still in front, that window gets the focus back; a click elsewhere, or a choice that opens one
of Skald's windows, has put another window in front, which keeps it.

The overlay is drawn by GPUI through DirectComposition, not into a bitmap Windows keeps for the window. D-49 had
the overlay make the window layered and set its opacity to whole; a layered window's opacity has Windows draw a
layered bitmap the window does not have, which could leave the pill black or empty. The overlay keeps the
layered and mouse-transparent styles, which are what make Windows pass a click to the window below, and sets
no opacity, as Electron makes its windows ignore the mouse. GPUI has no option of its own for it, and the
mouse-transparent style alone does not pass clicks through a top-level window. CI builds and tests this but
has no display to show the pill or a click on it; Thomas's machine does.

## D-55 — The overlay's recording hint names the hold key in use

2026-11-28, Claude; the words settled by the lead.

The pill's hint while a take records names the key the user holds, as the menu, the first-run window and the
terminal already do: «slipp ⌘» with ⌘ drawn for right ⌘, and «slipp Ctrl» in words for right Control, on
macOS as on Windows and Linux. Before, macOS always said «slipp ⌘», so with right Control chosen in Generelt
the pill named a key the user was not holding. The settings window and the first-run window call macOS's key
«Control»; the pill says «Ctrl», as Windows and Linux do, since it has room for few letters. A key written by
a newer Skald is hinted as the system's own, the key the listener then takes. The hands-free hint is the
chord and does not change. Changed: [design.md](design.md#overlay).

## D-54 — A microphone that cannot be opened is shown on the overlay

2026-11-28, Claude; that it is shown, the lead; the words, Claude.

The microphone opens when the hold key goes down, so the first words are kept (D-20). When it cannot be
opened, because another program holds it, its audio format is not one Skald reads, or it went away a moment
before the press and the next one was not chosen yet, the take that arms has nothing to record. It used to
end there with a line in the terminal and nothing on screen: no pill, no sound and no red dot, so the user held
the key and spoke to nothing. Now the overlay says «<mikrofon> · kunne ikke åpnes» for 2 s, as the other
notices stand, in the form of «<mikrofon> · koblet til, brukes nå»: the microphone's name first, cut to fit,
since the user acts on the microphone. The first-run test shows the terminal's line with the reason. A press
that does not arm, as in ⌘C, still shows nothing, and «Ingen mikrofon er koblet til» stays for a take that arms
with no microphone at all. Changed: [design.md](design.md#overlay).

## D-53 — Start at login on Windows is a value in the user's Run key naming the running exe

2026-11-28, Claude.

On Windows «Start Skald ved innlogging» keeps a value named Skald under
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, holding the running exe's path in quotes. Windows starts
what it names at login and Task Manager lists it among the start-up apps, where the user can turn it off without
Skald. It is applied at start and whenever the setting changes, as on macOS and Linux: written when the setting
is on and the value is missing or names another exe, removed when the setting is off. So a zip unpacked
elsewhere, or a build that has moved, is put right at the next start, as Linux's autostart entry is (D-47).
Scoop starts Skald from its `current` folder and winget from one folder per package (D-51), so an update keeps
the path. The user's own key needs no administrator rights; a scheduled task or a shortcut in the Startup folder
would do the same with more to keep. It replaces D-45's stand-in.

## D-52 — The Linux release is a tarball laid out as under /usr; skald-bin installs it on Arch

2026-11-28, the lead (what the tarball holds and the package's dependencies), Claude (the rest).

`packaging/linux/tarball.sh` packs the release's Linux build as `skald-VERSION-linux-ARCH.tar.gz`, with its
SHA-256 beside it: the release `skald`, its desktop entry and icons under the name `app.icebit.skald` (the
bundle identifier on macOS, D-34, and the windows' app id, D-47), the Hyprland lines as
`/usr/share/skald/hyprland.conf` to source, the Linux README, the licence, and THIRD-PARTY-NOTICES (D-57). Its tree is laid out as under `/usr`, so a package installs it as it is, and it packs to the same
bytes each time: sorted names, one owner, and `SOURCE_DATE_EPOCH` or the last commit's time on every file. It
packs a binary built for the checkout's version, or builds one.

The AUR package `skald-bin` is rendered from `packaging/arch/PKGBUILD.in` by `packaging/arch/aur.sh` for a
tarball, with its version and SHA-256, so the package never names a checksum it was not given; `--local`
makes the tarball itself the source, to try the package before anything is published. It depends on what the
binary links (glibc, libgcc, libstdc++, alsa-lib, libxcb, libxkbcommon, libxkbcommon-x11, the Vulkan loader),
what it opens as it runs (Wayland's client library), the programs it runs (wtype, and PipeWire for pw-play),
and the icon theme; a Vulkan driver, pipewire-alsa, the freedesktop sound theme and Hyprland's portal are
optional. It is for x86_64, which the release runner builds. Publishing the tarball and the package belongs to
the release pipeline (M6).

Evidence: a tarball packed twice from an x86_64 release build gave the same SHA-256; on Arch Linux, makepkg
built skald-bin from it, pacman installed it with its dependencies, `skald --version` and `skald --help` ran,
and namcap found nothing beyond the dependencies it cannot see (Wayland, opened as Skald runs; wtype and
pw-play, which it runs). Changed: [plan.md](plan.md) M5.

## D-51 — Windows ships as one zip with the DLLs beside skald.exe; Scoop and winget install it portable

2026-11-28, Claude; what the zip holds, the manifests and that nothing is published yet set by the lead.

The Windows release is one zip, `skald-<version>-windows-x86_64.zip`: `skald.exe`, the DLLs transcribe.cpp
builds beside it (transcribe, ggml, the CPU modules and the Vulkan module, D-43), the user's README in bokmål,
the licence and THIRD-PARTY-NOTICES, at the top of the zip. One zip serves Scoop and winget alike, and a user can
unpack it anywhere and start Skald there; Skald writes nothing beside itself (the settings in `%APPDATA%`, the
models and the state in `%LOCALAPPDATA%`). An installer would be a second artifact to sign and keep, for no gain.

`packaging/windows/package.ps1` builds in release mode, packs the zip, checks that the exe unpacked from it
starts with nothing else to lean on and answers with the workspace's version, and writes the SHA-256 beside it.
`manifests.ps1` fills the Scoop manifest for `icebit-no/scoop-bucket` (D-14) and the three winget manifests
(`Icebit.Skald`, schema 1.28.0, locale nb-NO) from the version and the hash. winget installs the zip as a
portable package with its folder on PATH, since a command alias in winget's Links folder would not find the DLLs
beside the exe; Scoop's shim starts the exe where it lies, and Scoop adds a Start menu shortcut. Nothing is
published: the release pipeline (M6) uploads the zip and its hash and opens the pull requests to the bucket and
to winget-pkgs.

The exe and the DLLs need Microsoft's Visual C++ runtime, which most Windows machines have: winget installs it
as a dependency, Scoop suggests it, and the README says where to get it. It is not put in the zip, so the zip
holds only what is built from the repository's sources, as SignPath Foundation asks. Linked in statically, each
DLL would have a runtime of its own, and memory one DLL allocates and another frees would break.

The exe carries Skald's icon, packed by the binary's build script from the PNG files in `assets/icon` at every
build, as the macOS bundle's `.icns` is (D-34), so no `.ico` is kept; GPUI's windows take it from the exe. The
`windows-package` workflow builds the zip for every change to main and keeps it two weeks, so the newest build
can be tried on Windows without building it; it shares the Vulkan SDK's installation with the test workflow.

Signing through SignPath Foundation (D-14) waits for Thomas's application; `packaging/windows/README.md` lists
what SignPath asks for. Changed: [plan.md](plan.md) M4.

D-103 adds a setup beside the zip, from 0.1.1, the site's download for Windows. D-108 has winget install that
setup in place of the zip.

## D-50 — On Linux transcribe.cpp's Vulkan backend is linked in

2026-11-27, Claude.

skald-engine builds transcribe.cpp with its Vulkan backend on Linux too, for NVIDIA, AMD and Intel GPUs alike,
but linked into the binary rather than loaded as a module as on Windows (D-43). What the modules guard
against on Windows is a machine without the Vulkan loader, where Windows would not start a binary that
links it; on Linux the loader is a package of its own (`vulkan-icd-loader` on Arch), which Skald's package
depends on. A machine with the loader and no Vulkan driver, or a driver that fails, still starts: ggml's
Vulkan backend catches the failure as it registers, steps aside, and the CPU computes. Linked in, Skald on
Linux stays one binary, with no rpath and no modules to ship beside it. lavapipe, Mesa's Vulkan on the
processor, counts as no GPU, since it is a CPU that speaks Vulkan.

When the model loads on the CPU for want of Vulkan, Skald says so on Linux as on Windows (design.md, First
run): the first-run window's «Talemodell» step, the line printed as the model loads, and `skald transcribe`. CI builds against Ubuntu's Vulkan headers and
glslc, and has no GPU, so its tests compute on the CPU. Evidence: in a container, the engine's tests and
Skald with NB-Whisper loaded pass with lavapipe and with no Vulkan driver at all, and the binary links
`libvulkan.so.1`. Changed: [design.md](design.md#first-run), [plan.md](plan.md) M5.

## D-49 — Skald runs its screen on Windows; the overlay lets clicks through as a layered window

2026-11-27, Claude; the administrator window's words, the windowed program and where the backend is shown
settled by the lead.

`skald` on Windows runs as on macOS and Linux (D-44): GPUI on the main thread with the icon in the
notification area (D-48), the overlay, the first-run window while the model is missing and the settings
window, and the dictation loop on a thread of its own; `--terminal` keeps the loop alone.

The overlay is GPUI's pop-up, a topmost tool window shown without activation. GPUI has no option for
click-through, so the overlay makes the native window layered, transparent to the mouse and never activated,
which is what Windows needs to pass a click to the window below; a layered window shows only once its opacity
is set, here whole, so the drawing's own alpha applies. It goes to the monitor of the window in front, where
the text lands; GPUI names a monitor by its handle. Kjedelig's acrylic, GPUI's blur behind the whole window,
is cut to the pill by a window region. The accent colour is Windows' own, and «Animation effects» turned off
counts as reduced motion.

When the window in front runs as administrator, the overlay says «Administratorvindu · ligger i Siste
tekster» (D-41), and the text is in «Siste tekster». The pill's fit test allows 0.6 em a letter, a third
above what Alegreya Sans and SF Pro measure, so Segoe UI in Kjedelig has room.

Decided by the lead: `skald.exe` is a windowed program, so no console opens beside the app when it starts
from the Start menu or at login, and it stays one binary (D-25). A command, `--terminal`, `--help` and a
wrong argument attach to the console of the program that ran them, so `skald last` prints in PowerShell; a
pipe an agent reads is used as it is. PowerShell and cmd.exe do not wait for a windowed program unless its
output is piped, so in an interactive console the prompt can come back before the answer.

Decided by the lead: Om shows under «Motoren» what the loaded model computes on, Metal, Vulkan or the CPU, and
the first-run window's «Talemodell» step says «Fant ingen skjermkortdriver med Vulkan, …» (D-43) when the
machine has no GPU with a Vulkan driver; it asks the engine as the window opens, which loads the backends the
model would load anyway. The overlay shows no message for it. Changed: [design.md](design.md#overlay)
(Overlay, First run, Settings).

The overlay sets no opacity on its layered window: D-56.

Kjedelig is called System and no longer reads the accent colour: D-68.

## D-48 — Skald's item on Windows is an icon in the notification area with the rune drawn at its size

2026-11-27, Claude.

On Windows skald-tray shows the item as an icon in the notification area through `Shell_NotifyIconW`, with a
hidden window of its own for the icon's messages. The window is made on the thread that makes the item, so
that thread's message loop dispatches them; in the app that is GPUI's. A click with either button, or Enter
on the icon, opens the menu, which is built each time from the shared entries (D-27), as on macOS: a tick for
the microphone in use and the written standard, greyed entries for an unplugged microphone and an empty
«Siste tekster», and the pinned microphone marked with 📌, since Windows' menus have no pin symbol of their
own. They have no tooltip per entry, so a long text shows its first 50 characters and copies whole. Shortcuts
belong to macOS's menu bar and are left out. The icon's tooltip reads «Skald», «Skald · Opptak» or «Skald ·
Rister», as VoiceOver reads the macOS item.

Windows takes an icon as a bitmap at the notification area's size, which grows with the display's scale. The
rune is drawn anew at that size from the strokes the menu bar icon is rendered from (`assets/icon/render.py`),
rather than scaled from the 18 and 36 px files, so it stays sharp at 125 % and 150 %. It is white on a dark
taskbar and black on a light one, as the system's own icons are, read from Windows' setting for the system's
colours and drawn again when it changes; the dot takes the identity's ochre or gold, the lighter on a dark
taskbar (D-27). The icon comes back when Explorer restarts. windows-sys, already in the tree, is the only
crate used. Changed: [design.md](design.md#menu).

## D-47 — Linux in the system's own words, by bindings only, with autostart, sounds and the portal's settings

2026-11-27, the lead, from the list of what was left of M5; Claude for how each is done.

Every line a user reads names the system's own key, chord and place for the item, in bokmål: `skald --help`
says «panelet», right Ctrl and Ctrl+Super+X on Linux, and «systemstatusfeltet» and Ctrl+Win+X on Windows,
where macOS says «menylinjen», right ⌘ and ⌃⌘X; the line for an item that could not be made gives its reason
in bokmål too. Skald takes the keys on Linux from the desktop's bindings and the GlobalShortcuts portal
alone (D-39): it never reads `/dev/input` and never asks for the `input` group, which would hand every
program of the user every keystroke.

«Start Skald ved innlogging» writes an XDG autostart entry, `skald.desktop` in `$XDG_CONFIG_HOME/autostart`,
naming the binary that wrote it, and removes it when turned off; an entry the user wrote under that name,
which lacks Skald's own marker line, is left alone. A compositor that ignores autostart entries starts Skald
from `exec-once`, which the Linux README gives. The start and end sounds on Linux are the freedesktop sound
theme's «audio-volume-change» and «complete», played with pw-play or paplay in a process of their own as on
macOS, and silent where the theme or both players are missing; the setting is honoured as on macOS.

Kjedelig reads the accent colour and reduced motion from the Settings portal through ashpd, in a pull request
of its own. X11 is out of scope for now, and the README says so. The first-run and settings windows name
themselves `app.icebit.skald`, the bundle identifier on macOS (D-34), so a Hyprland window rule can float
them; the README gives the rule. Changed: [design.md](design.md#recording) (Recording).

The accent colour is no longer read, and Kjedelig is called System: D-68.
`skald --help` names the key set, and where the Hyprland lines are for an installed skald: D-84.

## D-46 — The tray on Linux is a StatusNotifierItem through ksni

2026-11-27, Claude.

Waybar and the other panels on Linux show a program's item through StatusNotifierItem, and its menu through
dbusmenu, both over D-Bus. Skald speaks them through ksni 0.3.8 (Unlicense), on the zbus already in the tree
through GPUI and with its executor, rather than an implementation of its own: the two specifications, the
watcher that comes and goes with the panel, and the panels' differences are the hard part, and ksni has them.
It adds five crates: ksni, arc-swap, crossbeam-queue, task-local and a second pastey. The rune is the menu
bar icon's PNG drawn in bone, since a StatusNotifierItem has no template image the panel tints; the dot sits
where it does on macOS. The menu is skald-tray's, entry for entry: ticks where an entry chooses one of many,
the pinned microphone marked «festet» in words, and no shortcuts or tooltips, which dbusmenu panels do not
show. A click on the rune opens the menu, as on macOS.

ksni answers on a thread of its own, so the handler the app gives `Tray::new` is called from there on Linux,
and the handler must be `Send` and `Sync` on every system; the app's sends each action to its inbox, which
already was. Evidence: on a headless sway with Waybar, the item registers with Waybar's watcher, the bar
shows the rune with the red dot while a take records, the menu read over D-Bus holds every entry, and
«Avslutt Skald» clicked over D-Bus quits the app. Changed: [design.md](design.md#menu), [plan.md](plan.md) M5.

## D-45 — Skald runs in the terminal on Windows until it has a screen; start at login and the permissions stand in

2026-11-27, the lead (the order), Claude (the rest).

Until the notification-area icon and the overlay exist on Windows, `skald` there runs the dictation loop in
the terminal, as `--terminal` does, so dictation works on Windows before its screen is built. The hold key,
the hands-free chord, the microphones, the model on its own thread, the insertion and the named pipe (D-40)
work as on macOS, and the loop prints what the overlay will show.

Start at login registers nothing yet: the entry has to name the installed program, and where Scoop and winget
put it is M4's packaging item, so the setting is kept and does nothing on Windows until then. The first run's
permissions read as granted, since Windows asks for none of them: the key and the paste need no grant, and
the microphone is open to desktop programs unless the user has turned that off in the privacy settings, in
which case it fails to open, as an unplugged one does.

The console's Ctrl-C and Ctrl-Break end the loop as the signals do on Unix, so the model is dropped before the
process exits, and a second one ends the process at once. Closing the console window gives the loop four
seconds before Windows ends the process. The command the terminal prints for a missing model is `curl.exe`
with the path in double quotes on Windows, which PowerShell and cmd.exe both read.

Windows runs its screen from D-49.

Start at login on Windows: D-53.

## D-44 — On Linux the overlay is a layer-shell surface, and the app's screen runs there

2026-11-27, Claude; the layer-shell surface before the tray agreed with the lead.

`skald` on Linux runs the screen as on macOS (D-36): the overlay, the first-run window while the model is
missing, and the settings window, which the menu item reaches once StatusNotifierItem comes; until then the
settings are changed with `skald config`, and `--terminal` keeps the loop alone. On Wayland the overlay is a
layer-shell surface on the overlay layer, anchored to the bottom of the output and 32 pt above the area other
surfaces leave free, with no keyboard and an empty input region, so it takes no focus and every click goes
through. The compositor puts it on the output with the focus, so the window names no display. Hyprland and
the other wlroots compositors offer the protocol; GPUI has the surface and the input region, so nothing is
added. On X11 the overlay stays GPUI's pop-up, which is not tried. The accent colour and reduced motion are
not read on Linux, so Kjedelig draws in its own colours, and its blur comes on Hyprland from a layer rule.

Windows and Linux name the keys in the pill in words, «slipp Ctrl» and «Ctrl+Win+X stopper» or
«Ctrl+Super+X stopper», where macOS draws ⌘ and ⌃. The words are wider, so the oldest recording bars give way
to the hint rather than run under it.

Evidence: the overlay on a headless sway with software Vulkan, photographed recording, hands-free, after a
take that heard nothing, and in Kjedelig. Changed: [design.md](design.md#overlay), [plan.md](plan.md) M5.
The accent colour and reduced motion on Linux: D-47.

## D-43 — transcribe.cpp's backends are modules on Windows, so a machine without Vulkan starts on the CPU

2026-11-27, Claude; the words for the CPU fallback settled by the lead in review.

On Windows skald-engine builds transcribe.cpp with its Vulkan backend, for NVIDIA, AMD and Intel GPUs alike,
and with every backend as a module loaded at run time (transcribe.cpp's `dynamic-backends`): the Vulkan
module beside one CPU module per instruction-set tier, chosen for the processor when Skald starts. Linked in,
the Vulkan backend would keep Windows from starting Skald at all on a machine without the Vulkan loader,
which a GPU driver installs; as a module it fails to load quietly there and the CPU carries on, the
degradation transcribe.cpp designs for. The engine loads the modules once, before the first model, and says
whether a GPU is among the devices; on macOS Metal is built in and the loading does nothing. When the model
runs on the CPU for want of Vulkan, Skald says so. CUDA is not built: Vulkan reaches NVIDIA cards too, and
CUDA's toolkit and runtime would add gigabytes to the build and to the download.

The price is that Skald on Windows is `skald.exe` with transcribe.cpp's and ggml's DLLs beside it, which the
zip for Scoop and winget must carry (M4's packaging). CI builds against LunarG's Vulkan SDK 1.4.350.0, the
version transcribe.cpp's own Windows build uses, checked by its SHA-256. The runner has no GPU, so the tests
there compute on the CPU module; the Vulkan path is tried on Thomas's RTX machine. Changed:
[design.md](design.md#first-run), [research.md](research.md#stack).

## D-42 — On Wayland the clipboard goes through data-control in Skald itself, and Ctrl+V through wtype

2026-11-27, Claude; data-control or wl-clipboard, and wtype, offered by the lead's brief for M5.

Skald reads and sets the clipboard on Linux through the wlroots data-control protocol, which Hyprland, the
other wlroots compositors and KDE Plasma offer, rather than through wl-copy and wl-paste. wl-copy offers one
type per copy, so contents put back through it would lose their other types: the HTML beside a browser's
text, the file manager's own type beside a list of files. Through the protocol Skald puts every type back,
as D-21 does on macOS, and counts the selections the compositor announces, which stands in for macOS's
change count, so a copy made while the text is on the clipboard is left in place. wayland-client and the
protocol's crate are in the tree through GPUI at the same versions, so nothing is added; GNOME, which has
neither data-control nor a virtual keyboard for programs, is not served.

Wayland keeps no copy of what is copied: whoever set the selection is asked for it at each paste. A thread
of Skald's keeps the connection and answers for the text and for the contents it put back, so those stay on
the clipboard while Skald runs and go when it quits, unless a clipboard manager keeps them. The text on the
clipboard only for the paste is offered with `x-kde-passwordManagerHint`, the mark of a secret that
clipboard managers there skip, which stands in for macOS's transient type; contents a password manager
marked that way are neither read nor put back, as D-21 has it. A program that takes more than two seconds
per type to hand over its contents, or offers more than 256 MB, leaves the text on the clipboard.

Ctrl+V is sent by wtype, from a virtual keyboard with its own keymap, so it reads as Ctrl+V whatever the
layout. A Wayland program cannot see which keys are down, so the paste is sent as soon as the text is on the
clipboard; the hold key is up by then, since its release ended the take. The insertion is tried in CI on a
headless sway, with wl-clipboard and wev to look at the clipboard and the window in front. Changed:
[design.md](design.md#insertion).

## D-41 — Ctrl+Win+X on Windows; the overlay names an administrator window; no UI Access yet

2026-11-27, the lead.

The hands-free chord on Windows is Ctrl+Win+X, the counterpart of ⌃⌘X: the Windows key stands where ⌘ does,
as right Ctrl stands for right ⌘, and Ctrl+Alt is AltGr. handy-keys keeps the chord from the app in front, as
on macOS, and keeps the Windows key's release from opening the Start menu.

When the window in front runs as administrator (D-38), the overlay says «Administratorvindu · ligger i Siste
tekster» for 2 s, as the other messages stand, rather than the general «Ikke satt inn»: the user can act on
it. It follows «Ikke satt inn · ligger i Siste tekster» and fits the pill; «Kan ikke sette inn i et
administratorvindu» did not.

Skald does not ask for UI Access, which would let it hear the key in an administrator window and paste into
it: Windows grants it only to a signed binary installed under Program Files, which belongs to M4's packaging
item. Until then Skald says plainly that it cannot insert there. Changed: [design.md](design.md#recording)
(Recording, Overlay, Insertion).

## D-40 — The command line talks to Skald over a named pipe on Windows that only the user can open

2026-11-27, Claude.

On Windows, `skald` and the running Skald talk the protocol of D-28 over a named pipe,
`\\.\pipe\skald-` and a hash of the socket's path in Skald's folders. The pipe namespace is shared by
everyone on the machine, and the path holds the user's own folder, so each user's Skald has a pipe of its own,
and so does a Skald given a folder of its own, as the tests are. The hash ignores case, as Windows paths do.

The pipe's access list names the user alone, with nothing inherited, which is what the socket's 0700 folder and
0600 mode are on Unix. The pipe takes no connections from other machines. Pipe names are first come, first
served, so two more rules keep another program from standing in for Skald: the first instance is created
with the flag that fails when the name is already held, which Skald reports as another Skald running, and the
command line asks which process answers and goes on only when it runs as the same user. A pipe goes away with
its last handle, so a Skald that crashed leaves nothing to clear.

Skald keeps one instance listening at every moment, the next made before the connected one is handed to its
thread, so a command run while Skald answers another never finds the pipe missing and writes the files behind
the running Skald's back. Reads and writes are overlapped, so the command line's waits (30 s, 600 s for a
transcription) and the server's 60 s idle limit hold as they do on the socket. windows-sys, already in the
tree, is the only crate used; the interprocess crate would have brought its own async layers for one pipe.

## D-39 — On Linux the desktop's key bindings hold the key: `skald start`, `skald stop`, `skald toggle`

2026-11-27, Claude; the binding and the portal as the two ways in set by the lead's brief for M5, the
hands-free chord by the lead.

A Wayland compositor gives the keyboard to no program, so Skald on Linux cannot listen for right Ctrl as it
does on macOS and Windows. The desktop holds the key instead: a key binding runs `skald start` as the key goes down and
`skald stop` as it comes up, and each reaches the running Skald over its socket (D-28). On Hyprland the two
lines are `bindn` and `bindrn`; the `n` lets right Ctrl through to the app in front, so right Ctrl+C still
copies. A desktop with the GlobalShortcuts portal can report the key there instead: Skald registers the
shortcut `hold` under `app.icebit.skald` (D-34), and the portal reports the key going down and coming up.
ashpd, which GPUI already takes at the same version, speaks the portal; only its shortcuts feature is new.

Both feed one listener, which applies the hold rules a key heard from the keyboard gets (skald-input's
`HoldMachine`): a take arms after 200 ms and ends at the release, and a press or release reported twice
counts once. What a binding cannot tell is lost. Another key pressed with right Ctrl does not cancel the
take, so a shortcut held past 200 ms records, and the silence gate keeps it from becoming text unless the
user speaks; a release the desktop never reports leaves the take running until the 120 s cap. Reading the
keyboard from `/dev/input`, as handy-keys can on Linux and Voxtype does, would keep every rule, but only for
a user in the `input` group, which gives each of their programs every keystroke, passwords included; that is
the choice Wayland keeps from programs, and it is left to Thomas.

The hands-free chord on Linux is Ctrl+Super+X, the counterpart of ⌃⌘X, set by the lead. A binding reports a
press and nothing else, so it runs `skald toggle`, which presses the chord once in the same listener; a plain
`bind` keeps the chord from the app in front, as ⌃⌘X is kept on macOS (D-36). The portal registers it as a
second shortcut, `hands-free`.

The commands are answered only by a running Skald: without one they fail with the new error code
`not_running`, and on macOS and Windows, where Skald listens to the keyboard itself and its watchdog reads
the key's real state, with `invalid`. They are no MCP tools, since an agent has no reason to hold the key. Until Linux has a screen
(the tray and the overlay, later in M5), `skald` there runs the loop in the terminal, as `--terminal` does,
and text is not inserted: each take is kept in the history and printed. Changed:
[design.md](design.md#recording) (Recording, Command line), [plan.md](plan.md) M5.
Insertion on Linux: D-42. The screen on Linux: D-44. The tray on Linux: D-46. Bindings only: D-47. The portal's
connection and desktop entry: D-89.
On macOS and Windows the commands start and stop a take, and they are MCP tools: D-78.
The lines in Omarchy's Lua configuration: D-84.

## D-38 — Right Ctrl, Ctrl+V and the clipboard on Windows; a window run as administrator is checked first

2026-11-27, Claude.

skald-input listens for right Ctrl on Windows through handy-keys' low-level keyboard hook and reads the keys'
state with GetAsyncKeyState. AltGr arrives as left Ctrl with right Alt; handy-keys drops that left Ctrl, so
AltGr never reads as right Ctrl, and during a hold it is another key, which cancels the take. The hook needs
no permission, so the listener never reports one missing. Windows has no hands-free chord yet: design.md
leaves its key to M4, and Ctrl+Alt is AltGr.

Ctrl+V is four SendInput events in one call, left Ctrl down, V down and up, left Ctrl up, sent once every
modifier is up. Apps read a shortcut by its virtual key, so it is Ctrl+V on every layout, which ⌘V on macOS
is not. windows-sys, already in the tree through skald-models, is the only crate used; arboard and enigo are
not.

The clipboard is saved with every format it holds: a format that is a block of memory as its bytes, and the
enhanced metafile as its bits. Handles only their owner understands (owner display, the private and GDI
ranges) are left out, and so are the formats Windows makes again from one that is kept (a bitmap and its
palette from the DIB, a metafile picture from the enhanced metafile). A clipboard holding only formats left
out counts as unreadable, so the text stays on it. D-21's rule for secrets holds with Windows' markers:
contents carrying ExcludeClipboardContentFromMonitorProcessing, or CanIncludeInClipboardHistory set to 0, as
password managers place them, are neither read nor put back. The text there only for the paste carries both,
and CanUploadToCloudClipboard set to 0, so clipboard history and the cloud clipboard skip it; restored
contents carry no marker. The clipboard's sequence number tells a copy made after the paste, as macOS's
change count does.

Windows drops input sent to a window of a higher integrity level, such as an app run as administrator, and
SendInput does not say so (User Interface Privilege Isolation). So once the keys are up, the inserter compares
the integrity level of the window in front with its own; when the window's is higher it pastes nothing,
leaves the clipboard alone and reports why, so the take ends as «Ikke satt inn» with its text in «Siste
tekster», and the terminal says the window runs as administrator. A level that cannot be read counts as not
higher, and the paste is tried. The same rule keeps the hook from seeing keys pressed in such a window, so a
take cannot start there; the check catches the focus moving to one during a take. Running Skald with UI
Access would lift both, but needs a signed binary under Program Files, which is for M4's packaging.
Changed: [research.md](research.md#stack).

The hands-free chord on Windows, the overlay's words for an administrator window and UI Access: D-41.

## D-37 — `skald bench record` takes the test set while Enter is held; 60 sentences written for it

2026-11-27, Claude; «from a distance» as the built-in Mac microphone at 2 m, and Thomas looking through the
sentences before he reads them, settled by the lead in review.

The test set's 60 sentences were written for Skald (`research/test-set/`, MIT) to provoke what M3 measures:
compounds split or joined, hyphens, borrowed words with Norwegian endings, numbers, dates and names. Each
sentence is its own reference, and none uses a form bokmål allows two ways, so a word counted wrong is wrong.

`skald bench record <folder> --microphone <label>` shows them one at a time and records each take through
skald-audio, as Skald records one, into a folder the bench reads: `<label>-<nn>.wav`, 16 kHz mono 16-bit, the
sentence in `<label>-<nn>.txt`, and one manifest line per microphone (`"usb-*" = "usb"`). The labels are the
manifest's three, `usb`, `built-in` and `distance`, and no others, so a typo cannot split the tables. The folder
is the only state: a sentence is recorded once its take and reference are both there, and the take is moved
into place last. A new sitting starts after the last take and offers the skipped sentences at the end, and a
redo replaces the last take. A take under 0.5 s is a slip of the key and is not kept; one below the silence
gate's speech level is kept with a warning, since the bench would count it as silence.

A terminal reports a key going down, and again while it repeats, but not coming up. Holding Enter therefore
needs the kitty keyboard protocol, which Ghostty, and so Herdr, speaks; in other terminals, macOS's Terminal
among them, a take runs from one press of Enter to the next. crossterm 0.29.0 gives raw mode, the protocol and
the key events on all three systems. Without its default features it adds five crates: crossterm,
crossterm_winapi (Windows only), mio, signal-hook and signal-hook-mio.

«From a distance» is the Mac's built-in microphone about 2 m away, in a normal voice, against about 50 cm for
the built-in microphone and 15 to 25 cm for the USB microphone. Thomas looks through the sentences before he
reads them. Evidence: the tests in
`crates/skald-bench/src/record`. Changed: [plan.md](plan.md) M3 and Waiting on Thomas.

## D-36 — The app runs the dictation loop beside GPUI; ⌃⌘X is kept from other apps

2026-11-27, Claude; Silero VAD inside the binary decided in #18's review, the bench and settings wiring asked
by the lead, the three messages and keeping ⌃⌘X from other apps settled by the lead in review.

`skald` with no command runs GPUI on the main thread and #18's dictation loop on a thread of its own, unchanged
in its rules. The loop sends what happens (a take starting, its levels, its end, the microphones, the settings,
the history) as events over a channel to tasks on the main thread, which drive the overlay, the menu bar item
and the settings window. A change from the menu or the window goes through the same running Skald the socket
answers for, so the file is written only when it changes (D-19) and the loop takes it in within a tenth of a
second; a word corrected in Historikk goes to the pipeline's thread, which keeps the history and writes it.
Moving the loop into GPUI's tasks would have meant making its blocking wait for keys asynchronous for no gain.
`--terminal` runs the loop on the main thread without the screen, as #18 did, for debugging.

When the configured model is not in place and checked, or the microphone or Accessibility is not granted,
the app opens the first-run window (D-35) before the loop. It runs the window's download, asks for each
permission with the system's own prompt (AVFoundation's request for the microphone, and for Accessibility
the prompt that also lists Skald in System Settings), starts the loop when the test asks for it, and shows
the menu bar item once the window is done. A loop the test started that stops, as when the model will not
load, says why in the window, which can start it again; closing the window before Skald can take dictation
quits the app. The insertion runs on the pipeline's thread, as every take's does, so the window reads the
test's paste on the main thread while the insertion waits to put the clipboard back. A model given with
`--model` is the developer's, with no first run, and `--terminal` stops at what is missing as #18 did.

The engine must be dropped before the process exits (D-23), so «Avslutt Skald» asks the loop to stop and the
app quits once the loop has dropped the model; when the system ends the app, as at log out, the main thread
waits for the loop. The overlay shows a take's end only while that take is the one on screen, so a take
started while the last one is carved is not replaced by the last one's text. A take that ends without its
text says why, as Hørte ingenting does and for as long: «Ikke satt inn · ligger i Siste tekster» when the
paste was refused, «Transkriberingen feilet» when the model failed, and «Ingen mikrofon er koblet til» when
a take arms without one. The text not inserted is kept in the history, so «Siste tekster» has it.

The microphones connected are listed every three seconds for the menu and the settings window: the system
tells Skald only when the microphone in use changes, and the menu bar item builds its menu from the model it
was last given, with no word to the app as it opens. The ordskatt meter asks the loaded model for each text
once and keeps the count; a count asked while a take is being transcribed waits for that take.

⌃⌘X is caught by skald-input's state machine. While a hands-free take runs the hold key starts nothing and
other keys cancel nothing; a chord pressed during a hold spoils the hold first, as any other key does. The
chord is handed to handy-keys as a blocking hotkey, so it reaches no other app, where it would at best beep.
A hands-free take that ends at the 120 s cap or with its microphone is reported back to the listener, so the
next chord starts a new take rather than stopping one that has ended.

Start at login registers Skald.app as its own login item through SMAppService (macOS 13 and later), called
through the Objective-C runtime: four calls did not warrant a crate. It works only from an app bundle, so a
`skald` run elsewhere says so and leaves login items alone. The setting is applied at start and whenever it
changes; when System Settings must allow the item, Skald says where.

Silero VAD is held in the binary and written into the models folder when the file there is missing or holds
other bytes, compared byte for byte; a test checks the held file against the pinned SHA-256
(`assets/models/README.md`). Changed: [design.md](design.md#recording) (Recording, Overlay),
[plan.md](plan.md) M2.

## D-35 — The first-run window is a view over the app's download and test, and reads the permissions itself

2026-11-27, Claude; the test's text field, «Hopp over», skald-ui and the permission checks as functions settled
by the lead in review.

`skald-firstrun` draws the three steps of First run as the settings window draws its tabs (D-33): gpui-kit's
headless button, progress bar and text input, the same colours in light and dark mode, the system's UI font.
The colours, a text field's colours in them and gpui-kit's setup are in a small crate of their own,
`skald-ui`, which both windows take, so they cannot drift apart and gpui-kit is set up once whichever window
opens first. The overlay has its themes (D-24) and takes neither.

The window is a view over a model the app hands it, and each request goes back as an action. It does no file
or network work: the app runs the download through skald-models (D-26), asks the system for the permissions
and runs the test take. The model takes skald-models' status, events and errors as they are, so the app passes
them on, and the window turns each error into words the user can act on. The permissions the window reads
itself, through two functions the app passes in, when it opens and each time it comes to the front, as it does
when the user comes back from System Settings; the app can also tell it to read them, as when a prompt was
answered while the window kept the front. macOS says whether the microphone was refused or never asked for,
but not for Accessibility, so Accessibility counts as not asked until the window has asked for it once and
as refused after that, which turns «Gi tilgang» into «Åpne Systeminnstillinger».

The speed is what arrived over the last five seconds, shown once a second has passed, so a stall shows soon
and a burst does not swing the time left. A retry starts the measure over, since the wait before it says
nothing about the connection. A file of the pinned size that was never checked offers «Kontroller filen», and
a stopped download goes on from what it kept with «Fortsett».

The user moves between the steps freely, and on while the model downloads, so the permissions are granted in
the minutes a 3.1 GB file takes. The test take is inserted as every take is, into a text field in the window
that has the focus while the test listens, so the key, the microphone, the model and the insertion are all
tried, and macOS asks its clipboard question at first run rather than in the middle of work. Each take starts
with the field empty. When the text did not reach the field, as when the focus moved, the window shows what
Skald heard and says so. gpui-kit's text field takes ⌘V. The insertion waits on its own thread to put the
clipboard back while the window reads the paste on the main thread, so the app runs it on another thread.
The test may be skipped with «Hopp over», which becomes «Ferdig» once a take was heard; either waits until
Skald can take dictation. Changed: [design.md](design.md#first-run), [plan.md](plan.md) M2.

Its look in the system's UI font is replaced by the linocut look in D-62.

## D-34 — Skald.app is `app.icebit.skald`, for Apple Silicon, with the microphone entitlement alone

2026-11-27, the lead (Apple Silicon only, the microphone reason), Claude (the rest).

The bundle identifier is `app.icebit.skald`, the site's domain reversed. macOS files the microphone and
Accessibility grants under the identifier and the signing team, so neither changes once a release is out: a new
identifier or team would make every user grant both again. `LSUIElement` keeps Skald out of the Dock, as a menu
bar app. The bundle's development region is `nb`, so the system's own words inside the app are bokmål. The
microphone question gives the reason design.md, First run, quotes.

Every build, ad hoc ones too, is signed with the hardened runtime and the one entitlement the runtime would
otherwise withhold that Skald uses: audio input. Accessibility is a grant the user gives, not an entitlement;
Metal, GPUI and the event tap need none. Releases are signed with the Developer ID in the login keychain,
notarized with an App Store Connect API key and stapled (packaging/macos/README.md). The `.icns` is packed from
`assets/icon/` on every build rather than kept in the repository, so the icon has one source.

Skald ships for Apple Silicon only (arm64). An Intel Mac would run NB-Whisper Large slowly, and Metal hangs on
Intel Macs with AMD GPUs in Handy (research.md, Existing tools). M6 may reopen this. Changed:
[design.md](design.md#first-run) (the microphone question), [research.md](research.md#stack) (Packaging),
[plan.md](plan.md) M2.

## D-33 — The settings window draws gpui-kit's headless controls and sends each change to the app

2026-11-27, Claude; the light colours, the type, what «Bytt» keeps and the settings' names settled by the lead
in review.

`skald-settings` takes GPUI through gpui-kit at the overlay's revision and draws gpui-kit's headless
controls (`gpui_kit::base`: the text input, switch, checkbox and button) in Skald's colours. They come with
gpui-kit whatever its features, so the crate adds no dependency. gpui-kit's styled component library is left
out: turned on for one crate it is built into the binary for all of them, with a file watcher, a translation
crate and an icon set, and its own words, such as the text field's menu, are English and Chinese.

The window is a view over a model the app hands it, and each change goes back as an action. A change to the
configuration is applied by the function the tests run, and the app writes the file (D-19); the window shows
the change at once and takes the app's next model as the truth. Every change has a `skald` command that makes
the same change. Downloading a model is not a setting and has none yet. «Kopier» and the links in Om are the
window's own.

Dark mode gives the identity's colours their roles. The identity names no light ground, so light mode turns
bone and soot around, keeps gold for buttons and what is chosen, and writes links in soot and warnings in the
darker ochre, since gold does not read as text on light ground. Text is the system's UI font, at 12 to 13 pt
among the system's own windows. A model can be chosen once it is downloaded and checked, as with
`skald model use`. On macOS the hold key is right ⌘ or right Control; elsewhere only right Ctrl is offered.
The engine's credits in Om (transcribe.cpp, ggml, Silero VAD) are kept in `skald-settings` beside the
models' credits from `skald-models`.

In Historikk, a click picks a word and a shift-click takes in the words up to it, so a phrase the model split,
as «Post gres SQL», can be corrected. «Bytt» replaces the words in the history entry, which the app keeps
with `History::replace`, so «Kopier» and «Siste tekster» give the corrected text; it also sends a correction
and a word as the two boxes ask. «Rett dette automatisk neste gang» starts ticked, since a word that broke in
a real dictation is the evidence a correction needs, and «Legg … i ordskatten» unticked. Changed:
[design.md](design.md#settings), [plan.md](plan.md) M2.

Its look in the system's UI font is replaced by the linocut look in D-62.

## D-32 — `skald bench` reads spacing errors from the word alignment; RNNoise through nnnoiseless

2026-11-27, Claude; hyphen differences as a count of their own, nnnoiseless as a plain dependency and the
command in bokmål settled by the lead in review.

`skald bench <folder>` runs a test set through configurations and counts word errors, and spacing errors apart
from them. The reference and the text go through one normalisation (`crates/skald-bench/src/normalise.rs`):
lower case, punctuation removed, a hyphen, full stop or apostrophe inside a word kept, digit groups and decimal
marks written one way, and numbers not turned into words. Word errors are the usual count. A split (one
reference word against two or more words of the text that join to it, hyphens ignored) and a join (the other
way round) are steps of that same alignment, each costing the substitution and insertions or deletions it
stands for, so they never change the word error count; of the alignments with the fewest errors, the one with
the most splits and joins is taken. Read from the alignment, every spacing error is counted in the word error
rate exactly once, and the rate without spacing errors is the rest. A word that differs only in its hyphens
(«nord-østersjøen», «nordøstersjøen») is a hyphen difference: a substitution, counted in the word error rate
and in the rate without spacing errors, and also counted on its own beside splits and joins; where the
alignment could put the substitution elsewhere at the same cost, it takes the hyphen difference. On the 20
FLEURS clips, before
it split letters from the number they follow, the bench gave what engine-check.md measured with its own
helper: 5.6 % word errors with the silence cut and 5.2 % without, over 426 words. Splitting them makes
FLEURS's «2.4GHz» the same words as the model's «2,4 GHz», and the two rates 4.9 % and 4.4 % over 429 words.

A configuration is a list of words (`nb-whisper-large,greedy,trim,highpass`). Skald's own is the default, and
without `--config` the bench runs it and then each setting changed on its own. The level check reads the take
as recorded, as the meter does; the filters run before VAD, in the order high-pass, RNNoise, level
normalisation. Beam search and Bokfink are named and report that they are not available until the engine has
them. The command speaks bokmål and fails as the other commands do (D-28).

The high-pass (80 Hz, second-order Butterworth) and level normalisation (one gain per take, the loudest 60 ms
reading to −14 dBFS, no sample above −1 dBFS) are in `skald-audio`, where the app would take them from. RNNoise
comes from nnnoiseless 0.5.2, a Rust port of Xiph's RNNoise with its original weights (BSD-3-Clause; its last
functional release was in December 2022, a test fix followed in December 2025). RNNoise works at 48 kHz, so
the bench converts the take there and back. It stays in `skald-bench` until M3 shows it helps; if it does not,
the option and the crate go. It adds five crates: nnnoiseless, easyfft, array-init, generic_singleton and
anymap3. It is a plain dependency rather than one behind a cargo feature, so CI always builds and lints what
ships. Once the binary takes the command, nnnoiseless ships in `skald`, and its BSD notice belongs in
THIRD-PARTY-NOTICES.

Evidence: the tests in `crates/skald-bench/src` and `crates/skald-audio/src/filter.rs`, and the smoke run in
the pull request. Changed: [plan.md](plan.md) M3.

## D-31 — `skald mcp` written by hand on MCP 2025-11-25, and the skill installed file by file

2026-11-27, Claude.

`skald mcp` speaks the Model Context Protocol over standard input and output through a JSON-RPC layer of its
own on serde_json, which skald-control uses already, rather than the rmcp SDK. It needs four methods and the
notifications it ignores, and the commands it calls are synchronous; rmcp would bring tokio, schemars and
their trees, and macros that describe each tool a second time beside the command it calls. Each tool is a
command, named as its request on the socket (`fix_add`), taking the request's fields as its arguments, and
carried out by the code that carries out the command line's command, through the running Skald or on the
files, so it answers with the object `--json` prints. Arguments are checked against the tool's own list
first: a misspelt optional argument is refused rather than read as left out, since `mic_use` without `name`
removes the pin. A tool that fails answers with the command's error and `isError`, so the agent reads it; only
a call to a tool that does not exist is an error of the protocol.

It speaks 2025-11-25, the newest revision that opens with `initialize`, and answers a client that asks for 2025-06-18,
2025-03-26 or 2024-11-05 in that one, since they differ in nothing these tools use. 2026-07-28 replaces the handshake
with metadata on every request, which a local server started for one client gains nothing from; a client that speaks
only that revision is not served until it is added.

The skill is SKILL.md and a reference of every command, held in the binary, so the skill installed is the one
written for the commands beside it. `skald skill install` writes them into the skills folder of Claude Code's
configuration, `~/.claude` or `CLAUDE_CONFIG_DIR` when it is set, or the folder named with `--dir`. It
writes and removes Skald's files one by one, so a folder that holds anything else keeps it, and it refuses a
folder whose SKILL.md is another skill's. Changed: [design.md](design.md#command-line), [plan.md](plan.md) M2.

## D-30 — The overlay window opens per appearance; the runes show once the text has arrived

2026-11-27, Claude; the runes, how long the two messages stand and the bars under reduced motion settled by the
lead in review.

`skald-overlay` opens the overlay's window when the pill appears and closes it once the pill has faded out,
on the screen with the keyboard focus each time (AppKit's main screen), centred 32 pt above the Dock. GPUI
cannot move a window, and a closed window draws nothing between takes. The window is a GPUI PopUp, a
non-activating panel that never takes focus. GPUI caps a window without focus at about 30 frames a second
through `inactive_frame_interval`, and the pill never has focus, so the overlay turns the cap off; the window
draws at the display's rate while it shows. GPUI has no option for click-through or for leaving out AppKit's
window shadow, so both are set on the native window. GPUI's blurred background, which Kjedelig uses, covers the
whole window as a rectangle, the shadow's room included; the overlay sizes the blur to the pill and masks it to
the capsule.

The chisel's pace is the median of the latest eight takes' seconds of work, from the release to the text, per
second of audio, starting from 0.12 (NB-Whisper Large on an M4 Pro, M1a). It is kept while the app runs. The
bars run linear in decibels from −60 dBFS, below the room tone skald-core measured, to −15 dBFS. A letter with
an accent is carved as the letter without it.

The text does not exist while the chisel moves, so the runes cannot stand behind it from the start as the
drawings show. Until the text arrives, the bars the chisel has passed are drawn as fresh cuts; when it arrives,
the runes of the carved stretch appear, the chisel runs out in 150 ms, the row of at most 40 runes, the start
of the text, stands 0.4 s, and Satt inn follows. Hørte ingenting stands 2 s and Mikrofon byttet 2.5 s; a
microphone change during a take waits until the take is done. With reduced motion the recording bars are a
still picture of the last 2.4 s, replaced once a second with the time, so the pill still shows that the
microphone hears. Changed: [design.md](design.md#overlay), [plan.md](plan.md) M2.

Satt inn no longer follows the runes; the pill leaves: D-65.

## D-29 — The microphone opens at the press; one Skald at a time

2026-11-27, the lead (the press, the permission check, the sounds), Thomas (the indicator), Claude (the rest).

The microphone opens when the hold key goes down rather than when the take arms 200 ms later, so the first
words are kept. skald-input reports the press, and every press ends in either armed or not armed, so a
microphone opened for a shortcut such as right ⌘C is closed again and its audio thrown away. The price is that
macOS shows its microphone indicator for a moment at each right-⌘ shortcut, and a Bluetooth headset in use as
the microphone drops to call quality for that moment; design.md already suggests putting headsets last. Thomas
accepted the indicator to keep the first 200 ms.

The start and end sounds are diktafon's: the system sound Tink when a take arms and Pop as its text is
inserted, honouring the sounds setting. Each plays in an `afplay` process of its own, because diktafon found
that a sound played on the main thread can stall it for ten seconds when an output will not start.

macOS gives a program it refused the microphone digital silence rather than an error, so skald-audio asks
AVFoundation whether access is granted, which never prompts. Without Accessibility or the microphone, Skald
says which and where in System Settings to grant it, and stops.

The terminal loop reads the model files where D-26 puts them, or where `--model` and `--vad` say.

A lock beside the state file lets one Skald at a time take dictation, so a second one started by mistake says
so and stops instead of pasting every take twice.

The configuration is read again when the file changes. A file that cannot be read keeps the settings in use
and says why, as does a file that disappears, since an editor may remove it for a moment while saving; a new
model is used from the next start, since loading one takes seconds. While Skald takes dictation it answers the
command line on its socket (D-28); a change made there is written to the file and taken in the same way within
a tenth of a second. A socket that cannot be made leaves Skald taking dictation, and the commands work on the
files. Changed: [design.md](design.md#recording),
[plan.md](plan.md) M1b.

A new model is loaded while Skald runs since D-74.

## D-28 — The command line's protocol, and the same commands whether Skald runs or not

2026-11-27, Claude; skald-control depending on skald-core alone agreed with the lead.

`skald` and the running Skald talk JSON lines over the socket, one request and one answer, each with the
protocol version, so a Skald updated while it ran tells the command line to start it again instead of
misreading it. The socket's folder is made 0700 before the socket is created, and the socket 0600; the folder
keeps others out in the moment between. A socket nobody answers on is what a crash leaves, and binding
replaces it; anything else at that path is left alone. Windows gets a named pipe in M4.

Every command is carried out by the same code on top of one trait, which the app implements and the command
line implements on the files while Skald is not running, so the answer and its `--json` object are the same
either way, with `running` saying which. While Skald is not running, a change is written under a lock on the
configuration's folder, so commands an agent runs at once do not lose each other's change, and the file is
replaced in one step. What the files cannot say (the microphones connected, the models downloaded, a
transcription) comes from a second trait the binary implements, so skald-control depends on skald-core alone.
The ordskatt's token count needs the model's tokenizer, so it is shown only while Skald runs.

`skald config` takes the configuration file's keys and values, and true or false also as ja, nei, på or av.
It sets only values this version knows, though the file keeps the others (D-19), and it points settings with
a command of their own to that command. `skald vocab sentence` sets the ordskatt's sentence, which the
settings window can change too, and `skald mic use --first` removes the pin. `skald model use` refuses a model
that is not downloaded. `skald transcribe` prints the text Skald would insert, with the model's text before
corrections and the rules that applied. A command exits with 0 when done, 1 when it failed and 2 for wrong
arguments; with `--json`, an error is `{"error": {"code", "message"}}` on standard output. Changed:
[design.md](design.md#command-line) (Command line, Microphones), [plan.md](plan.md) M2.

## D-27 — The menu ticks the microphone in use and pins the pinned one

2026-11-27, Claude.

design.md named the «Mikrofon» submenu's entries but not how it shows the pin. The tick marks the microphone
a take uses now, which is what the menu is opened to check; the system's pin symbol marks the microphone
chosen in the menu, and «Bruk den første som er koblet til» is ticked while nothing is pinned. A pinned
microphone that is unplugged stays listed, greyed with its pin, so the user sees why the order applies and
can remove the pin.

On macOS the heading «Skald · bokmål» is AppKit's section header from macOS 14 on: a disabled line is greyed
whatever colour its title is given, and only the hint is meant to be greyed. The dot is drawn by a view over
the template icon rather than inside it, so the menu bar still tints the rune for a light or dark bar; it is
the darker of the identity's ochre or gold on a light bar and the lighter on a dark one. A separator stands
before «Avslutt Skald», as in macOS menus; design.md's single line for the last group was a compact list.
Changed: [design.md](design.md#menu).

## D-26 — Models downloaded with ureq over rustls, checked by the system's verifier

2026-11-27, Claude; the folder layout set by the lead.

`skald-models` fetches a model's file with ureq, a blocking HTTP client, over rustls with ring, and has the
system check the server's certificate (rustls-platform-verifier: Security.framework on macOS, CryptoAPI on
Windows, the system's certificate store on Linux), so a certificate the user's system trusts or revokes counts
the same in Skald. A download is one long GET on a thread of its own, with a range when it goes on from a
stopped one. An async client (reqwest) would bring tokio and hyper for that; native-tls would mean OpenSSL to
build and ship on Linux and Windows. ring is in the tree for TLS and also gives the SHA-256, so no hashing
crate is added. Hugging Face redirects the pinned URL to its CDN; the redirect is followed over HTTPS only, and
the range goes with it. Nothing else is contacted.

The models folder holds a folder per model, named by its id, with the file in it as the binary loads it
(`nb-whisper-large/ggml-model.bin`), and Silero VAD's file at its top. A file takes that name only after its
SHA-256 matched, and the hash is then written beside it (`ggml-model.bin.sha256`). So `skald model list` knows a
file is checked without reading 3 GB, a file put there by hand is checked once before it is used, and a pin
moved to a new file is not mistaken for the old one. A stopped download's part carries the start of its hash in
its name, so it is never continued against another file.

A broken connection is tried again up to five times, after 1, 2, 4, 8 and 16 s, and the count starts over
whenever a try brings more of the file; then the download stops and keeps what arrived for the next one. The
free-space check asks macOS for the room it would give a file the user asked for, which counts the purgeable
space that statvfs leaves out.

Evidence: the tests in `crates/skald-models/tests/download.rs`, and the pinned file fetched for a few seconds,
stopped and resumed, with the bytes at the resume point matching the server's. Changed:
[research.md](research.md#stack).

## D-25 — One binary is both the app and its command line

2026-11-27, Claude.

`skald` with no command runs Skald: in M1b the dictation loop in a terminal, from M2 with the menu bar item and
the overlay. With a command (`skald last`, `skald vocab add …`) it is the command line: it talks to the running
Skald over the local socket, or writes the configuration file directly when Skald is not running (design.md,
Command line). The `.app` bundle's executable is the same binary. One binary means one build, one signature and
one version for the app and the tool an agent uses, so they never disagree about the configuration. GPUI joins
the workspace rather than a workspace of its own, because there is no separate check its tree would burden.

## D-24 — The overlay has three themes, Runepinne by default

2026-11-27, Thomas.

Three Viking directions were drawn for the overlay: forged iron, a rune stick of dark oak, and a strip of the
icon's granite. Thomas liked the rune stick best and made it the default, kept forged iron as a choice, and left
out the stone. A plain theme that looks like the rest of the system joins them, because the iron plate looked
more like macOS than Windows, and a dictation overlay sits over everyone's work: on macOS it follows the HUD
style, on Windows 11 its acrylic surface. It is called Kjedelig, which says what it is. The theme applies to the
overlay only. In the rune stick the bars stand 8 pt apart while carving so each holds one rune. Changed:
[design.md](design.md#overlay), [plan.md](plan.md) M2.

A fourth theme, Gjennomsiktig, shows nothing: D-65.

Kjedelig is called System, and carves in gold: D-68.

## D-23 — transcribe.cpp as a vendored crate with Skald's patches; 500 ms kept around the speech

2026-11-27, Claude; the known-phrase limit, the cut and the VAD model settled by the lead in review.

Skald builds transcribe.cpp with its two patches (D-22) from a copy of the `transcribe-cpp-sys` crate in
`third_party/`, which the root `Cargo.toml` puts in place of the crates.io crate; the safe `transcribe-cpp`
crate stays from crates.io. The copy is the published crate as it is plus the patches, and a script writes it
from the crate's SHA-256 and the patch files, so what differs from upstream is the patches and nothing else,
and anyone can check that. The other ways each cost more: a patched install elsewhere (`TRANSCRIBE_DIR`) is a
separate build on every machine and in CI; a git submodule needs CI changes; a fork would be a public
repository of Thomas's; applying the patches at build time needs a patch tool on every machine. The price is
about 35 MB of C++ source in the repository (5 MB as the published crate), marked as vendored so pull requests
collapse it. The copy goes when an upstream release carries both changes.

The budget patch lets the prompt and the text before each 30-second window share Whisper's 223 tokens, the
prompt first, as whisper.cpp does: the second of the two fixes engine-check.md names (the first, the prompt
alone at each window's head, was not measured). The 97 s take with the full 213-token ordskatt then has 9.8 %
word errors, against 60.3 % in stock transcribe.cpp and 10.5 % in whisper.cpp, so the meter keeps its 223
tokens.

The silence before and after the speech is cut with 500 ms kept on either side. Cut at Silero's own 30 ms of
padding, the 20 FLEURS clips lost words (5.2 → 5.9 % word errors clean, 20.2 → 23.9 % with noise); with
500 ms they came out about as with the whole take (5.6 % and 19.2 %). A text with no word in it ends a take as
the silence checks do: there is nothing to insert.

Decided by the lead in review. A known phrase counts as silence only under 350 ms of speech, not 1000 ms: just
above the 250 ms VAD must find before the model runs, and below the shortest real word measured («Hei.»,
380 ms). With 1000 ms a spoken «Ja.» (444 ms) was never inserted, while VAD alone stopped every take without
speech (0 ms). The silence around the speech stays cut at 500 ms, as design.md says, and M3 compares cutting
it or not. Silero VAD ships inside the app (MIT, 1.2 MB) instead of being downloaded on first run. The engine
has to be dropped before the process exits, since the Metal backend aborts at exit while a model is loaded;
that is for the integration item.

Evidence: [research/engine-check.md](research/engine-check.md), the model tests in `crates/skald-engine/tests`,
the margins in `crates/skald-engine/src/vad.rs`. Changed: [plan.md](plan.md) M1b and M3,
[design.md](design.md#silence) and [First run](design.md#first-run), the default of
`known_phrase_max_speech_ms`.

## D-22 — transcribe.cpp's Rust crates, a patched build, NbAiLab's model file, no no-speech check

2026-11-27, Claude; the patched build, the model file and the silence gate settled by the lead in review.

`skald-engine` binds transcribe.cpp through `transcribe-cpp` and `transcribe-cpp-sys`, the crates published from
the transcribe.cpp repository with each release, pinned to the exact version of the library. transcribe-rs, the
first candidate, does not use transcribe.cpp: it wraps whisper.cpp and ONNX Runtime and cannot run Bokfink. A
binding of our own would redo what `transcribe-cpp-sys` already is: FFI generated from the same header and checked
against its ABI hash. The safe crate lacks the Whisper extension's prompt placement and the per-window decoding
trace; Skald uses `transcribe-cpp-sys` for those two until the safe crate has them. The choice holds while
transcribe.cpp is the only engine; a second engine for beam search would reopen it.

Skald builds transcribe.cpp with its own patches until upstream releases them: the budget for a prompt carried
into every 30-second window, without which a full ordskatt breaks long takes, and Bokfink's language names
([bokfink-gguf.md](research/bokfink-gguf.md)). So the ordskatt meter keeps its 223 tokens; the engine caps a
carried prompt at 111 tokens only while the budget patch is not in the build.

First run downloads NbAiLab's own `ggml-model.bin` at a pinned revision with its SHA-256. transcribe.cpp loads it
directly, it gives the reference text, and the National Library hosts it, so Skald hosts no model file.

The silence gate drops the model's no-speech probability, D-11's third check. It never fires: NB-Whisper's is
0.000 on every silent take, and Bokfink has none. Level, Silero VAD and known phrases carry the gate. A model
whose probability works may add the check back.

Evidence: [research/engine-check.md](research/engine-check.md). Changed: [research.md](research.md#stack),
[design.md](design.md#silence) and [First run](design.md#first-run), [plan.md](plan.md) M1b.

## D-21 — Clipboard and paste through NSPasteboard and CoreGraphics on macOS

2026-11-27, Claude.

The previous clipboard is put back as it was, every item with every type it held: rich text, images, files and
types private to an app. arboard handles plain text, HTML and images, so Skald reads and writes NSPasteboard
items itself through objc2, which handy-keys already brings in. The text that is on the clipboard only for the
paste is marked transient, so clipboard history tools skip it. ⌘V is two CoreGraphics key events carrying the
Command flag, which needs no dependency beyond those; enigo is not used.

A mouse click while right ⌘ is held cancels the take, as a key does: ⌘-click is a shortcut.

Restoring the clipboard means reading it, and once macOS enforces pasteboard privacy it may ask the user once
whether Skald may. That is acceptable; if it is denied, the text stays on the clipboard, and first run says so
(M2).

Contents marked `org.nspasteboard.ConcealedType` or `org.nspasteboard.TransientType` are neither read nor put
back; the dictated text stays on the clipboard instead. A password manager clears a secret only while the
clipboard still holds what it put there, and a restore would put the secret back beyond that clearing. Restored
contents carry no marker of their own, or the next dictation would refuse to put back what this one restored.
Changed: [research.md](research.md#stack), [design.md](design.md#recording) (Recording and Insertion).

## D-20 — Microphone fallback, matching by name, a lost microphone and the menu pin

2026-11-27, Claude.

D-10 left four cases open. When no microphone in the order is connected, Skald uses the system's default
input, then the first connected microphone, so a take still records; while any microphone in the order is
connected, the order wins over the default. A device can get a new id when it is plugged into another port, so
an entry whose id is gone matches a connected microphone of the same name that no other entry holds by id. A
microphone that disappears during a take ends the take with what was recorded, and the next take uses the next
microphone; switching in the middle would put two microphones in one take.

Choosing a microphone in the menu pins it: the app puts it first in the order it uses until «Bruk den første
som er koblet til», and while it is unplugged the rest of the order applies. The pin is a setting, so
`skald mic use` sets the same pin. Changed: [design.md](design.md#microphones).

## D-19 — The configuration keeps the keys it does not know

2026-11-27, Claude.

Settings, `skald` and a person with an editor all change one TOML file, and versions of Skald will meet older
and newer files. A missing key takes its default, so an older file loads. A key this version does not know is
read, has no effect, and is written back as it was, at the top, in a section and in each correction, so an
older Skald that saves its settings does not delete those of a newer one; a hold key or model it does not
know is kept as written for the same reason. A key never changes type: a setting that needs another type gets
a new key, so a value of the wrong type is a mistake in the file, and loading fails with the line rather than
putting a default in place of what the user chose. Comments in the file are not kept when it is written.

The file is written only when a setting changes, never after a take: the command line and a person's editor
share it, and a write per take would race both. How often each correction applied is state, kept next to the
history and keyed by the rule's words, whatever their case and spacing, so a rule given a new replacement
keeps its count.

## D-18 — Corrections match whole words, ignore case, and the longest match wins

2026-11-27, Claude.

A rule that fired inside another word would break words it was never meant for, so a rule matches only where
its words stand alone; letters, æøå included, and digits belong to a word, and spaces, punctuation and
hyphens end it, so «Post gres SQL-databasen» is corrected. The model capitalises at will and at the start of
every sentence, so case is ignored when matching, and a replacement written in lower case takes a capital
first letter where the text had one; a replacement with capitals, such as «PostgreSQL», is written as given.
The text is read once: where rules overlap, the leftmost match is taken, then the longest, then the earlier
rule, and what a rule writes is never read again, so the result does not depend on rules feeding each other.
Changed: [design.md](design.md#vocabulary-and-corrections).

## D-17 — The app icon is ᚨ cut in light granite

2026-11-27, Thomas.

Four stones were drawn, each with the rune cut as a V-groove and painted red ochre: light granite, dark gneiss,
granite with a cut frame line, and a free-standing standing stone. Light, coarse granite without a frame line was
chosen. The standing stone was liked best, but its outline does not fit among the macOS icons, which share a
rounded square. The frame line was left out; it makes the rune smaller at the small sizes.

The groove's free ends are square at every size, as the rule for free ends says; the chosen drawing had round
ones. From 64 px up the files are the large drawing, which still reads at 64 px when halved down from one large
render. At 32 and 16 px the rune is two to four pixels wide, so those sizes are drawn again with a wider groove,
half the grain at 32 px and none at 16 px. The menu bar rune has a 2 pt stroke, which stays sharp at 1x; 1.5 pt
blurs on one side. Changed: [design.md](design.md#identity), [plan.md](plan.md) M2.

## D-16 — Spacing errors are measured before anything is tuned

2026-11-27, Thomas.

Split and joined words are worst with a distant or poor microphone. diktafon runs whisper-server with
`--beam-size -1`, which decodes greedily, and without VAD. Skald gets beam search 5 from the start; level
normalisation, an 80 Hz high-pass, RNNoise and Bokfink are compared on a recorded test set (`skald bench`)
and kept only where the numbers improve. Changed: [plan.md](plan.md) M3, [design.md](design.md#audio-in).

Changed by D-71: greedy decoding until M3 measures beam search. Changed by D-73: measured; no beam search,
no filters, a 1000 ms margin.

## D-15 — The site is nynorsk first and shows the models with their error rates

2026-11-27, Thomas.

skald.icebit.app is static Astro, served by Cloudflare Pages. Nynorsk at `/`, bokmål under `/nb`. It
names the National Library's models, links to them, and compares word error rates on one benchmark. It shows
the command line and `skald skill install`. The runestone hero was rejected; concept A, a longship whose
skald's voice rises into the northern lights and ends as runes, was chosen.

Changed by D-96: served by Cloudflare Pages, not by a self-hosted server.

## D-14 — One Homebrew tap and one Scoop bucket for all icebit apps

2026-11-27, Thomas, on Claude's recommendation.

`icebit-no/homebrew-tap` and `icebit-no/scoop-bucket`, plus winget and the AUR. Homebrew 6 asks the user to
trust each tap, so one shared tap is one question for every icebit app, and there are fewer repositories to
keep. macOS builds are signed with Developer ID and notarized; Windows builds are signed through SignPath
Foundation, which is free for open-source projects.

## D-13 — A Viking-age identity, plain words

2026-11-27, Thomas.

Colours from painted runestones (soot, bone, red ochre) and brooch gold. Display type Eczar, body Alegreya
Sans, runes in Noto Sans Runic. The wordmark has only vertical and diagonal strokes, as runes cut across the
grain of wood. The icon is ᚨ, ansuz, cut into stone and painted red in the groove; an earlier version where
the branches poked out past the stem, and a "blood on stone" variant, were rejected. Viking words appear in a
few places only; buttons and settings say plainly what they do. Changed: [design.md](design.md#identity).

«Ordskatt» is called «Skaldens ord»: D-63, and then «Kenningar»: D-67.

## D-12 — `skald` command line and a Claude skill

2026-11-27, Thomas.

When Skald mishears a word, the user tells their AI assistant, and the assistant fixes it. `skald` talks to
the running app over a local socket only the user can open, with `--json` on every command and `skald mcp` for
agents that use MCP. The skill ships with the app and is installed with
`skald skill install`. Changed: [design.md](design.md#command-line).

## D-11 — Silence never becomes text

2026-11-27, Thomas.

Whisper turns silence into «ja», «ja takk» or «den satt». A take passes four checks before anything is
inserted: the level, Silero VAD, the model's no-speech probability and a list of known phrases. Changed:
[design.md](design.md#silence).

The no-speech check was dropped in D-22.

## D-10 — Microphones in a priority list

2026-11-27, Thomas.

A microphone that moves between machines on a USB switch comes and goes. Skald uses the first connected
microphone in the user's order, says so in the overlay when it changes, and offers a quick switch in the menu.

## D-9 — Copying to the clipboard is a choice; history keeps five texts

2026-11-27, Thomas. Supersedes diktafon's rule that the text stays on the clipboard.

The text is always inserted at the cursor. One checkbox, «Kopier også teksten til utklippstavlen», off by
default, decides whether it also stays on the clipboard; otherwise the previous clipboard is put back. The five
latest texts are kept on the machine, in the menu and the History tab, with no setting for the number.

The number became a setting, none, 3, 5 or 10, and the history can be emptied: D-79.

## D-8 — Right ⌘ on macOS, right Ctrl on Windows and Linux

2026-11-27, inherited from diktafon. See [CLAUDE.md](../CLAUDE.md) for why.

## D-7 — macOS first, then Windows, then Linux

2026-11-27, Thomas.

macOS replaces diktafon first. Windows targets an NVIDIA RTX machine and any GPU through Vulkan. Linux means
Omarchy and Hyprland first.

## D-6 — Norwegian only

2026-11-27, Thomas. Changed by D-66.

The output is bokmål or nynorsk, the interface is bokmål, and no other language is added.

## D-5 — NB-Whisper Large by default, Bokfink as a choice

2026-11-27, Thomas.

NB-Whisper Large is the best measured model for Norwegian today. NB-ASR Bokfink02, the National Library's
newer Qwen3-ASR model, is offered as a choice marked beta once M1a shows it runs; Nordlyd follows when it is
open. Models are downloaded on first run from pinned revisions and credited. Changed:
[research.md](research.md#models).

## D-4 — transcribe.cpp as the engine

2026-11-27, Claude, agreed by Thomas.

One engine runs Whisper models as GGUF, Qwen3-ASR (the family Bokfink and Nordlyd belong to) and Silero VAD,
with Metal, Vulkan and CUDA. It is MIT and released often. whisper-rs was the first choice; it pins an older
whisper.cpp and has no safe setter for `carry_initial_prompt`, and it cannot run Qwen3-ASR.

## D-3 — Rust and GPUI

2026-11-27, Thomas.

The overlay must show without taking focus. GPUI's PopUp window is a non-activating panel on macOS and a
topmost window shown without activation on Windows, and GPUI already runs on all three systems. egui,
iced and Slint take focus on macOS today; Tauri needs a third-party panel plugin, and its transparent windows
turn black on Windows.

## D-2 — Name, licence, repository

2026-11-27, Thomas.

Skald, at skald.icebit.app, MIT, public from the first commit. «Utter» was taken by another dictation app.

## D-1 — Build Skald rather than adopt Handy

2026-11-27, Thomas.

Handy (MIT) runs NB-Whisper as a custom model, but has no exact corrections and cannot bind right ⌘ alone. Skald
is a Norwegian-first product with its own vocabulary workflow, overlay and command line. Handy's issue tracker
is used as a list of problems Skald must avoid. The prototype it replaces, diktafon, stays as it is until
Skald takes over.
