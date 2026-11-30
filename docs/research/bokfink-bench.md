# Bokfink against NB-Whisper on the nynorsk test set

M3, the model comparison in [plan.md](../plan.md): NB-Whisper Large against NB-ASR Bokfink02 as BF16 and as Q8_0,
on Thomas's own recordings. Measured on 2026-11-30.

**In short.**

- **The conversion is the same as M1a's, byte for byte.** Bokfink02 at NbAiLab's pinned revision, converted again
  by the recipe in [bokfink-gguf.md](bokfink-gguf.md), gives GGUFs with the same SHA-256 as M1a's, and the same text
  on the 20 FLEURS clips in bokmål and nynorsk.
- **Bokfink makes fewer word errors as scored**: 11.5 % against 13.6 % over all 180 takes, and fewer on every
  microphone. At **distance (about 1 m) it is 20.3 % against 23.9 %**: fewer errors than NB-Whisper on 26 takes,
  more on 15, the same on 19.
- **Most of that gap is how numbers are written, not what is heard.** NB-Whisper writes «3. desember» as «3.12.»
  and «på grunn av» as «pga»; Bokfink writes «20» as «tjue». Leave out the seven sentences where that decides
  the count, for both models, and the two are level close to the microphone (USB 7.2 % against 6.6 %, built-in
  6.8 % each), while at distance Bokfink stays ahead, 21.6 % against 23.8 %. None of the per-microphone
  differences is beyond chance on 60 sentences.
- **Spacing errors hardly occur in this set**, with either model or microphone: the bench counts two splits and
  no joins, both Bokfink's (BF16 and Q8_0 alike) on the USB microphone. At distance it counts none. Read by hand,
  NB-Whisper broke two long compounds into other words at distance («kommunestyrerepresentantane» →
  «kommunestyret og representantane») that Bokfink wrote whole, and Bokfink broke one.
- **Bokfink keeps to nynorsk better.** NB-Whisper slips into bokmål forms («trenger», «forhånd», «tirsdag»,
  «vannkokeren») more than twice as often.
