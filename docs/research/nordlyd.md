# Nordlyd against NB-Whisper and Bokfink

M3, a follow-up to [bokfink-gguf.md](bokfink-gguf.md) and [bokfink-bench.md](bokfink-bench.md): the National
Library's Nordlyd Qwen, December 2026 preview, in both sizes, converted to GGUF, checked against NbAiLab's own
script, and measured on Thomas's nynorsk test set beside NB-Whisper Large and Bokfink. Measured on 2026-12-02.

**In short.**

- **Both sizes convert by Bokfink's recipe and run in Skald's engine unchanged.** Nordlyd is Qwen3-ASR with
  NbAiLab's tokenizer and the same prompt as Bokfink (`language Norwegian Nynorsk<asr_text>`, keywords in the
  system message). transcribe.cpp writes the same text as NbAiLab's `inference.py` in float32 on 48 of 48 runs for
  0.6B, as BF16 and as Q8_0, and on 47 of 48 for 1.7B. The one difference is a near tie on «802.11n», where
  transcribe.cpp writes the keyword as given.
- **Nordlyd 1.7B makes the fewest word errors on the nynorsk set**: 8.8 % as Q8_0, against 12.8 % for NB-Whisper
  Large and 10.8 % for Bokfink Q8_0. Take by take it made fewer errors than NB-Whisper on 58 takes and more on 36
  (sign test p = 0.03). Against Bokfink the count was 46 fewer and 29 more (p = 0.06).
- **At about 1 m it is in another class**: 12.2 % against 22.2 % for NB-Whisper and 19.0 % for Bokfink. Close
  up it is level with Bokfink: 6.8 % on USB and 7.3 % built-in, against 7.4 % and 5.9 %.
- **Nordlyd 0.6B is no gain**: 13.4 % overall. It made more errors than Bokfink on 46 takes and fewer on 27
  (p = 0.03), at the same size and speed. It is not worth offering beside Bokfink.
- **Borrowed words are still the weak spot, and NB-Whisper is best at them.** The set has 33 English stems
  with nynorsk endings («merga», «pull-requesten», «deploya», «committa», «branchen»). NB-Whisper wrote 16 of
  them as said, Nordlyd 1.7B 10 and Bokfink 7. The Qwen models make them Norwegian: «bransjen» for «branchen»,
  «deployert» for «deploya», «Bugfiksane» for «Bugfiksen».
- **Kenningar's words help the Qwen models a little, but they copy the bare form.** Given the nine developer
  words as terms, Nordlyd 1.7B wrote 12 of the 33 and went to 8.6 % overall; Bokfink wrote 13. The terms come back
  as listed, without the ending that was spoken: «merge pull-requesten», «commit», «refaktorere». NB-Whisper,
  given the same words with no nynorsk sentence before them, slid into bokmål on 31 takes and rose to 15.2 %.
- **`<notranslate>` does not fix them.** Run through NbAiLab's own script, it changed 13 of 72 texts for 1.7B
  and lifted the borrowed words from 8 to 10 of 33. Most of its gain overall (10.5 % to 9.7 %) is numbers written
  as digits («3. desember», «20 år») rather than as words. It tagged no English passage for 1.7B; 0.6B took one
  whole sentence at a distance for English («Bergficksen is committed and released him after lunch.»).
  transcribe.cpp refuses the token, and a patch for it is not worth making for this.
- **Q8_0 is as good as BF16** for both sizes: 8.8 % against 9.1 % for 1.7B. Nordlyd 1.7B Q8_0 is 2.19 GB.
  It takes 56 ms per second of audio, 2.6 times faster than NB-Whisper Large (147 ms) and half as fast as
  Bokfink (29 ms). The median take is 302 ms.
- **Silence: as good as Bokfink or better.** Neither size wrote anything for digital silence or synthetic noise
  in bokmål or nynorsk, where Bokfink writes «Det er.» in nynorsk. Room tone gave «Ja.» or «Takk.» in nynorsk,
  and both are already known phrases. The gate stopped all ten takes without speech for both sizes, in both
  written standards.
