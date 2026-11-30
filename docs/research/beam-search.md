# Greedy decoding against beam search 5

M3, the comparison of greedy decoding and beam 5 in [plan.md](../plan.md), as D-71 set it up: transcribe.cpp
decodes Whisper greedily only, so the beam column comes from whisper.cpp on the same takes, beside a whisper.cpp
greedy column that shows how closely the two engines agree. Measured on 2026-11-30 on Thomas's nynorsk test set.

**In short.**

- **The two engines agree when both decode greedily.** transcribe.cpp and whisper.cpp write the same text on 174
  of 180 takes (all 60 built-in, 58 USB, 56 distance), and the six that differ do so in a word or two: 13.6 %
  word errors against 13.7 %. What beam 5 changes in whisper.cpp is a fair guess at what it would change in
  transcribe.cpp.
- **Beam 5 lowers word errors at a distance and hardly anywhere else.** From 13.7 % to 12.6 % over the set
  (259 to 239 word errors), nearly all of it at about 1 m: 24.1 % to 21.1 %. USB stays at 9.4 %; built-in goes
  from 7.6 % to 7.4 %, one word.
- **It changed 26 of 180 takes: 12 better, 2 worse,** and 12 with as many errors in other words. 17 of the 26
  are distance takes, 10 of them better and 1 worse.
- **There were no spacing errors for it to fix.** Greedy decoding wrote no split compound and no wrongly joined
  words in any of the 180 takes, so beam 5 had none to change. Spacing went wrong only where the words were
  misheard as well, which counts as wrong words: 6 times in greedy, 5 of them at a distance. Beam 5 fixed 1 of
  the 6 («kommunestyrerepresentantane»).
- **Beam 5 takes 11 % longer than greedy in the same engine**: 962 ms against 864 ms per take (median).
  transcribe.cpp takes 775 ms greedy.

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro: 14-core CPU (10 performance, 4 efficiency), 20-core GPU, 48 GB; macOS 26.7.3 (25G342) |
| Takes | Thomas's nynorsk set (D-72): the 60 sentences of `research/test-set/sentences-nn.txt`, each read with a USB microphone, the Mac's built-in microphone and the built-in one from about 1 m (`distance`). 180 takes, 16.3 min, 5.4 s on average; 631 reference words per microphone, 1893 in all |
| transcribe.cpp | As Skald runs it: `transcribe-cpp` 0.5.1 with Skald's patches (`third_party/transcribe-cpp-sys`), Metal, through `skald bench` at commit `b36feb1` plus this branch |
| whisper.cpp | 1.9.6 from Homebrew (`/opt/homebrew/bin/whisper-cli`), Metal (`MTL0`), started once per take by `skald bench --whisper-cli` |
| Model | NbAiLab's `ggml-model.bin` (NB-Whisper Large, F16, SHA-256 `0f2f66f2…`) from Skald's model folder, the same file for both engines |
| Audio | As Skald hears a take: the level check, Silero VAD and its 250 ms rule, the silence around the speech cut away, no filter. whisper.cpp gets exactly the samples transcribe.cpp gets, as a 16 kHz WAV of 32-bit floats on its standard input |
| Decoding | Nynorsk (`nn`), no prompt, no timestamps, temperature 0 with fallback (step 0.2), the model's suppressed tokens. whisper.cpp with `--beam-size 1` (greedy) or `--beam-size 5`, `--best-of 1` and `--suppress-nst` |
| Scoring | `skald bench` as for every M3 comparison: words normalised as `crates/skald-bench/src/normalise.rs` says, splits and joins counted as `crates/skald-bench/src/score.rs` says |

Best-of is 1 in both whisper.cpp columns, not the tool's default of 5. Best-of is how many candidates whisper.cpp
samples when a window falls back to a higher temperature. transcribe.cpp samples one, as Hugging Face does, so
with 1 the two whisper.cpp columns differ only in the beams at temperature 0. No take fell back in either
column, so here best-of changed nothing.

The run is in `target/bench/three/` of the branch's worktree (`summary.md`, and `takes.jsonl` with every take's
text), which stays on Thomas's Mac.

### How to run it again

```sh
cargo run --release -p skald-bench --example bench -- ~/skald-testsett-nn \
  --config greedy --config whisper-cpp,greedy --config whisper-cpp,beam5 \
  --whisper-cli /opt/homebrew/bin/whisper-cli --out target/bench/three
```

`--whisper-cli` alone, without `--config`, runs the two whisper.cpp configurations after the usual comparison.
The tool is found only where the option points; `skald bench --help` has the rest.

