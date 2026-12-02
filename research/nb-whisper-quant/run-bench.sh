#!/usr/bin/env bash
# Runs `skald bench` on the nynorsk test set once per NB-Whisper Large file, one after another, each in its
# own process so /usr/bin/time measures that file's memory. The configuration is Skald's own
# (nb-whisper-large,greedy,trim: the silence cut with D-73's margin, no filter, no prompt); only the file
# behind nb-whisper-large changes.
#
#   research/nb-whisper-quant/run-bench.sh [label ...]
#
# Labels are those of file_for below; with none, all run in the order listed. Results go to
# $RUNS/<label>/ (the bench's takes.jsonl and summary.md), $RUNS/<label>.log (its progress, with the load
# time) and $RUNS/<label>.time (/usr/bin/time -l); $RUNS is $OUT/runs unless set.
set -euo pipefail

OUT=${OUT:-$HOME/skald-research-models/nb-whisper-quant}
SET=${SET:-$HOME/skald-testsett-nn}
BENCH=${BENCH:-target/release/examples/bench}
RUNS=${RUNS:-$OUT/runs}
SKALD_MODEL="$HOME/Library/Application Support/Skald/models/nb-whisper-large/ggml-model.bin"

ORDER=(f16-bin f16-gguf q8_0 q5_1 q5_k_m q5_0 q5_0-nbailab q4_k_m)
file_for() {
  case $1 in
    f16-bin) echo "$SKALD_MODEL" ;;
    f16-gguf) echo "$OUT/nb-whisper-large-F16.gguf" ;;
    q8_0) echo "$OUT/nb-whisper-large-Q8_0.gguf" ;;
    q5_1) echo "$OUT/nb-whisper-large-Q5_1.gguf" ;;
    q5_k_m) echo "$OUT/nb-whisper-large-Q5_K_M.gguf" ;;
    q5_0) echo "$OUT/nb-whisper-large-Q5_0.gguf" ;;
    q5_0-nbailab) echo "$OUT/nbailab-src/ggml-model-q5_0.bin" ;;
    q4_k_m) echo "$OUT/nb-whisper-large-Q4_K_M.gguf" ;;
    *) echo "unknown label $1" >&2; return 1 ;;
  esac
}

if [ $# -gt 0 ]; then labels=("$@"); else labels=("${ORDER[@]}"); fi
mkdir -p "$RUNS"
for label in "${labels[@]}"; do
  file=$(file_for "$label")
  run=$RUNS/$label
  rm -rf "$run"
  echo "$(date '+%H:%M:%S') $label: $file (load $(uptime | sed 's/.*averages: //'))"
  /usr/bin/time -l -o "$run.time" "$BENCH" "$SET" --config nb-whisper-large \
    --model "nb-whisper-large=$file" --out "$run" > /dev/null 2> "$run.log"
  grep -h "^Lastet" "$run.log"
done
echo "$(date '+%H:%M:%S') done (load $(uptime | sed 's/.*averages: //'))"
