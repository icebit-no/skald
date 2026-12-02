#!/usr/bin/env python3
"""Transcribe WAV files with NbAiLab's own Nordlyd inference.py (the reference).

Loads `NordlydASR` from the `inference.py` that ships in the model folder, so
the prompt, decoding and text clean-up are NbAiLab's, unchanged. The model is
loaded once; every `*.wav` in the clip folder is transcribed once per target
language. Writes one JSON line per run, in the shape of
`research/bokfink/reference.py`, so `research/bokfink/compare.py` can join it
with `research/bokfink/transcribe_cpp.py`:

    {"clip": "fleurs-nb-1970", "target_lang": "nob", "keywords": "",
     "notranslate": false, "text": "...", "raw_tagged_text": null,
     "duration_seconds": 15.42, "truncated": false, "seconds": 3.1}

With `--notranslate`, each run asks for NbAiLab's language-preserving mode
(`<notranslate>` first in the SYSTEM message): `text` is the plain text
without language markers and `raw_tagged_text` keeps the `<lang_no>` and
`<lang_en>` markers, as NbAiLab's helper returns them.

Usage (the model folder is a download of
NbAiLab/nordlyd-asr-qwen06B-dec26preview or -qwen17B- at a pinned revision):

    python reference.py --model <model dir> --clips <clip dir> \
        --out reference.jsonl [--langs nob,nno] [--only a,b] [--float32] \
        [--notranslate] [--keywords keywords.tsv [--keywords-only]]

`--keywords` names a tab-separated file `<clip>\t<keywords>`; each listed clip
is run once more per language with those keywords as SYSTEM context.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import sys
import time
from pathlib import Path


def load_inference_module(model_dir: Path):
    spec = importlib.util.spec_from_file_location("nordlyd_inference", model_dir / "inference.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read_keywords(path: Path | None) -> dict[str, str]:
    if path is None:
        return {}
    table = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        clip, words = line.split("\t", 1)
        table[clip.strip()] = words.strip()
    return table


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--clips", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--langs", default="nob,nno")
    parser.add_argument("--keywords", type=Path, default=None)
    parser.add_argument("--keywords-only", action="store_true",
                        help="run only the clips listed in --keywords")
    parser.add_argument("--notranslate", action="store_true",
                        help="NbAiLab's language-preserving mode for every run")
    parser.add_argument("--device", default="cpu")
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument("--float32", action="store_true",
                        help="cast the loaded model to float32 (a precision check; "
                             "NbAiLab's script runs BF16)")
    parser.add_argument("--only", default="", help="comma-separated clip names to run")
    args = parser.parse_args()

    import torch

    torch.set_num_threads(args.threads)
    inference = load_inference_module(args.model)
    asr = inference.NordlydASR(model=str(args.model), backend="transformers", device=args.device)
    if args.float32:
        asr.wrapper.model.float()

    clips = sorted(args.clips.glob("*.wav"))
    if args.only:
        clips = [clip for clip in clips if clip.stem in args.only.split(",")]
    if not clips:
        sys.exit(f"no .wav files in {args.clips}")
    keywords = read_keywords(args.keywords)
    langs = args.langs.split(",")
    jobs = [] if args.keywords_only else [(clip, lang, "") for clip in clips for lang in langs]
    jobs += [(clip, lang, keywords[clip.stem]) for clip in clips if clip.stem in keywords for lang in langs]

    with args.out.open("w", encoding="utf-8") as out:
        for clip, lang, words in jobs:
            start = time.perf_counter()
            result = asr.transcribe(str(clip), target_lang=lang, keywords=words,
                                    preserve_language=args.notranslate)
            row = {
                "clip": clip.stem,
                "target_lang": lang,
                "keywords": words,
                "notranslate": args.notranslate,
                "text": result["text"],
                "raw_tagged_text": result.get("raw_tagged_text"),
                "duration_seconds": result["duration_seconds"],
                "truncated": result["truncated"],
                "seconds": round(time.perf_counter() - start, 3),
            }
            out.write(json.dumps(row, ensure_ascii=False) + "\n")
            out.flush()
            shown = row["raw_tagged_text"] if args.notranslate else row["text"]
            print(f"{clip.stem} {lang} {'kw ' if words else ''}{row['seconds']:.1f}s  {shown}", file=sys.stderr)


if __name__ == "__main__":
    main()