- **Q8_0 is as good as BF16**: the same text on 179 of 180 takes and the same word errors, at 54 % of the size.
- **Bokfink is five times faster as Q8_0, nearly four as BF16**, on these takes with nothing else on the GPU:
  28 ms per second of audio for Q8_0, 38 ms for BF16 and 142 ms for NB-Whisper Large; a median take of 152, 203
  and 768 ms.

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro: 14-core CPU (10 performance, 4 efficiency), 20-core GPU, 48 GB; macOS 26.7.3 (25G342) |
| Test set | `~/skald-testsett-nn`: the 60 sentences of `research/test-set/sentences-nn.txt` read by Thomas, once with each of three microphones (`usb`, `built-in`, `distance` at about 1 m), 180 takes, 16.3 minutes. The manifest says nynorsk (D-72), so every take was transcribed to nynorsk |
| NB-Whisper | NbAiLab's `ggml-model.bin` for [NB-Whisper Large](https://huggingface.co/NbAiLab/nb-whisper-large) at revision `8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac`, SHA-256 `0f2f66f22e11a7c7da3c582d8e5c89cb2c0011753ba9c7c9731e320a4ba33e76`, read from Skald's model folder |
| Bokfink | The two GGUFs below, converted from [NbAiLab/nb-asr-qwen06b-bokfink02-beta](https://huggingface.co/NbAiLab/nb-asr-qwen06b-bokfink02-beta) at revision `71292119b4505ab54c8a48a0ffcd2784b25f1c71` and kept outside the repository |
| VAD | Silero VAD `silero-vad-v6.2-F32.gguf`, SHA-256 `0d871a800c420fdd5d1b17a3aea4296d1c39608f0ff4a9295eb76457eb1c88e6` |
| Engine | Skald's transcribe.cpp 0.5.1 with its two patches (`third_party/transcribe-cpp-sys/SKALD.md`), on Metal, through `skald-engine` as this pull request leaves it |
| Configurations | `bokfink-bf16`, `bokfink-q8_0`, `nb-whisper-large`, each greedy, with the silence around the speech cut and no filter, as Skald runs a take today. No prompt for either model |

```sh
cargo run --release -p skald-bench --example bench -- ~/skald-testsett-nn \
  --config bokfink-bf16 --config bokfink-q8_0 --config nb-whisper-large \
  --model bokfink-bf16=$M/nb-asr-bokfink02-BF16.gguf --model bokfink-q8_0=$M/nb-asr-bokfink02-Q8_0.gguf \
  --out target/bench/run1
```

with `$M` the folder that holds the GGUFs. NB-Whisper comes from Skald's model folder.

## The conversion again

The files of M1a were no longer on this Mac, so Bokfink was converted again by the recipe in
[bokfink-gguf.md](bokfink-gguf.md#what-was-run), in a folder outside the repository and outside Skald's model
folder:

- **Download.** The 16 files of NbAiLab's repository at revision `71292119b4505ab54c8a48a0ffcd2784b25f1c71`. All 14
  files listed in its `release_provenance.json` match their SHA-256; `model.safetensors` is
  `6beaa1b49913e98174e3b040d101f8d1be3d58891a70449275149cb5755f7e1a`, as in M1a.
- **Converter.** transcribe.cpp at commit `4a4e08f99c62ae1036551c259477fe4f3127f092` with
  `research/bokfink/transcribe-cpp-qwen3-asr-language-names.patch`, Release build with Metal, and the Python
  environment pinned in `research/bokfink/requirements.txt` (Python 3.12.11 through uv 0.11.32). The
  `convert-qwen3_asr.py` and `transcribe-quantize --quant Q8_0` commands are those of bokfink-gguf.md.

| File | Bytes | SHA-256 | M1a |
|---|---:|---|---|
| `nb-asr-bokfink02-BF16.gguf` | 1 571 490 208 | `2207cf66ad84619f691e964027a13e5e195be29e3157e47b288317c8da65cd51` | the same |
| `nb-asr-bokfink02-Q8_0.gguf` | 850 423 648 | `b074bc30068368f6aece078d75c01efc306fbc4a6702bfc2762e4d98694e907e` | the same |

Both files are identical to M1a's. As a check of the files in use, `research/bokfink/transcribe_cpp.py` ran the 20
FLEURS clips of M1a (fetched again with `research/clips/fetch.py`; all 20 hashes match) through `transcribe-cli`,
with the bokmål and the nynorsk prefix. BF16 wrote the text M1a's tables give for transcribe.cpp on all 40 runs.
Q8_0 changed the three texts M1a lists («skipssekvenser» → «skipssekursjoner», «metall, selvfølgelig» → «metall.
Selvfølgelig», nynorsk «skipssekursjonar» → «skipssekskursjonar») and nothing else. Nothing differs from M1a.

## What the bench needed

`skald bench` named Bokfink but could not run it: `skald-engine` loaded only Whisper models. This pull request lets
the engine load a Qwen3-ASR GGUF and run it in transcribe.cpp's own way, with no other change to how a take goes
through the bench:

- **The language prefix follows the set.** The bench gives the engine the set's written standard, nynorsk here
  from the manifest. The engine turns it into the code the model's family takes: `no` or `nn` for NB-Whisper, `nb`
  or `nn` for Bokfink, which the patched transcribe.cpp sends as `language Norwegian<asr_text>` or `language
  Norwegian Nynorsk<asr_text>` (bokfink-gguf.md). Evidence: the engine's unit test of the codes; its test with the
  real GGUFs (`bokfink_writes_bokmal_or_nynorsk_as_asked` in `crates/skald-engine/tests/model.rs`), which gets
  M1a's bokmål and nynorsk text for FLEURS clip 1994 from both BF16 and Q8_0; and the bench's own texts, which are
  nynorsk throughout («eg», «ikkje», «kjem»).
- **No prompt for Bokfink.** Kenningar's prompt is written for Whisper; Bokfink asks for bare words in another
  place (bokfink-gguf.md, item 4 of what Skald needs). The engine sends Bokfink none, and says so in the
  transcript. This run used no prompt for NB-Whisper either.
- **Bokfink's file is always named** with `--model`: it is in no download list yet. Without it, a Bokfink
  configuration is reported as not available, with a pointer to `--model`, so `skald bench <folder>` alone still
  runs to the end and exits as before.

## Word errors per microphone

Word error rate as `skald bench` scores it (`crates/skald-bench/src/score.rs`): words compared after its
normalisation, splits and joins counted when the parts spell the compound. «Other errors» is the rate without
the word errors of splits and joins. 60 takes and 631 reference words per microphone.

| Model | Microphone | Word errors | Rate | Splits | Joins | Hyphen only | Other errors |
|---|---|---:|---:|---:|---:|---:|---:|
| NB-Whisper Large | usb | 58 | 9.2 % | 0 | 0 | 0 | 9.2 % |
| Bokfink BF16 | usb | 51 | 8.1 % | 2 | 0 | 0 | 7.4 % |
| Bokfink Q8_0 | usb | 51 | 8.1 % | 2 | 0 | 0 | 7.4 % |
| NB-Whisper Large | built-in | 48 | 7.6 % | 0 | 0 | 1 | 7.6 % |
| Bokfink BF16 | built-in | 38 | 6.0 % | 0 | 0 | 0 | 6.0 % |
| Bokfink Q8_0 | built-in | 38 | 6.0 % | 0 | 0 | 0 | 6.0 % |
| NB-Whisper Large | **distance** | 151 | **23.9 %** | 0 | 0 | 0 | 23.9 % |
| Bokfink BF16 | **distance** | 128 | **20.3 %** | 0 | 0 | 1 | 20.3 % |
| Bokfink Q8_0 | **distance** | 128 | **20.3 %** | 0 | 0 | 1 | 20.3 % |
| NB-Whisper Large | all | 257 | 13.6 % | 0 | 0 | 1 | 13.6 % |
| Bokfink BF16 | all | 217 | 11.5 % | 2 | 0 | 1 | 11.3 % |
| Bokfink Q8_0 | all | 217 | 11.5 % | 2 | 0 | 1 | 11.3 % |

No take was stopped by the silence gate, none stopped early, and Bokfink wrote no control tag (`<inaudible>` and
the like) in any of its 360 texts.

Take by take, Bokfink BF16 against NB-Whisper:

| Microphone | Bokfink fewer errors | NB-Whisper fewer | The same | NB-Whisper's rate less Bokfink's, 95 % interval |
|---|---:|---:|---:|---|
| usb | 14 | 15 | 31 | 1.1 points (−3.4 to 5.6) |
| built-in | 14 | 11 | 35 | 1.6 points (−0.8 to 4.3) |
| distance | 26 | 15 | 19 | 3.6 points (−1.1 to 8.7) |
| all | 54 | 41 | 85 | 2.1 points (−0.2 to 4.5) |

The interval is a paired bootstrap over the takes (20 000 draws). Every microphone points the same way, but on 60
sentences none is beyond chance on its own; distance comes closest.

### How numbers are written

Seven sentences hold numbers, dates or a phrase that one model writes its own way, and there the way of writing
decides the count:

- NB-Whisper writes dates as numerals and shortens, in sentences 4, 11, 42 and 55: «3. desember» → «3.12.»,
  «20. januar 2027» → «20.1.2027», «1. mars til 30. juni» → «1.3 til 30.6», «på grunn av» → «pga». Each costs
  two or three word errors.
- Bokfink writes some numbers as words, in sentences 18, 35 and 48: «20» → «tjue», «4 350» → «fire tusen tre
  hundre og femti», «12,5» → «tolv komma fem».

In these seven sentences NB-Whisper has 21, 10 and 18 word errors on usb, built-in and distance, and Bokfink 11, 0
and 7.

`skald bench` turns no numbers into words (D-32), so both habits count in full. Without these seven sentences, for
both models alike, 53 takes and 559 words per microphone:

| Microphone | NB-Whisper Large | Bokfink BF16 | NB-Whisper's rate less Bokfink's, 95 % interval |
|---|---:|---:|---|
| usb | 37 (6.6 %) | 40 (7.2 %) | −0.5 points (−3.2 to 2.1) |
| built-in | 38 (6.8 %) | 38 (6.8 %) | 0 (−2.1 to 2.2) |
| distance | 133 (23.8 %) | 121 (21.6 %) | 2.1 points (−2.5 to 6.9) |
| all | 208 (12.4 %) | 199 (11.9 %) | 0.5 points (−1.4 to 2.5) |

So what each model hears is about the same close to the microphone, and Bokfink hears a little more at distance.
The rest of the gap in the first table is how the two write numbers, which a user may or may not mind.

## At distance (about 1 m)

This is where Thomas saw his errors in daily use, so it is the row that matters most.

- **Word errors:** Bokfink 128 of 631 (20.3 %), NB-Whisper 151 (23.9 %); without the number sentences 21.6 %
  against 23.8 %. Bokfink has fewer errors on 26 takes, more on 15. Q8_0 is the same as BF16 here, take for take.
- **Spacing errors:** the bench counts none at distance for either model. Errors at distance are words misheard,
  dropped or added, not compounds split. Read by hand, three long compounds came apart in other words, which the
  bench counts as substitutions rather than splits:
  - NB-Whisper: «rundkøyringa» → «rundt køyringa» and «kommunestyrerepresentantane» → «kommunestyret og
    representantane». Bokfink wrote both whole.
  - Bokfink: «styremøtereferatet» → «styremøtet refererer». NB-Whisper lost the word as well, in another way.
  - Both lost «overmorgon» (to «over i …») and wrote «kaffikanna» as «kaffi».
- **What the errors are.** Most are shared: the borrowed verbs and nouns («merga», «pull-requesten», «deploya»,
  «committa», «releasen») come out garbled by both models at distance, and so do some names. Each model also has
  its own: NB-Whisper turns into bokmål and numerals, Bokfink writes a plural for a singular («barnehageplassen»
  → «barnehageplassane», «frisørtime» → «frisørtimar»; NB-Whisper did the first too).

In short, at distance Bokfink makes fewer substitutions (83 against 105) and about as many dropped and added words
(26 and 18 against 27 and 19); neither model splits compounds there in the way the bench counts.

## Close up (USB and built-in)

- **Splits:** the only two the bench counts are Bokfink's on the USB microphone: «sideinngangen» → «side inngangen»
  and «sms-varsel» → «sms varsel» (the hyphen lost). NB-Whisper wrote both right.
- **Bokmål in nynorsk:** counting only words a model wrote that are in the bokmål version of the same sentence and
  not in the nynorsk one, NB-Whisper wrote 24 («treng» → «trenger», «førehand» → «forhånd», «tysdag» → «tirsdag»,
  «vasskokaren» → «vannkokeren», «påminning» → «påminnelse», «burettslaget» → «borettslaget»), Bokfink 10, most of
  them shared and some likely what Thomas said («lita» → «liten»). The count misses bokmål words that are not in
  the bokmål sentence, such as NB-Whisper's «siden» and «vinterferieplanene».
- **Borrowed words:** both wrote «pull-requesten» as «pulverkvesten» and lost «merga» on the USB microphone.
  There NB-Whisper got «deploya», «committa» and «releasen» right, where Bokfink wrote «deployte», «deployert»,
  «komitter» and «releaseen».

## BF16 against Q8_0

Q8_0 wrote the same text as BF16 on 179 of 180 takes. On the one other («ein» → «han», at distance) both have five
word errors. So the word errors, splits and joins are the same on every microphone. Q8_0 is 850 MB against 1.57 GB.

## Time per second of audio

From a second run of the same command, 11:01 to 11:05, with nothing else on the GPU. A watcher logged every
second which other speech engines were running: only diktafon's `whisper-server` and the Skald app, both idle (at
most 0.2 % and 0.6 % CPU). The other M3 worker's runs had ended at 10:56 and 10:59. Load average 6.70 / 5.18 /
5.06 at the start. The time is the bench's transcription time: the whole call to the engine with the model loaded,
on the take with the silence around the speech cut. All 540 texts were the same as in the first run, so the word
errors above stand.

| Model | Per second of audio | Median take | Times faster than real time | File |
|---|---:|---:|---:|---:|
| NB-Whisper Large | 142 ms | 768 ms | 7 | 3.10 GB |
| Bokfink BF16 | 38 ms | 203 ms | 27 | 1.57 GB |
| Bokfink Q8_0 | **28 ms** | **152 ms** | 35 | 850 MB |

«Per second of audio» is the total transcription time over the total length of the takes as recorded (16.3
minutes; a median take is 5.3 s). It is the same on every microphone, within 2 ms. NB-Whisper's time hardly
depends on a take's length (768 ms for the median take here, 834 ms for 9.24 s in
[engine-check.md](engine-check.md)), since Whisper's encoder works on a 30-second window; Bokfink's grows with the
speech (197 ms for Q8_0 on those 9.24 s in M1a). So on longer takes the gap narrows, to about four times for Q8_0
at 9 s. Loading took 0.6 s for NB-Whisper and 0.2–0.3 s for Bokfink, with the files already in memory.

