# Pianissimo against NB-Whisper, Bokfink and Nordlyd

Klang's [Pianissimo for Norwegian](https://huggingface.co/KlangAI/pianissimo-no), published on 2 December 2026:
NVIDIA's Parakeet TDT 0.6B v3 trained further on Norwegian speech, with a small language prompt after the encoder
that picks bokmål or nynorsk. Klang publishes it under CC BY 4.0 and with its own GGUF files for transcribe.cpp.
Measured on Thomas's nynorsk test set beside the four models Skald offers, on 2026-12-14 and 2026-12-15.

**In short.**

- **It runs in Skald's engine with a small change.** transcribe.cpp loads it as a `parakeet` model. The language
  is its GGUF's code, `nb` or `nn`; Kenningar's words go in as phrases its decoder is drawn towards. transcribe.cpp
  gives no token count for a Parakeet model, so the engine counts words. Without that, the count failed and every
  word was dropped silently.
- **It makes the fewest word errors on the nynorsk set**: 8.5 % as Q8_0 (161 errors), against 8.8 % for Nordlyd
  1.7B, 10.8 % for Bokfink and 13.0 % for NB-Whisper Large. Take by take it made fewer errors than NB-Whisper on 57
  takes and more on 27 (sign test p = 0.001). Against Nordlyd the count was 42 fewer and 39 more (p = 0.82): the
  two are level.
- **Close up it is the best of the five**: 5.7 % on USB and 5.5 % built-in. At about 1 m it makes 14.3 %, behind
  Nordlyd's 12.2 % and well ahead of NB-Whisper's 22.8 %.
- **Borrowed words: close to NB-Whisper.** It wrote 15 of the set's 33 English stems with nynorsk endings as said,
  against 16 for NB-Whisper Large, 17 for its Q5 file, 10 for Nordlyd and 7 for Bokfink, and made the fewest word
  errors in those six sentences (20 of 180). Its errors there are Norwegian forms, as the Qwen models make them:
  «deployet» for «deploya», «bransjen» for «branchen».
- **It is the fastest by far**: 9 ms per second of audio, a median take of 52 ms. NB-Whisper Large takes 146 ms,
  Nordlyd 57 and Bokfink 29.
- **It takes the least memory**: 0.70 GB of the GPU's while it transcribes, against 1.04 GB for Bokfink, 2.37 GB
  for Nordlyd and 3.69 GB for NB-Whisper Large.
- **Kenningar's words do not help it on this set.** Given the nine developer words, it went from 8.5 % to 8.7 %
  and wrote 12 of the 33 borrowed words instead of 15.
- **It writes a more conservative nynorsk and drops some endings**: «Om» for «Viss» in FLEURS clip 1994,
  «vinterjakke» for «vinterjakka», «liten» for «lita», «foreldremøte» for «foreldremøtet». These are most of its
  errors close up.
- **Silence is stopped before it reaches the model.** It writes nothing for digital silence. Given noise or room
  tone with no gate before it, it writes a number: «2025», «2016», «20», «202». The gate stopped all ten takes
  without speech, in both written standards, at the level or speech-detection step.
- **Bokmål is not measured well enough to rank.** On the 20 FLEURS clips of bokfink-gguf.md it made 18 word errors
  of 429, against 15 for NB-Whisper and Nordlyd and 17 for Bokfink.
- **The licence is open.** The model and its GGUF repository are CC BY 4.0, and so is NVIDIA's Parakeet v3 under
  it. Skald may download Klang's file unchanged from Klang's repository, as long as Klang is credited, the
  licence is named and linked, and nothing says Klang stands behind Skald.

## What was run

