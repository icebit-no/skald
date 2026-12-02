#!/usr/bin/env python3
"""Read the runs of run-bench.sh and print the tables of docs/research/nb-whisper-quant.md.

Each run is a folder the bench wrote (`takes.jsonl`), named after the file it ran, with `<run>.log` (the
bench's progress, which has the load time) and `<run>.time` (`/usr/bin/time -l`) beside it. The first run
named is the baseline. Per run it prints:

- word errors, overall and per microphone;
- how many inserted texts differ from the baseline's, and take by take on how many takes the run made fewer
  word errors than the baseline, more or the same, with the two-sided sign test of research/nordlyd/analyse.py;
- the 33 borrowed words, counted as research/nordlyd/analyse.py counts them, and the word errors in their six
  sentences;
- time per second of audio, the median and slowest take, the load time, and the process's peak memory.

With `--diff` it also prints every take whose text differs from the baseline's. With `--again FOLDER`, a folder
holding a second run of each file under the same names, it prints how many texts differ between the two runs of
each file and the time of both.

    python3 analyse.py ~/skald-research-models/nb-whisper-quant/runs/{f16-bin,f16-gguf,q8_0,...} \
        [--diff] [--again ~/skald-research-models/nb-whisper-quant/runs-2]

Standard library only.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import statistics
from pathlib import Path

_spec = importlib.util.spec_from_file_location(
    "nordlyd_analyse", Path(__file__).resolve().parent.parent / "nordlyd" / "analyse.py")
_nordlyd = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_nordlyd)
BORROWED, MICROPHONES = _nordlyd.BORROWED, _nordlyd.MICROPHONES
borrowed_right, microphone, sentence, sign_test = (
    _nordlyd.borrowed_right, _nordlyd.microphone, _nordlyd.sentence, _nordlyd.sign_test)


def percent(x: float) -> str:
    return f"{x * 100:.1f} %"


def gigabytes(n: int) -> str:
    return f"{n / 1e9:.2f} GB"


def load(run: Path) -> dict:
    rows = [json.loads(line) for line in (run / "takes.jsonl").read_text(encoding="utf-8").splitlines() if line]
    takes = {row["take"]: row for row in rows}
    log = run.with_suffix(".log").read_text(encoding="utf-8")
    model = re.search(r"^Laster \S+ fra (.+)$", log, re.M).group(1)
    loaded = re.search(r"^Lastet \S+ på (\S+) på ([\d,]+) s", log, re.M)
    timing = run.with_suffix(".time").read_text(encoding="utf-8")
    rss = int(re.search(r"(\d+)\s+maximum resident set size", timing).group(1))
    footprint = int(re.search(r"(\d+)\s+peak memory footprint", timing).group(1))
    return {
        "name": run.name,
        "takes": takes,
        "file": Path(model),
        "device": loaded.group(1),
        "load_s": float(loaded.group(2).replace(",", ".")),
        "rss": rss,
        "footprint": footprint,
    }


def errors(takes: dict, mic: str | None = None) -> tuple[int, int]:
    chosen = [row for take, row in takes.items() if mic is None or microphone(take) == mic]
    return sum(r["word_errors"] for r in chosen), sum(r["reference_words"] for r in chosen)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("runs", type=Path, nargs="+")
    parser.add_argument("--diff", action="store_true", help="print each take whose text differs from the baseline")
    parser.add_argument("--again", type=Path, help="a folder with a second run of each file")
    args = parser.parse_args()
    runs = [load(run) for run in args.runs]
    base = runs[0]

    print(f"Baseline: `{base['name']}`\n")
    print("### Word errors\n")
    print("| Run | File | Word errors | All 180 | USB | Built-in | About 1 m |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for run in runs:
        e, n = errors(run["takes"])
        cells = [percent(errors(run["takes"], mic)[0] / errors(run["takes"], mic)[1]) for mic in MICROPHONES]
        print(f"| `{run['name']}` | {gigabytes(run['file'].stat().st_size)} | {e} of {n} | {percent(e / n)} | "
              + " | ".join(cells) + " |")

    print("\n### Against the baseline, take by take\n")
    print("| Run | Texts changed | Fewer errors | More | Same | Sign test p |")
    print("|---|---:|---:|---:|---:|---:|")
    for run in runs[1:]:
        changed = better = worse = same = 0
        for take, row in run["takes"].items():
            other = base["takes"][take]
            changed += row["text"] != other["text"]
            d = row["word_errors"] - other["word_errors"]
            better, worse, same = better + (d < 0), worse + (d > 0), same + (d == 0)
        print(f"| `{run['name']}` | {changed} of {len(run['takes'])} | {better} | {worse} | {same} "
              f"| {sign_test(better, worse):.2f} |")

    print("\n### Borrowed words\n")
    print("| Run | USB | Built-in | About 1 m | All | Word errors in the six sentences |")
    print("|---|---:|---:|---:|---:|---:|")
    for run in runs:
        cells, right_all, count_all, e, n = [], 0, 0, 0, 0
        for mic in MICROPHONES:
            right = count = 0
            for take, row in run["takes"].items():
                if microphone(take) == mic and sentence(take) in BORROWED:
                    r, c = borrowed_right(take, row["text"])
                    right, count = right + r, count + c
                    e, n = e + row["word_errors"], n + row["reference_words"]
            cells.append(f"{right} of {count}")
            right_all, count_all = right_all + right, count_all + count
        print(f"| `{run['name']}` | " + " | ".join(cells)
              + f" | {right_all} of {count_all} | {e} of {n} ({percent(e / n)}) |")

    print("\n### Time and memory\n")
    print("| Run | ms per second of audio | Median take | Slowest take | Load | Peak RSS | Peak footprint |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for run in runs:
        rows = [r for r in run["takes"].values() if r.get("transcribe_ms") is not None]
        audio = sum(r["audio_s"] for r in rows)
        times = [r["transcribe_ms"] for r in rows]
        print(f"| `{run['name']}` | {sum(times) / audio:.0f} | {statistics.median(times):.0f} ms | "
              f"{max(times):.0f} ms | {run['load_s']:.1f} s | {gigabytes(run['rss'])} | "
              f"{gigabytes(run['footprint'])} |")

    if args.again:
        print("\n### The second run\n")
        print("| Run | Texts that differ from the first run | ms per second of audio, first / second "
              "| Median take, first / second | Load, first / second |")
        print("|---|---:|---:|---:|---:|")
        for run in runs:
            again = load(args.again / run["name"])
            differ = sum(row["text"] != again["takes"][take]["text"] for take, row in run["takes"].items())
            cells = []
            for r in (run, again):
                rows = [x for x in r["takes"].values() if x.get("transcribe_ms") is not None]
                times = [x["transcribe_ms"] for x in rows]
                cells.append((sum(times) / sum(x["audio_s"] for x in rows), statistics.median(times), r["load_s"]))
            (a1, m1, l1), (a2, m2, l2) = cells
            print(f"| `{run['name']}` | {differ} of {len(run['takes'])} | {a1:.0f} / {a2:.0f} | "
                  f"{m1:.0f} / {m2:.0f} ms | {l1:.1f} / {l2:.1f} s |")

    if args.diff:
        for run in runs[1:]:
            print(f"\n### `{run['name']}`: texts that differ from `{base['name']}`\n")
            for take in sorted(run["takes"]):
                row, other = run["takes"][take], base["takes"][take]
                if row["text"] != other["text"]:
                    print(f"- **{take}** ({other['word_errors']} → {row['word_errors']} errors)\n"
                          f"  - base: {other['text']}\n  - this: {row['text']}")


if __name__ == "__main__":
    main()
