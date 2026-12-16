# Skald's commands

Every command takes `--json` and then prints one JSON object with `running`: true when Skald was running and
carried the command out itself, false when the command read or wrote Skald's files directly. Over MCP
(`skald mcp`), each command is a tool named after it, taking the arguments named below and answering with the
same object, as `structuredContent` and as JSON text.

Put words with spaces in quotes. A word that starts with `-` goes after `--`:
`skald fix add -- "-aktig" "aktig" --json`.

## Texts

**`skald last`** · tool `last`. The latest text Skald inserted, after corrections:
`{"running", "last": {"text", "unix_ms", "microphone"}}`, with `last` null before the first take. `unix_ms`
is when the take ended, in milliseconds since 1970-01-01 UTC, or 0 when unknown.

**`skald history`** · tool `history`. The latest texts, newest first: `{"running", "texts": [...]}`, each
as in `last`. As many as `history_size` keeps: 5 unless the user chose otherwise, and none when it is 0, so an
empty list may mean the user keeps no texts rather than that there were none.

**`skald history clear`** · tool `history_clear`. Empties the history, in memory and on disk, as «Tøm
historikken» in the settings window does: `{"running", "cleared"}`, how many texts went, 0 when it was empty.
The texts cannot be brought back, so run it only when the user asks.

## Corrections

**`skald fix list`** · tool `fix_list`. `{"running", "corrections": [{"from", "to", "applied"}]}`, in the order
the user keeps them; `applied` counts how often the rule has changed a text.

**`skald fix add <from> <to>`** · tool `fix_add` with `from` and `to`. Writes `to` wherever the model writes
`from`. `{"running", "from", "to", "previous"}`: `previous` is the replacement a rule for the same words had
before, null for a new rule, and equal to `to` when nothing changed.

How a rule matches: whole words only, where letters, æøå included, and digits make a word and spaces,
punctuation and hyphens end it, so «Post gres SQL-databasen» holds «Post gres SQL». Case is ignored, and a
replacement written in lower case takes a capital first letter where the text had one. Where rules overlap,
the leftmost match is taken, then the longest, then the earlier rule, and a replacement is never corrected
again.

**`skald fix remove <from>`** · tool `fix_remove` with `from`. `{"running", "from", "to"}`, the rule removed;
`not_found` when no rule has those words.

## Kenningar

**`skald vocab list`** · tool `vocab_list`. `{"running", "sentence", "words", "tokens"}`. `words` are in prompt
order, the most important last. `tokens` is `{"used", "limit"}` while Skald runs and null when it does not,
since counting needs the loaded model.

**`skald vocab add <word>`** · tool `vocab_add` with `word`. Adds the word last.
`{"running", "word", "changed", "tokens"}`; `changed` is false when the word was there already, and it then
keeps its place. One word or name at a time.

**`skald vocab remove <word>`** · tool `vocab_remove` with `word`. Takes the word out, written exactly as
`vocab list` shows it. Answers like `vocab add`.

**`skald vocab sentence <sentence>`** · tool `vocab_sentence` with `sentence`. Replaces the sentence
at the start of Kenningar; an empty one removes it. Answers like `vocab list`.

## Settings

**`skald config get [<key>]`** · tool `config_get`, with `key` or without. All settings,
`{"running", "settings": {"<key>": <value>}}`, or one, `{"running", "key", "value"}`.

**`skald config set <key> <value>`** · tool `config_set` with `key` and `value`. `{"running", "key", "value"}`,
with the value as stored: a string, true or false, or a number.

| Key | Values |
|---|---|
| `hold_key` | `right-command`, `right-control`, `right-shift`, `right-option`, `left-command`, `left-control`, `left-shift`, `left-option`, `fn`, `f1–f19` |
| `language` | `bokmal`, `nynorsk` |
| `overlay_theme` | `runepinne`, `smidd-jern`, `rund`, `system`, `usynlig` |
| `copy_to_clipboard` | `true`, `false` |
| `start_at_login` | `true`, `false` |
| `sound_set` | `off`, `system`, `runepinne`, `smidd-jern`, `tromme` |
| `history_size` | `0`, `3`, `5`, `10` |
| `free_memory_after` | `0`, `15`, `30`, `60`, `240` |
| `check_for_new_versions` | `true`, `false` |
| `update_automatically` | `true`, `false` |

