# Design

How Skald behaves and looks. Everything a user reads in the app is Norwegian: the windows, the menu and the
overlay are in nynorsk when «Skriftspråk» is nynorsk, and in bokmål otherwise (D-66); the terminal, the command
line and the agents' tools stay bokmål. The quoted texts below are the app's own words in bokmål; each has its
nynorsk form beside it in the code.

## Recording

- Hold right ⌘ (macOS) or right Ctrl (Windows, Linux), or the key chosen in its place (D-61): a modifier alone,
  by side (⌘, Control, ⇧ or ⌥, the Windows or Super key, Ctrl, Shift or Alt), fn on a Mac, or a function key
  from F1 to F19. The take arms after 200 ms; another key pressed while it is held cancels the take. A mouse
  click counts as another key, since ⌘-click is a shortcut. Which side is held comes from the key's own event,
  never from the hardware's state per key, which names the wrong side on some keyboards. A function key held
  is kept from the app in front, which would act on it; a release its events miss ends at the cap.
- On Linux a Wayland desktop gives the keyboard to no program, so the desktop's own key binding holds the key:
  it runs `skald start` as right Ctrl goes down and `skald stop` as it comes up, or reports the key through the
  GlobalShortcuts portal. Skald then knows that key alone, so another key does not cancel the take, and a
  release the desktop never reports ends the take at the cap. The portal knows Skald by its desktop entry,
  `app.icebit.skald.desktop`; when it turns the shortcuts down, the terminal says why (D-89). The binding
  lines, in Hyprland's own language and in Omarchy's Lua (D-84), are in
  [packaging/linux](../packaging/linux/README.md), and a release installs them as `share/skald/hyprland.conf`
  and `share/skald/hyprland.lua`.
- The microphone opens when the key goes down, so the words said before the take arms are kept. A press that
  does not arm, as in ⌘C, closes it again and throws its audio away.
- So macOS shows its microphone indicator for a moment at each right-⌘ shortcut; that is accepted for the first words.
- A take ends when the key is released, at the cap, or when its microphone disappears.
- ⌃⌘X starts and stops a hands-free take on macOS, Ctrl+Win+X on Windows, where the Windows key stands for ⌘,
  and Ctrl+Super+X on Linux, where a key binding of the desktop runs `skald toggle`. Ctrl+Alt is AltGr on
  Norwegian layouts.
  While a hands-free take runs, the hold key starts nothing and other keys cancel nothing, so the user can type
  and use shortcuts; the chord itself never reaches the app in front.
- `skald start` starts a take and `skald stop` stops it, and `skald toggle` does whichever is due, so a
  launcher, a button, a script or an agent can drive dictation; the overlay, the sounds and the menu bar item's
  dots show the take as any other (D-78). On macOS and Windows no key is held behind a command, so there is no
  shortcut to tell apart from a take: the take is hands-free and starts at once, ⌃⌘X stops it as it stops any
  hands-free take, and `skald stop` stops one ⌃⌘X started. While the hold key holds a take, down alone, the
  commands leave it to the key. A `start` with no `stop` ends at the cap. On Linux the desktop's key bindings
  run these commands for the keys, so there `start` and `stop` are the hold key, with the 200 ms, and `toggle`
  the chord.
