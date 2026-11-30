# Kenningar and silence for Bokfink

M3, the Bokfink item of [plan.md](../plan.md): items 4 to 7 of what Skald needs in
[bokfink-gguf.md](bokfink-gguf.md#what-skald-needs-before-bokfink-can-be-offered-as-a-beta-choice). How Bokfink is
given Kenningar's words, what it writes for silence, and whether a long take needs anything of Whisper's. Measured on
2026-11-30; what Skald does with it is D-75.

**In short.**

- **Order matters for Bokfink, the other way round from Whisper.** It heeds the front of its keyword list: with the
  four keywords of bokfink-gguf.md at the front of a list of 60 to 199 terms, all four took effect; at its end, one
  or none did. Skald keeps Kenningar's rule, the most important word last, and sends Bokfink the words in reverse,
  so the most important come first.
- **A long list did no harm**: up to 199 invented terms (551 tokens), no term found its way into a text where it was
  not said, and the word errors over the 20 FLEURS clips stayed between 4.7 and 5.4 %. It costs time: a full list
  of 223 tokens added 80 to 100 ms to the median take.
- **Bokfink writes nothing for silence in bokmål**, with or without words, on all 10 silent and noisy takes. In
  nynorsk it writes «Det er.», «Ja.» or «Takk.», and given words it may write one of them, or another short phrase.
  The level and VAD stopped all of these takes before the model ran.
- **On a lone syllable it writes what was said** («Eg har.», «Det kom feil.»), never a word of Kenningar.
- **Control tags** never appeared, but transcribe.cpp would leave them in Bokfink's text; Skald takes them out.
- **A take of 103 s** goes through in one call, complete, in 2.6 s.

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro, 48 GB, macOS 26.7.3, as in [bokfink-bench.md](bokfink-bench.md); other jobs ran at the same time (load average 8 to 21), so the times are rough |
| Model | Bokfink Q8_0, `nb-asr-bokfink02-Q8_0.gguf`, SHA-256 `b074bc30068368f6aece078d75c01efc306fbc4a6702bfc2762e4d98694e907e` ([bokfink-gguf.md](bokfink-gguf.md)); BF16 for the engine's tests |
| VAD | Silero VAD `silero-vad-v6.2-F32.gguf`, as in bokfink-bench.md |
| Engine | Skald's transcribe.cpp with its patches, through `skald-engine` as this pull request leaves it, run with its `transcribe` example |
| Clips | The 20 FLEURS clips of bokfink-gguf.md (`research/clips/fetch.py`) |
| Takes without speech | Seven made with ffmpeg: 5 s of digital silence, white noise at `a=0.003` and `a=0.03`, pink at `a=0.03` and `a=0.2`, brown at `a=0.1`, and a 50 Hz hum at 0.05 with white noise at 0.005. Three of room tone, cut by `research/bokfink/kenningar/takes.py` from the quiet before the speech in Thomas's nynorsk test set (`~/skald-testsett-nn`), one per microphone |
| Takes with almost no speech | The first 150, 250 or 400 ms of the speech of three takes per microphone (USB and built-in), laid into that room tone by the same script: 18 takes |
| Word lists | The four keywords of bokfink-gguf.md (`research/bokfink/kenningar/keywords.txt`) alone, or after or before the first 16, 60, 120 or 199 of 199 invented names and terms (`distractors.txt`: places, software, people, institutions and medicines), none of which is said in the clips |

The commands, with `$M` the GGUF, `$V` Silero VAD, `$C` the clips, `$K` `research/bokfink/kenningar` and `$T` the
takes:

```sh
python3 $K/takes.py ~/skald-testsett-nn $T
for n in 16 60 120 199; do
  { head -n $n $K/distractors.txt; cat $K/keywords.txt; } > last-$n.txt
  { cat $K/keywords.txt; head -n $n $K/distractors.txt; } > first-$n.txt
done
X="cargo run --release -p skald-engine --example transcribe -- --model $M --vad $V"
$X [--nynorsk] --words last-60.txt $C/fleurs-nb-*.wav > bokmal-last-60.txt   # and so on
python3 $K/score.py $C bokmal-*.txt
$X [--nynorsk] [--words $K/keywords.txt] --model-only $T/*.wav               # the model alone
$X [--nynorsk] [--words $K/keywords.txt] $T/*.wav                            # through the gate
```

## Kenningar as terms

NbAiLab asks for «a short list of plausible names/terms, joined by spaces, preserving multiword phrases», in the
system message, and says that the keywords are hints and that most training rows had none. transcribe.cpp puts its
`vocabulary` terms there joined by single spaces, which `prompt_check.py` showed to be NbAiLab's own layout
(bokfink-gguf.md). Skald passes each word or name of Kenningar as one term, so «Ola Nordmann» stays whole, and no
sentence: the sentence is written for Whisper.

**Order.** A first run sent the terms as they were listed and with no limit. With the keywords at the front, all four
took effect in lists of 60, 120 and 199 terms (201 to 551 tokens), in bokmål and nynorsk alike. At the end of the
same lists, one, one and none did in bokmål, and one, none and none in nynorsk. With 16 terms or fewer, three of the
four took effect at either end; clip 1811's «802.11n» did not, in either standard. Whisper keeps the end
of its prompt, so Kenningar holds the most important word last; Bokfink heeds the front. Skald therefore sends
Bokfink the words in reverse.

**With Skald as it now is**, terms reversed and fitted to 223 tokens by dropping the least important, the lists as
the user would keep them (`last-*`, the keywords last, most important) and the other way round (`first-*`):

| Run | Terms' tokens | Word errors, bokmål | Keywords | Word errors, nynorsk | Keywords | A distractor in a text |
|---|---:|---:|---:|---:|---:|---|
| none | 0 | 22 (5.2 %) | 0 of 4 | 178 | 0 of 4 | |
| the four keywords | 27 | 20 (4.7 %) | 3 of 4 | 176 | 3 of 4 | none |
| last-16 | 81 | 20 (4.7 %) | 3 of 4 | 178 | 3 of 4 | none |
| last-60 | 202 | 21 (4.9 %) | 4 of 4 | 179 | 4 of 4 | none |
| last-120 | 222 | 20 (4.7 %) | 4 of 4 | 176 | 4 of 4 | none |
| last-199 | 223 | 20 (4.7 %) | 4 of 4 | 178 | 4 of 4 | none |
| first-16 | 80 | 20 (4.7 %) | 3 of 4 | 176 | 3 of 4 | none |
| first-60 | 202 | 22 (5.2 %) | 0 of 4 | 185 | 0 of 4 | none |
| first-120 | 221 | 22 (5.2 %) | 0 of 4 | 178 | 0 of 4 | none |
| first-199 | 221 | 23 (5.4 %) | 0 of 4 | 178 | 0 of 4 | none |

426 reference words; the nynorsk texts are scored against FLEURS' bokmål references, so only their differences
count. In `last-120` and `last-199` the list is longer than 223 tokens and its front is dropped, so the keywords are
kept; in `first-120` and `first-199` they are what is dropped.

**Length.** The first run, with no limit, sent up to 551 tokens of terms; no distractor appeared in any text, and the
word errors moved by at most two words. Nothing measured says that more than 223 tokens helps, and each token costs
time: on these clips the median take went from 238 ms with no terms to 320 ms with 223 tokens in bokmål, and from
267 to 363 ms in nynorsk. The context window would hold tens of thousands of tokens.

## Silence

### What Bokfink writes with no gate before it

The whole take, given to the model alone (`--model-only`):

| Take | Loudest | Bokmål | Nynorsk | Nynorsk, the four keywords given |
|---|---:|---|---|---|
| digital silence | −100 dBFS | (nothing) | «Det er.» | «Det er.» |
| white noise 0.003 | −54.9 | (nothing) | (nothing) | (nothing) |
| pink noise 0.03 | −40.1 | (nothing) | «Det er.» | «Det er.» |
| white noise 0.03 | −34.9 | (nothing) | (nothing) | (nothing) |
| brown noise 0.1 | −31.0 | (nothing) | «Det er.» | «Det er.» |
| pink noise 0.2 | −23.1 | (nothing) | (nothing) | «Det er.» |
| 50 Hz hum | −45.3 | (nothing) | «Ja.» | «Ja.» |
| room tone, USB | −36.9 | (nothing) | «Ja.» | «Ja.» |
| room tone, built-in | −48.2 | (nothing) | «Takk.» | «Takk.» |
| room tone, at 1 m | −63.5 | (nothing) | «Takk.» | «Takk.» |

Bokmål was empty for all ten with the keywords too. In nynorsk, other word lists gave other texts in the first run,
which sent the terms as listed: with 16 names ending in «Skald», eight of the ten were «Skald.»; on five of the
takes, «Tromsø» alone gave «Takk.» or «Tromsø.», and «PostgreSQL» and «Ola Nordmann» gave «Post.» or «PostgreSQL.»
beside «Det er.» and «Ja.»; the 16 names in reverse gave «Skjønner.», «Skal vi?» and «Kva?». So in nynorsk, given
words, Bokfink may write one of them for silence, or a short phrase of its own.

### Through the gate

The same ten takes as Skald runs a take, in bokmål and nynorsk, with and without the keywords: all 40 ended before
the model, three below speech level and the rest with VAD finding no speech (0 ms). Bokfink has no no-speech
probability, so this is where its silence is stopped.

The 18 takes with a lone syllable: VAD found no speech in six, and 316 to 604 ms in the other twelve. Bokfink wrote the
start of what was said: «Eg har.», «Det kom.», «Det kom feil.», «Barnet.», «Barnehage.», «Berre.», «Rekord.»,
«Bardenhagen.» for «Barnehageplassen», and in bokmål most often nothing. No text was a word of Kenningar or a known
phrase.

## Control tags

Bokfink's vocabulary types `<inaudible>`, `<laughter>`, `<applause>` and `<cough>` as control tokens, beside Qwen's
`<non_speech>`, `<asr_text>`, `<|im_end|>` and the like. transcribe.cpp's Qwen3-ASR family decodes every token it
generates to text: its `keep_special_tags` switch is read only by its Canary, Parakeet and SenseVoice families. None
appeared in these runs, in bokfink-gguf.md's or in bokfink-bench.md's 360 texts. Skald takes every tag of those two
shapes out of Bokfink's text (`crates/skald-engine/src/text.rs`).

## A long take

Nine FLEURS clips end to end, 103 s with 69 s of speech, transcribed through the gate with 20 terms, the four
keywords among them: one call, 2.6 s (encoder 0.37 s, decoder 2.2 s), complete, the text running to the end of the last clip, with 15 word
errors over 175 reference words and «802.11n» from the list. transcribe.cpp runs Qwen3-ASR on the whole take, and
Skald caps a take at 120 s, so there is no 30-second window and nothing to carry into one.

## Limits

- 20 read clips, four keywords and invented distractors: enough to see which end of the list Bokfink heeds and that
  a long list does not leak into the text, not to measure how much Kenningar helps on Thomas's own dictation. `skald
  bench --words` now gives both models the same words, so that can be measured on the test set.
- The silent and noisy takes are made, apart from the room tone. Takes that VAD passes without speech in them, a
  cough or a chair, were not recorded.
- Q8_0 alone for the tables; in the engine's tests BF16 wrote the same as Q8_0 for digital silence.
