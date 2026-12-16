"""Tail analysis of skald bench runs: word errors, invented endings, fallbacks and segment timing.

Usage: analyse.py RUN [RUN ...], each RUN a bench output folder with takes.jsonl. An invented ending is a
take whose text, compared word by word with the reference, ends in words the reference does not have.
"""
import sys, json, re, difflib, collections, os

def words(text):
    return [w for w in re.sub(r"[^\w\-]+", " ", text.lower()).split() if w.strip("-")]

def tail_insert(ref, hyp):
    r, h = words(ref), words(hyp)
    ops = difflib.SequenceMatcher(a=r, b=h, autojunk=False).get_opcodes()
    if not ops:
        return []
    tag, i1, i2, j1, j2 = ops[-1]
    if tag == "insert" and i1 == len(r):
        return h[j1:j2]
    if tag == "replace" and i2 == len(r) and (j2 - j1) - (i2 - i1) >= 2:
        # A split or a misheard word at the end is no invented ending: the hypothesis's last words still
        # spell much the same as the reference's.
        ref_part = "".join(r[i1:i2]).replace("-", "")
        hyp_part = "".join(h[j1:j2]).replace("-", "")
        if difflib.SequenceMatcher(a=ref_part, b=hyp_part).ratio() > 0.6:
            return []
        return h[j1 + (i2 - i1):j2]
    return []

for run in sys.argv[1:]:
    rows = collections.OrderedDict()
    tails = collections.defaultdict(list)
    seg_info = collections.defaultdict(list)
    for line in open(os.path.join(run, "takes.jsonl")):
        d = json.loads(line)
        cfg = d["configuration"].replace(",greedy,trim", "").replace("nb-whisper-large", "F16").replace("F16-q5", "Q5")
        mic = d.get("microphone") or "-"
        for key in ((cfg, mic), (cfg, "all")):
            row = rows.setdefault(key, collections.Counter())
            row["takes"] += 1
            row["ref"] += d["reference_words"]
            row["err"] += d["word_errors"]
            if any(w.get("fallbacks", 0) > 0 for w in d.get("windows", [])):
                row["fallback"] += 1
            t = tail_insert(d["reference"], d["text"])
            if t:
                row["tail"] += 1
                row["tail_words"] += len(t)
                if mic != "all" and key[1] != "all":
                    tails[cfg].append((d["take"], " ".join(t), d["text"]))
            if d.get("dropped_segments"):
                row["dropped"] += 1
            segs = d.get("segments") or []
            if segs and key[1] == "all":
                row["multi_seg"] += len(segs) > 1
                seg_info[cfg].append((d["take"], d["speech_end_s"], segs, d["text"], d["reference"]))
    print(f"\n## {run}\n")
    print("| configuration | mic | takes | WER | invented endings | extra words | fallback takes | >1 segment | dropped |")
    print("|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for (cfg, mic), r in rows.items():
        print(f"| {cfg} | {mic} | {r['takes']} | {100*r['err']/r['ref']:.1f} % | {r['tail']} | {r['tail_words']} | {r['fallback']} | {r['multi_seg']} | {r['dropped']} |")
    print("\nInvented endings:")
    for cfg, items in tails.items():
        for take, t, text in items:
            print(f"- {cfg} {take}: «{t}» — {text}")
    print("\nSegments around invented endings (start of last segment − speech end):")
    for cfg, items in seg_info.items():
        for take, end, segs, text, ref in items:
            t = tail_insert(ref, text)
            if t or len(segs) > 1:
                last = segs[-1]
                print(f"- {cfg} {take}: {len(segs)} seg, last starts {last['start_s']-end:+.2f} s from speech end, «{last['text'].strip()}»{' TAIL' if t else ''}")
