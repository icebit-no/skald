# Text after the speech: closing phrases at the end of a window

M3, a follow-up to [measurements.md](measurements.md). Thomas noticed on 2026-12-15 that his long dictations
often ended in a sentence he had not said, «Det er greitt.». Measured on 2026-12-15.

**In short.**

- **The cause is Whisper's 30-second window.** Without timestamps, transcribe.cpp decodes Whisper in fixed
  30-second windows, each starting where the last ended. Skald keeps a second of audio after the last speech
  (D-73). When the speech ends within the last second of a window, that second spills into a window of its own
  that holds nothing but room tone. NB-Whisper writes a closing phrase there: «Det er fint.», «Det er bra.»,
  «Takk.», «Takk for invitasjonen!», «Det er greitt.».
- **NB-Whisper gives no sign that such a window has no speech.** Its no-speech probability stayed below 0.0002
  in all 5 438 windows of these runs, so transcribe.cpp's no-speech check (0.6) never drops one.
- **Short takes do not do it.** All 180 takes of the nynorsk set are under 30 seconds. None ended in an invented
  phrase in any configuration, also with 1.5 s of each microphone's room tone added after the take.
- **Long takes do.** 35 takes of about 31 seconds were joined from the same recordings so that the speech ends
  between 29.0 and 29.9 s. Of these, 13 ended in an invented phrase with F16 and 13 with Q5.
- **A shorter tail makes it rarer, but does not stop it.** With 300 ms kept after the speech, 2 and 1 of the 35
  still did: a speech that ends in the last 300 ms of a window still opens one.
- **Taking out the segments after the speech stops it.** Whisper decodes with segment timestamps, and the
  segments that start at or after the end of the last speech VAD found are taken out of the text (D-114).
  - That gave 0 of 35, and the word errors on the long takes fell from 13.5 % to 10.7 % (F16) and from 15.0 % to
    10.8 % (Q5).
  - On the short set, the word errors held or fell a little: 13.0 % to 12.8 % with F16, 12.7 % to 12.5 % with Q5.
  - Every segment taken out started 0.08 to 0.88 s after the speech ended, and every last segment kept started
    at least 1.03 s before it.
- **It costs some time on long takes.** A 31-second take took about 15 % longer: 2.36 s against 2.06 s with
  F16, and 1.93 s against 1.68 s with Q5. On the short set the difference was within the runs' spread.
