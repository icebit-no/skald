# NB-Whisper Large quantized against F16

M3, a follow-up to [nordlyd.md](nordlyd.md): NB-Whisper Large as Q8_0, Q5_0, Q5_1, Q5_K_M and Q4_K_M, and
NbAiLab's own Q5_0 file, measured on Thomas's nynorsk test set against the F16 `ggml-model.bin` Skald downloads.
Kviskr, another Norwegian dictation app, ships a «compressed NB-Whisper Large» of about 1.1 GB as its default;
Thomas asked on 2026-12-02 whether a file that small is as good. Measured on 2026-12-02.

**In short.**

- **NbAiLab already publishes a quantized file**, in the repository and at the revision Skald pins:
  `ggml-model-q5_0.bin`, 1 081 140 203 bytes, SHA-256
  `feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2`, made from `ggml-model.bin` with whisper.cpp
  1.5.1's `quantize` (the repository's `export_models.sh`) and offered on the model card. It is the size of Kviskr's
  file; whether Kviskr ships this very file was not checked. Skald can download it from NbAiLab exactly as it
  downloads the F16 file, with nothing to host.
- **Q5_0 makes as many word errors as F16**: 242 against 243 of 1 893 words, 12.8 % each. It changes 38 of the 180
  texts: 11 with fewer errors, 12 with more, 15 with the same (sign test p = 1.00). It wrote 18 of the 33 borrowed
  words as said, against 16 for F16.
- **Its changes do not all fall the same way.** At about 1 m it is a little ahead (21.7 % against 22.2 %, 7 takes
  better and 6 worse); on the USB microphone a little behind (9.4 % against 8.7 %, 1 take better and 5 worse,
  p = 0.22), with slips like «tungt» for «tomt», «Solvær» for «Svolvær» and the bokmål «Strømrekninga». None of
  this is beyond chance on 60 sentences.
- **NbAiLab's Q5_0 and a Q5_0 made by Skald's transcribe.cpp from the same F16 weights write the same text on all
  180 takes**, and score the same. So the quantization measured here is the one NbAiLab ships.
- **Q8_0 is nearly identical to F16**: it changes 4 texts, all at 1 m, and makes 247 errors (13.0 %). It is 1.67 GB.
  NbAiLab does not publish it, so Skald would have to host it, as it hosts Bokfink.
- **Q5_1 (1.19 GB) and Q5_K_M (1.16 GB) are larger than Q5_0 and no better**: 252 and 255 errors, 23 and 24 texts
  changed. **Q4_K_M (1.00 GB) is the only one that loses borrowed words**: 15 of 33, and 30 errors in their six
  sentences against 24.
- **Quantized files are a little faster, not much.** Q5_0 took 137 ms per second of audio in both runs,
  against 156 and 162 for F16, a median take of 740 ms against 840 to 880 ms. The other quantized files fall
  between 132 and 146 ms, except NbAiLab's Q5_0 in its first run (160 ms, then 138).
- **Memory follows the file.** Skald holds the F16 `.bin` in a process of 3.84 GB at its peak; with NbAiLab's
  Q5_0 the same process peaks at 1.72 GB. The weights take what the file takes, and the rest is about 0.7 GB either
  way.
- **Silence holds for every file.** Through Skald's gate, all ten takes without speech were stopped before the
  model for all eight files in bokmål and nynorsk, 160 of 160, and each file let the same 12 of the 18 near-silent
  takes through, writing the start of what was said. Without the gate, every file, F16 included, invents text for
  silence and room tone; Whisper samples it with a fresh seed on each run, so the same file writes different
  sentences each time, and the runs say nothing for or against a quantization.
- **NbAiLab's distilled turbo is not a candidate as published.** `NbAiLab/nb-whisper-large-distil-turbo-beta`
  (756 M parameters, two decoder layers) is a beta in Transformers' format only, F32, with no whisper.cpp or GGUF
  file, and its card names bokmål as its one language; transcribe.cpp does not run it as it is, so it was not
  measured.