- A take is capped at 120 seconds. A sound plays when a take arms and another as its text is inserted, from
  the set the user chose ([Sounds](#sounds)).

## Sounds

«Spill av lyd når opptaket starter og slutter» turns the sounds on or off, and while they are on the set is
chosen under it; choosing one plays its start and then its end. Turning them on again brings back the set
chosen before. Skald's own sets also have a muted sound for «Hørte ingenting». A take cancelled by another key plays
nothing more, since a right-⌘ shortcut held a moment is common. Every sound of theirs is short, the start under 200 ms and the end under 400 ms, well below full scale and without a click
at either end. They are synthesized by `scripts/sounds/sounds.py` and built into the binary.

| Set | As a take arms | As its text is inserted | Hørte ingenting |
|---|---|---|---|
| Off, the switch turned off | Nothing | Nothing | Nothing |
| Systemets (standard) | macOS's Tink; on Linux the freedesktop sound theme's «audio-volume-change»; on Windows «Speech On» from its Media folder | Pop; «complete», on Omarchy the short «dialog-information» (D-85); «Speech Off» | Nothing |
| Runepinne | A knife's tap on dry oak | A soft wooden knock | A dull knock |
| Smidd jern | A small, bright anvil ping | A lower clink | A clank damped by the hand |
| Tromme | A soft tap near a frame drum's rim | A double tap | A tap with the hand on the skin |

On Linux the sounds play through pw-play or paplay; the system's sounds there play where the theme is
installed.

## Overlay

A pill near the bottom of the active screen, about 430 × 58 pt. It never takes focus and lets clicks through. On
Linux under Wayland it is a layer-shell surface, which the compositor puts on the output with the focus. Its
look is a theme, chosen under «Overleggets utseende» in Generelt; the states, their texts and their timing are the
same in every theme that shows them. The settings window has no themes.

| Theme | Look |
|---|---|
| Runepinne (standard) | A rune stick of dark oak: the level bars are knife notches, and the runes are cut with a knife behind the chisel |
| Smidd jern | A hammered iron plate with domed rivets; the gold edge is two Urnes-style serpents biting each other's tails |
| Rund | A capsule in the system's material and type, as macOS draws a HUD panel, light or dark as the system is. No ornament and no runes: the chisel line crosses the bars in the Viking themes' gold, a darker gold on a light panel. It can be chosen on every system |
| System | Looks like the system it runs on. On Omarchy, a box in the current Omarchy theme; on Windows, a Windows 11 flyout in acrylic; on macOS, a capsule of Liquid Glass (all below). Where Skald has no look of the system's own, on macOS before 26 and on Linux without an Omarchy theme it can read, System draws as Rund |
| Usynlig | Shows nothing, and the overlay's window never opens. The sounds and the menu bar item's dots still tell the state |

The configuration writes them `runepinne`, `smidd-jern`, `rund`, `system` and `usynlig`. Usynlig was called
Gjennomsiktig, and Rund, System's look until each system got its own, was called Kjedelig; `kjedelig`,
`gjennomsiktig` and nynorsk `usynleg` are still read as Rund and Usynlig.

**System on Omarchy** looks like the windows and the bar around it (D-87): a box whose corners are Hyprland's
`decoration:rounding`, with a 2 pt border in the theme's `accent` and its `background` at 92 % (94 % in a light
theme), so Hyprland's blur for the `skald` layer shows through; «skald» is set into the top border at the left,
as a terminal program titles a panel. The words are in the font fontconfig gives for `monospace`, the one the
bar and the terminals use: the theme's `foreground`, and its `dark_foreground` made readable on the background
for the quieter words. Opptak shows a small square in the theme's `red` and the level as block characters
(▁▂▃▄▅▆▇█): square bars standing on one line, eight heights, in the foreground. Rister carves no runes: the bars
the chisel has passed turn to the accent behind a block cursor █ that steps from bar to bar, and the bars still
ahead are the theme's `muted`. Håndfritt has a padlock drawn in outline in the accent. A message's border and
title are in the muted colour. The box follows a change of Omarchy theme while Skald runs.

**System on Windows** looks like a Windows 11 flyout (D-92): Windows' acrylic, the blur behind it under a
tint (40 40 40 at 78 % in dark mode, 243 243 243 at 82 % in light), with Windows' 8 px corners and a 1 px
stroke inside the edge (white at 9 % in dark mode, black at 7 % in light). The overlay's window is the pill
itself, so it has no shadow: Windows gives a pop-up none. The words are in Segoe UI Variable Text, Segoe UI
where it is missing: the time at 15 pt, the rest at 13, in Fluent's primary and secondary text colours,
light or dark as the app mode (`AppsUseLightTheme`) is. Opptak shows a round dot in Fluent's critical red
(#FF99A4 dark, #C42B1C light) and bars 3 pt wide with rounded ends in the secondary text colour. The hint's
keys are key caps, each with a 1 px edge and a 2 px bottom edge: «slipp [Ctrl]», and «[Ctrl] [Win] [X]
stopper» in a hands-free take. Rister carves no runes: the chisel line, the bars it has passed and Håndfritt's
padlock are the system's accent colour, its lighter shade (Light 2) on a dark plate and its darker (Dark 1)
on a light one, moved toward the text only as far as it must be to be seen; the bars still ahead are in
Fluent's disabled text colour. A message has an outlined info icon before it. The look follows a change of
mode or accent colour while Skald runs. On Windows 10 the corners stay square.

**System on macOS** looks like macOS 26 (D-93): a capsule of Liquid Glass, AppKit's `NSGlassEffectView` in
its regular style, clearer than Rund's HUD, so what is behind the pill shows through, with the light rim AppKit
gives the glass. The words are in SF Pro Text, 13 pt medium as in Rund, in the system's label colours
(`labelColor`, `secondaryLabelColor`). Opptak shows a round dot in `systemRed` as macOS 26 draws it (#FF4245
dark, #FF383C light) and bars 3 pt wide with rounded ends in the secondary label colour. The hint's keys stand
in small filled caps, ⌘ and ⌃ drawn: «slipp [⌘]», and «[⌃⌘X] stopper» in a hands-free take. Rister carves no
runes: the chisel line, the bars it has passed and Håndfritt's padlock, filled as macOS's symbol is, are the
user's accent colour (`controlAccentColor`), so Graphite, Purple or Orange chosen in System Settings shows in
the pill; an accent the glass would swallow, as yellow on light glass, is moved toward the words only as far as
it must be to be seen. The bars still ahead are in `tertiaryLabelColor`. The glass fades in and out with the
pill. The look follows light and dark mode and a change of accent colour while Skald runs. Before macOS 26,
which has no Liquid Glass, System draws as Rund.

The colours named below are the two Viking themes'; Rund uses the system's label colours, and their gold where
it carves, and System on Omarchy the theme's, on Windows Fluent's and the accent colour, and on macOS the
system's label colours and the accent colour.

The settings window shows each theme as a still miniature of the pill, drawn by the overlay's own code at the
moment that tells the themes apart: halfway through Rister, with runes cut behind the chisel and the bars still
to come in front of it. Rund's material cannot be seen through another window, so there it is one flat
colour of the panel; System's tile on Omarchy is the box in the current theme, on Windows the flyout with
its acrylic flattened to one colour (Fluent's fallback, #2C2C2C dark and #F9F9F9 light) and its shadow, and
on macOS the capsule with its glass flattened to one colour (#2C2C2E dark, #F2F2F4 light), a light rim along
its top, a hairline edge and its shadow; Usynlig draws no pill.

| State | What it shows |
|---|---|
| Opptak | A glowing ember-red dot, the elapsed time, the last 2.4 s as 40 bars (3 pt wide, 6 pt apart) scrolling smoothly at 60 fps, and the hold key to let go of: «slipp ⌘» for right ⌘, «slipp Ctrl» for right Control, on every system |
| Rister | On release the bars fold into the whole take; a gold chisel line moves across it, and behind it the bars, now 8 pt apart so each holds one rune, become runes: the dictated text transliterated to the Younger Futhark. «rister …» |
| Venter på modellen | «laster modellen …» in the place of «rister …», the take's bars folded but still 6 pt apart and the chisel not yet there, when a take ends before the model is in memory. Once it is, the row widens and Rister begins (D-111) |
| Hørte ingenting | «Hørte ingenting · lyttet på <mikrofon>» |
| Ikke satt inn | «Ikke satt inn · ligger i Siste tekster», when the text could not be inserted |
| Administratorvindu | «Administratorvindu · ligger i Siste tekster», on Windows, when the window in front runs as administrator and refuses the text |
| Transkriberingen feilet | «Transkriberingen feilet», when the model failed on the take |
| Ingen mikrofon | «Ingen mikrofon er koblet til», when a take arms without one |
| Mikrofon åpnet ikke | «<mikrofon> · kunne ikke åpnes», when a take arms on a microphone that cannot be opened: another program holds it, its audio format is not one Skald reads, or it went away a moment before |
| Mikrofon byttet | «<mikrofon> · koblet til, brukes nå», once, when the active microphone changes |
| Håndfritt | A padlock instead of the dot, and «⌃⌘X stopper» («Ctrl+Win+X stopper» on Windows, «Ctrl+Super+X stopper» on Linux); also for a take `skald start` began on macOS and Windows |

The chisel's speed comes from this machine's measured seconds of work per second of audio, kept from recent
takes, so it reaches the end about when the text arrives. Past 96 % it slows down instead of stopping. It never
carves the runes of a text that does not exist yet: until the text arrives, the bars it has passed are fresh
cuts. When the text arrives, the carved stretch shows its runes, the chisel runs to the end in 150 ms, the row
stands 0.4 s, and the pill leaves. The text is already where the cursor is by then, so nothing more is shown.

«laster modellen …» comes once the bars have folded, 280 ms after the release, so a wait too short to read shows
none. The wait does not count in the chisel's measured speed.

Hørte ingenting, Ikke satt inn, Administratorvindu, Transkriberingen feilet, Ingen mikrofon and Mikrofon åpnet
ikke stand 2 s, and Mikrofon byttet 2.5 s.

With reduced motion asked for, the pill shows each state without movement; the recording bars are a still picture
of the last 2.4 s, replaced once a second.

In nynorsk the hint is «slepp ⌘» and «⌃⌘X stoppar», and the messages read «Høyrde ingenting · lytta på
<mikrofon>», «Ikkje sett inn · ligg i Siste tekstar», «Administratorvindauge · ligg i Siste tekstar»,
«Transkriberinga feila», «Ingen mikrofon er kopla til», «<mikrofon> · kunne ikkje opnast» and «<mikrofon> ·
kopla til, blir brukt no», and the wait «lastar modellen …»; «rister …» is nynorsk too.

Transliteration to the Younger Futhark: a ᛅ, b/p ᛒ, c/g/k/q ᚴ, d/t ᛏ, e/i/j ᛁ, f ᚠ, h ᚼ, l ᛚ, m ᛘ, n ᚾ,
o/u/v/w/y/ø ᚢ, r ᚱ, s/x/z ᛋ, æ ᛅ, å ᚬ, and ᛫ between words.

## Silence

Whisper turns silence into «ja», «ja takk» or «den satt». Bokfink writes nothing for it in bokmål, but «Det er.»,
«Ja.» or «Takk.» in nynorsk, or one of the words it was given. Nordlyd writes nothing for digital silence or noise,
and «Ja.» or «Takk.» for room tone in nynorsk. Pianissimo writes nothing for digital silence, but a number such as
«2025» or «20» for noise and room tone. A take is transcribed only after these checks, in order:

1. **Level:** the loudest reading never reached speech level, so the model is not run.
2. **Speech detection:** Silero VAD finds less than 250 ms of speech. Silence before and after the speech is cut
   before the model sees the audio.
3. **Text after the speech:** NB-Whisper gives its text in segments with their times, and a segment that starts
   at or after the end of the last speech VAD found is taken out of the text. A take whose speech ends just
   before one of Whisper's 30-second windows ends leaves a window of nothing but the second kept after the
   speech, and NB-Whisper writes a closing phrase there, such as «Det er greitt.» (D-114,
   [research](research/tail.md)). This takes out text; it ends the take only when nothing else is left.
4. **Known phrases:** the whole text is a known silence phrase, or one of the words and names the model was given
   of Kenningar, and VAD found almost no speech. The list grows from real cases.

No model has a probability that a take held no speech which Skald can use, so the level and VAD are what keep
silence from the model. Any of the checks ends the take with «Hørte ingenting», and nothing is inserted; so does a
text with no word in it, only punctuation or nothing, once the tags a model writes for what is not speech, such
as `<laughter>`, are taken out.

## Insertion

The text is put on the clipboard and pasted with ⌘V (Ctrl+V) after the key is released, with a trailing space so
consecutive takes do not run together. Then the previous clipboard is put back, unless «Kopier også teksten til
utklippstavlen» is ticked. Corrections are applied before insertion. Numbers, dates and abbreviations go in as the
model writes them, «3.12.» or «pga» included (D-76).

Putting the previous clipboard back means reading it, and macOS may ask once whether Skald may do that. If the
user says no, the text stays on the clipboard. Contents marked concealed or transient, as password managers
mark a secret, are never read or put back; the text stays on the clipboard instead, so the secret is not
restored where the manager's own clearing can no longer reach it.

On Windows a window run as administrator refuses keystrokes from an app that is not, so Skald pastes nothing
into it, leaves the clipboard alone and says so (Administratorvindu); the text is in «Siste tekster». Windows
does not show Skald the hold key while such a window is in front either, so a take cannot start there.

On Linux the clipboard is read and set through Wayland's data-control protocol, and Ctrl+V comes from a virtual
keyboard (wtype). Wayland keeps no copy of what is copied, so contents Skald put back stay on the clipboard
while Skald runs and go when it quits, unless a clipboard manager keeps them. The text on the clipboard only for
the paste is offered as a secret, the mark clipboard managers skip there, and contents a password manager
marked the same way are neither read nor put back.

## Microphones

The user orders the microphones in Generelt. Skald uses the first one that is connected and falls back to the
next when it disappears. When none of them is connected, it uses the system's default input, then the first
connected microphone. A microphone whose id has changed, as when it is plugged into another port, is
recognised by its name. A microphone that disappears during a take ends the take with what was recorded; the
next take uses the next one.

On Linux the microphones are those PulseAudio's server lists, which PipeWire desktops run as
pipewire-pulse: its sources, each by the name the desktop's sound settings show, and none of the monitors that
record what an output plays. The server's default source is the system's default input, and a take records
from the source chosen. Without such a server they are ALSA's devices. A microphone unplugged during a take
is not noticed there yet: the server moves the take to its default source (D-88).

The menu's «Mikrofon» submenu switches at once by pinning the chosen microphone ahead of the order; while it
is unplugged the order applies, and «Bruk den første som er koblet til» removes the pin. `skald mic use` sets
the same pin, and `skald mic use --first` removes it. Bluetooth headsets drop to call quality while their microphone is open, so the help text
suggests putting them last.

## Vocabulary and corrections

**Kenningar**, after the skalds' kennings, is the context sent to the model before each take: a sentence that
shows inflected forms, then words and names, the most important last. NB-Whisper gets the sentence, then the
words. Bokfink and Nordlyd, both Qwen3-ASR models, get the words and names alone, as keyword context: separated
by spaces, a name of several words kept whole, and the most important first, since they heed the front of the
list where Whisper keeps the end. Pianissimo, a Parakeet model, gets the same list, as phrases its decoder is drawn
towards rather than text it reads. None of the three is sent the sentence, and Kenningar says so while one of them
is in use; with no words they are sent nothing. Bokfink and Nordlyd tend to write a word as it is listed, without
the ending that was said, so for them a word is best given in the form it is said. A meter shows the tokens the
model in use is sent, of the 223 it may take; for Pianissimo it counts words, since transcribe.cpp gives no token
count for a Parakeet model. For every model, what does not fit falls away from the front of the list, so the most
important names go last.

**Rettinger** are exact replacements for words the model hears right but writes wrong: «Post gres SQL» →
«PostgreSQL», «mercha» → «merget». Each rule counts how often it applies, so the rules that work are visible.
A rule matches whole words only and ignores case; a replacement written in lower case gets a capital first
letter where the text had one, so a sentence still starts with a capital. Where two rules match at the same
place, the longer match wins, and a replacement is never corrected again.

Both stand in the settings' Talemodell tab, under the model they fit (D-91).

## History

The latest texts, kept on this machine only: none, 3, 5 or 10 of them, 5 unless the user chooses otherwise
(D-79). They are in the menu under «Siste tekster» (click to copy), the newest also as «Kopier siste tekst», and
in the History tab, where a word can be clicked to correct it: «Bytt "mercha" med [merget]», with «Rett dette
automatisk neste gang» and «Legg til "merget" i Kenningar».

Historikk opens with «Tekster Skald tar vare på», a row of segments «Ingen», «3», «5», «10», with «Bare på denne
maskinen, i Siste tekster i menyen og her.» under the heading and «Tøm historikken» at the row's other end.
`skald config set history_size` sets the same number. Lowering it lets the oldest texts go at once, from memory
and from the state file; raising it brings none back. A number the window does not offer, written by a newer
Skald or by hand, is kept as written and that many texts are kept, at most 10; the row then says «Satt til 7 i
filen, så Skald tar vare på 7.»

With «Ingen» nothing is written to the state file, and Historikk and «Siste tekster» are empty, Historikk saying
«Skald tar ikke vare på tekstene.» A text that could not be inserted is the exception, since the overlay says it
is in «Siste tekster»: it stays there and in Historikk, in memory only, until the next take's text or a clearing
takes it away, and Historikk says «Teksten ble ikke satt inn, så den ligger her til neste opptak.» The clipboard is
left as Insertion says.

«Tøm historikken» asks once in place: it becomes «Tøm nå?» with «Avbryt» beside it, and only that second click
empties the history, in memory and on disk; «Avbryt» or another tab puts it back. It is greyed while there is
nothing to clear. `skald history clear` does the same. The correction counts are kept.

In nynorsk the row is «Tekstar Skald tek vare på», with «Berre på denne maskina, i Siste tekstar i menyen og
her.», and the texts read «Sett til 7 i fila, så Skald tek vare på 7.», «Skald tek ikkje vare på tekstane.»,
«Teksten vart ikkje sett inn, så han ligg her til neste opptak.» and «Tøm no?»; «Ingen», «Tøm historikken» and
«Avbryt» are the same in both.

## Menu

The menu bar item (notification area on Windows, Waybar on Linux) is ᚨ as a one-colour template icon, with a red
dot while recording and a gold dot while transcribing.

- Skald · <bokmål|nynorsk>
- «Hold høyre ⌘ for å snakke» (greyed)
- «Skald bruker 3,2 av 16 GB minne (20 %)» (greyed)
- «Frigjør minnet»
- «Kopier siste tekst» ⌘C
- Mikrofon ▸ · Siste tekster ▸ · Skriftspråk ▸
- «Versjon 0.1.1 er ute …», while a release newer than this build is known, or «Start på nytt med versjon
  0.1.1» once Skald has downloaded it and it waits to be installed (D-99)
- Innstillinger … ⌘,
- Avslutt Skald ⌘Q

A separator stands after the line on memory, after «Frigjør minnet», after «Skriftspråk» and before «Avslutt
Skald». «Versjon 0.1.1 er ute …», the
same words in nynorsk, opens the settings window on Om, which says how to update ([Settings](#settings), D-98);
«Start på nytt med versjon 0.1.1», the same words in nynorsk, restarts Skald into the new version once no take
is running (D-99). The item gets no dot of its own for either, since its gold dot means transcribing. The menu has no entry for
Kenningar: «Innstillinger …» leads to it, in Talemodell (D-91). On Windows and Linux the hint
reads «Hold høyre Ctrl for å snakke». «Skriftspråk» holds «Bokmål» and «Nynorsk», and the choice turns the
menu, the windows and the overlay with the text: in nynorsk the hint reads «Hald høgre ⌘ for å snakke», and
«Siste tekstar» and «Innstillingar …» change with it. VoiceOver reads the item as
«Skald», during a take «Skald · Opptak» or «Skald · Rister», and the pin as «Festet», «Festa» in nynorsk.

**Memory (D-111).** The line under the hint says how much of the memory the model computes in Skald takes, the
card's or a Mac's; «Talemodellen ligger i minnet» where the system does not say, «Laster inn talemodellen …» while
it loads, and «Talemodellen er ikke i minnet» once it has left. «Frigjør minnet» takes the model out of memory, and
is greyed while it loads. With the model out, the entry is «Last inn talemodellen nå», the icon is dimmed while no
take runs, and its name is «Skald · Minnet er frigjort». The hold key works all the while: the next take loads the
model. In nynorsk they read «Skald brukar …», «Talemodellen ligg i minnet», «Lastar inn talemodellen …»,
«Talemodellen er ikkje i minnet», «Frigjer minnet» and «Last inn talemodellen no». The numbers are as they were
when the model last came or went or a take ended.

In «Mikrofon» the microphone in use is ticked and the pinned one carries a pin; a pinned microphone that is
unplugged stays listed, greyed, and «Bruk den første som er koblet til» is ticked while nothing is pinned.
«Siste tekster» is greyed while it holds no text, as it is with «Ingen» but for a text not inserted
([History](#history)), and a long text is cut with «…» and shown whole as its
tooltip; Windows' menus have no tooltips, so there it shows its start and copies whole.

«Kopier siste tekst», the same words in nynorsk, copies the newest of «Siste tekster» whole in one click, as
choosing it in the submenu does (D-113). Its tooltip is that text, it is greyed while «Siste tekster» is, and on a
Mac ⌘C chooses it while the menu is open.

On Linux the item is a StatusNotifierItem, which Waybar shows: the rune in bone, for the dark panels Hyprland
desktops have, with the same dots. A click on it opens the menu. The pinned microphone is marked «festet» in
words, since the menu there has no pin, and the menu has no shortcuts and no tooltips.

**Starting (D-106).** Skald shows that it started when the user starts it. Opened from the Start menu, a
shortcut, Finder, Launchpad, Spotlight or a launcher, or as `skald` in a terminal without `--terminal`, it opens
the settings window on Generelt as its item appears. When the first-run window opens on that start, it opens in
the settings window's place, not beside it, and the settings window does not follow it. When the system starts
Skald at login, only the item appears. Started again while it runs, the running Skald opens its settings window
on Generelt, or brings it to the front on the tab it shows, and brings the first-run window to the front instead
while that is open. The second start then ends, and says «Skald kjører allerede, og innstillingene er åpnet
der.» in its terminal. On a Mac, opening Skald.app while it runs does the same. A start Skald cannot tell counts
as the user's, so nobody is left wondering whether Skald started.

Skald tells the system's start by what started it. On Windows the Run entry it writes for start at login runs
`skald.exe --login`, and on Linux the autostart entry's `Exec` gives `--login`; an entry Skald wrote before,
without it, is written again with it at the next start while start at login is on. Hyprland's `exec-once` and
Omarchy's `o.launch_on_start` give `skald --login` the same way (packaging/linux). A Mac's login item takes no
arguments, so there Skald reads the mark macOS gives the launch event of a login item (`keyAELaunchedAsLogInItem`)
as it finishes launching. `--login` is Skald's own argument and is left out of `skald --help`.

## Settings

| Tab | Holds |
|---|---|
| Generelt | Hold-to-talk key; bokmål or nynorsk; microphone order; the sounds, on or off, with their set; «Kopier også teksten til utklippstavlen»; start at login; «Overleggets utseende» (Usynlig, Runepinne, Smidd jern, Rund, System) |
| Talemodell | «Modell»: NB-Whisper Large, NB-Whisper Large Q5, NB-ASR Bokfink beta, Nordlyd 1.7B beta, Pianissimo beta, each with how it did in Skald's measurement and its size, and a badge that says whether the graphics card does the work; «Minnet på skjermkortet»: whether the model lies in memory and how much Skald takes of it, «Frigjør minnet», and after how long unused it leaves by itself (D-111); Kenningar: the sentence, the words with the token meter; the corrections with their counts, «+ Ny retting», «Prøv på en tekst» |
| Agenter | What `skald`, the skill and the MCP server let the user and an AI agent do; whether `skald` is on the PATH, with the line that puts it there; the skill's state, «Installer skillen» and `skald skill install`; `skald mcp`, with Claude Code's line as an example; each command with «Kopier» |
| Historikk | «Tekster Skald tar vare på» (Ingen, 3, 5, 10) and «Tøm historikken»; the latest texts, «Kopier», correct a word |
| Om | Version, and under it a newer release with how to update to it while one is known, or that Skald is downloading it or has it ready with «Start på nytt»; models and engine with their licences, what the loaded model computes on by its interface (Metal or Vulkan), where a model's file comes from when that is not its model card's repository, source link; one switch, «Oppdater Skald automatisk» where Skald updates itself and «Se etter nye versjoner» elsewhere, and «Se etter ny versjon nå» with its answer beside it (D-105, D-107) |

The settings are named «Tasten du holder inne for å snakke», «Skriftspråk», «Mikrofoner», «Spill av lyd når
opptaket starter og slutter», «Kopier også teksten til utklippstavlen», «Start Skald ved innlogging» and
«Overleggets utseende». Talemodell opens with «Velg talemodellen, og form den etter deg. Du kan også be en
AI-agent om å gjøre tilpasninger. Se Agenter.» in the quiet colour of help, as Agenter's opening text is, and
holds «Modell»,
then «Kenningar» with «Setningen» and «Ord og navn» under it on the left, and «Rettinger» and «Prøv på en tekst»
on the right (D-91). «Spill av lyd når
opptaket starter og slutter» is a switch in a row like the other two; while it is on, the sets «Systemets»,
«Runepinne», «Smidd jern» and «Tromme» ([Sounds](#sounds)) stand under it as radio buttons side by side, and
choosing one, with the mouse or the keyboard, plays its start and then its end. Turned off, the sets are hidden
and nothing plays; turned on, it brings back the set chosen before and plays it. Om opens with «Versjon 0.1.0»,
the licence and the source link centred over the site's line in runes; the wordmark is in the band above, and
«Nye versjoner» stands at its foot, with its one switch and «Se etter ny versjon nå» under it (New versions,
below). The
window follows the system's light or dark mode and looks the same on every system but one: on Omarchy it takes
the current Omarchy theme's colours, dark or light as the theme is, and changes with the theme while it is
open ([Identity](#identity)).

In nynorsk (D-66) the window is «Innstillingar», its tabs Generelt, Talemodell, Agentar, Historikk and Om, and the
settings «Tasten du held inne for å snakke», «Skriftspråk», «Mikrofonar», «Spel av lyd når opptaket startar og
sluttar», «Kopier også teksten til utklippstavla», «Start Skald ved innlogging» and «Utsjånaden på overlegget»;
Talemodell opens with «Vel talemodellen, og form han etter deg. Du kan òg be ein AI-agent om å gjere
tilpassingar. Sjå Agentar.»; Om holds «Oppdater Skald automatisk», or «Sjå etter nye versjonar» where Skald does
not update itself, under «Nye versjonar» and «Sjå etter ny versjon no», which answers «Spør GitHub …», «Du har den nyaste versjonen.»,
«Versjon 0.1.1 er ute.» or «Fekk ikkje svar frå GitHub. Prøv igjen seinare.», says «Last ned frå GitHub:» where
no package manager is named, and «Versjon 0.1.1 er ute.» with «Oppdater no», «Versjon 0.1.1 er ute og blir
lasta ned …» and «Versjon 0.1.1 er klar og blir installert når Skald startar på nytt.» while it updates itself; Talemodell holds «Modell», «Kenningar» with
«Setninga» and «Ord og namn», «Rettingar» and «Prøv på ein tekst»; the system's sound set is «Frå systemet», the
themes are Usynleg, Runepinne, Smidd jern, Rund and System, and Modell's badge reads «Akselerert av
skjermkortet», «Brukar prosessoren» or «Ikkje lasta enno».
Choosing Skriftspråk turns the whole window at once, its title and the empty fields' words with it.

A setting changed here, in the menu, with `skald` or in the configuration file takes effect at once; one changed
while a take runs takes effect when the take ends, so a take keeps the settings it started with. Nothing waits
for a restart (D-102). While the file cannot be read, a line above every tab says so in the colour of a warning:
«Skald kan ikke lese ~/Library/Application Support/Skald/config.toml, linje 4, så det som står der nå, er ikke
tatt i bruk. Innstillingene fra før gjelder til filen er rettet.», in nynorsk «Skald kan ikkje lese …, linje 4,
så det som står der no, er ikkje teke i bruk. Innstillingane frå før gjeld til fila er retta.», with the file's
whole path, and without the line when the file could not be opened. It goes once the file reads again.

Generelt shows whole without scrolling in the window as it opens, in light and dark mode, with five microphones
listed and the sounds on: two columns, the hold key, Skriftspråk and the three switches, the sets under the
sounds', on the left and the microphones on the right, then «Overleggets utseende» across the window (D-91). On
Linux it shows whole the same way, with the hold key's lines folded. The window opens 905 pt tall, so every tab
shows whole in bokmål and nynorsk, Om too at its tallest, with a downloaded release waiting for a restart
(D-105). It can be made no shorter. A screen that leaves less opens it shorter, with room for its title bar,
and that is then its minimum. When Generelt is taller than the window all the same,
with more microphones than fit or with the hold key's lines shown, it scrolls, and a thin scroll bar shows at
the window's right edge; while it fits there is none, and the tab looks as it would without one (D-94). Every
tab scrolls this way when it does not fit, and a tab opens at its top. Its
five themes are tiles, three to a row, in the order Usynlig, Runepinne (standard), Smidd jern, Rund, System:
each tile has the pill drawn small by the overlay's own code, wide enough to read its runes, and the theme's
name under it. Usynlig's tile is an empty frame, since it draws nothing; System's shows the look it has on this
system. The chosen tile has a gold edge; every tile's name has the same weight, so choosing one moves nothing.
The tiles are a radio group: a click, Space or Enter chooses one, the arrow keys move the choice and the focus to
the next or the previous, Tab stops only at the chosen one, and VoiceOver reads each by the theme's name. The
sound set's radio buttons behave the same way. In every radio group, Talemodell's and Skriftspråk's segments
too, the chosen option keeps the weight of the rest: its radio mark, or its gold, says which it is.

Talemodell holds the model and what fits it to the user: first «Modell», then the memory it takes, then Kenningar
and the corrections
([Vocabulary and corrections](#vocabulary-and-corrections)). «Modell» lists NB-Whisper Large, NB-Whisper Large
Q5 under it (the same model in NbAiLab's smaller Q5_0 file, D-97), NB-ASR Bokfink marked «beta», Nordlyd 1.7B
marked «beta», and Klang's Pianissimo marked «beta» (D-115). A model whose maker has not opened it to everyone
would be listed greyed with «Ikke åpnet for alle ennå»; none is now. Under each model's name stand one or two
sentences on how it did in Skald's own measurement (D-116): what it is best or weakest at, how many words of 100
it wrote wrong, how long it takes for ten seconds of speech, and how much memory it takes. NB-Whisper Large's reads
«Best på engelske lånord som «pushet». 13 av 100 ord feil, 1,5 sekunder per 10 sekunder tale, 3,7 GB minne.» The
sentences are the model registry's, in the window's standard. Under them a
quiet line starts with the model's size in gigabytes and says «lastet ned» once it is here: «3,1 GB · lastet ned»,
and «1,1 GB» with «Last ned» beside it. Under the list one quiet line says where the numbers come from: «Tallene
er fra Skalds egen test: 180 opptak på nynorsk, én stemme og tre mikrofoner, på en Mac med M4 Pro. På andre
maskiner går det raskere eller saktere.», in nynorsk «Tala er frå Skald sin eigen test: 180 opptak på nynorsk, éi
stemme og tre mikrofonar, på ein Mac med M4 Pro. På andre maskinar går det raskare eller seinare.» A download shows its
progress with «Stopp», and «Fortsett» after a stop. Only a model downloaded and checked can be chosen (D-117):
until then its radio button is dimmed and takes no click, so a model is downloaded first and chosen after.
Choosing a downloaded model switches to it while Skald runs: its row says «Lastes inn …» while Skald drops the
model in use and loads it, a take made meanwhile waits for it, and nothing restarts. `skald model use` and the
file switch the same way, and refuse a model that is not downloaded. A model that will not load leaves the one
before in use, and the setting goes back to it. In nynorsk the row says «Blir lasta inn …».

Every row with something of its model on disk, downloaded or stopped part way, has «Slett» at its end, to free the
space (D-117): a downloaded model «Slett» alone, a stopped download «Fortsett» and «Slett», a file never checked
«Sjekk filen» and «Slett». The first click turns it into «Slett nå?» with «Avbryt» beside it, in place of the
row's other button, as «Tøm historikken» asks, and only the second deletes; the row then reads as a model not
downloaded, with «Last ned», and the terminal says «NB-ASR Bokfink er slettet fra maskinen.» The model in use
has no «Slett», nor has a model while it downloads: choose another model, or stop the download, first. In nynorsk
it asks «Slett no?».

A badge at the end of «Modell»'s heading says what the loaded model computes on, as information the user cannot
set (D-83, D-91). The graphics card is good news, and the badge says so: «✓ Akselerert av skjermkortet», a
rounded chip with the tick, its edge and its words in the colour of what is done, on a Mac and on Windows and
Linux with a driver for the card. Without one it reads «Bruker prosessoren», quiet and with no tick, and on
Windows and Linux a line under the list adds «Med en Vulkan-driver for skjermkortet går det raskere.» Before a
model has loaded it reads «Ikke lastet ennå», quiet. The badge names no interface: Om says «Akselerert av
skjermkortet gjennom Metal.», «… gjennom Vulkan.» or «Bruker prosessoren.» under «Motoren», for whoever wants
to know. So the user sees at a glance whether the graphics card or the processor does the work — which the
terminal and the first-run window say too when the processor has to (First run).

**Memory (D-111).** Under «Modell» stands «Minnet på skjermkortet», or «Minnet i maskinen» on a Mac, where the
graphics card has no memory of its own, with «3,2 av 16 GB · 20 %» at the heading's end: Skald's part of the
whole. A box under it holds two rows. The first says «Talemodellen ligger i minnet» and that it is ready as soon
as the hold key is held, with «Frigjør minnet»; «Laster inn talemodellen …», with the button greyed; or
«Talemodellen er ikke i minnet», that the key is held as usual and the model loads while the user speaks, with
«Last inn nå». Under it the memory is one row of notches: Skald's part cut in gold, other programs' in the quiet
colour, and what is free only scored, each named below with its size. A row of notches with a chisel is on its way
to being full, as a download; this one has none. The second row is «Frigjør minnet når Skald ikke er brukt på» with
15 min, 30 min, 1 time, 4 timer and Aldri, an hour the default; the configuration writes the minutes as
`free_memory_after`, 0 for never, and a number the window does not offer is kept and told. A take or a loading
starts the time again. The numbers are asked for every other second while the window is open. Where the system does
not say, the heading is «Minnet», and the numbers and the row of notches are left out.

A model out of memory is loaded again when a take starts, by «Last inn nå», by `skald model load` or by `skald
transcribe`. One that will not load fails the take that asked for it, says why in the terminal, and is tried again
by the next.

Agenter opens with what `skald`, the skill and the MCP tools let the user and an AI agent do, naming no agent
and in the quiet colour of help (D-91),
then three sections, each command on one line in a box with «Kopier», cut in the middle on screen when it is too
long and copied whole.
«Kommandoen skald» shows where `skald` is found on the PATH, or «Ikke funnet på PATH.» and the line that puts it
there for how this Skald was installed: the program inside Skald.app, or one built from the source, is linked
into `~/.local/bin` when that is on the PATH and else into /usr/local/bin with `sudo`; Scoop makes its shim
again with `scoop reset skald`; any other copy on Windows adds its folder to the user's Path in PowerShell.
Homebrew's cask, skald-bin and the Linux tarball put `skald` on the PATH themselves. «Skillen» says that it
teaches an AI agent Skald's commands in the Agent Skills format several agents read, whether it is installed and
where, with «Installer skillen», which does what `skald skill install` does, and that command for a terminal.
«MCP-verktøy» gives `skald mcp`, the server any MCP client starts, and under «Eksempel for Claude Code:» `claude
mcp add --scope user skald -- skald mcp`.
The tab looks again each time it is chosen and when the window comes to the front on it, and shows whole
without scrolling in the window as it opens. Nothing on it is a setting: an agent does all of it through
`skald` already.

**New versions (D-98, D-107).** «Nye versjoner», at the foot of Om, holds one switch and the button «Se etter ny
versjon nå». The switch is the one that rules the daily check for how this Skald was installed:

- **Where Skald updates itself** (below): «Oppdater Skald automatisk». On, Skald asks GitHub once a day, and
  downloads, checks and swaps in a newer release it finds. Off, Skald never goes on the network by itself: it
  asks when the user clicks «Se etter ny versjon nå», and downloads a release it found when the user clicks
  «Oppdater nå».
- **Elsewhere**, where Homebrew, Scoop, the AUR or anything under `/usr` installed it, or Skald cannot replace
  itself: «Se etter nye versjoner». On, Skald asks GitHub once a day and tells of a newer release with
  how to get it; it never downloads one. Off, it asks only when the user clicks the button.

The switch is on until the user turns it off. While it is on, Skald asks GitHub for its newest release 30 seconds
after it starts, so the check never delays the start, and then once a day while it runs, by the clock, so a
machine that slept through the day asks when it wakes. It is one request,
`GET https://api.github.com/repos/icebit-no/skald/releases/latest`, with `User-Agent: Skald/<version>` and the
two headers GitHub's API asks for, its media type and its version. GitHub sees the request and the IP address
it comes from; nothing else is sent: no identifier, no setting, no cookie. The endpoint leaves out drafts and
pre-releases. Its release is compared with this build by semver, so a pre-release build, as 0.1.0-rc.2, hears
of 0.1.0, and a build of the same version or newer hears of nothing. A check that fails is one line in the
terminal and nothing in the windows, and the next comes a day later.

A release newer than this build puts a line under «Versjon 0.1.0», after a gold dot: «Versjon 0.1.1 er ute.
Oppdater med Homebrew:» and the command in a box with «Kopier», as Agenter's are, where Skald can tell which
package manager installed it: Homebrew's cask by its Caskroom, with `brew upgrade --cask skald`, and Scoop by
its folder, with `scoop update skald`. Where Skald updates itself and has not started downloading the release,
the line is «Versjon 0.1.1 er ute.» with «Oppdater nå», «Oppdater no» in nynorsk, under it. Elsewhere,
skald-bin, a build from the source, or a copy Skald cannot replace, it says «Versjon 0.1.1 er ute. Last ned fra
GitHub:» and links the release's page. Om's tab carries a
gold dot after its name while the release is known, and VoiceOver reads the tab «Om · ny versjon»; the menu has
its entry ([Menu](#menu)).
Nothing pops up: no window, no notification, no sound, and a take is never interrupted.

The switch stands in Om, by the version it is about, rather than in Generelt, which must show whole without
scrolling. Under it, in the quiet colour of help, Om says what goes on the network and when. Where Skald updates
itself: «Én gang om dagen spør Skald GitHub om det er kommet en ny versjon, laster den ned, sjekker signaturen og
bytter til den nye når Skald starter på nytt, avsluttes eller ikke er i bruk. Slått av går Skald aldri på nettet
av seg selv, bare når du trykker «Se etter ny versjon nå» eller «Oppdater nå». GitHub ser spørsmålet, nedlastingen
og IP-adressen din; ingenting annet sendes.», in nynorsk «Ein gong om dagen spør Skald GitHub om det har kome ein
ny versjon, lastar han ned, sjekkar signaturen og byter til den nye når Skald startar på nytt, blir avslutta eller
ikkje er i bruk. Slått av går Skald aldri på nettet av seg sjølv, berre når du trykkjer «Sjå etter ny versjon no»
eller «Oppdater no». GitHub ser spørsmålet, nedlastinga og IP-adressa di; ingenting anna blir sendt.» Elsewhere:
«Én gang om dagen spør Skald GitHub om det er kommet en ny versjon, og sier fra her og i menyen, men laster ikke
ned noe. Slått av går Skald aldri på nettet av seg selv, bare når du trykker «Se etter ny versjon nå». GitHub ser
spørsmålet og IP-adressen din; ingenting annet sendes.», in nynorsk «Ein gong om dagen spør Skald GitHub om det har
kome ein ny versjon, og seier frå her og i menyen, men lastar ikkje ned noko. Slått av går Skald aldri på nettet av
seg sjølv, berre når du trykkjer «Sjå etter ny versjon no». GitHub ser spørsmålet og IP-adressa di; ingenting anna
blir sendt.»

Turned off, Skald makes no request by itself, and the line, the dots and the menu's entry for a release the daily
check found go at once; a download the switch started stops and is deleted. Turned on, Skald asks at once when a
day has passed since it last asked, and where it updates itself downloads a release it knows of.

In the configuration the two switches are two keys, `update_automatically` and `check_for_new_versions`, and
`skald config set` sets either ([Command line](#command-line)). Where Skald updates itself, the daily check runs
while `update_automatically` is on; elsewhere while `check_for_new_versions` is on. Updating by itself needs the
check, so the two move together one way: turning `update_automatically` on turns `check_for_new_versions` on,
turning `check_for_new_versions` off turns `update_automatically` off, and a file read with the check off has
updating off. So `check_for_new_versions = false` keeps every Skald off the network, as it did before there was one
switch, and each key reads as Om's switch shows. Only the app with its menu bar item asks by itself; `skald
--terminal` and the commands never do, and `skald version check` asks once each time it is run (below).

**Asking now (D-105).** «Se etter ny versjon nå» is a button under the switch, «Sjå etter ny versjon no» in
nynorsk. It sends the daily check's request at once, to the same address with the same headers and nothing more,
and it asks while the switch is off too: the user asked this once, by hand, and the switch still means the daily
check alone. While it asks, it is greyed and «Spør GitHub …» stands beside it. Then the answer stands there,
quietly, until the window closes:

- «Du har den nyeste versjonen.», in nynorsk «Du har den nyaste versjonen.», when GitHub names no newer release;
- «Versjon 0.1.1 er ute.» for a newer one, which also gets the notice under the version, Om's dot and the menu's
  entry as the daily check gives them. Where Skald updates itself with the switch on, the download starts as it
  would after the daily check; with the switch off, the notice offers «Oppdater nå» (D-107);
- «Fikk ikke svar fra GitHub. Prøv igjen senere.», in nynorsk «Fekk ikkje svar frå GitHub. Prøv igjen
  seinare.», when no answer comes or Skald cannot read it, and the reason in the terminal.

Nothing pops up and nothing sounds. The answer stands beside the button rather than under the version: on a
screen that opens the window shorter, Om is taller than the window while a release is known, and the version is
then out of sight from the button. A check by hand counts as the day's, so the daily one comes a day after it; one asked while a
check is under way waits for that check's answer rather than sending a second request. The button has the
keyboard, focus ring and screen-reader label of Om's other buttons. `skald version check` asks the same way
([Command line](#command-line)).

**Updating itself (D-99), from the release after 0.1.0.** Skald updates itself where it can:

- the release workflow built it;
- no package manager installed it (Homebrew's cask, Scoop, skald-bin, or anything under `/usr` on Linux);
- the user can write where it lies;
- on a Mac, it runs from `Skald.app`.

That is Skald.app dragged from the disk image, the Windows setup's folder (the user's setup or winget's, D-108),
the zip or the tarball unpacked by hand;
a Skald started from the mounted image lies on a read-only volume. Elsewhere Om shows the notice above, and Skald
never asks for a password. There Om's switch is «Oppdater Skald automatisk», the same words in nynorsk (above).

**«Oppdater nå» (D-107).** With the switch off, a release found by «Se etter ny versjon nå» or `skald version
check` stands as «Versjon 0.1.1 er ute.» with «Oppdater nå» under it, a primary button with the keyboard, focus
ring and screen-reader label of Om's other buttons. A click downloads the release exactly as the switch would, and
the same lines follow: «… er ute og lastes ned …», then «… er klar …» with «Start på nytt». The switch stays off,
and turning it on and off again does not stop a download the user asked for.

When the check finds a newer release with the switch on, or the user clicks «Oppdater nå», Skald downloads three
files from that release on GitHub: `SHA256SUMS`, its
signature `SHA256SUMS.sig`, and its own archive. It checks the signature against the key built into it and the
archive against the signed checksum, unpacks the archive away from the installed copy, and on a Mac checks the
new bundle's Developer ID and team. Meanwhile Om's line reads «Versjon 0.1.1 er ute og lastes ned …»; then
«Versjon 0.1.1 er klar og installeres når Skald starter på nytt.», with «Start på nytt» beside it, and the
menu's entry becomes «Start på nytt med versjon 0.1.1». A download or a check that fails is one line in the
terminal, Om shows the notice with the release's page, and the next daily check tries again, or with the switch
off the next «Se etter ny versjon nå» after «Oppdater nå». Nothing pops up and
nothing sounds.

The new version takes the old one's place, never while a take runs:

- when Skald quits;
- at its next start, before the model loads, if a quit missed it;
- on «Start på nytt», which waits for a take to end;
- by itself when Skald is idle. Idle means all of these hold:
  - no take for 30 minutes, and the hold key not down;
  - no keyboard or mouse input to the machine for 10 minutes;
  - no Skald window open, no model downloading or loading, and the overlay not showing.

A Linux desktop that cannot tell how long its user has been away gets no idle restart. After «Start på nytt»,
in Om or the menu, Skald comes back with the settings window open on Om, so the user sees the new version
(D-106). After the restart it makes by itself when idle, it comes back as it was: its item in the menu bar or
notification area, and no window opened. A swap at the next start keeps what that start shows ([Menu](#menu),
Starting). Start at login stays as it was. The terminal says «Skald er oppdatert til 0.1.1.» on the first start
of the new version.

**The Windows setup (D-103).** From 0.1.1 Windows has a setup beside the zip, `Skald-X.Y.Z-setup.exe`, the site's
download for Windows. It installs the zip's files for the user alone in `%LOCALAPPDATA%\Programs\Skald`, with no
administrator prompt and no folder to choose, adds «Skald» to the Start menu (to the desktop only where the user
ticks it) and an entry «Skald» to Settings › Apps, offers «Legg skald til i PATH», ticked, and ends with «Start
Skald» ticked, which is the user's start ([Menu](#menu), Starting). It speaks bokmål, as Inno Setup's own Norwegian is. A newer setup installs in place, and closes a
Skald that runs from that folder first by Skald's own quit. The uninstaller does the same, removes the folder, the
shortcut, the entry, start at login and the folder on the PATH, and deletes the speech models in
`%LOCALAPPDATA%\Skald\models`, which take gigabytes. It says so, and that the settings and the history stay, in
`%APPDATA%\Skald` and `%LOCALAPPDATA%\Skald`. A Skald the setup installed updates itself as one from the zip does,
and at every start writes its version into the entry, so Settings › Apps and winget show the version that runs.
winget installs this setup, not the zip (D-108): for the user alone, silently, with the ticked defaults, so a Skald
from winget has the Start menu entry, the entry in Settings › Apps and `skald` on the PATH, and updates itself.

**Look: Linosnitt.** The settings window and the first-run window share the site's flat linocut print: the
identity's colours (on Omarchy the theme's), Eczar for headings with the heading echoed in Younger Futhark
runes beside it, Alegreya Sans for text, carved rules between sections, and the runes ᚴ, ᛋ, ᛅ, ᚼ and ᚨ marking
Generelt, Talemodell, Agenter, Historikk and Om. Controls stay plain controls with plain labels and visible
focus; the Viking character comes from colour, type, rules and runes, never from renaming. The drawings are in
the sketch round «Skald – innstillinger», direction A.

«Tasten du holder inne for å snakke» shows the key set by name, «Høyre ⌘» or «F13», with «Velg tast …»: the
field then shows «Trykk tasten du vil holde inne …», takes the next modifier pressed and let go alone or the
next function key, and Esc or «Avbryt» leaves the key as it was. It warns, and does not refuse, for right ⌥,
Alt Gr on a PC: «Høyre ⌥ trengs til @, [ ], { } og | på norsk tastatur.», and for left ⌘, left Control and left
⇧, which shortcuts and typing use: «Venstre ⇧ brukes når du skriver og i snarveier. Holder du den litt før neste
tast, starter et opptak som avbrytes når tasten kommer.», and for fn, whose Globe key macOS also gives a task of
its own: «🌐 gjør også det som står under Systeminnstillinger › Tastatur › «Trykk på 🌐-tasten for å». Sett den
til «Gjør ingenting» hvis du bruker 🌐 til Skald.» On Linux the desktop's key binding holds the key, so
the field gives the Hyprland lines that bind the key set (packaging/linux) in place of «Velg tast …», in the
language the desktop's configuration is written in (D-84): «Skrivebordet holder tasten. Med disse linjene i
Hyprland-oppsettet holder du høyre Ctrl:» for `bindn` and `bindrn`, or, where Omarchy's Lua helpers are
installed (`$OMARCHY_PATH/default/hypr/helpers.lua`), «Med dette i ~/.config/hypr/bindings.lua holder du
høyre Ctrl:» for one `o.bind_hold`, broken over four lines to fit the field. The lines are folded behind «Vis
linjene» under that sentence when the window opens, so Generelt fits it (D-94). Shown, they stand under the
button, which says «Skjul linjene», with «Kopier» beside it, which puts them on the clipboard as they go into
the configuration and then says «Kopiert»; in nynorsk «Vis linjene», «Gøym linjene» and «Kopier». The
overlay's hint, the menu and the first run's test name the key set: ⌘ drawn, any other in words.

## First run

1. For a user who has never run Skald, a welcome: Skriftspråk and start at login (D-104).
2. Choose the model and download it at a pinned revision, with size, progress and SHA-256: NB-Whisper Large,
   NbAiLab's own `ggml-model.bin`, unless the configuration names another or the user chooses another.
   NB-Whisper Large Q5 is NbAiLab's own `ggml-model-q5_0.bin` from the same repository; NB-ASR Bokfink and
   Nordlyd 1.7B are GGUFs converted from NbAiLab's weights and kept in `icebit-app/nb-asr-bokfink02-gguf` and
   `icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf` on Hugging Face. Pianissimo is Klang's own
   `pianissimo-no-Q8_0.gguf` from `KlangAI/pianissimo-no-gguf`, unchanged. Silero VAD (MIT, 1.2 MB) ships inside the app and is credited with the other notices; it is not downloaded.
3. Permissions: Microphone, and on macOS Accessibility «for tasten og innsettingen». macOS asks for the
   microphone with Skald's reason: «Skald tar opp det du sier mens du dikterer, og gjør det om til tekst på
   maskinen. Ingenting sendes fra maskinen.»
4. A test: «Hold høyre ⌘ og si "Hei, dette er en prøve"».

The window, «Kom i gang med Skald», shows the steps as «Velkommen», «Talemodell», «Tilganger» and «Prøv», and
opens on the first one not done, so on «Talemodell» whenever the chosen model is missing at start. «Velkommen»
is there only for a user who has never run Skald: one with no configuration file and nothing of any model in the
models folder. Anyone upgrading has one or the other, sees the three other steps as before, and is never asked
again. Over every step stands «Velkommen til Skald» and a line that counts the steps: «Fire steg, så er Skald
klar: velg skriftspråk, last ned talemodellen, gi tilgang og prøv.», or «Tre steg …» without the welcome. The
window is wide enough for the band to hold the wordmark and four steps.

«Velkommen» holds «Skriftspråk», with «Det du dikterer, blir skrevet på bokmål eller nynorsk, og Skald bruker det
samme i menyen og vinduene.» and Bokmål and Nynorsk as segments, as in Generelt. Nynorsk is chosen when the
system's preferred languages name Norwegian Nynorsk (`nn`) before any other Norwegian, so a system in English
with nynorsk further down its list gets nynorsk too; bokmål otherwise. Picking one turns the window's words at
once, its title with them. Under «Oppstart», «Start Skald ved innlogging» is a checkbox with «Da er Skald klar når
du har logget inn.» under it. It is ticked in this window, while the configuration's default stays off for a user
who never sees it. Last comes «Begge kan endres senere under Innstillinger › Generelt.» The two choices are the
window's until the user goes on from the step, by «Neste» or by another step in the band. Then both are written
to the configuration in one write, as Generelt and `skald config set` write them. Going back and on again writes
them again; closing the window on the step writes nothing. Start at login takes effect when the loop starts, as
the setting does, and on a Mac only for Skald.app. The segments are buttons Tab reaches, and the checkbox
toggles with Space; a screen reader reads each by its words. In nynorsk the step is «Velkomen»: «Fire steg, så
er Skald klar: vel skriftspråk, …», «Det du dikterer, blir skrive på bokmål eller nynorsk, og Skald brukar det
same i menyen og vindauga.», «Då er Skald klar når du har logga inn.» and «Begge kan endrast seinare under
Innstillingar › Generelt.»

«Talemodell» is headed «Velg talemodell» and opens with «Skald gjenkjenner talen din her på maskinen. Modellen
lastes ned én gang, og ingenting sendes fra maskinen. Du kan bytte senere under Innstillinger › Talemodell.» It
lists the models Settings' Talemodell lists, in the same order, as a radio group: NB-Whisper Large, chosen unless
the configuration names another, NB-Whisper Large Q5, and NB-ASR Bokfink, Nordlyd 1.7B and Pianissimo, each
marked «beta».
Each row's quiet line gives the model's size, then a plain word for its speed and one for how it hears:

| Model | Line |
|---|---|
| NB-Whisper Large | «3,1 GB · tar lengst tid · best på engelske lånord» |
| NB-Whisper Large Q5 | «1,1 GB · tar lengst tid · hører like godt» |
| NB-ASR Bokfink | «0,85 GB · rask · hører godt» |
| Nordlyd 1.7B | «2,2 GB · rask · best på avstand» |
| Pianissimo | «0,74 GB · raskest · hører godt» |

Once a model is here its line says «lastet ned» after the size. The words come from Skald's own measurement of
the five on one nynorsk set (research/nordlyd.md, research/nb-whisper-quant.md, research/pianissimo.md) and claim
no more than Settings' rows do. The milliseconds per second of speech were measured on one Mac's graphics card, and the word errors
belong to one person's voice. Shown as numbers, either would read as a promise for every machine, so only their
order is said. In nynorsk the lines read «tek lengst tid», «høyrer like godt», «raskast», «høyrer godt» and «lasta
ned».

Choosing a model, with the mouse, Space or the arrow keys, writes it to the configuration at once, as `skald
config set model` would, and the step then shows that model: what of it is on disk, and «Last ned» for it. Tab
stops at the chosen row, and a screen reader reads each row by its name and its line. While a download runs no
other model can be chosen, and «Avbryt nedlastingen for å velge en annen modell.» («Avbryt nedlastinga for å
velje ein annan modell.») stands under the list; a model downloaded before stays on disk when another is chosen.
Under the list the chosen model shows its name, size, licence and credit, then «Last ned», the progress with
speed and time left and «Avbryt», «Fortsett» after a stop, and a plain reason with «Prøv igjen» after an error.
Under that box comes where its file is downloaded from and the SHA-256 it is checked against.

The user may go on while the model downloads. Each permission shows its state, with «Gi tilgang» while the
system can still ask and «Åpne Systeminnstillinger» once it has refused, and is read again when the window
comes back to the front and each second while one is missing. Skald has no Dock icon and is not in the app
switcher, so the window comes back to the front by itself when a permission is granted and when the system's
microphone prompt is answered. On macOS the step says that macOS may ask once whether Skald may read the clipboard
(Insertion). A Skald started from a terminal, not as Skald.app, is listed under Tilgjengelighet and Mikrofon
as that terminal, since macOS asks on behalf of the process it holds responsible; the step then says so and
names the program to turn on, «Skald er startet fra Herdr Core, så macOS viser Herdr Core, ikke Skald, under
Tilgjengelighet og Mikrofon. Slå på Herdr Core der.», or «terminalprogrammet» when its name is not found.
The test take is inserted into a field in the window, «Teksten settes inn her»; when it does not arrive there,
the window shows «Skald hørte:» and the text. «Hopp over» leaves the test out and becomes
«Ferdig» once a take was heard; both wait until the model is checked and the permissions are granted. The
window has the settings window's look, and on Omarchy the current theme's colours as that window does
([Identity](#identity)).

On Windows and Linux the model computes on the GPU through Vulkan, on NVIDIA, AMD and Intel alike. A machine
with no Vulkan driver runs it on the CPU, and the window's «Talemodell» step says so: «Fant ingen
skjermkortdriver med Vulkan, så talemodellen regner på prosessoren og bruker lengre tid.» `skald --terminal`
prints the same line when the model loads, and Om shows what the model computes on (Settings).

## Command line

`skald` talks to the running app over a local socket only the user can open; when the app is not running it
writes the configuration file directly. Every command takes `--json`.

A change takes effect in the running Skald at once, or when the take under way ends, as one made in the settings
window does; so does an edit of the configuration file by hand, which Skald looks for once a second between
takes (D-102). A file that does not parse changes nothing: Skald keeps the settings it has and says in the
terminal what is wrong and on which line, and `skald config set` refuses until the file is mended.

| Command | Does |
|---|---|
| `skald last`, `skald history` | The latest text, or all of those kept |
| `skald history clear` | Empty the history, as «Tøm historikken» does |
| `skald fix list\|add\|remove` | Corrections |
| `skald vocab list\|add\|remove\|sentence` | Kenningar: the words, with the token count while Skald runs, and the sentence at the start |
| `skald config get\|set` | Key (`right-command`, `left-option`, `fn`, `f13`, …), bokmål or nynorsk, the overlay's look, copy to clipboard, start at login, the sound set (`off`, `system`, `runepinne`, `smidd-jern`, `tromme`), how many texts are kept (`history_size`: 0, 3, 5, 10), the minutes unused before the model leaves memory (`free_memory_after`: 15, 30, 60, 240, or 0 for never, D-111), whether to ask GitHub for a newer release (`check_for_new_versions`, D-98), whether Skald updates itself where it can (`update_automatically`, D-99); which of the two Om's switch shows and how they move together is in [New versions](#settings) (D-107) |
| `skald mic list\|use\|order` | Microphones and their order |
| `skald model list\|use` | Models, which are downloaded and which is a beta; `use` switches to a downloaded model, which a running Skald loads at once |
| `skald model free\|load` | Take the model out of memory, as «Frigjør minnet» does, or load it again now; both need a running Skald (D-111) |
| `skald version check` | Ask GitHub now whether a newer Skald is out, as «Se etter ny versjon nå» does, and print what came of it (D-105) |
| `skald transcribe <file.wav>` | Transcribe a file, so an agent can try a correction |
| `skald start`, `skald stop` | Start a take, and stop it so its text is inserted where the cursor is ([Recording](#recording)); `--print` gives the text back instead |
| `skald toggle` | Start or stop a hands-free take; `--print` as for the one it does |
| `skald bench <folder>` | Run a test set through the configurations and count errors |
| `skald skill install\|uninstall [--dir DIR]` | Install the Claude skill that teaches an agent these commands, or take it out |
| `skald mcp` | The same commands as MCP tools over standard input and output |

An exchange it is made for: «Skald skrev "mercha", det skal være "merget"» → `skald fix add "mercha" "merget"`
and `skald vocab add merget`.

With `--print`, the command that starts or stops a take waits for its text and prints it, and nothing is
inserted; with `--json` it answers the take's transcription as `skald transcribe` does, or why it heard
nothing. `skald start --print` waits until the take ends, by ⌃⌘X, `skald stop` or the cap, so one call takes
the user's dictation, which is how an agent asks for it. The take otherwise runs as any, with the overlay, the
sounds, the corrections and the history, and the clipboard is left alone (D-78).

`skald version check` is «Se etter ny versjon nå» for an agent (D-105). While Skald runs it asks the running
Skald, which checks as the button does: Om and the menu show what it finds, it counts as the day's check, and
where Skald updates itself with its switch on the download starts. While Skald does not run, the command sends
the same request itself and downloads nothing. It prints the answer Om gives, in bokmål: «Du har den nyeste
versjonen.», the notice's line with the package manager's command or the release's page, «Versjon 0.1.1 er ute.
Trykk «Oppdater nå» under Om i innstillingene, eller last ned fra GitHub:» with the page where Om offers «Oppdater
nå» (D-107), or that Skald is downloading the release or has it ready; and «Fikk ikke svar fra GitHub. Prøv igjen
senere.» with the reason when it fails.

The skill goes into Claude Code's own skills, `~/.claude/skills/skald`, or the folder named; an install replaces
Skald's files and leaves anything else in the folder alone. Agenter in the settings window installs it the same
way (Settings). Each MCP tool is a command named as it is on the
socket (`fix_add`, `mic_use`), takes the same arguments and answers with the same JSON as `--json`.

`skald --help` says how Skald runs with no command and names the key set in the configuration, read as the
commands read it, or the system's own when the file cannot be read or names a key Skald cannot listen for:
«hold høyre Super, snakk, slipp». On Linux it also says where the Hyprland lines are for this skald: the
settings window shows the hold key's, and all of them are in `share/skald` beside an installed skald
(`/usr/share/skald` for `/usr/bin/skald`), or in the Linux README on GitHub for a skald that came without them
(D-84).

## Audio in

Word errors grow with a distant or poor microphone; on Thomas's recordings they are misheard words, not spacing
errors (compounds split, words joined). Skald decodes greedily and
cuts the silence before and after the speech with a margin of one second. NB-Whisper decodes with segment
timestamps, so each 30-second window starts where the last whole segment ended, and the segments written after
the speech are taken out (D-114). Beam search 5, level normalisation, an
80 Hz high-pass and RNNoise were measured and left out (D-73, [measurements](research/measurements.md)).

## Site

skald.icebit.app, static Astro. Nynorsk at `/`, bokmål under `/nb`, the language switch in the corner. The page's
title is «Skald – norsk diktering og tale til tekst med lokal AI», the same words in both languages.

1. Hero: the longship concept, the wordmark, a line that says plainly what Skald is, «Norsk diktering som køyrer
   på di eiga maskin», the tagline «Du snakkar. Skalden skriv.» as the heading, the line «Hald inne ein tast,
   snakk, slepp. Teksten står der markøren er. Gratis og open kjeldekode.», and the download button for the
   visitor's system: while Skald has only pre-releases it says the first version is coming and leads to the
   install commands; once a release is out it is that release's file for the system, on a Mac the disk image
   where the release has one (D-101), on Windows the setup where the release has one (D-103).
2. «Slik verkar det»: one take from holding the key to the text being inserted, drawn on the page and running
   on its own, with its four steps under it: «Hald inne tasten», «Snakk», «Slepp», «Teksten står der». The key
   is the visitor's system's. Four stills where reduced motion is asked for.
3. Three points: «Alt blir på maskina»; «God på norsk», which links to the National Library's AI lab and
   quotes word errors per 100 words for NB-Whisper Large and for OpenAI's Whisper large-v3 from the National
   Library's paper, and names no dictation that was not measured the same way; «Mac, Windows og Linux». Under
   them, one picture split in three shows the theme System on macOS, on Windows 11 and on Omarchy, and under it
   three small pictures of the pill halfway through carving, as the settings window's tiles show the themes:
   Runepinne, Smidd jern and Rund. A line beside them says that Skald can look like the system or like one of the
   themes it comes with. All three pills in the large picture are Skald's own, clips recorded on each system.
4. The models: what NB-Whisper is; then Skald's own measurement of NB-Whisper Large, Bokfink, Nordlyd and
   Pianissimo, without NB-Whisper's Q5 file, which is the same model: a chart of the time
   for ten seconds of speech against word errors per 100 words on Thomas's nynorsk test set, each point named
   with its numbers and its download, labelled as Skald's own with how, on what and on which machine it was
   measured (an Apple M4 Pro, [pianissimo.md](research/pianissimo.md)), and that it is not comparable with FLEURS;
   then word errors per 100 words on FLEURS for each model with links, from the National Library's paper,
   Bokfink, Nordlyd and Pianissimo without a bar until they are measured the same way. The model Skald uses by
   default is marked «Standard», and those three «Beta», as the settings window marks them. The National Library
   and Klang are credited with their licences, Apache 2.0 and CC BY 4.0.
5. For AI agents: the command line and `skald skill install`.
6. «Om Skald»: Thomas's own note, in his nynorsk on both pages, signed «Helsing Thomas» without a date, with a
   rock-carving figure beside it and a plain link to his page on Buy Me a Coffee. The README carries the same
   note.
7. «Spørsmål og svar»: seven questions, each answered in a few sentences from what this document says: «Kostar
   Skald noko?», «Verkar Skald utan nett?», «Kan Skald skrive nynorsk?», «Kva for maskiner verkar Skald på?»,
   «Kva for talemodell brukar Skald?», «Kan eg rette ord som Skald skriv feil?» and «Er Skald laga med AI?».
   The last answers «Ja, skamlaust»: all of Skald is made by AI (Claude) as
   [working-method.md](working-method.md) describes, with the testing that runs on its own, the first ten days
   in numbers (first commit 27 November, 0.1.0 six days later, 185 pull requests, about 11 million tokens written
   and over 3 billion read), and Thomas's point that he needed Skald himself and let AI write it. Search engines
   get the same questions as FAQPage data.
8. Install commands (Homebrew, Scoop, winget, AUR), with the release's files once one is out, the disk image
   first for macOS and the setup first for Windows where the release has one; a package that is not there yet is
   marked «kjem seinare». Under them a line asks for faults and wishes, by e-mail to skald@icebit.no or as an
   issue on GitHub, and the footer lists the address too. Then «Sagaen», the changelog, from the releases that
   are not pre-releases, with no line under its heading: the three newest in view, and the older ones folded
   under «5 eldre versjonar», which opens without a script.

The site's texts do not call Skald's pill «overlegget»: they name Skald, or the theme. The site's own words say «AI»,
never «KI» (Thomas, 2026-12-03).

## Identity

| Token | Value | Use |
|---|---|---|
| soot | `#12100d` | Ground |
| hearth | `#1b1813` | Surfaces |
| iron | `#25211b` | Raised surfaces |
| seam | `#3a3329` | Lines |
| bone | `#ede4d0` | Text |
| ash | `#ab9f88` | Secondary text |
| ochre | `#c2412d` / `#e2664e` | Recording, the rune's paint |
| gold | `#d9a94e` / `#f0c674` | Carving, highlights, buttons |

The settings and first-run windows follow the system into light mode, with bone and soot turned around. There
a warning is `#bb3d2a`, a shade darker than ochre, so small text has 4.5:1 on the light ground; the chosen
tab's rune keeps ochre.

**On Omarchy** the two windows take the colours of the current Omarchy theme, its `colors.toml`, in place of
the identity's, and the theme's `mode`, not the system's, makes them dark or light (D-86). Each role takes the
theme's colour below where that colour holds the role's contrast, and is moved only as far as it must
otherwise, toward the theme's foreground, or toward black or white when even that falls short: text, links,
what is done and warnings 4.5:1 on the ground, the band and the fields, secondary text 6:1 or a step under
the text where the text stands lower, the edges of controls, the focus ring and the rune echo 3:1, and the
text on a gold fill 4.5:1 on it. A theme set while
Skald runs shows in the open windows within a second. A key the theme lacks takes the nearest it has. Off
Omarchy, and on a theme without a palette Skald can read, the windows keep the identity's colours.

| Role | The Omarchy theme's colour |
|---|---|
| Ground | `background` |
| The band, lists and boxes | Dark: halfway from `background` to `lighter_background`. Light: `dark_background` |
| Fields, buttons, a meter's track | Dark: `lighter_background`. Light: `background`, 60 % of the way to white |
| Text | `foreground` |
| Secondary text | `dark_foreground` |
| What cannot be chosen now, placeholders | Between the ground and the secondary text, at 4.5:1 |
| Rules and the lines between rows | `selection` where it stands 1.25–2.2:1 on the ground; else a step from the ground toward the text, at 1.5:1 |
| Edges of controls | `muted` |
| Gold as a fill: buttons, what is chosen | `accent` |
| Gold as a line or a dot, the focus ring, the rune echo | `accent` |
| Text on gold | `background` or `foreground`, whichever reads better on `accent` |
| Links | `accent` |
| What is done | `green` |
| Warnings | `orange` |
| The paint in the chosen tab's rune | `orange`, as it is |
| A switch's knob while it is off | Dark: the text. Light: the fields' colour |
| Selected text in a field | `selection` where the text reads 4.5:1 on it; else `accent` at 35 % |

Type: Eczar for display, Alegreya Sans for text, Noto Sans Runic for runes, IBM Plex Mono for code.

**Wordmark.** SKALD in strokes only, vertical and diagonal, stroke width 11 in a 364 × 100 box, mitre joins.
Strokes that meet another stroke have butt caps and end on its centre line; free ends are square:

```svg
<g fill="none" stroke-linejoin="miter" stroke-miterlimit="6">
  <path stroke-linecap="square" d="M60 6 L12 40 L54 62 L6 94"/>
  <g transform="translate(84 0)"><path stroke-linecap="square" d="M6 4 V96"/><path stroke-linecap="butt" d="M6 56 L59.9 2.1 M26 36 L60.6 100.85"/></g>
  <g transform="translate(166 0)"><path stroke-linecap="square" d="M4 96 L30 16.5 L56 96"/><path stroke-linecap="butt" d="M11.85 72 L42.9 56"/></g>
  <g transform="translate(244 0)"><path stroke-linecap="square" d="M8 4 V94"/><path stroke-linecap="butt" d="M8 92 L48.9 71.5"/></g>
  <g transform="translate(310 0)"><path stroke-linecap="square" d="M6 4 V96"/><path stroke-linecap="butt" d="M6 6 L54 50 L6 94"/></g>
</g>
```

**Icon.** ᚨ, ansuz, the rune of Odin, who gave people the mead of poetry; the Old English rune poem calls it «the
source of all speech». It is cut as a V-groove into light, coarse-grained grey granite and painted red ochre
inside the groove. The stone fills the rounded square that macOS icons share, with no frame line around the rune.
Light falls from the top left, so the shadow in the groove shows that the rune is cut, not painted on. The groove's
free ends are square at every size. The files from 64 px up are the large drawing; the 32 and 16 px files are
drawn again with a wider groove, half the grain at 32 px and none at 16 px. The menu bar icon is the flat rune in
one colour with a 2 pt stroke, without stone.

**Words.** Viking words appear only in «rister …», «Kenningar», «Sagaen» and the site's tagline. Everything else
says plainly what it does.
