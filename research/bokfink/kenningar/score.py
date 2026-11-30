#!/usr/bin/env python3
"""Score runs of the transcribe example over the FLEURS clips, one run per word list.

For each run (the example's output saved to a file) it prints the word errors over the clips, scored as
crates/skald-engine/tests/model.rs scores them; how many of the four keywords in keywords.txt the text of
their clip holds; and any distractor from distractors.txt the texts hold that the clip's reference does
not.

Usage: score.py CLIPS RUN.txt [RUN.txt …], with CLIPS the folder of fleurs-nb-*.wav and *.txt. Standard
library only.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
PUNCTUATION = ".,!?;:«»\"“”()[]"
KEYWORD_CLIPS = ["fleurs-nb-1970", "fleurs-nb-1811", "fleurs-nb-1981", "fleurs-nb-2000"]


def words(text):
    return [w.strip(PUNCTUATION).lower() for w in text.split() if w.strip(PUNCTUATION)]


def errors(reference, text):
    reference, text = words(reference), words(text)
    row = list(range(len(text) + 1))
    for i, r in enumerate(reference):
        diagonal, row[0] = row[0], i + 1
        for j, t in enumerate(text):
            substitution = diagonal + (r != t)
            diagonal = row[j + 1]
            row[j + 1] = min(substitution, row[j] + 1, row[j + 1] + 1)
    return row[len(text)], len(reference)


def lines(name):
    with open(os.path.join(HERE, name), encoding="utf-8") as f:
        return [line.strip() for line in f if line.strip()]


def texts(run):
    found, clip, tokens = {}, None, "0"
    with open(run, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.endswith(".wav"):
                clip = os.path.basename(line)[:-4]
            elif line.startswith("prompt "):
                tokens = line.split()[1]
            elif line.startswith("text: "):
                found[clip] = line[6:]
    return found, tokens


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    clips = sys.argv[1]
    keywords = dict(zip(KEYWORD_CLIPS, (k.lower() for k in lines("keywords.txt"))))
    distractors = lines("distractors.txt")
    print("| Run | Terms' tokens | Word errors | Keywords | Distractors in the text |")
    print("|---|---:|---:|---:|---|")
    for run in sys.argv[2:]:
        found, tokens = texts(run)
        wrong = total = hits = 0
        leaks = []
        for clip, text in sorted(found.items()):
            with open(os.path.join(clips, clip + ".txt"), encoding="utf-8") as f:
                reference = f.read()
            e, n = errors(reference, text)
            wrong, total = wrong + e, total + n
            hits += clip in keywords and keywords[clip] in words(text)
            heard = set(words(text))
            for term in distractors:
                term_words = words(term)
                if all(w in heard for w in term_words) and not all(w in words(reference) for w in term_words):
                    leaks.append(f"{term} ({clip})")
        name = os.path.splitext(os.path.basename(run))[0]
        print(f"| {name} | {tokens} | {wrong} of {total} ({100 * wrong / total:.1f} %) | {hits} of 4 | "
              f"{', '.join(leaks) or 'none'} |")


if __name__ == "__main__":
    main()