- **Recommendation: download NbAiLab's `ggml-model-q5_0.bin` by default, and keep the F16 file as a choice.**
  See [Recommendation](#recommendation). The decision is Thomas's.

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro, 48 GB, macOS 26.7.3 (25G342), as in nordlyd.md. Thomas's own Skald was running and Thomas was working on the Mac |
| F16 | NbAiLab's `ggml-model.bin` for [NB-Whisper Large](https://huggingface.co/NbAiLab/nb-whisper-large) at revision `8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac`, 3 095 033 483 bytes, SHA-256 `0f2f66f22e11a7c7da3c582d8e5c89cb2c0011753ba9c7c9731e320a4ba33e76`, from Skald's model folder |
| NbAiLab's Q5_0 | `ggml-model-q5_0.bin` from the same repository and revision, 1 081 140 203 bytes, SHA-256 `feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2`, as Hugging Face lists it for that revision |
| Converter and quantizer | transcribe.cpp at commit `4a4e08f99c62ae1036551c259477fe4f3127f092` (v0.5.1), the build of [bokfink-gguf.md](bokfink-gguf.md) (Metal, Release): `scripts/convert-whisper.py` unchanged, run through `research/nb-whisper-quant/convert.py`, and `transcribe-quantize`. Python 3.12.11 with `research/bokfink/requirements.txt` (numpy 2.4.4, safetensors 0.7.0, gguf 0.18.0, transformers 4.57.6) |
| Bench | `skald bench` (`crates/skald-bench`), unchanged by this pull request, with Skald's transcribe.cpp 0.5.1 and its two patches on Metal: `nb-whisper-large,greedy,trim`, so greedy, the silence cut with D-73's 1000 ms margin, no filter, no prompt, as in nordlyd.md. Each file ran in its own process, given as `--model nb-whisper-large=<file>`, one after another, twice |
| Test set | `~/skald-testsett-nn`: the 60 sentences of `research/test-set/sentences-nn.txt` read by Thomas with three microphones (USB, built-in, about 1 m away), 180 takes, 16.3 minutes, transcribed to nynorsk (D-72) |
| VAD | Silero VAD `silero-vad-v6.2-F32.gguf`, SHA-256 `0d871a800c420fdd5d1b17a3aea4296d1c39608f0ff4a9295eb76457eb1c88e6` |
| Silence | The 28 takes of nordlyd.md and [bokfink-kenningar.md](bokfink-kenningar.md), run through `skald-engine`'s `transcribe` example with and without `--model-only` |

The scripts in `research/nb-whisper-quant/`:

| File | Does |
|---|---|
| `fetch.sh` | Fetches the Transformers folder's small files and the headers of its two safetensors files at Skald's revision, and NbAiLab's `ggml-model-q5_0.bin`, checked against its SHA-256 |
| `bin_to_safetensors.py` | Rebuilds a Transformers folder from `ggml-model.bin`: its tensors under their Transformers names in one `model.safetensors`, checked against the headers, and its own mel filterbank in `preprocessor_config.json` |
| `convert.py` | Runs transcribe.cpp's `convert-whisper.py` with NB-Whisper Large added to its table of display names |
| `check_f16.py` | Checks that a GGUF holds the same weights and mel filterbank as a `ggml-model.bin` |
| `run-bench.sh` | Runs the bench once per file, each in its own process under `/usr/bin/time -l` |
| `silence.sh` | Runs the silence takes through each file, in bokmål and nynorsk, with and without the gate |
| `analyse.py` | Prints the word-error, take-by-take, borrowed-word, time and memory tables below from the bench's runs; borrowed words are counted with `research/nordlyd/analyse.py` |
| `silence.py` | Prints the silence tables |

With `$TC` and `$BUILD` the transcribe.cpp checkout and build of bokfink-gguf.md, `$PY` its venv's Python, `$D`
the folder for the model files and `$M` Skald's model folder:

```sh
research/nb-whisper-quant/fetch.sh
$PY -I research/nb-whisper-quant/bin_to_safetensors.py $M/nb-whisper-large/ggml-model.bin $D/hf-config \
  $D/hf-from-bin --headers $D/hf-config/model-00001-of-00002.header.json \
  --headers $D/hf-config/model-00002-of-00002.header.json
$PY -I -W ignore research/nb-whisper-quant/convert.py $TC/scripts/convert-whisper.py $D/hf-from-bin \
  $D/nb-whisper-large-F32.gguf --repo-id NbAiLab/nb-whisper-large --variant nb-whisper-large
for p in F16 Q8_0 Q5_1 Q5_0 Q5_K_M Q4_K_M; do
  $BUILD/bin/transcribe-quantize $D/nb-whisper-large-F32.gguf $D/nb-whisper-large-$p.gguf --quant $p
done
$PY -I research/nb-whisper-quant/check_f16.py $M/nb-whisper-large/ggml-model.bin $D/nb-whisper-large-F16.gguf

cargo build --release -p skald-bench --example bench -p skald-engine --example transcribe
research/nb-whisper-quant/run-bench.sh                       # and again with RUNS=$D/runs-2, in reverse order
research/nb-whisper-quant/silence.sh
python3 research/nb-whisper-quant/analyse.py $D/runs/{f16-bin,f16-gguf,q8_0,q5_1,q5_k_m,q5_0,q5_0-nbailab,q4_k_m}
python3 research/nb-whisper-quant/silence.py $D/silence f16-bin f16-gguf q8_0 q5_1 q5_k_m q5_0 q5_0-nbailab q4_k_m
```

The files, kept outside the repository in `~/skald-research-models/nb-whisper-quant/`:

| File | Bytes | SHA-256 |
|---|---:|---|
| `nb-whisper-large-F32.gguf` | 6 176 026 496 | `65f250f77bc42635e611287ec2afecb48e664f33ed12cc35f9d48d386f97fe21` |
| `nb-whisper-large-F16.gguf` | 3 107 236 736 | `9f4ea5f0834d5b5f9b3c52ed4015ebe7e38440bc2e930e00dcac8cf5a4aee3f9` |
| `nb-whisper-large-Q8_0.gguf` | 1 668 741 536 | `999ecef3567f0133fabe712f73e04e8892a471752621492faed5148279b6ea5a` |
| `nb-whisper-large-Q5_1.gguf` | 1 189 243 136 | `b0bb4e440b6e68449b38bcc0669a52f3aa267c6f360df7bd1c0d445d11c23536` |
| `nb-whisper-large-Q5_K_M.gguf` | 1 161 143 104 | `dee0e583bdb0b37700d171f9e51d48a426f482a06aae965a7a8f9bb248722ffc` |
| `nb-whisper-large-Q5_0.gguf` | 1 093 343 456 | `4cc65e53557427be572e5a1e97eb136cba34f5bd65868aca93278307119d2e16` |
| `nb-whisper-large-Q4_K_M.gguf` | 997 303 104 | `7e909cf53fffc2417309f2b6f63317f5947fb85a6b94b1d79ca52213c74058ad` |
| `nbailab-src/ggml-model-q5_0.bin` (NbAiLab's) | 1 081 140 203 | `feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2` |
| `hf-from-bin/model.safetensors` | 3 094 505 456 | `310ee0c46fcc3bc3004fe61330ef7463446d4db337dd063e84ad38be26620d66` |

## What NbAiLab publishes

At revision `8c6249f`, which is also the head of `main` today, `NbAiLab/nb-whisper-large` holds the weights in
six forms: Flax, PyTorch, two safetensors shards (F32), ONNX, CTranslate2 (`model.bin` and `ct2/model.bin`) and
whisper.cpp's format as `ggml-model.bin` (F16) and `ggml-model-q5_0.bin` (Q5_0). The two whisper.cpp files are the
only ones transcribe.cpp loads as they are. `export_models.sh` in the repository made them: NbAiLab's own
`convert-h5-to-ggml.py` from the PyTorch weights, then `./quantize ../ggml-model.bin ../ggml-model-q5_0.bin q5_0`
with whisper.cpp v1.5.1. The model card offers both files and the commands to run either. There is no Q8_0, Q5_1
or K-quant.

NbAiLab also publishes [nb-whisper-large-distil-turbo-beta](https://huggingface.co/NbAiLab/nb-whisper-large-distil-turbo-beta)
(revision `5f3a904a7ff82fbf3de5c48d59edf9c59b820773`, Apache 2.0, not gated): 756 M parameters, the large encoder
of 32 layers with 2 decoder layers and 128 mel bins, as one F32 `model.safetensors` of 3.0 GB. Its card calls it
work in progress, released for testing, and its summary names Norwegian (Bokmål) as the language. It has no
whisper.cpp or GGUF file, so it would need converting first, and was not measured here.

## Making the quantized files

`transcribe-quantize` reads GGUF only, and transcribe.cpp converts Whisper from a Transformers folder with one
`model.safetensors`. Rather than convert NbAiLab's two F32 shards (6.2 GB more to download), the files here were
made from the F16 `ggml-model.bin` itself, so they hold what Skald downloads and nothing else:

- `bin_to_safetensors.py` reads the 1 259 tensors of `ggml-model.bin` and writes them under their Transformers
  names, inverting the name map of NbAiLab's `convert-h5-to-ggml.py`. Names and shapes match the headers of the two
  shards for all 1 259 tensors. whisper.cpp's converter rounds every tensor to F16 and stores the 744 small ones
  (biases, norms, positional tables) as F32; they are written as stored. The `.bin`'s mel filterbank goes into
  `preprocessor_config.json`; it differs from the one Transformers computes by at most 3.7 × 10⁻⁹.
- transcribe.cpp's converter turns that folder into an F32 GGUF, whose values are exactly the F16 values, and
  `transcribe-quantize` makes F16, Q8_0, Q5_1, Q5_0, Q5_K_M and Q4_K_M from it, each in under 40 seconds. Its
  policy (transcribe.cpp's `docs/tools/quantization.md`) quantizes the 513 weight matrices and keeps the
  convolution stem, biases, norms and positional tables in F32. Q5_0 and Q5_1 are uniform; Q5_K_M and Q4_K_M keep
  the attention output projections in Q8_0 and the token embedding in Q6_K, which is why Q5_K_M is larger than Q5_0.
- `check_f16.py` finds the same values in all 1 259 tensors of the F16 GGUF as in `ggml-model.bin`, and the same mel
  filterbank. On the test set the F16 GGUF wrote the same text as `ggml-model.bin` on all 180 takes. So what the
  quantized GGUFs change below is the quantization alone.
- `convert.py` only adds the name «NB-Whisper Large» to the converter's table of known variants, which it refuses
  to convert without; the name is metadata and changes nothing the engine does.

## The test set

As Skald runs a take today, without Kenningar. The first run; the second, in reverse order, is under
[Speed, loading and memory](#speed-loading-and-memory).

| File | Size | Word errors | All 180 | USB | Built-in | About 1 m |
|---|---:|---:|---:|---:|---:|---:|
| **F16, `ggml-model.bin` (Skald's)** | **3.10 GB** | **243** | **12.8 %** | **8.7 %** | **7.6 %** | **22.2 %** |
| F16 GGUF | 3.11 GB | 243 | 12.8 % | 8.7 % | 7.6 % | 22.2 % |
| Q8_0 | 1.67 GB | 247 | 13.0 % | 8.7 % | 7.6 % | 22.8 % |
| Q5_1 | 1.19 GB | 252 | 13.3 % | 9.2 % | 7.6 % | 23.1 % |
| Q5_K_M | 1.16 GB | 255 | 13.5 % | 9.2 % | 7.9 % | 23.3 % |
| Q5_0 | 1.09 GB | 242 | 12.8 % | 9.4 % | 7.3 % | 21.7 % |
| **Q5_0, `ggml-model-q5_0.bin` (NbAiLab's)** | **1.08 GB** | **242** | **12.8 %** | **9.4 %** | **7.3 %** | **21.7 %** |
| Q4_K_M | 1.00 GB | 252 | 13.3 % | 9.4 % | 7.9 % | 22.7 % |

1 893 words in all, 631 per microphone. The F16 file wrote the same text as NB-Whisper in nordlyd.md on all 180
takes. The bench counted no joins, and one split each for Q5_K_M and Q4_K_M («hente staden») and Q5_0 («lille
Strøm»).

Take by take against Skald's F16 file: how many inserted texts differ, and on how many takes each file made fewer
word errors, more, or the same. The sign test counts only the takes that differ:

| File | Texts changed | USB | Built-in | About 1 m | Fewer / more / same | p |
|---|---:|---:|---:|---:|---:|---:|
| F16 GGUF | 0 of 180 | 0 | 0 | 0 | 0 / 0 / 180 | 1.00 |
| Q8_0 | 4 of 180 | 0 | 0 | 4 | 1 / 3 / 176 | 0.62 |
| Q5_1 | 23 of 180 | 8 | 1 | 14 | 7 / 12 / 161 | 0.36 |
| Q5_K_M | 24 of 180 | 5 | 4 | 15 | 4 / 9 / 167 | 0.27 |
| Q5_0 | 38 of 180 | 11 | 8 | 19 | 11 / 12 / 157 | 1.00 |
| Q5_0, NbAiLab's | 38 of 180 | 11 | 8 | 19 | 11 / 12 / 157 | 1.00 |
| Q4_K_M | 41 of 180 | 8 | 8 | 25 | 11 / 15 / 154 | 0.56 |

NbAiLab's Q5_0 and the Q5_0 GGUF wrote the same text on all 180 takes, word for word.

- **Q8_0** changed four takes at 1 m and none closer: «branchen» for «Branchen» and «vi» for «eg» on take 12,
  «frå Dekkhotellet» for «Fradekk-hotellet» on 44 (two errors fewer), and two takes that were already wrong
  becoming a little more wrong (26 and 54).
- **Q5_0** changes more, in both directions. Better: «sikra frå august» for «frå Høgst», «hentestaden» for
  «hentestedet», «1. mars til 30. juni» for «1.3 til 30.6» (four errors fewer, at 1 m), «Bugfiksen» and «branchen»
  on the built-in microphone. Worse: on USB «batteriet er tungt» for «tomt», «Solvær» for «Svolvær», «17.
  mai-ferjinga» for «-feiringa» and the bokmål «Strømrekninga» for «Straumrekninga»; at 1 m «sidan 2020» for «2023»
  and «oppvaskhunden» for «oppvaskkummen». Two of its 38 changes are only punctuation.
- At 1 m every file changes more than close up: there the F16 file is already unsure, and small changes in the
  weights tip it.

## Borrowed words

The 33 English stems with nynorsk endings of nordlyd.md («merga», «pull-requesten», «deploya», «pusha», «branchen»,
«Bugfiksen», «committa», «releasen», «refaktorerte», «appen»), counted the same way with `research/nordlyd/analyse.py`:

| File | USB | Built-in | About 1 m | All | Word errors in the six sentences |
|---|---:|---:|---:|---:|---:|
| **F16 (Skald's)** | **8 of 11** | **4 of 11** | **4 of 11** | **16 of 33** | **24 of 180 (13.3 %)** |
| F16 GGUF | 8 of 11 | 4 of 11 | 4 of 11 | 16 of 33 | 24 of 180 (13.3 %) |
| Q8_0 | 8 of 11 | 4 of 11 | 4 of 11 | 16 of 33 | 25 of 180 (13.9 %) |
| Q5_1 | 8 of 11 | 4 of 11 | 4 of 11 | 16 of 33 | 26 of 180 (14.4 %) |
| Q5_K_M | 8 of 11 | 4 of 11 | 4 of 11 | 16 of 33 | 24 of 180 (13.3 %) |
| Q5_0, both | 8 of 11 | 6 of 11 | 4 of 11 | 18 of 33 | 24 of 180 (13.3 %) |
| Q4_K_M | 7 of 11 | 4 of 11 | 4 of 11 | 15 of 33 | 30 of 180 (16.7 %) |

The Q5 files and Q8_0 keep what F16 gets right. Q5_0 gains two on the built-in microphone: «Bugfixen er kommentar,
og girliesen kjem» became «Bugfiksen er kommentar, og releaseen kjem», and «bransjen» became «branchen». On built-in
take 3 «pull-rekvesten» became «pulverkvesten», wrong either way. Q4_K_M is the one that slips: «Bugfixen» for
«Bugfiksen» on USB, and at 1 m «Eg har med overkjøp i luktespørsmålet, men endringane er ikkje deployerte» where F16
wrote «Eg har møtte produktmesteren, men endringane er ikkje deklara».

## Speed, loading and memory

Two runs of each file, the second in reverse order, with Thomas working on the Mac (load average 2 to 4 for most
of both runs, 13 at the start of the second). Every file wrote the same text in both runs, take for take.

| File | ms per second of audio, run 1 / run 2 | Median take | Slowest take, run 1 | Load | Peak footprint |
|---|---:|---:|---:|---:|---:|
| **F16, `ggml-model.bin` (Skald's)** | **156 / 162** | **840 / 880 ms** | **1 490 ms** | **1.3 / 1.5 s** | **3.84 GB** |
| F16 GGUF | 160 / 162 | 850 / 882 ms | 1 579 ms | 0.5 / 0.8 s | 0.58 GB, mapped |
| Q8_0 | 146 / 141 | 773 / 768 ms | 1 590 ms | 0.1 / 0.3 s | 0.58 GB, mapped |
| Q5_1 | 141 / 137 | 751 / 743 ms | 1 406 ms | 0.2 / 0.2 s | 0.58 GB, mapped |
| Q5_K_M | 144 / 144 | 768 / 776 ms | 1 388 ms | 0.2 / 0.2 s | 0.58 GB, mapped |
| Q5_0 | 137 / 137 | 739 / 743 ms | 990 ms | 0.2 / 0.2 s | 0.58 GB, mapped |
| **Q5_0, `ggml-model-q5_0.bin` (NbAiLab's)** | **160 / 138** | **839 / 742 ms** | **1 615 ms** | **0.6 / 0.3 s** | **1.72 GB** |
| Q4_K_M | 146 / 132 | 776 / 720 ms | 1 557 ms | 0.2 / 0.1 s | 0.58 GB, mapped |

The peak footprints were the same in the second run, to 0.02 GB.

- **Speed.** The quantized files took a tenth to a seventh less time: Q5_0 137 ms in both runs against F16's 156
  and 162. The same file can differ by 22 ms between runs (NbAiLab's Q5_0: 160, then 138, the one quantized run
  not below F16), so the order among the quantized files is not settled. The median take is under a second for
  every file.
- **Loading.** The `.bin` files are read into memory: 1.3 and 1.5 s for F16, 0.6 and 0.3 s for NbAiLab's Q5_0.
  A GGUF is mapped rather than read (transcribe.cpp maps a GGUF on Metal and hands the pages to the GPU), so it
  loads in 0.1 to 0.8 s. All of these are with the file already in the page cache; a first load after a restart
  reads it from the disk, and the larger file takes longer.
- **Memory.** `/usr/bin/time -l` reports the process's peak resident size and footprint, which is what Activity
  Monitor shows for Skald. For a `.bin` the weights are copied into the process: 3.84 GB for F16, 1.72 GB for
  NbAiLab's Q5_0, so about 0.7 GB besides the weights. For a GGUF the weights are the file's own pages, mapped and
  read by the GPU: the footprint is 0.58 GB for every GGUF, and `vmmap`, run on the Q5_0 GGUF in the middle of a
  run, counted only 32 MB of the mapped files as resident. The weights sit in the page cache instead, outside what
  the process is charged. So the GGUF rows are not comparable with the `.bin` rows; the memory a GGUF takes in
  all should be its size plus about the same 0.6 to 0.7 GB, though that was not measured.

## Silence

Whisper turns silence into whole sentences when nothing stops it (design.md, Silence). transcribe.cpp decodes
greedily and falls back to sampling at higher temperatures when the text fails Whisper's checks, as it does for
silence; the sampler's seed is drawn anew for each run. So the text a file invents for silence is a fresh draw each
time: the F16 file, run three times on digital silence in nynorsk, wrote «… under proteksjonen, og derfor ikke har
maten bedre stand.», «… som er mer verdifulle enn den som er …» and «Spesielt fordi collegaen min er veldig god!».
What can be compared between files is whether they wrote words at all, and what the gate let through.

The ten takes without speech (digital silence, five noises, a 50 Hz hum, room tone from each microphone), given
whole to the model with no gate before it (`--model-only`): how many came back with a word in them. The rest came
back as «...» or «... ...», which Skald treats as nothing.

| File | Bokmål | Nynorsk |
|---|---:|---:|
| **F16 (Skald's)** | **3 of 10** | **8 of 10** |
| F16 GGUF | 4 of 10 | 8 of 10 |
| Q8_0 | 4 of 10 | 8 of 10 |
| Q5_1 | 4 of 10 | 7 of 10 |
| Q5_K_M | 5 of 10 | 8 of 10 |
| Q5_0 | 4 of 10 | 8 of 10 |
| Q5_0, NbAiLab's | 4 of 10 | 7 of 10 |
| Q4_K_M | 4 of 10 | 7 of 10 |

The F16 GGUF, whose weights are the F16 file's, comes out one higher in bokmål, and NbAiLab's Q5_0 one lower in
nynorsk than the Q5_0 GGUF that writes the same text for speech: the spread between files is the spread between
runs.

Four of the sixteen runs wrote «Enhver likhet med virkelige hendelser og personer er tilfeldig.», a subtitle line
Whisper learned from films, for digital silence or room tone: Q8_0 and Q4_K_M in bokmål, Q5_1 in both standards.
F16 wrote «Revisorisk konsert ble i dag ildegitt til BBC.» and «Gratulerer med dagen!». Room tone from the USB
microphone gave «Det er ...» in nynorsk for all eight files; Skald's phrase list already holds «det er».

Through the gate, as Skald runs a take:

| | Takes without speech stopped | Near-silent takes let through |
|---|---:|---:|
| Every file, bokmål | 10 of 10 | 12 of 18 |
| Every file, nynorsk | 10 of 10 | 12 of 18 |

All 160 runs of a take without speech ended before the model: below speech level, or with VAD finding no speech.
Of the 18 takes with only the first 150, 250 or 400 ms of a sentence, every file let the same 12 through, and wrote
what F16 wrote for them, or close to it: «Det kom feil.», «Berre no.», «Barnehage.», «Eg høyrer ...», and also
«Velkomen.», «Hei, Kåre.» and «Rekord.» for a syllable or two. Q5_K_M and Q4_K_M wrote «Hei, Karm.» for «Hei,
Kåre.», and Q4_K_M «Erik?» and «Kva er det?» where F16 wrote «Rekord.» and «Berre det.». None of them is a known
silence phrase, and F16 itself writes words like these for a syllable; the phrase list needs nothing new.

## What it means for Skald

- **A smaller NB-Whisper Large is as good on this set.** Q5_0 makes as many word errors as F16 (242 against 243)
  and writes as many borrowed words, at 35 % of the size. It is not the same model to the letter: one text in five
  changes, and on the clearest microphone it slipped a little more often than it gained. 180 takes from one speaker
  cannot tell a difference of a percentage point in either direction.
- **The file is NbAiLab's own.** It sits beside `ggml-model.bin` in the repository and at the revision Skald pins,
  so offering it is a registry entry with its URL, size and SHA-256, as for the F16 file today; nothing to convert,
  host or credit beyond what NB-Whisper Large already has. transcribe.cpp loads it as it loads the F16 `.bin`.
- **What a user gains**: 2.0 GB less to download before the first take (1.08 GB against 3.10 GB), 2.0 GB less on
  disk, and 2.1 GB less memory for as long as Skald runs, since the model stays loaded (CLAUDE.md). On an 8 GB Mac
  that is 1.7 GB of the 8 against 3.8.
- **Speed is a small gain at most**: Q5_0 took 137 ms per second of audio in both runs, F16 156 and 162, and
  NbAiLab's Q5_0 160 and then 138.
- **Q8_0 is the safest smaller file but needs hosting**: it hardly changes a text (4 of 180), at 54 % of the size.
  Skald would host it in `icebit-app` as it hosts Bokfink's and Nordlyd's GGUFs. Q5_0's results give no reason to
  pay that: it is as good overall and 0.6 GB smaller.
- **Q5_1, Q5_K_M and Q4_K_M are not worth offering**: larger than Q5_0 and no better, or smaller and worse on the
  borrowed words.
- **Silence needs nothing new.** The gate stopped every take without speech for every file, and the near-silent
  takes came out as with F16.

## Recommendation

**Download NbAiLab's `ggml-model-q5_0.bin` by default, and keep the F16 `ggml-model.bin` as a choice.**

- Default: `ggml-model-q5_0.bin` from `NbAiLab/nb-whisper-large` at `8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac`,
  1 081 140 203 bytes, SHA-256 `feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2`: 12.8 % word
  errors like F16, 18 of 33 borrowed words against 16, the gate holding for silence, at 1.08 GB against 3.10 GB and
  a process of 1.7 GB against 3.8 GB.
- A choice: the F16 file as it is today, for whoever has the room and wants the National Library's full-precision
  weights. It costs nothing new to keep, and it is the fallback if real dictations show Q5_0 slipping on clear
  speech, as it did on 5 of the 60 USB takes here (and gained on 1).
- Not Q8_0: it is the closest to F16, but not measurably better than Q5_0 on this set, 0.6 GB larger, and it
  would have to be hosted.

## Questions for Thomas

- **The default.** Download NbAiLab's Q5_0 (1.08 GB) instead of the F16 file (3.10 GB) for new users? Or keep F16
  as the default and offer Q5_0 as a smaller choice?
- **Both in the list?** If Q5_0 becomes the default, should the F16 file stay in the model choice as a second
  NB-Whisper Large, and under what name?
- **Users who already have F16.** Should Skald keep using the 3.1 GB file they have downloaded, or offer to switch
  and free the space?

Answered on 2026-12-02 (D-97): the F16 file stays the default, and NbAiLab's `ggml-model-q5_0.bin` is a choice
beside it as «NB-Whisper Large Q5», downloaded from NbAiLab as the F16 file is. Users who have the F16 file keep it
and can switch themselves.