## 1. The two greedy runs

| Microphone | Takes | Same text | transcribe.cpp word errors | whisper.cpp word errors |
|---|---:|---:|---:|---:|
| USB | 60 | 58 | 58 (9.2 %) | 59 (9.4 %) |
| Built-in | 60 | 60 | 48 (7.6 %) | 48 (7.6 %) |
| Distance | 60 | 56 | 151 (23.9 %) | 152 (24.1 %) |
| **All** | **180** | **174** | **257 (13.6 %)** | **259 (13.7 %)** |

The six that differ do so in a word or two where the take is hard to hear, one engine or the other closer each
time: «kjøpte lammelår» came out as one word, «kjøttlamlor» from transcribe.cpp and «kjøttlamlår» from
whisper.cpp; «torsdagar» was right in transcribe.cpp and «Torsdag her» in whisper.cpp; whisper.cpp wrote the
bokmål «Strøm-» in «Straumrekninga».
Equal error counts in 4 of the 6; transcribe.cpp ahead by one word in the other 2. That fits the engine check
(38 of 40 FLEURS clips the same, [engine-check.md](engine-check.md#1-conversion-and-the-same-text-as-whispercpp)):
small numerical differences between the two engines' kernels decide close calls. Run again, each engine wrote
exactly the same text as before on all 180 takes.

## 2. Greedy against beam 5, per microphone

Word errors and the word error rate; splits are compounds written as two words, joins are words written as
one that should be two, as `skald bench` counts them.

| Microphone | Words | transcribe.cpp greedy | whisper.cpp greedy | whisper.cpp beam 5 |
|---|---:|---:|---:|---:|
| USB | 631 | 58 (9.2 %) | 59 (9.4 %) | 59 (9.4 %) |
| Built-in | 631 | 48 (7.6 %) | 48 (7.6 %) | 47 (7.4 %) |
| Distance | 631 | 151 (23.9 %) | 152 (24.1 %) | 133 (21.1 %) |
| **All** | **1893** | **257 (13.6 %)** | **259 (13.7 %)** | **239 (12.6 %)** |
| Splits, all microphones | | 0 | 0 | 0 |
| Joins, all microphones | | 0 | 0 | 0 |
| Hyphen differences | | 1 | 1 | 1 |
| Takes heard as nothing | | 0 | 0 | 0 |

The split and join counts are zero for every microphone and every column, so the word error rate without
spacing errors equals the word error rate throughout.

## 3. What beam 5 changed

Takes whose text beam 5 changed, against whisper.cpp greedy (the same engine) and against transcribe.cpp greedy
(Skald as it is):

| Microphone | Changed | Better | Worse | Same count | Word errors | Against transcribe.cpp: changed, better, worse, word errors |
|---|---:|---:|---:|---:|---:|---|
| USB | 3 | 1 | 1 | 1 | ±0 | 5, 1, 2, +1 |
| Built-in | 6 | 1 | 0 | 5 | −1 | 6, 1, 0, −1 |
| Distance | 17 | 10 | 1 | 6 | −19 | 18, 9, 1, −18 |
| **All** | **26** | **12** | **2** | **12** | **−20** | **29, 11, 3, −18** |

What it fixed, in short words (the reference first, then what greedy wrote):

- A compound broken by an inserted word, written whole: «kommunestyrerepresentantane» for «kommunestyret og
  representantane» (distance).
- Names and borrowed words: «Hardangervidda» for «Hardandevidda» (distance), «pull-requesten» for
  «pull-rekvesten» (built-in), «innloggingsmodulen» for «innloggingsmodullen» (distance).
- Dates: «1. mars» and «30. juni» for «1.3» and «30.6» (distance), four word errors in one take.
- The biggest gains were all distance takes: 10 word errors down to 6 in one, 4 to 0 (the dates), and 3 to 0
  in two (one of them the compound above).

What it made worse: «skriv» became «skrur» (distance), and a USB take dropped one more word. Where the count
stayed the same, beam 5 picked another wrong word: «releasen» as «releaseen» instead of «girliesen»,
«Grønland» as «grammen» instead of «gramlen».

**Spacing errors.** Beam search was wanted for split and joined compounds (D-16), and there were none on this
set. On all three microphones, greedy NB-Whisper wrote no compound as two words and joined no two words into
one where the letters were right. The scorer counts a split or a join only then; spacing that went wrong where
the words were also misheard counts as wrong words. Searching the texts for a word close to two reference words
run together, or two words close to one, and reading what came up, finds these:

| Kind | Reference, and what greedy wrote | Microphone | Beam 5 |
|---|---|---|---|
| Compound in two | «rundkøyringa»: «rundt køyringa» | Distance | The same |
| Compound in two | «nordvest»: «nord best» | Distance | The same |
| Compound in two, a word between | «kommunestyrerepresentantane»: «kommunestyret og representantane» | Distance | Right |
| Two words in one | «trådlaust tastatur»: «trålestattatur» | Built-in | «trålestatatur» |
| Two words in one | «kjøpte lammelår»: «kjøttlamlor» | Distance | «kjøttlamlår» |
| Words in one | «minner eg om at fristen»: «mindreigomatfristen» | Distance | «mindre godmatfristen» |

Six in greedy and five with beam 5, all but one at a distance, and every one in speech the model misheard.
Thomas saw spacing errors with the built-in microphone at about a metre and unclear speech (D-71). Read for the
test set in a quiet room at a normal pace, the distance takes give misheard words instead, with an odd space
among them.

## 4. Time per take

Median over the 180 takes with the model loaded, and the range of the middle 80 %:

| | Median | 10th–90th percentile | Against whisper.cpp greedy |
|---|---:|---:|---:|
| transcribe.cpp greedy | 775 ms | 727–838 ms | −10 % |
| whisper.cpp greedy | 864 ms | 800–945 ms | – |
| whisper.cpp beam 5 | 962 ms | 859–1079 ms | +11 % |

- transcribe.cpp's time is the wall clock around Skald's transcribe call. whisper.cpp's is the tool's own sum
  of its stages (spectrogram, sampling, encoding, decoding, batched decoding, prompt). That leaves out starting
  the process and loading the model, which whisper-cli does again for every take.
- whisper-cli runs each take as its first run after loading, so its warm-up could be in these times. It is
  not, or hardly: five takes, each run once and then three times in one process, greedy and beam 5, gave first
  runs at most 11 % slower than the warm ones, six of the ten within 2 %, and two warm runs slower than the
  first.
- The ratios match the engine check on a FLEURS clip
  ([engine-check.md](engine-check.md#5-time-to-transcribe-9-s-of-speech)): transcribe.cpp 11–12 % faster
  than whisper.cpp greedy, and beam 5 12–13 % slower than greedy. Beam search in transcribe.cpp would likely
  cost about the same share: some 90 ms on these 5-second takes.
- **What else ran.** During the run (10:43–10:56 CET) a watcher logged every speech-engine process once a
  second. No other bench, transcribe.cpp or whisper.cpp process ran. Two programs holding a model were open:
  diktafon's whisper-server, idle throughout, and the Skald app. The app was busy, at 15–25 % CPU, for about
  45 s while the transcribe.cpp column ran and for 3 s while whisper.cpp's did. Six transcribe.cpp takes ran
  slow then, up to 1.39 s. The transcribe.cpp column was run again alone at 10:57–10:59, with the app
  busy for about 10 s: median 775 ms against 781 ms, the same text on all 180 takes. The table gives the second
  run.

## Recommendation

Beam 5 helps where the errors are: at a metre it removes one word error in eight (152 to 133) and makes ten
takes better for one worse. Close to the microphone it changes next to nothing. It does not do what it was
wanted for, because this set has no spacing errors for it to fix, only misheard words that also came out wrongly
spaced, and it fixed one of six of those. The cost is about 11 % more time per take.

Recommended, for the lead to decide: count the gain at a distance as enough to go ahead with beam search 5 in
transcribe.cpp's Whisper decoder as a pull request upstream (D-71, option a). It is what D-71 asked for, a
help on Thomas's own recordings where the errors were, and the cost is small. But the case rests on misheard
words at a metre, not on spacing errors. Skald keeps decoding greedily until that pull request lands; nothing
here argues for a second engine. Whether beam 5 fixes the spacing errors Thomas meets in daily use is still
open. A folder of real dictations where a compound broke, each WAV with the text it should have been, would
settle it with the same command: `skald bench` runs `whisper-cpp,beam5` on any such folder.

## Credits

- NB-Whisper Large by the National Library of Norway (Nasjonalbiblioteket, NbAiLab), Apache 2.0.
- whisper.cpp by the ggml authors, MIT; transcribe.cpp and its Rust crates by handy-computer, MIT.
- Silero VAD by the Silero Team, MIT; its GGUF from handy-computer.