`usynlig` shows no overlay at all; the sounds and the menu bar item's dots still tell the state. `system`
looks like the system it runs on (on Omarchy the current theme's colours), and `rund` is a capsule in the
system's material. The old names `kjedelig` and `gjennomsiktig` are still taken, and read back as `rund` and
`usynlig`.
`history_size` is how many of the latest texts Skald keeps; `0`, also taken as `ingen`, keeps none, and
lowering it lets the oldest go at once. It reads back as a number.
`free_memory_after` is the minutes without a take after which the speech model leaves memory, the graphics
card's where it computes there; the next take loads it again while the user speaks. `0`, also taken as `aldri`,
keeps it there for as long as Skald runs. It reads back as a number.
The settings window has one switch for new versions, and which key it shows depends on how Skald was
installed. Where Skald updates itself (the disk image, the Windows setup whether the user or winget ran it, the
zip or the tarball unpacked by hand), the switch is «Oppdater Skald automatisk», `update_automatically`: on,
Skald asks GitHub once a day, downloads a newer release, checks its signature and installs it when Skald
restarts, quits or is idle, never during a dictation; off, Skald never goes on the network by itself, and the
user updates with «Oppdater nå» in Om. Elsewhere (Homebrew, Scoop, the AUR, a build from source), the switch is
«Se etter nye versjoner», `check_for_new_versions`: on, Skald asks GitHub once a day and Om and the menu say so;
off, it never asks by itself. GitHub sees the requests and the address, and nothing else is sent.
Updating by itself needs the check, so `update_automatically true` turns `check_for_new_versions` on, and
`check_for_new_versions false` turns `update_automatically` off. So `check_for_new_versions false` keeps any
Skald off the network, `update_automatically true` turns the daily check on everywhere and updating where Skald
can, and `update_automatically false` stops a Skald that updates itself from going on the network by itself
and changes nothing where a package manager updates it.
`true` and `false` are also taken as `ja` and `nei`, or `på` and `av`. A key may be written with hyphens.
The rest of the configuration has commands of its own: the model `skald model use`, the microphones
`skald mic`, Kenningar `skald vocab`, the corrections `skald fix`.
A change takes effect in the running Skald at once; one made while a take runs takes effect when the take
ends. There is no need to restart Skald. An edit of the configuration file by hand is picked up the same way.
While the file does not parse, Skald keeps the settings it had, and `config set` answers with the error and
the line until the file is mended.

## Microphones

**`skald mic list`** · tool `mic_list`.
`{"running", "microphones": [{"name", "position", "connected", "pinned", "active"}], "pinned", "active"}`.
`position` is the place in the order, from 1, or null when the microphone is not in it; `active` is the one
the next take uses.

**`skald mic use <name>`** · tool `mic_use` with `name`. Uses this microphone ahead of the order while it is
connected. `skald mic use --first`, or the tool without `name`, removes that choice, so the first connected
microphone in the order is used. `{"running", "pinned"}`. The name as `mic list` gives it; case is ignored.

**`skald mic order <name> ...`** · tool `mic_order` with `names`, a list. Sets the whole order.
`{"running", "order"}`. A Bluetooth headset drops to call quality while its microphone is open, so suggest
putting one last.

## Models

The speech models are made by the National Library of Norway (Nasjonalbiblioteket), but for Pianissimo, which
is made by Klang:

| id | name | |
|---|---|---|
| `nb-whisper-large` | NB-Whisper Large | The default; NbAiLab's own file, 3.1 GB |
| `nb-whisper-large-q5` | NB-Whisper Large Q5 | The same model in NbAiLab's own Q5_0 file, from the same repository, 1.08 GB. As many word errors as the default in Skald's measurements, with under half the memory; given Kenningar as the default is |
| `nb-asr-bokfink` | NB-ASR Bokfink | Beta; four to five times faster. A GGUF converted from NbAiLab's weights, from `huggingface.co/icebit-app/nb-asr-bokfink02-gguf`, 850 MB |
| `nordlyd` | Nordlyd 1.7B | Beta; the fewest errors in Skald's measurements, and by far at a distance. NbAiLab's December 2026 preview, a GGUF converted from its weights, from `huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf`, 2.19 GB |
| `pianissimo` | Pianissimo | Beta; as few errors as Nordlyd in Skald's measurements, the fastest and the smallest. Klang's own GGUF, from `huggingface.co/KlangAI/pianissimo-no-gguf`, 744 MB |

A model is downloaded in Skald's settings window (Talemodell › Modell), not by `skald`.

**`skald model list`** · tool `model_list`.
`{"running", "models": [{"id", "name", "beta", "downloaded", "active"}]}`; `active` is the model the
configuration names.

**`skald model use <id>`** · tool `model_use` with `id`. Switches to a downloaded model, by its id or its name;
`invalid` when it is not downloaded. `{"running", "id", "name"}`. A running Skald loads it in place of the
one in use within seconds, and a take made meanwhile waits for it; if it will not load, Skald goes back to
the model before and the configuration names that one again.

**`skald model free`** · tool `model_free`. Takes the model out of memory, as «Frigjør minnet» in Skald's menu
does, for a user who needs the memory for something else. `{"running", "id", "name", "in_memory"}`, with
`in_memory` false. The key still works: the next take or `transcribe` loads the model again. Skald does the same
by itself after `free_memory_after` minutes without a take.

**`skald model load`** · tool `model_load`. Loads it again now, and answers once it is there, with `in_memory`
true. Both answer `not_running` without a running Skald.

## Transcribing

**`skald transcribe <file.wav>`** · tool `transcribe` with `path`, the file's full path. Transcribes the file
as a take and applies the corrections:
`{"running", "text", "model_text", "corrections": [{"from", "to"}], "heard_nothing"}`. `text` is what Skald
would insert and `model_text` the model's text before corrections, both null when Skald heard nothing;
`corrections` are the rules that changed the text; `heard_nothing` is null, or why: `below_speech_level`,
`too_little_speech`, `no_words` or `known_phrase`. Without a running Skald, the command loads the model
itself first.

## Takes

**`skald start`** · tool `start`. Starts a take as the user starts one: the overlay shows, the start sound
plays, and Skald records from the user's microphone until `skald stop`, the hands-free shortcut (⌃⌘X on
macOS, Ctrl+Win+X on Windows, Ctrl+Super+X on Linux) or the 120-second cap. Then it inserts the text where the
user's cursor is, in whatever app has the focus. The text is not printed; `skald last` has it a few seconds
after the take ends. On macOS and Windows the take is hands-free and starts at once, and keys the user
presses meanwhile neither start nor cancel anything. A take the user holds with the key to talk is theirs:
`start`, `stop` and `toggle` leave it alone.