- **The open question is access, not the licence.** The licence is plain Apache 2.0, and the card's advice
  against public apps on the preview is, in its own words, advisory. But the repository is gated with manual
  approval, so Skald cannot download from it for its users. A GGUF would have to be hosted by Skald, as Bokfink's
  is, and NbAiLab gated the preview on purpose (see [Licence, access and hosting](#licence-access-and-hosting)).

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro, 48 GB, macOS 26.7.3 (25G342), as in bokfink-bench.md |
| Models | [NbAiLab/nordlyd-asr-qwen06B-dec26preview](https://huggingface.co/NbAiLab/nordlyd-asr-qwen06B-dec26preview) at revision `7446bf745ef8aae63a11995d83fa207dfa5ca9c1`; `model.safetensors` 1 564 926 456 bytes, SHA-256 `a5b1836fed73fb6d0f5a1746523948bc71ef603f69437642ec7e8e9121440b5f`. [NbAiLab/nordlyd-asr-qwen17B-dec26preview](https://huggingface.co/NbAiLab/nordlyd-asr-qwen17B-dec26preview) at revision `14bf91870be4e6439c727a57246f351ee313d1e9`; `model.safetensors` 4 076 191 640 bytes, SHA-256 `0c2ad7cd896bb6899659f234c6cbf520c7cdc5c8df0e086a8d64cf50b40cac6e`. Each repository's 24 files match the hashes Hugging Face lists for that revision. Both are gated; they were downloaded with an account NbAiLab had approved |
| Converter | transcribe.cpp at commit `4a4e08f99c62ae1036551c259477fe4f3127f092` with `research/bokfink/transcribe-cpp-qwen3-asr-language-names.patch`, the build of bokfink-gguf.md (Metal, Release) |
| Reference | NbAiLab's `inference.py` from each model folder, imported unchanged by `research/nordlyd/reference.py`: `NordlydASR` with the Transformers backend, greedy, cast to float32, on this Mac's CPU (6 threads). Python 3.12.11 with `research/bokfink/requirements.txt` (qwen-asr 0.0.6, transformers 4.57.6, torch 2.11.0, gguf 0.18.0) |
| Bench | `skald bench` (`crates/skald-bench`) as this pull request leaves it, with Skald's transcribe.cpp 0.5.1 and its two patches on Metal, greedy, the silence cut with D-73's 1000 ms margin, no filter |
| Test set | `~/skald-testsett-nn`: the 60 sentences of `research/test-set/sentences-nn.txt` read by Thomas with three microphones (USB, built-in, about 1 m away), 180 takes, 16.3 minutes, transcribed to nynorsk (D-72) |
| NB-Whisper | NbAiLab's `ggml-model.bin` for NB-Whisper Large at revision `8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac`, SHA-256 `0f2f66f22e11a7c7da3c582d8e5c89cb2c0011753ba9c7c9731e320a4ba33e76`, from Skald's model folder |
| Bokfink | `nb-asr-bokfink02-Q8_0.gguf`, SHA-256 `b074bc30068368f6aece078d75c01efc306fbc4a6702bfc2762e4d98694e907e` (bokfink-gguf.md) |
| VAD | Silero VAD `silero-vad-v6.2-F32.gguf`, SHA-256 `0d871a800c420fdd5d1b17a3aea4296d1c39608f0ff4a9295eb76457eb1c88e6` |

The scripts in `research/nordlyd/`:

| File | Does |
|---|---|
| `reference.py` | Transcribes WAV files with NbAiLab's `inference.py`, once per language, plus keyword runs, optionally in `<notranslate>` mode; writes the JSON lines of `research/bokfink/reference.py` |
| `analyse.py` | Reads the bench's `takes.jsonl` or `reference.py`'s lines and prints the borrowed-word, take-by-take and time tables below |
| `words-dev.txt` | The nine developer words given as Kenningar in the second bench run, the most important last |

`research/bokfink/transcribe_cpp.py`, `compare.py` and `prompt_check.py` are used as they are. The commands, with
`$TC` and `$BUILD` the transcribe.cpp checkout and build of bokfink-gguf.md, `$PY` its venv's Python, `$C` the 20
FLEURS clips of bokfink-gguf.md and `$M06`, `$M17` the two model folders:

```sh
$PY -I $TC/scripts/convert-qwen3_asr.py $M06 nordlyd-0.6b-dec26-BF16.gguf \
  --repo-id NbAiLab/nordlyd-asr-qwen06B-dec26preview --variant nordlyd-asr-qwen06b-dec26preview \
  --name "Nordlyd Qwen 0.6B December 2026 preview" --author "National Library of Norway (Nordlyd, NbAiLab)" \
  --organization NbAiLab --language nb=Norwegian --language "nn=Norwegian Nynorsk" --language en=English
# the same for $M17 as nordlyd-1.7b-dec26-BF16.gguf, "Nordlyd Qwen 1.7B December 2026 preview"
$BUILD/bin/transcribe-quantize nordlyd-0.6b-dec26-BF16.gguf nordlyd-0.6b-dec26-Q8_0.gguf --quant Q8_0

$PY -I -W ignore research/bokfink/prompt_check.py --model $M06
$PY -I -W ignore research/nordlyd/reference.py --model $M06 --clips $C --out reference-06b-fp32.jsonl \
  --keywords research/bokfink/keywords.tsv --float32
python3 research/bokfink/transcribe_cpp.py --cli $BUILD/bin/transcribe-cli --model nordlyd-0.6b-dec26-Q8_0.gguf \
  --clips $C --out tc-0.6b-Q8_0.jsonl --keywords research/bokfink/keywords.tsv
python3 research/bokfink/compare.py reference-06b-fp32.jsonl tc-0.6b-Q8_0.jsonl --clips $C

target/release/examples/bench ~/skald-testsett-nn \
  --config nb-whisper-large --config bokfink-q8_0 \
  --config nordlyd-0.6b-bf16 --config nordlyd-0.6b-q8_0 --config nordlyd-1.7b-bf16 --config nordlyd-1.7b-q8_0 \
  --model bokfink-q8_0=nb-asr-bokfink02-Q8_0.gguf \
  --model nordlyd-0.6b-bf16=nordlyd-0.6b-dec26-BF16.gguf --model nordlyd-0.6b-q8_0=nordlyd-0.6b-dec26-Q8_0.gguf \
  --model nordlyd-1.7b-bf16=nordlyd-1.7b-dec26-BF16.gguf --model nordlyd-1.7b-q8_0=nordlyd-1.7b-dec26-Q8_0.gguf \
  --out run1                                    # and again with --words research/nordlyd/words-dev.txt
python3 research/nordlyd/analyse.py run1/takes.jsonl --against nb-whisper-large,greedy,trim \
  --against bokfink-q8_0,greedy,trim [--words]

$PY -I -W ignore research/nordlyd/reference.py --model $M17 --clips ~/skald-testsett-nn --langs nno --float32 \
  --only usb-01,…,usb-60,built-in-03,…,distance-59 --out set-17b-plain.jsonl   # and with --notranslate
python3 research/nordlyd/analyse.py --reference set-*.jsonl
```

The bench learned the four Nordlyd files as `nordlyd-0.6b-bf16`, `nordlyd-0.6b-q8_0`, `nordlyd-1.7b-bf16` and
`nordlyd-1.7b-q8_0`; like Bokfink's, each is given with `--model`, since Skald does not download them. The silence
takes were made as in [bokfink-kenningar.md](bokfink-kenningar.md) (ffmpeg and `research/bokfink/kenningar/takes.py`)
and run through `skald-engine`'s `transcribe` example, with and without `--model-only`.

The GGUFs made this way, kept outside the repository:

| File | Bytes | SHA-256 |
|---|---:|---|
| `nordlyd-0.6b-dec26-BF16.gguf` | 1 571 490 240 | `7f92583b9061e84cfd2d0b90d5ed2076890db7b8acf144c65b80bc5211a171ca` |
| `nordlyd-0.6b-dec26-Q8_0.gguf` | 850 423 680 | `1829268e2d66fa7d3bb2f5c162f2affa9cc0b39eac2f6690d1f401fef6f9ffba` |
| `nordlyd-1.7b-dec26-BF16.gguf` | 4 083 088 160 | `65aa36d91c35803ea71b0354e5e69f05fbb2e3f956241127019a2d07f7c4cf50` |
| `nordlyd-1.7b-dec26-Q8_0.gguf` | 2 185 030 880 | `0df54b4b0b27108316e71a55c28b5f594997dbccfb72698e5d8d5228ffffcdb4` |

## Conversion and the check against NbAiLab's script

**Conversion.** Both sizes convert as Bokfink does: the 0.6B checkpoint to 613 tensors, the 1.7B to 709, each in
under a minute. Their `config.json` has Qwen3-ASR's architecture (the 0.6B with an 18-layer audio encoder of width
896 and a 28-layer decoder of width 1024, the output head tied to the embedding). The 1.7B is Qwen's larger variant,
which transcribe.cpp's converter knows. Nordlyd's `support_languages` now lists «Norwegian» and «Norwegian Nynorsk»,
but stock transcribe.cpp maps codes to names through its own fixed table, so the language-names patch is needed as
it was for Bokfink.

**Tokenizer and prompt.** NbAiLab's tokenizer renames more reserved tokens than Bokfink's: beside `<verbatim>` and
the event tags, Nordlyd has `<notranslate>` (151684), `<nopunct>` (151702), and `<lang_no>`, `<lang_nn>`, `<lang_en>`
with 14 other language markers (151685 to 151701, not special, so NbAiLab's decoding keeps them in the text).
`prompt_check.py` renders NbAiLab's prompt with its own `make_prompt` and processor. For both sizes, the prompt
is token for token the one transcribe.cpp builds, for both language prefixes with no, one and three keywords.

**Same text as NbAiLab's script.** The 20 FLEURS clips in bokmål and nynorsk, and the 4 keyword clips in both, 48
runs, against NbAiLab's script in float32 (bokfink-gguf.md showed that its BF16 run tips near ties the other way):

| GGUF | Same as NbAiLab float32 | Word errors against FLEURS, bokmål, 20 clips |
|---|---:|---:|
| 0.6B BF16 | 48 of 48 | 17 of 432 (3.9 %) |
| 0.6B Q8_0 | 48 of 48 | 17 of 432 (3.9 %) |
| 1.7B BF16 | 47 of 48 | 19 of 432 (4.4 %) |
| 1.7B Q8_0 | 47 of 48 | 19 of 432 (4.4 %) |

The one difference, the same for both 1.7B files, is nynorsk clip 1811 with the keyword «802.11n»: NbAiLab's
script writes «802.1ln-standardane», transcribe.cpp «802.11n-standardane». Bokfink made 20 errors on the same 432
words; 20 clips are too few to tell these apart, and the test set decides.

## The test set

Without Kenningar, as Skald runs a take today. Times from a run with nothing else on the GPU (load average 3.9 at the
start, 1.6 at the end):

| Configuration | Word errors | All 180 | USB | Built-in | About 1 m | ms per second of audio | Median take | File |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| NB-Whisper Large | 243 | 12.8 % | 8.7 % | 7.6 % | 22.2 % | 147 | 800 ms | 3.1 GB |
| Bokfink Q8_0 | 204 | 10.8 % | 7.4 % | 5.9 % | 19.0 % | 29 | 153 ms | 0.85 GB |
| Nordlyd 0.6B BF16 | 260 | 13.7 % | 10.1 % | 9.8 % | 21.2 % | 38 | 204 ms | 1.57 GB |
| Nordlyd 0.6B Q8_0 | 253 | 13.4 % | 10.1 % | 9.2 % | 20.8 % | 29 | 154 ms | 0.85 GB |
| Nordlyd 1.7B BF16 | 172 | 9.1 % | 7.3 % | 7.4 % | 12.5 % | 83 | 448 ms | 4.08 GB |
| **Nordlyd 1.7B Q8_0** | **166** | **8.8 %** | **6.8 %** | **7.3 %** | **12.2 %** | **56** | **302 ms** | **2.19 GB** |

1 893 words in all, 631 per microphone. NB-Whisper and Bokfink make fewer errors here than in bokfink-bench.md
(13.6 % and 11.5 %) because the margin around the speech is now 1000 ms (D-73). The bench counts no more than three
splits or joins for any configuration; spacing is not where these models differ. The slowest take took 439 ms with
Nordlyd 1.7B Q8_0, against 971 ms with NB-Whisper. Loading took 0.7 s, against 1.3 s.

Take by take, the word errors of each configuration against NB-Whisper and against Bokfink. The sign test counts
only the takes that differ:

| Configuration | Against NB-Whisper: fewer / more / same | p | Against Bokfink: fewer / more / same | p |
|---|---:|---:|---:|---:|
| Bokfink Q8_0 | 51 / 44 / 85 | 0.54 | | |
| Nordlyd 0.6B Q8_0 | 47 / 54 / 79 | 0.55 | 27 / 46 / 107 | 0.03 |
| Nordlyd 1.7B BF16 | 57 / 39 / 84 | 0.08 | 45 / 31 / 104 | 0.14 |
| Nordlyd 1.7B Q8_0 | 58 / 36 / 86 | 0.03 | 46 / 29 / 105 | 0.06 |

At distance, Nordlyd 1.7B wrote six sentences without an error where NB-Whisper and Bokfink each made three or
more (takes 1, 4, 9, 13, 29 and 52). One of them is take 13: Nordlyd wrote «Styremøtereferatet treng godkjenning
før årsmøtet i burettslaget.». Bokfink wrote «Styremøte referatet etter ei godkjenning …» and NB-Whisper «Styret må
treffe rattet etter godkjenning …». «Kommunestyrerepresentantane» came out whole from Nordlyd and Bokfink alike.
Where Nordlyd fails at 1 m, it fails as the others do: sentence 3 became «Eg har møtt publikum, men endringane er
ikkje deklarert til publikasjon.».

The National Library's own numbers point the same way: on its held-out sets, the 1.7B has 3.30 % word errors on NST
against 4.73 % for the 0.6B, and 4.03 % against 6.77 % on its far-field noise panel (the model cards'
`evaluation_progression.md`).

## Borrowed words

Sentences 3, 12, 21, 30, 46 and 59 of the set hold eleven English stems with nynorsk endings: «merga»,
«pull-requesten», «deploya» (twice), «pusha», «branchen», «Bugfiksen», «committa», «releasen», «refaktorerte» and
«appen». Read with three microphones, that makes 33. How many each configuration wrote as said, and its word errors
in those six sentences:

| Configuration | USB | Built-in | About 1 m | All | Word errors in the six sentences |
|---|---:|---:|---:|---:|---:|
| NB-Whisper Large | 8 of 11 | 4 of 11 | 4 of 11 | **16 of 33** | **24 of 180 (13.3 %)** |
| Bokfink Q8_0 | 3 of 11 | 2 of 11 | 2 of 11 | 7 of 33 | 39 of 180 (21.7 %) |
| Nordlyd 0.6B Q8_0 | 3 of 11 | 3 of 11 | 2 of 11 | 8 of 33 | 39 of 180 (21.7 %) |
| Nordlyd 1.7B BF16 | 3 of 11 | 3 of 11 | 2 of 11 | 8 of 33 | 41 of 180 (22.8 %) |
| Nordlyd 1.7B Q8_0 | 4 of 11 | 4 of 11 | 2 of 11 | 10 of 33 | 35 of 180 (19.4 %) |

So the gain Nordlyd 1.7B makes over the whole set does not come from these words. On them NB-Whisper is ahead,
as it was against Bokfink in bokfink-bench.md. The Qwen models write the words as Norwegian words, or in a
Norwegian form:

| Take | Said | NB-Whisper | Bokfink | Nordlyd 1.7B Q8_0 |
|---|---|---|---|---|
| usb-12 | «til branchen» | «til branchen» | «til bransjen» | «til bransjen» |
| usb-21 | «Bugfiksen er committa, og releasen» | as said | «Bugfiksane komitter og releaseen» | «Bugfiksane kjem etter, og releasen» |
| usb-59 | «Ho har deploya» | as said | «Ho har deployert» | «Ho har deployert» |
| usb-03 | «Eg har merga pull-requesten» | «Eg har mykje av pulverkvesten» | «Eg har mykje pulverkvesten» | «Eg har mørt puljerekvisten» |
| all three, sentence 30 | «refaktorerte» | «refakturerte» | «refakturerte» | «refakturerte» |

### With Kenningar's words

The same run with `research/nordlyd/words-dev.txt` as Kenningar's words: «refaktorere», «release», «bugfiks»,
«branch», «push», «commit», «deploy», «merge», «pull-request». The Qwen models get them as terms, the most important
first (D-75). NB-Whisper gets them as words after an empty sentence, as Skald gives them when the sentence is empty.
The list is written for this set's sentences, so it shows what Kenningar can do at best.

| Configuration | All 180 | USB | Built-in | About 1 m | Borrowed words | Word errors in the six sentences |
|---|---:|---:|---:|---:|---:|---:|
| NB-Whisper Large | 15.2 % | 11.6 % | 9.4 % | 24.7 % | 18 of 33 | 27 of 180 |
| Bokfink Q8_0 | 10.2 % | 7.4 % | 5.5 % | 17.6 % | 13 of 33 | 30 of 180 |
| Nordlyd 0.6B Q8_0 | 12.8 % | | | | 12 of 33 | 28 of 180 |
| Nordlyd 1.7B Q8_0 | 8.6 % | 5.7 % | 6.3 % | 13.8 % | 12 of 33 | 36 of 180 |

- **The Qwen models copy the term as listed.** Nordlyd 1.7B wrote «Eg har merge pull-requesten» (USB and
  built-in), «Bugfiksane, commit og release kjem etter lunsj» and «Ho refaktorere innloggingsmodulen». The stem is
  right and the spoken ending is lost, so a word list of base forms trades one error for another. Kenningar for
  these models works best with the words in the form they are said.
- **NB-Whisper slid into bokmål.** With a bare list of words and no nynorsk sentence before them, it wrote 31 takes
  worse and 3 better: «Jeg fikk et SMS-varsel», «Hovedinngangen er stengt», «vedlikehold». That is the old rule from
  diktafon at work: Whisper's prompt should open with a sentence in the output's own language
  (CLAUDE.md). Skald's Kenningar for nynorsk should keep one.
- These times overlapped with the reference runs on the CPU, so they are rougher than the table above.

## `<notranslate>`

Nordlyd's language-preserving mode puts `<notranslate>` first in the system message, and the model marks each
passage `<lang_no>` or `<lang_en>`, keeping English passages in English. NbAiLab calls switching within a sentence
experimental. transcribe.cpp cannot send it: `--vocabulary '<notranslate>'` stops with «vocabulary contains the
control token "<notranslate>" (id 151684); control tokens are not accepted in prompting text». So it was tried
through NbAiLab's own script, as a check on whether a transcribe.cpp patch would be worth making.

72 takes, all 60 sentences on USB and the six borrowed-word sentences on the built-in and distance microphones, in
nynorsk, with and without `<notranslate>`. Scored with `analyse.py --reference`, a simpler normalisation than the
bench's, so compare these rows with each other only:

| Model, mode | Word errors | Rate | Borrowed words | Word errors in the six sentences |
|---|---:|---:|---:|---:|
| 0.6B | 94 of 754 | 12.5 % | 8 of 33 | 39 of 180 |
| 0.6B, `<notranslate>` | 85 of 754 | 11.3 % | 8 of 33 | 41 of 180 |
| 1.7B | 79 of 754 | 10.5 % | 8 of 33 | 41 of 180 |
| 1.7B, `<notranslate>` | 73 of 754 | 9.7 % | 10 of 33 | 42 of 180 |

- **It changed 13 of the 72 texts for 1.7B and 14 for 0.6B.** Most of the gain is in how numbers are written:
  «Møtet tredje desember er utsett til fredag tolvte desember» became «Møtet 3. desember … 12. desember», and «i tjue
  år» became «i 20 år». That is the difference M3 found between NB-Whisper and Bokfink (D-76), not anything to do
  with English.
- **The borrowed words hardly move.** On usb-03, 1.7B wrote «Eg har mørja pull-requesten, men endringane er ikkje
  deploya» with it, against «mørt puljerekvisten … deployerte» without. Elsewhere «bransjen», «deployert» and
  «refakturerte» stayed as they were.
- **No passage was tagged English for 1.7B**: each take came back as one `<lang_no>` passage. The 0.6B tagged one
  take at 1 m English from start to end: «Bergficksen is committed and released him after lunch.» The mode is
  built for passages in English, not for English stems inside a Norwegian sentence, and that is what Thomas's
  speech has.

A transcribe.cpp patch for `<notranslate>` is not worth making for the borrowed words. If digits for numbers are
wanted, that is a separate question (D-76 left numbers as each model writes them).

## Silence

What the model writes for the whole take with no gate before it (`--model-only`), Q8_0, for the ten takes without
speech of bokfink-kenningar.md:

| Take | 0.6B bokmål | 0.6B nynorsk | 1.7B bokmål | 1.7B nynorsk | Bokfink nynorsk, for comparison |
|---|---|---|---|---|---|
| digital silence | (nothing) | (nothing) | (nothing) | (nothing) | «Det er.» |
| white noise 0.003 and 0.03, pink 0.03 and 0.2, 50 Hz hum | (nothing) | (nothing) | (nothing) | (nothing) | «Det er.» on pink 0.03, «Ja.» on the hum |
| brown noise 0.1 | (nothing) | (nothing) | (nothing) | «Ja.» | «Det er.» |
| room tone, USB | (nothing) | «Takk.» | (nothing) | «Ja.» | «Ja.» |
| room tone, built-in | (nothing) | «Ja.» | (nothing) | «Ja.» | «Takk.» |
| room tone, at 1 m | (nothing) | «Takk.» | (nothing) | (nothing) | «Takk.» |

Through the gate, as Skald runs a take, all ten were stopped before the model, for both sizes in both written
standards: 40 of 40. Skald's known phrases already hold «Ja.» and «Takk.».

The 18 takes with only the first 150, 250 or 400 ms of a sentence: the gate let 12 through in nynorsk for either
size, and 3 (0.6B) or 4 (1.7B) in bokmål. Nordlyd wrote the start of what was said: «Eg har.», «Det kom feil.»,
«Berre no.», «Barnehage.». With no gate, 1.7B also wrote «Velkommen.» and «Erik?» for two of the shortest, and the gate
stopped both of those.

## Licence, access and hosting

- **Licence.** Both repositories carry the plain Apache 2.0 text (`LICENSE`, 11 358 bytes, nothing added), as
  Bokfink's does, on Qwen3-ASR, also Apache 2.0. A GGUF converted and hosted by Skald needs what bokfink-gguf.md
  lists for Bokfink: the licence text, a notice that the file was converted and how, the attribution («Nordlyd Qwen
  1.7B — December 2026 preview, National Library of Norway», with the repository and revision, as the card asks)
  and the card's caveats.
- **The card's advice.** It calls the release a private preview «intended primarily for internal research,
  experimentation, and evaluation», strongly discourages public-facing applications on it, and says that this
  recommendation is advisory and does not restrict the rights Apache 2.0 grants.
- **Access.** Both repositories are gated with manual approval. The access form asks to share the account's username
  and email and adds no terms of its own. Skald downloads its models without an account, so its users cannot
  download from NbAiLab's repository. Offering Nordlyd means hosting a GGUF, as `icebit-app` hosts Bokfink's. The
  licence allows that, but it would make public a model NbAiLab has kept behind approval on purpose.

## What it means for Skald

- **Nordlyd 1.7B Q8_0 is the strongest model measured for Skald so far**, and the only one that holds up at a
  distance. It is worth offering as a beta choice. At 2.19 GB it sits between Bokfink (0.85 GB) and NB-Whisper
  (3.1 GB); a median take of 302 ms is well inside what dictation needs.
- **It could replace Bokfink rather than join it.** It is ahead of Bokfink overall and at a distance (46 takes
  better against 29), level close up, and half as fast. Bokfink stays the choice for a machine where 2 GB or the
  extra time matters.
- **Nordlyd 0.6B adds nothing** Bokfink does not do as well, so it is left out.
- **For a developer's jargon, NB-Whisper still writes the English stems best.** No model gets them reliably. Skald's
  corrections, added when a word breaks in a real dictation, stay the tool for words that break often.
- **Nothing in the engine has to change** to run it. The family comes from the GGUF, the language is `nb` or `nn`,
  Kenningar goes as terms, and `without_control_tags` already takes out `<lang_no>`-shaped tags. Offering it is the
  registry entry and the model choice D-74 built for Bokfink, plus a hosted file.

## Questions for Thomas

Answered on 2026-12-02 (D-95): Nordlyd 1.7B is offered as a beta beside Bokfink, its Q8_0 GGUF hosted by Skald in
[icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf](https://huggingface.co/icebit-app/nordlyd-asr-qwen17b-dec26preview-gguf)
without asking NbAiLab first, and NB-Whisper Large stays the default.

- **Offer Nordlyd 1.7B as a beta choice?** And should it replace Bokfink in the list, or join it?
- **Hosting.** Ask NbAiLab (ai-lab@nb.no) before hosting the Q8_0 GGUF of a gated preview, wait for an open or
  stable release, or host it now with the licence and attribution above?
- **The default.** Nordlyd 1.7B beats NB-Whisper on the whole set and by far at a distance, but loses on borrowed
  English words. Does the default stay NB-Whisper until Nordlyd is open?
