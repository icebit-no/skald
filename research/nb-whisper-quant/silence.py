#!/usr/bin/env python3
"""Read silence.sh's output and print the silence tables of docs/research/nb-whisper-quant.md: what each file
wrote for the ten takes without speech with no gate before it, per written standard, and what the gate let
through of all 28 takes.

    python3 silence.py ~/skald-research-models/nb-whisper-quant/silence f16-bin q8_0 q5_0 ...

Standard library only.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

NO_SPEECH = ["digital-silence", "white-0.003", "white-0.03", "pink-0.03", "pink-0.2", "brown-0.1", "hum-50hz",
             "room-usb", "room-built-in", "room-distance"]
LANGUAGES = ["bokmal", "nynorsk"]


def read(path: Path) -> dict[str, dict]:
    """Each take's text, if the model ran, and the gate's decision, if there was one."""
    takes: dict[str, dict] = {}
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.endswith(".wav") and " " not in line.strip():
            current = Path(line.strip()).stem
            takes[current] = {"text": None, "decision": None}
        elif current and line.startswith("text:"):
            takes[current]["text"] = line[len("text:"):].strip()
        elif current and line.startswith("decision:"):
            takes[current]["decision"] = line[len("decision:"):].strip()
    return takes


def shown(text: str | None) -> str:
    return "(nothing)" if not text else f"«{text}»"


def has_word(text: str | None) -> bool:
    return bool(text) and re.search(r"\w", text) is not None


def main() -> None:
    folder, labels = Path(sys.argv[1]), sys.argv[2:]
    alone = {(l, lang): read(folder / f"{l}-{lang}-model-only.txt") for l in labels for lang in LANGUAGES}
    gated = {(l, lang): read(folder / f"{l}-{lang}-gate.txt") for l in labels for lang in LANGUAGES}

    # Whisper falls back to sampling at higher temperatures with a seed drawn per run, so what it invents for
    # silence differs from run to run; whether it wrote words at all is what can be compared.
    print("### The model alone: takes without speech that came back with words\n")
    print("| File | " + " | ".join(LANGUAGES) + " |")
    print("|---|" + "---:|" * len(LANGUAGES))
    for l in labels:
        cells = [f"{sum(has_word(alone[(l, lang)][t]['text']) for t in NO_SPEECH)} of {len(NO_SPEECH)}"
                 for lang in LANGUAGES]
        print(f"| `{l}` | " + " | ".join(cells) + " |")

    for lang in LANGUAGES:
        print(f"\n### The model alone, {lang}\n")
        print("| Take | " + " | ".join(f"`{l}`" for l in labels) + " |")
        print("|---|" + "---|" * len(labels))
        for take in NO_SPEECH:
            print(f"| {take} | " + " | ".join(shown(alone[(l, lang)][take]["text"]) for l in labels) + " |")

    print("\n### Through the gate\n")
    print("| File | Standard | No speech stopped | Short takes inserted | Texts inserted from the short takes |")
    print("|---|---|---:|---:|---|")
    for l in labels:
        for lang in LANGUAGES:
            takes = gated[(l, lang)]
            stopped = sum(1 for t in NO_SPEECH if not takes[t]["decision"].startswith("insert"))
            short = {t: v for t, v in takes.items() if re.search(r"-\d+ms$", t)}
            inserted = {t: v for t, v in short.items() if v["decision"].startswith("insert")}
            texts = ", ".join(sorted({shown(v["text"]) for v in inserted.values()}))
            print(f"| `{l}` | {lang} | {stopped} of {len(NO_SPEECH)} | {len(inserted)} of {len(short)} | {texts} |")


if __name__ == "__main__":
    main()
