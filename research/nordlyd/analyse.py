#!/usr/bin/env python3
"""Read the bench's takes.jsonl, or reference.py's JSON lines, and print the tables of nordlyd.md.

For the bench's `takes.jsonl` (one row per take and configuration) it prints:

- the borrowed words: of the eleven English stems with nynorsk endings in sentences 3, 12, 21, 30, 46 and
  59 of the nynorsk test set, how many each configuration wrote as the reference does, per microphone, and
  the word errors in those six sentences;
- take by take, each configuration against the first one named with `--against`: on how many takes it made
  fewer word errors, more or the same, with a two-sided sign test on the takes that differ;
- the time: transcription time per second of audio and the median take.

For reference.py's JSON lines (`--reference`, each run of NbAiLab's script on the test set's takes) it
prints, per file, the word errors and the borrowed words, scored with the simple normalisation below.
It is close to the bench's (`crates/skald-bench/src/normalise.rs`) for these sentences, but not the same,
so compare reference files with each other, not with the bench.

Usage:

    python analyse.py takes.jsonl [--against nb-whisper-large,greedy,trim ...] [--words]
    python analyse.py --reference set-17b-plain.jsonl set-17b-notranslate.jsonl ... --set ~/skald-testsett-nn

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import statistics
from collections import defaultdict
from pathlib import Path

# The borrowed words, by sentence number in research/test-set/sentences-nn.txt.
BORROWED = {
    3: ["merga", "pull-requesten", "deploya"],
    12: ["pusha", "branchen"],
    21: ["bugfiksen", "committa", "releasen"],
    30: ["refaktorerte"],
    46: ["appen"],
    59: ["deploya"],
}
MICROPHONES = ["usb", "built-in", "distance"]


def words(text: str) -> list[str]:
    """Lower case; hyphens and full stops inside a word kept; other marks dropped."""
    text = text.lower().replace("‐", "-").replace("‑", "-")
    return re.findall(r"[\wæøå]+(?:[-.'][\wæøå]+)*", text)


def edit_distance(a: list[str], b: list[str]) -> int:
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        previous, row[0] = row[0], i
        for j, y in enumerate(b, 1):
            previous, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, previous + (x != y))
    return row[-1]


def sentence(take: str) -> int:
    return int(take.rsplit("-", 1)[1])


def microphone(take: str) -> str:
    return take.rsplit("-", 1)[0]


def borrowed_right(take: str, text: str) -> tuple[int, int]:
    """How many of the take's borrowed words the text has, and how many there are."""
    wanted = BORROWED.get(sentence(take), [])
    have = words(text)
    return sum(1 for word in wanted if word in have), len(wanted)


def sign_test(better: int, worse: int) -> float:
    """Two-sided exact binomial test, p = 0.5, on the takes that differ."""
    n = better + worse
    if n == 0:
        return 1.0
    k = min(better, worse)
    tail = sum(math.comb(n, i) for i in range(k + 1)) / 2**n
    return min(1.0, 2 * tail)


def percent(x: float) -> str:
    return f"{x * 100:.1f} %".replace(".", ",")


def bench(path: Path, against: list[str], show_words: bool) -> None:
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    configurations = list(dict.fromkeys(row["configuration"] for row in rows))
    by = defaultdict(dict)
    for row in rows:
        by[row["configuration"]][row["take"]] = row

    print("### Borrowed words\n")
    print("| Configuration | " + " | ".join(MICROPHONES) + " | All | Word errors in the six sentences |")
    print("|---|" + "---:|" * (len(MICROPHONES) + 2))
    for configuration in configurations:
        cells, total, errors, words_in = [], [0, 0], 0, 0
        for mic in MICROPHONES:
            right = count = 0
            for take, row in by[configuration].items():
                if microphone(take) == mic and sentence(take) in BORROWED:
                    r, c = borrowed_right(take, row["text"])
                    right, count = right + r, count + c
                    errors += row["word_errors"]
                    words_in += row["reference_words"]
            cells.append(f"{right} of {count}")
            total = [total[0] + right, total[1] + count]
        print(f"| `{configuration}` | " + " | ".join(cells)
              + f" | {total[0]} of {total[1]} | {errors} of {words_in} ({percent(errors / words_in)}) |")

    if show_words:
        print("\n### What each configuration wrote in the six sentences\n")
        for number in BORROWED:
            for mic in MICROPHONES:
                take = f"{mic}-{number:02d}"
                reference = next(by[c][take]["reference"] for c in configurations if take in by[c])
                print(f"**{take}** — {reference}\n")
                for configuration in configurations:
                    row = by[configuration].get(take)
                    if row:
                        print(f"- `{configuration.split(',')[0]}`: {row['text']}")
                print()

    for base in against:
        print(f"\n### Take by take against `{base}`\n")
        print("| Configuration | Fewer errors | More | Same | Sign test p |")
        print("|---|---:|---:|---:|---:|")
        for configuration in configurations:
            if configuration == base:
                continue
            better = worse = same = 0
            for take, row in by[configuration].items():
                other = by[base].get(take)
                if other is None:
                    continue
                d = row["word_errors"] - other["word_errors"]
                better, worse, same = better + (d < 0), worse + (d > 0), same + (d == 0)
            print(f"| `{configuration}` | {better} | {worse} | {same} | {sign_test(better, worse):.3f} |")

    print("\n### Time\n")
    print("| Configuration | ms per second of audio | Median take | Slowest take |")
    print("|---|---:|---:|---:|")
    for configuration in configurations:
        takes = [row for row in by[configuration].values() if row.get("transcribe_ms") is not None]
        audio = sum(row["audio_s"] for row in takes)
        times = [row["transcribe_ms"] for row in takes]
        print(f"| `{configuration}` | {sum(times) / audio:.0f} | {statistics.median(times):.0f} ms "
              f"| {max(times):.0f} ms |")


def reference(paths: list[Path], test_set: Path) -> None:
    print("| File | Takes | Word errors | Rate | Borrowed words right | Word errors in the six sentences |")
    print("|---|---:|---:|---:|---:|---:|")
    for path in paths:
        rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
        errors = total = right = count = dev_errors = dev_words = 0
        for row in rows:
            truth = (test_set / f"{row['clip']}.txt").read_text(encoding="utf-8").strip()
            e = edit_distance(words(truth), words(row["text"]))
            errors, total = errors + e, total + len(words(truth))
            if sentence(row["clip"]) in BORROWED:
                r, c = borrowed_right(row["clip"], row["text"])
                right, count = right + r, count + c
                dev_errors, dev_words = dev_errors + e, dev_words + len(words(truth))
        print(f"| `{path.name}` | {len(rows)} | {errors} of {total} | {percent(errors / total)} "
              f"| {right} of {count} | {dev_errors} of {dev_words} |")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("files", type=Path, nargs="+")
    parser.add_argument("--against", action="append", default=[])
    parser.add_argument("--words", action="store_true", help="print each configuration's text")
    parser.add_argument("--reference", action="store_true")
    parser.add_argument("--set", type=Path, default=Path.home() / "skald-testsett-nn")
    args = parser.parse_args()
    if args.reference:
        reference(args.files, args.set)
    else:
        for path in args.files:
            bench(path, args.against, args.words)


if __name__ == "__main__":
    main()
