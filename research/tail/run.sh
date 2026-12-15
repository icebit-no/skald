#!/usr/bin/env bash
# The runs of docs/research/tail.md. $1 = the nynorsk test set, $2 = the folder room-<mic>.wav are in
# (research/bokfink/kenningar/takes.py makes them), $3 = a folder for the sets and results, $4 = the bench
# (skald bench, or the skald-bench example). Run from the repository's root.
set -euo pipefail
nn=$1 rooms=$2 out=$3 bench=$4
python3 -I research/tail/add_tone.py "$nn" "$rooms" "$out/nn-tone" 1.5
python3 -I research/tail/long_takes.py "$nn" "$rooms" "$out/nn-long"
short=()
for m in nb-whisper-large nb-whisper-large-q5; do
  for c in ",no-segments" ",no-segments,tail-500" ",no-segments,tail-300" ",segments" ""; do short+=(--config "$m$c"); done
done
"$bench" "$nn" "${short[@]}" --out "$out/runs/nn"
"$bench" "$out/nn-tone" "${short[@]}" --out "$out/runs/nn-tone"
long=()
for m in nb-whisper-large nb-whisper-large-q5; do
  for c in ",no-segments" ",no-segments,tail-300" ",no-segments,window-tail" ""; do long+=(--config "$m$c"); done
done
"$bench" "$out/nn-long" "${long[@]}" --out "$out/runs/nn-long"
python3 -I research/tail/analyse.py "$out/runs/nn" "$out/runs/nn-tone" "$out/runs/nn-long"