- **Cutting the tail at the window's end also stops it** (`window-tail`), with no extra time: 0 of 35, with word
  errors of 11.8 % and 14.6 %. It was not chosen; see [Why segments](#why-segments).

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro, 48 GB, macOS 26.7.3 (25G342). Thomas's own Skald was running and Thomas was working on the Mac |
| Models | NbAiLab's `ggml-model.bin` (F16) and `ggml-model-q5_0.bin` (Q5) for NB-Whisper Large at the revision Skald pins, from Skald's model folder |
| Engine | Skald's transcribe.cpp 0.5.2 with its two patches, on Metal, greedy, no prompt |
| Bench | `skald bench` as this pull request leaves it: `no-segments` is the engine before D-114, the default is the engine after it, `segments` keeps every segment, and `tail-<ms>` and `window-tail` change the audio kept after the speech |
| Test set | `~/skald-testsett-nn`: the 60 sentences of `research/test-set/sentences-nn.txt`, read by Thomas with three microphones (USB, built-in, about 1 m away), 180 takes |
| Room tone | `room-<mic>.wav` from `research/bokfink/kenningar/takes.py`: 5 s of the quiet before the speech in that microphone's takes |
| Takes with room tone after | `research/tail/add_tone.py`: each take followed by 1.5 s of its microphone's room tone, so the second Skald keeps after the speech is room tone throughout |
| Long takes | `research/tail/long_takes.py`: each microphone's takes in order, cut to their speech and joined with that microphone's room tone between them. The joined speech ends at 29.0, 29.3, 29.6, 29.8 or 29.9 s, in turn, after 1 s of room tone, and 1.5 s of room tone follows. That gives 35 takes of 30.5 to 31.4 s (11 built-in, 12 USB, 12 at 1 m) with 1 828 words of reference |
| Invented phrase | `research/tail/analyse.py`: the text, compared word by word with the reference, ends in words the reference does not have. A split or a misheard last word, whose letters are mostly the reference's, does not count |
| Commands | `research/tail/run.sh` |

The order of the runs was not fixed, and two bench processes sometimes shared the GPU. The times above are from
the long takes run alone, with nothing else from the bench.

## The long takes

| Configuration | Invented phrases | Word errors | Takes with segments taken out | Time per take |
|---|---:|---:|---:|---:|
| F16, before D-114 | 13 of 35 | 13.5 % | | 2.06 s |
| F16, 300 ms tail | 2 of 35 | 11.4 % | | |
| F16, tail cut at the window's end | 0 | 11.8 % | | |
| **F16, segments after the speech taken out** | **0** | **10.7 %** | 14 | 2.36 s |
| Q5, before D-114 | 13 of 35 | 15.0 % | | 1.68 s |
| Q5, 300 ms tail | 1 of 35 | 13.8 % | | |
| Q5, tail cut at the window's end | 0 | 14.6 % | | |
| **Q5, segments after the speech taken out** | **0** | **10.8 %** | 14 | 1.93 s |

- **The phrases from the run before D-114** were «Det er fint.» (three times), «Det er bra.» (twice), «Det er …»
  (twice), «Takk.», «Takk for invitasjonen!», «Det er fantastisk.», «Det er ei flott rapport.» and «Det er ikkje
  lov å seie kva som er gale.». Once there was garbage: «CD-smok laverar utgreiing».
- **Q5 wrote much the same**, with «Det er greitt.» and «Takk for samtalen!» among them.
- **Earlier runs on the same takes wrote other phrases at the same places.** When a window's first try fails,
  Whisper tries again with temperature sampling and a fresh seed, so each run draws its phrase anew.
- **The long takes show more word errors than the short ones without these phrases too.** Every 30 seconds the
  window is cut without regard to the words, and the phrases themselves count as errors.
- **With segment timestamps, Whisper starts the next window where the last whole segment ended,** not 30 seconds
  on. That is likely why taking out the segments lowers the errors more than cutting the tail does.

By microphone, before and after D-114:

| | Built-in, 11 takes | USB, 12 | 1 m, 12 |
|---|---|---|---|
| F16 before: invented, word errors | 6, 9.5 % | 6, 10.2 % | 1, 20.5 % |
| F16 after | 0, 6.0 % | 0, 7.2 % | 0, 18.7 % |
| Q5 before | 6, 9.3 % | 6, 16.1 % | 1, 19.4 % |
| Q5 after | 0, 5.7 % | 0, 6.9 % | 0, 19.5 % |

## The short set

| Configuration | Invented phrases | Word errors | With room tone after: invented, word errors |
|---|---:|---:|---|
| F16, before D-114 | 0 | 13.0 % | 0, 13.0 % |
| F16, 500 ms tail | 0 | 12.8 % | 0, 12.8 % |
| F16, 300 ms tail | 0 | 12.8 % | 0, 12.9 % |
| F16, every segment kept | 0 | 12.8 % | 0, 12.9 % |
| **F16, segments after the speech taken out** | **0** | **12.8 %** | **0, 12.9 %** |
| Q5, before D-114 | 0 | 12.7 % | 0, 12.6 % |
| Q5, 500 ms tail | 0 | 12.5 % | 0, 12.4 % |
| Q5, 300 ms tail | 0 | 12.7 % | 0, 12.7 % |
| Q5, every segment kept | 0 | 12.5 % | 0, 12.8 % |
| **Q5, segments after the speech taken out** | **0** | **12.5 %** | **0, 12.8 %** |

- **No segment was taken out of a short take.** The model wrote one segment for most sentences, starting at the
  take's start.
- **Timestamps alone changed the text of 5 to 9 of the 180 takes** in each run. 2 to 4 of them got fewer errors
  and 0 to 4 more, about as two runs of the same configuration differ.
- **Room tone in the tail did not lead to an invented phrase in a take under 30 seconds.** That held for the
  built-in microphone too.

## Why segments

Both changes stopped the invented phrases on the long takes. Taking out the segments after the speech is what
Skald does (D-114):

- **It goes by what was heard.** A segment that starts where VAD heard no more speech was written for no speech,
  wherever the window boundary falls and whatever the model writes there. Cutting the tail covers only the case
  measured here: a window opened by the tail alone.
- **It decodes the long takes better.** With timestamps, Whisper starts each window where its last whole segment
  ended, so no word is cut in two at 30 or 60 seconds. On the long takes that gave 10.7 % against 11.8 % (F16)
  and 10.8 % against 14.6 % (Q5).
- **It leaves a clear margin.** The segments taken out started at least 0.08 s after the end of the speech, at
  the start of the next window. Every last segment kept started more than a second before the end. A word said
  after a pause is speech to VAD, and moves the end with it.
- **Its cost is small.** About a quarter of a second on a 30-second take, and nothing measurable on a short one.

The tail stays a second (D-73): on the short set a shorter tail gained nothing beyond the runs' spread.

Bokfink and Nordlyd decode the whole take in one pass, with no 30-second windows, and give no segments. Nothing
changes for them.