The first run overlapped another bench run on the same set and a build of this branch; its times were two to
three times these, and are not used.

## Limits of this measurement

- One speaker, one room, 60 sentences, read rather than dictated. A difference of a few words per microphone is
  within chance, as the intervals show.
- Thomas reads in his own way of speaking and the references are standard nynorsk, so some word errors are dialect
  forms that cost both models alike.
- No prompt. In daily use NB-Whisper gets Kenningar's sentence and words; Bokfink would get the words as bare
  terms, a path Skald does not have yet. How each does with its vocabulary is not measured here.
- NB-Whisper decoded greedily, as Skald does today. Greedy against beam 5 is measured by the other M3 pull request.
- Bokfink is a beta checkpoint, and its nynorsk output on silence is «Det er.» (bokfink-gguf.md); in this run VAD
  stopped no take, so the silence gate did not come into it.

## Recommendation

For the lead and Thomas to decide.

- **If Bokfink is offered, offer Q8_0.** It writes what BF16 writes at little more than half the size, and is
  faster.
- **Bokfink is worth the beta label in the model choice** (the M3 item «Bokfink in the model choice, marked beta»).
  On Thomas's own nynorsk it makes fewer word errors than NB-Whisper Large as scored, on every microphone and most
  clearly at distance; it keeps to nynorsk better; and as Q8_0 it is four to five times faster on these takes and
  a quarter of the size. On what is heard alone, it is level close up and a little ahead at distance.
- **NB-Whisper stays the default for now.** The gains are within chance on this set, the spacing errors Thomas
  saw at distance do not show here for either model, and Bokfink still lacks Kenningar (bare words) and its own
  silence phrase in the gate (bokfink-gguf.md, items 4 and 5). Measuring both with their vocabulary, once Bokfink
  has one, is what would settle a change of default.
- **Numbers and dates are a question of their own.** The four sentences where NB-Whisper writes dates as numerals
  («3.12.» for «3. desember») or shortens «på grunn av» to «pga» hold 21 of its 58 word errors on the USB
  microphone. Whether Skald should leave that as the model writes it is a design question, not a model one.