**`skald stop`** · tool `stop`. Stops the take `start` began, or one the user started hands-free, and its
text is inserted.

**`skald toggle`** · tool `toggle`. Starts a hands-free take, or stops the one running.

**`--print`** · `print` true on the tool. The text comes back to the command and is not inserted, and the
clipboard is left alone; the take is otherwise as any, with the overlay, the sounds, the corrections and the
history. `skald stop --print` answers once the take it stopped is transcribed. `skald start --print` waits
until the take it started has ended, by the user's hands-free shortcut, `skald stop` or the cap, so one call
takes the user's dictation; a `start --print` while a take runs answers at once with no text. In text, the
command prints the text alone.

Each answers `{"running", "take", "changed", "transcription"}`: `take` is the take the command left running,
`none`, `held` (the user holds the key, and the take ends when they let go) or `hands_free`, and `changed` is
false when the command found the take as it asks, as a `start` while a take runs. `transcription` is null
without `--print`, or when the command started or stopped no take; with it, it is the take's, as
`skald transcribe` answers for a file: `{"text", "model_text", "corrections", "heard_nothing"}`. A take that
gave no text, cancelled or without a microphone, answers `failed` with the reason. `not_running` while Skald
is not running.

On Linux the desktop's key bindings run these commands for the keys, as in Hyprland's
`bindn = , Control_R, exec, skald start`, `bindrn = CTRL, Control_R, exec, skald stop` and
`bind = CTRL SUPER, X, exec, skald toggle`, or, in Omarchy's Lua configuration (`~/.config/hypr/bindings.lua`),
`o.bind_hold("Control_R", "Start Skald (push-to-talk)", "skald start", "Stop Skald (push-to-talk)", "skald stop",
{ non_consuming = true })` and `o.rebind("SUPER + CTRL + X", "Toggle Skald (hands-free)", "skald toggle")`.
There `start` and `stop` press and release the key under its rules: the take arms once the key has been down
for 200 ms, and it is `held`.

## New versions

**`skald version check`** · tool `version_check`. Asks GitHub now whether a newer Skald is out, as «Se etter ny
versjon nå» in the settings window does, with the request the daily check sends; GitHub sees it and the address
it comes from, and nothing else is sent. It asks whether `check_for_new_versions` is on or off. `{"running",
"version", "newer"}`: `version` is this build's, and `newer` is null when it is the newest, or
`{"version", "page", "update"}`. `update` says how this Skald gets the release: `{"how": "command", "manager",
"command"}` for the package manager that installed it, `{"how": "page"}` to download it from `page` by hand, or,
where Skald updates itself, `{"how": "button"}` while `update_automatically` is off, when the user clicks
«Oppdater nå» under Om in the settings window, and `{"how": "downloading"}` and `{"how": "ready"}`, when it
installs on the next restart. A running Skald also shows the release in its settings window and menu, counts
the check as the day's, and downloads the release where it updates itself with `update_automatically` on;
without a running Skald nothing is downloaded. With no answer
from GitHub, or one Skald cannot read, it answers `failed`, «Fikk ikke svar fra GitHub. Prøv igjen senere.»,
with the reason in brackets. Run it only when the user asks.

## Errors

`{"error": {"code", "message"}}`, with the message in bokmål for the user. The exit code is 1, or 2 for
`usage`.

| Code | Means |
|---|---|
| `usage` | Wrong arguments; the message shows how the command is used |
| `not_found` | No such correction, word, microphone, model or setting |
| `invalid` | A value the setting or command does not take |
| `unreadable` | A file Skald keeps cannot be read as it is; the message names the file and the line |
| `io` | Reading or writing a file, or reaching Skald, failed |
| `version` | Skald was updated while it ran; it must be quit and started again |
| `protocol` | Skald answered with something this command does not understand |
| `failed` | The work itself failed, such as loading the model |
| `not_running` | Skald is not running, and the command works only while it runs |

## Installing

`skald skill install [--dir DIR]` writes this skill into `~/.claude/skills/skald` (or DIR), replacing an older
copy; `skald skill uninstall [--dir DIR]` takes it out. `skald mcp` serves the tools above over standard input
and output; these three are commands only, not tools.
