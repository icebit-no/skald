# Build plan

How Skald behaves is in [design.md](design.md). This file says in which order it is built and what each
milestone contains. How a run works is in [working-method.md](working-method.md).

## M0 Repository and plan

- [x] Public repository `icebit-no/skald`, MIT.
- [x] Design, plan, decisions, research and working method as text in `docs/`.

## M1 Engine check and the core on macOS

Design: [Recording](design.md#recording), [Silence](design.md#silence), [Insertion](design.md#insertion),
[Vocabulary and corrections](design.md#vocabulary-and-corrections). Research: [Models](research.md#models),
[Stack](research.md#stack).

### M1a Engine check

Two pull requests, each with a report in `docs/research/`; they can run side by side. The engine and silence
items in M1b wait until both are merged, because they decide the binding and which models Skald can offer; the
workspace, the core, audio and input do not depend on them. Test clips are fetched
by a script from a pinned source with SHA-256 checks, not committed.

**NB-Whisper and VAD** (`docs/research/engine-check.md`):

- [x] Build transcribe.cpp with Metal. Convert NB-Whisper Large to GGUF with transcribe.cpp's converter and
      check on 10 Norwegian clips that its text matches whisper.cpp with NbAiLab's `ggml-model.bin`.
- [x] Check that the vocabulary prompt works with NB-Whisper in transcribe.cpp: as initial prompt, and carried
      into each 30-second window for a long take.
- [x] Run Silero VAD from transcribe.cpp on the same clips, including silent takes.
- [x] Choose the Rust binding: transcribe-rs, or our own over transcribe.cpp's C API. Say why.
- [x] Measure the time to transcribe 9 s of speech with NB-Whisper on Apple Silicon.

**Bokfink** (`docs/research/bokfink-gguf.md`):

- [x] Convert NB-ASR Bokfink02 (Qwen3-ASR 0.6B with NbAiLab's own tokenizer) to GGUF. Check that its text
      matches NbAiLab's `inference.py` on 20 clips. Find out whether transcribe.cpp takes the custom tokenizer,
      the language prefixes (`language Norwegian<asr_text>` and `language Norwegian Nynorsk<asr_text>`) and
      keyword context, and what is missing if not.
- [x] Measure the time to transcribe 9 s of speech with Bokfink on Apple Silicon.

### M1b The core

- [x] Cargo workspace: `skald-core` (configuration, vocabulary, corrections, history; no I/O), `skald-engine`
      (transcribe.cpp), `skald-audio` (capture, resampling, levels), `skald-input` (hotkey and paste), and the
      `skald` binary.
- [x] Right ⌘ hold with handy-keys: arm after 200 ms, cancel when another key joins, a watchdog for a missed
      release.
- [x] Capture with cpal, resampled to 16 kHz mono with rubato, level readings for the meter; the microphone
      chosen by the priority list.
- [x] The silence gate: level, VAD (at least 250 ms of speech), known phrases.
- [x] Transcribe with NB-Whisper Large on Metal, loaded once.
- [x] Greedy decoding until M3 measures beam search (D-71). transcribe.cpp decodes Whisper greedily only
      ([engine-check.md](research/engine-check.md#beam-search-three-ways-and-the-one-recommended)).
- [x] Insert by clipboard and ⌘V after the key is released; put the previous clipboard back unless the user
      chose to copy the text.
- [x] Vocabulary prompt and corrections from a TOML configuration; history of the five latest texts.
- [x] Runs from a terminal and can replace diktafon for daily use: built in #18; Thomas has dictated with it
      daily since 2026-11-28 and turned diktafon off on 2026-11-30 (#22).

## M2 The app on macOS

Design: [Overlay](design.md#overlay), [Menu](design.md#menu), [Settings](design.md#settings),
[First run](design.md#first-run), [Command line](design.md#command-line), [Identity](design.md#identity).

One binary, `skald` (D-25). New crates, one area each: `skald-overlay` (the GPUI overlay and its themes),
`skald-tray` (the menu bar item and its menu), `skald-control` (the local socket, its protocol and the command
line's commands), `skald-models` (downloading a model), `skald-settings` (the settings window, after the
overlay has set GPUI up), `skald-firstrun` (the first-run window), and `skald-ui` (what the two windows share).
The binary joins them.

- [x] Overlay on GPUI: a PopUp window that takes no focus, lets clicks through, is transparent and draws at
      60 fps; the states recording, carving, inserted, heard nothing, microphone changed and hands-free, in the
      three themes Runepinne (the default), Smidd jern and System.
- [x] Carving paced by the measured seconds of work per second of audio on this machine.
- [x] The themes Kjedelig and Gjennomsiktig renamed System and Usynlig, the old words still read; System
      carves in the Viking gold; a still preview of each theme for the settings window, drawn by the
      overlay's code (D-68).
- [x] Menu bar item with the ᚨ template icon: microphone, latest texts, bokmål or nynorsk, Kenningar,
      settings, quit.
- [x] Settings window with the tabs Generelt, Kenningar, Historikk and Om.
- [x] The app's words in nynorsk when Skriftspråk is nynorsk (D-66): the settings window, the first-run window,
      the menu and the overlay.
- [x] How many texts the history keeps, none, 3, 5 or 10, in Historikk and with `skald config set
      history_size`; «Tøm historikken» and `skald history clear` (D-79).
- [x] «Kopier siste tekst» at the top of the menu (D-113, Thomas, 2026-12-15): the newest text in one click, ⌘C
      while the menu is open on a Mac, the text as its tooltip, greyed while there is none.
- [x] The app: `skald` runs the overlay, the menu bar item and the settings window on GPUI, the dictation loop
      on a thread of its own and the socket beside them, `--terminal` without them; ⌃⌘X for a hands-free take;
      the overlay's messages for a text not inserted, a failed transcription and no microphone; the first-run
      window while the model or a permission is missing; Silero VAD inside the binary; start at login through
      SMAppService; `skald bench`. Built in #26; in Thomas's daily use since 2026-11-28 (#22).
- [x] First run: model download with progress (pinned revision, SHA-256), permissions, a test dictation.
- [ ] First run's choices (D-104, Thomas, 2026-12-03): a welcome step for a user who has never run Skald, with
      Skriftspråk, nynorsk proposed where the system names Norwegian Nynorsk first, and «Start Skald ved
      innlogging», ticked there; the model step lists the four models with size and a word for speed and one
      for how each hears, and the one chosen is written and downloaded. Built in the pull request that adds
      D-104; ticked once Thomas has gone through it from a fresh install on Windows.
- [ ] Skald shows that it started (D-106, Thomas, 2026-12-04): the user's start opens the settings window on
      Generelt, or the first-run window in its place; the system's start at login shows only the item, told by
      `--login` in the Run entry and the autostart entry and by the login item's mark on a Mac; a second start
      brings the running Skald's window forward and ends; «Start på nytt» comes back on Om, an idle restart
      quietly. Built in the pull request that adds D-106; ticked once Thomas has checked it on the Windows PC
      and on Omarchy, and a login on the Mac has stayed quiet.
- [x] `skald` command line over a local socket only the user can open; `--json` on every command; writes the
      configuration file directly when the app is not running.
- [x] Claude skill in `packaging/skills/skald/`, installed with `skald skill install`; `skald mcp`.
- [x] `skald start`, `skald stop` and `skald toggle` start and stop a take on every system, for a launcher, a
      button, a script or an agent, and are MCP tools; with `--print` the take's text is the answer and is not
      inserted (D-78).
- [x] App icon in granite: 1024, 512, 256, 128 and 64 px from the chosen drawing, own drawings for 32 and
      16 px, and the one-colour ᚨ for the menu bar, with the source they are rendered from.
- [x] `.app` bundle signed with Developer ID and notarized: built and signed in `packaging/macos/`; Apple
      notarized `v0.1.0-rc.1` and `v0.1.0-rc.2`, both stapled (2026-12-02).

## M3 Measurement

Design: [Audio in](design.md#audio-in).

- [x] Test set: 60 sentences with references in bokmål (`research/test-set/`), and `skald bench record` to read
      them into a folder `skald bench` reads.
- [x] The same 60 sentences in nynorsk, recorded with `skald bench record --nynorsk` into a folder of their own
      that `skald bench` transcribes to nynorsk (D-72).
- [x] Test set read with a good USB microphone, with the built-in Mac microphone and from a distance: the
      nynorsk set, 180 takes, the distance at about 1 m.
- [x] `skald bench`: word error rate and spacing errors (split or joined compounds), per configuration.
- [x] Compare greedy and beam 5, level normalisation, an 80 Hz high-pass, RNNoise, cutting the silence around
      the speech or not, and NB-Whisper against Bokfink as BF16 and as Q8_0 (Q5_K_M changed 9 of 48 texts in
      M1a and is left out). Keep what helps; write the numbers into `docs/research/`: [measurements.md](research/measurements.md),
      and D-73 for what was kept (a 1000 ms margin, nothing else). Greedy against beam 5
      on the nynorsk set: [beam-search.md](research/beam-search.md). NB-Whisper against Bokfink:
      [bokfink-bench.md](research/bokfink-bench.md).
- [x] Beam search 5 in transcribe.cpp's Whisper decoder, only if the comparison shows it helps (D-71): it does
      not, once the margin is a second (D-73).
- [x] Bokfink in the model choice, marked beta: Q8_0 from `icebit-app` on Hugging Face, Kenningar's words given
      to it as bare terms, its own silence phrase in the gate (research/bokfink-gguf.md). The model choice and
      switching in D-74; the terms, the silence gate, the control tags and long takes in D-75
      ([bokfink-kenningar.md](research/bokfink-kenningar.md)).
- [x] Nordlyd's December 2026 preview, 0.6B and 1.7B, converted to GGUF, checked against NbAiLab's script and
      measured on the nynorsk set against NB-Whisper and Bokfink, with Kenningar's words and with `<notranslate>`:
      [nordlyd.md](research/nordlyd.md). Nordlyd 1.7B Q8_0 makes the fewest word errors (8.8 %, 12.2 % at 1 m);
      the 0.6B gains nothing over Bokfink.
- [x] Nordlyd 1.7B in the model choice beside Bokfink, marked beta: Q8_0 from `icebit-app` on Hugging Face,
      hosted by Skald as Bokfink's is, with what D-74 and D-75 built for Bokfink (switching, Kenningar's words
      as terms, the silence gate, control tags, long takes); NB-Whisper Large stays the default (D-95).
- [x] NB-Whisper Large quantized (Q8_0 and the Q5 types, about 1.1 GB, as Kviskr ships it) measured on the nynorsk
      set against the F16 file Skald downloads: word errors, borrowed words, speed, memory, silence (Thomas,
      2026-12-02): [nb-whisper-quant.md](research/nb-whisper-quant.md). NbAiLab's own `ggml-model-q5_0.bin`
      (1.08 GB, at Skald's pinned revision) makes as many word errors as F16 (12.8 %, 242 against 243), writes 18
      of the 33 borrowed words against 16, and holds the silence gate, in a process of 1.7 GB against 3.8 GB.
- [x] NB-Whisper Large Q5 in the model choice beside the F16 file: NbAiLab's own `ggml-model-q5_0.bin`, from its
      repository at the revision Skald pins, with what D-74 built (switching, «Last ned og bruk», `skald model
      use` and `model_use`, the first run); the F16 file stays the default and keeps its id, so nothing is
      downloaded again (D-97).
- [x] A test set of Thomas's own developer dictation, which is how he uses Skald (Thomas, 2026-12-03): about 40
      of his real prompts, in nynorsk with English developer words and English stems with nynorsk endings,
      scored per model as word errors per 100 words, English terms written right and time per 10 s of speech,
      with and without his Kenningar and corrections. Recorded and run with `skald bench` on 2026-12-04, on the
      M4 Pro with a USB microphone. The prompts, the recordings, the results and his settings stay on his Mac
      and are not in this repository or on the site (Thomas, 2026-12-04).
- [x] A sentence NB-Whisper writes after the speech, «Det er greitt.» at the end of a long dictation (Thomas,
      2026-12-15): found to be a 30-second window holding only the second kept after the speech, measured on the
      nynorsk set and on long takes joined from it ([tail.md](research/tail.md)), and stopped by decoding with
      segment timestamps and taking out the segments that start after the speech (D-114).
- [x] Klang's Pianissimo for Norwegian (Parakeet 0.6B, CC BY 4.0) measured on the nynorsk set against the four
      models Skald offers: word errors, borrowed words, speed, memory, silence, Kenningar
      ([pianissimo.md](research/pianissimo.md)). It makes the fewest word errors (8.5 %, level with Nordlyd) at
      9 ms per second of audio and 0.70 GB.
- [x] Pianissimo in the model choice, marked beta: Klang's own Q8_0 from `KlangAI/pianissimo-no-gguf`, unchanged,
      with what D-74 built for Bokfink; the engine loads Parakeet models and counts their terms in words; Klang
      and NVIDIA credited with the licence; NB-Whisper Large stays the default (D-115).
- [x] Each model in Settings described in one or two sentences with the word errors, the time for ten seconds of
      speech and the memory Skald measured, and a line under the list on where the numbers come from (Thomas,
      2026-12-15); the first run keeps its short words (D-116).
- [x] «Slett» for what a model has on disk, downloaded or stopped part way, asked once with «Slett nå?», never
      for the model in use; a model's radio button takes a click only once it is downloaded, and «Last ned og
      bruk» is gone (D-117, Thomas, 2026-12-15).
- [ ] NB-Whisper's 30-second windows decoded while the key is still held, so a long take waits only for its last
      window after the release (Thomas, 2026-12-16; not in the round that makes 0.1.8). On a working day of his
      dictation with NB-Whisper Large on the M4 Pro, 192 takes, 14 % were over 30 s and held 45 % of the audio.
      The text came 2.7 s after the release at 30–60 s, 4.5 s at 60–90 s and 6.9 s at 118 s, against 1.5 s at
      20–30 s. Each window after the first starts where the last whole segment ended (D-114), so they run in order
      as the audio comes. transcribe.cpp runs a take in one call, so either Skald drives the windows or
      transcribe.cpp gets a patch. The start of the speech is found while recording; the segments after the
      speech and the silence gate stay at the release; a cancelled take throws the work away. Measured first on
      takes of one and two minutes: the same text as one call gives, and the wait after the release. Bokfink,
      Nordlyd and Pianissimo run a take in one call and are not changed.

## M4 Windows

Tried on Thomas's Windows 11 PC with an NVIDIA RTX GPU on 2026-11-30 and 2026-12-01; what was seen and what is
left is ticked in #57.

- [x] Right Ctrl hold, and a Vulkan build that says so plainly on a machine without Vulkan: the hold (#30, D-80)
      and Vulkan (#34) seen on the RTX PC (#57), 9 s of speech in about a second; with `TRANSCRIBE_BACKENDS=cpu`
      Skald says it found no Vulkan driver and works on the processor.
- [ ] Vulkan on AMD and Intel GPUs: not tried, for want of such a machine.
- [x] Icon and menu in the notification area (#42): seen on the RTX PC (#57), with the dots and the tooltip while
      recording and carving, light and dark, the menu, and the icon back after Explorer restarts.
- [x] Paste with Ctrl+V, the clipboard put back as it was: seen on the RTX PC (#57), with formatted text, an
      image, a file, Win+V's history and a password manager.
- [x] The overlay as a topmost window that takes no focus; a window running as administrator cannot receive the
      paste, and Skald says so; start at login. The pill is drawn on the RTX PC (#43, D-81), and Skald started at
      login after a restart there (2026-12-02); the focus staying, a click reaching the window under the pill, two
      monitors, «Animation effects» off and the administrator window were seen in #57, which closed on 2026-12-02
      with every check ticked.
- [ ] Zip and manifest in `icebit-no/scoop-bucket`, a winget manifest, signing through SignPath Foundation.
      The zip and the manifests' templates are in `packaging/windows/` (D-51); the winget manifest installs the
      setup (D-108) and passes winget's JSON schemas (the zip's earlier one passed `winget validate` in #57);
      the bucket gets its first manifest with `v0.1.0`, and signing waits for Thomas's application to SignPath
      Foundation.
- [x] Tested on a real Windows machine with an NVIDIA RTX GPU: #57 closed on 2026-12-02 with every check ticked.
- [ ] The overlay's System looks like Windows 11: a flyout in acrylic with 8 px corners, Segoe UI Variable,
      key caps in the hint, carving in the system's accent colour (D-92, #98). Built and seen in light mode
      on the RTX PC by Claude; ticked once Thomas has seen it in light and dark mode there.

## M5 Linux (Omarchy and Hyprland)

- [x] Hold-to-talk through the GlobalShortcuts portal, or Hyprland `bind`/`bindr` calling `skald start` and
      `skald stop`: built in #31, with the lines for Omarchy's Lua configuration (D-84); Thomas held right ⌘
      (`Super_R`, `o.bind_hold`) on Omarchy 4.5 on 2026-12-01 (#40). The portal's registration is fixed in #104
      (D-89).
- [x] Overlay as a layer-shell surface, insertion with wtype, icon through StatusNotifierItem (Waybar):
      insertion built in #33, the overlay in #35, the icon in #36; Thomas tried them on Omarchy 4.5 on
      2026-12-01 (#40), where the icon sits in the Omarchy shell's tray rather than Waybar's.
- [x] On Omarchy the settings and first-run windows take the current theme's colours (D-86, #103), and the
      overlay's System is a box in the theme, with its old look kept on every system as Rund (D-87); Thomas
      tried them on Omarchy and closed #40 on 2026-12-02.
- [ ] Vulkan build; AUR package `skald-bin`. The Vulkan build is built in #41, the tarball and the package in
      #51; ticked once M6's release pipeline publishes them. The pre-releases carry the tarball. The AUR closed
      registration of new accounts (seen 2026-12-02), so the first release ships the tarball without
      `skald-bin`, whose push the pipeline skips while `AUR_SSH_KEY` is unset.

## M6 Release and site

Design: [Site](design.md#site).

- [x] `THIRD-PARTY-NOTICES` written from Cargo.lock by `scripts/notices/` and checked in CI, and carried in the
      macOS bundle and the Windows zip (D-57); a README that says how to build and run Skald from source.
- [x] Release pipeline: notarize on the Mac runner, cask to `icebit-no/homebrew-tap`, manifest
      to `icebit-no/scoop-bucket`, AUR. Built in `.github/workflows/release.yml` (D-58), each release approved
      once and its secrets kept in the environment `release-keys` (D-59), tried by its dry run; ticked once
      Thomas has done the steps in `packaging/RELEASING.md` (the tap and the bucket, the mail forwarding, the AUR
      account, the keys and the secrets) and the first tag is released. `v0.1.0-rc.1` and `v0.1.0-rc.2` went
      through it, notarized; pre-releases skip the tap and the bucket, so their first push comes with
      `v0.1.0`. Only the three deploy keys reach the publish job's runner (#125). `v0.1.0` was released on
      2026-12-03, notarized, with the cask and the Scoop manifest pushed; the AUR waits for an account (below).
- [x] The Mac's disk image (D-101): `Skald-X.Y.Z.dmg` beside the zip, made from the stapled bundle by
      `packaging/macos/dmg.sh`, signed, notarized and stapled itself, and in `SHA256SUMS`; the site's download for
      the Mac. `v0.1.0-rc.5` carries one (rc.4 was tagged but never built).
- [ ] The Windows setup (D-103, Thomas, 2026-12-03): `Skald-X.Y.Z-setup.exe` beside the zip from 0.1.1, compiled
      with Inno Setup from the zip's files by `packaging/windows/setup.ps1`, installed, upgraded over a running
      Skald and uninstalled on the runner by `check-setup.ps1`, and in `SHA256SUMS`; for the user alone in
      `%LOCALAPPDATA%\Programs\Skald`, with a Start menu shortcut, «Legg skald til i PATH» ticked, and an entry in
      Settings › Apps whose version follows a Skald that updated itself; an uninstall that takes the folder off the
      PATH, deletes the speech models and keeps the settings and the history (Thomas, 2026-12-03); the site's
      download for Windows. Ticked once Thomas has installed a release's setup on the RTX PC, let it update itself,
      installed a newer setup over it and uninstalled it, with `skald` found in a new terminal before and the
      models gone after. Seen so far (2026-12-04): `Skald-0.1.1-setup.exe` installed on the RTX PC, and that
      Skald updated itself to 0.1.2.
- [x] Release check (D-98): while «Se etter nye versjoner» is on, Skald asks GitHub for its newest release 30
      seconds after it starts and then once a day, compares it with this build by semver, and tells of a newer
      one in Om (the package manager's command, or the release's page) with a gold dot on Om's tab and an entry
      in the menu. It never downloads or installs anything, and `skald config` sets the switch.
- [x] «Se etter ny versjon nå» (D-105, Thomas, 2026-12-03): a button in Om that asks GitHub at once, with the
      switch off too, greyed while it asks, and says beside it that this is the newest version, that a newer
      one is out, or that GitHub gave no answer; a newer release gets Om's notice, the dot and the menu's entry,
      and the download where Skald updates itself. `skald version check`, the MCP tool `version_check` and the
      skill ask the same way. The settings window opens 905 pt tall, so every tab shows whole, and on a small
      screen it leaves room for its title bar.
- [x] One switch for new versions (D-107, Thomas, 2026-12-04): Om's «Nye versjoner» holds one switch and the
      button. Where Skald updates itself it is «Oppdater Skald automatisk», and off, Skald never goes on the
      network by itself: a release found by hand gets «Oppdater nå», which downloads, checks and stages it for
      «Start på nytt». Elsewhere it is «Se etter nye versjoner». Help under the switch says what goes on the
      network and when. Both keys stay; updating by itself needs the check, so a file with the check turned off
      keeps Skald off the network. `skald config`, MCP, `skald version check` (`button`) and the skill say what
      the window says.
- [ ] The model's memory (D-111, Thomas, 2026-12-13): Talemodell and the menu say how much of the card's memory
      Skald takes, «Frigjør minnet» takes the model out of it, and it leaves by itself after an hour unused, or
      the time chosen. The next take loads it again while the user speaks, and the pill says «laster modellen …»
      if it is not ready at the release. `skald model free` and `load`, MCP and the skill do the same. Built, and
      measured on the M4 Pro; ticked once the numbers, the release and the loading are seen with Vulkan on the RTX
      PC.
- [x] Self-update for installs no package manager made, after 0.1.0, researched first (Thomas, 2026-12-02):
      [self-update.md](research/self-update.md). Thomas chose Skald's own updater on macOS, Windows and Linux,
      with «Oppdater Skald automatisk» as a setting of its own and an update at quit, on «Start på nytt» or
      when idle (D-99). It ships in the release after 0.1.0, in the three steps below.
- [x] The signature in the release pipeline (D-99): `update-sign` in `release-keys` signs `SHA256SUMS`, the
      release carries `SHA256SUMS.sig`, and the dry run signs with a throwaway key; the script that makes the
      key pair and keeps the private half in 1Password, the committed public key, and `packaging/RELEASING.md`.
      Ticked once the lead has made the key with the script and set `UPDATE_SIGNING_KEY`: done on 2026-12-03,
      the public half on main (#152).
- [ ] The updater in `skald-release` and the swap on macOS (D-99): the download, the signature, the checksum and
      the code signature checked, the update staged and swapped in at quit, at the next start, on «Start på
      nytt» or when idle; Om's lines and «Start på nytt», the menu's entry, «Oppdater Skald automatisk» with
      `skald config`, MCP and the skill. Ticked once Thomas has installed Skald from the zip on his Mac,
      granted it, let it update itself and dictated with its grants intact. Seen so far (2026-12-04): 0.1.1 from
      the disk image found 0.1.2 30 s after a start and staged it beside the bundle; the swap and the grants
      after it are left.
- [ ] The swap on Windows and Linux (D-99): the portable folder with its DLLs, and the tarball's files under
      the binary's prefix. Ticked once Thomas has run the steps on the RTX PC and on Omarchy. The RTX PC is done:
      the setup's 0.1.1 found 0.1.2, staged it, and was 0.1.2 after «Start på nytt» (2026-12-04). Omarchy is
      left.
- [x] `icebit-no/skald-site`: Astro on Cloudflare Pages, deployed from the site's repository by GitHub Actions
      (D-96). skald.icebit.app answers from Pages since 2026-12-02, with the same pages and headers as
      skald-site.pages.dev. On a 404 Cloudflare adds its bot-detection script, which the content security policy
      blocks, because Pages sends a 404 with `no-store` and without `no-transform`.
- [ ] Skald in the National Library's list of solutions built on NB-Whisper,
      [leverandorer.md](https://github.com/NbAiLab/nostram/blob/main/leverandorer.md) in NbAiLab/nostram: one
      fairly neutral paragraph in bokmål, as the page asks, by a pull request or by e-mail to ai-lab@nb.no, as
      the page says. After `v0.1.0` is out (Thomas, 2026-12-02); Thomas sends it.

## Waiting on Thomas

- The first release: the tap and the bucket repositories, forwarding for `skald@icebit.no`, the five Apple
  secrets, the tap's and the bucket's keys in `release-keys` and the pre-release `v0.1.0-rc.1` are done
  (2026-12-02), and `v0.1.0-rc.2`, with #99 and #107 in it, is released. `v0.1.0-rc.3` adds D-97 and D-98.
  Left: trying `v0.1.0-rc.3` (approved 2026-12-02), and then `v0.1.0`; an AUR account, once the AUR opens
  registration again, or another Arch channel (Omarchy's own repository is the candidate).