| | |
|---|---|
| Machine | Apple M4 Pro, 48 GB, macOS 26.7.3 (25G342), as in nordlyd.md |
| Model | [KlangAI/pianissimo-no-gguf](https://huggingface.co/KlangAI/pianissimo-no-gguf) at revision `5ed9d63ae367a4e9d8e0136452d63882c1bbecf8`: `pianissimo-no-Q8_0.gguf`, 744 256 224 bytes, SHA-256 `e33a1bf0a7d833e8abb83e734437962f9e8799785f1d4f7af8dc1bd86cb12f66`, and `pianissimo-no-F16.gguf`, 1 264 795 424 bytes, SHA-256 `a841af1cde3c3178dc0821e0f694f41c01c9bf6eede422907af5d6214e8ff5c2`, as the repository lists them |
| Bench | `skald bench` (`crates/skald-bench`) as this pull request leaves it, with Skald's transcribe.cpp and its two patches on Metal, greedy, the silence cut, and NB-Whisper's segments after the speech taken out (D-114) |
| Test set | `~/skald-testsett-nn`: the 60 sentences of `research/test-set/sentences-nn.txt` read by Thomas with three microphones (USB, built-in, about 1 m away), 180 takes, 16.3 minutes, transcribed to nynorsk (D-72) |
| Other models | NB-Whisper Large's `ggml-model.bin` and `ggml-model-q5_0.bin`, Bokfink's and Nordlyd's Q8_0, the files Skald downloads (engine-check.md, nb-whisper-quant.md, bokfink-gguf.md, nordlyd.md) |
| Memory | `skald-engine`'s `memory()`, what Talemodell shows as Skald's part: after loading each model and after two takes, the longest of the set (`distance-11`, 15 s) and `usb-01` |

The commands, with `$M` Skald's model folder and `$P` the folder of the two Pianissimo files:

```sh
target/release/examples/bench ~/skald-testsett-nn \
  --config nb-whisper-large --config nb-whisper-large-q5 --config bokfink-q8_0 \
  --config nordlyd-1.7b-q8_0 --config pianissimo-q8_0 \
  --model nb-whisper-large=$M/nb-whisper-large/ggml-model.bin \
  --model nb-whisper-large-q5=$M/nb-whisper-large-q5/ggml-model-q5_0.bin \
  --model bokfink-q8_0=nb-asr-bokfink02-Q8_0.gguf \
  --model nordlyd-1.7b-q8_0=$M/nordlyd/nordlyd-asr-qwen17b-dec26preview-Q8_0.gguf \
  --model pianissimo-q8_0=$P/pianissimo-no-Q8_0.gguf --out all5
target/release/examples/bench ~/skald-testsett-nn --config pianissimo-f16 --config pianissimo-q8_0 \
  --model pianissimo-f16=$P/pianissimo-no-F16.gguf --model pianissimo-q8_0=$P/pianissimo-no-Q8_0.gguf \
  --words research/nordlyd/words-dev.txt --out words
python3 research/nordlyd/analyse.py all5/takes.jsonl --against nb-whisper-large,greedy,trim \
  --against nordlyd-1.7b-q8_0,greedy,trim
```

The bench learned the two files as `pianissimo-f16` and `pianissimo-q8_0`, given with `--model` like the others.
The silence takes are those of nordlyd.md, run through `skald-engine`'s `transcribe` example with and without
`--model-only`. The engine's tests with the real model (`SKALD_TEST_PIANISSIMO` in `tests/model.rs`) pass:
bokmål and nynorsk as asked, the words as terms counted in words, and nothing for digital silence.

## The nynorsk set

| Configuration | Word errors | All 180 | USB | Built-in | About 1 m | ms per second of audio | Median take | Memory |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| NB-Whisper Large | 247 | 13.0 % | 8.6 % | 7.8 % | 22.8 % | 146 | 787 ms | 3.69 GB |
| NB-Whisper Large Q5 | 247 | 13.0 % | 9.5 % | 7.3 % | 22.3 % | 142 | 753 ms | 1.59 GB |
| Bokfink Q8_0 | 204 | 10.8 % | 7.4 % | 5.9 % | 19.0 % | 29 | 153 ms | 1.04 GB |
| Nordlyd 1.7B Q8_0 | 166 | 8.8 % | 6.8 % | 7.3 % | 12.2 % | 57 | 303 ms | 2.37 GB |
| **Pianissimo Q8_0** | **161** | **8.5 %** | **5.7 %** | **5.5 %** | **14.3 %** | **9** | **52 ms** | **0.70 GB** |
| Pianissimo F16 | 168 | 8.9 % | 5.7 % | 5.9 % | 15.1 % | 9 | 52 ms | |

All rows but F16's come from one run on 2026-12-15, with nothing else heavy running; F16's are from two runs on
2026-12-14. NB-Whisper made 247 word errors here and 243 in nordlyd.md, which ran before D-114 took out the
segments after the speech. An earlier run of the set on 2026-12-14, with other work on the Mac, gave Pianissimo
the same 161 word errors and 18 ms per second of audio; the order of the five by speed did not change.

The memory is what Skald's part of the GPU's memory grew by: the weights and the engine's room, once two takes
had run. The two Whisper files grow by about 0.35 GB on the first take; the three GGUF models do not grow.

## Licence and source

- [KlangAI/pianissimo-no](https://huggingface.co/KlangAI/pianissimo-no) and
  [KlangAI/pianissimo-no-gguf](https://huggingface.co/KlangAI/pianissimo-no-gguf) are CC BY 4.0 and not gated.
  The base model, [nvidia/parakeet-tdt-0.6b-v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3), is CC BY 4.0
  as well.
- CC BY 4.0 allows any use, commercial use included, and puts no condition on the licence of a program that uses
  the model. It asks for the maker's name, a link to the licence and the material, a note of any change, and that
  nothing implies the maker endorses the use. Skald downloads Klang's own Q8_0 unchanged, the file Klang's card
  recommends, so it hosts nothing, as with NB-Whisper.
- Skald credits Klang and NVIDIA in Om and in the first run, from the registry, and in `THIRD-PARTY-NOTICES` with
  the licence's name and link and a line that Klang neither made nor endorses Skald.
