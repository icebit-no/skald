#!/usr/bin/env bash
# What each NB-Whisper Large file writes for silence and almost-silence, in bokmål and nynorsk: the model alone
# on the whole take (--model-only) and through Skald's gate, as docs/research/nordlyd.md did, with skald-engine's
# transcribe example. One file at a time.
#
#   research/nb-whisper-quant/silence.sh [label ...]
#
# The takes are those of nordlyd.md and bokfink-kenningar.md: ten without speech (digital silence, five noises,
# a hum, room tone from each microphone) and eighteen with only the first 150, 250 or 400 ms of a sentence. If
# $TAKES does not exist, they are made as bokfink-kenningar.md made them; the noises are random, so new takes
# differ from those of the earlier reports. Output: $OUT/silence/<label>-<bokmal|nynorsk>-<model-only|gate>.txt.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT=${OUT:-$HOME/skald-research-models/nb-whisper-quant}
TAKES=${TAKES:-$HOME/skald-bench-models/nordlyd/silence}
TRANSCRIBE=${TRANSCRIBE:-$ROOT/target/release/examples/transcribe}
MODELS="$HOME/Library/Application Support/Skald/models"
VAD="$MODELS/silero-vad-v6.2-F32.gguf"

ORDER=(f16-bin f16-gguf q8_0 q5_1 q5_k_m q5_0 q5_0-nbailab q4_k_m)
file_for() {
  case $1 in
    f16-bin) echo "$MODELS/nb-whisper-large/ggml-model.bin" ;;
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

if [ ! -d "$TAKES" ]; then
  mkdir -p "$TAKES"
  f() { ffmpeg -hide_banner -loglevel error -y "$@"; }
  O=(-t 5 -ar 16000 -ac 1 -c:a pcm_s16le)
  f -f lavfi -i anullsrc=r=16000:cl=mono "${O[@]}" "$TAKES/digital-silence.wav"
  f -f lavfi -i anoisesrc=r=16000:a=0.003:c=white "${O[@]}" "$TAKES/white-0.003.wav"
  f -f lavfi -i anoisesrc=r=16000:a=0.03:c=white "${O[@]}" "$TAKES/white-0.03.wav"
  f -f lavfi -i anoisesrc=r=16000:a=0.03:c=pink "${O[@]}" "$TAKES/pink-0.03.wav"
  f -f lavfi -i anoisesrc=r=16000:a=0.2:c=pink "${O[@]}" "$TAKES/pink-0.2.wav"
  f -f lavfi -i anoisesrc=r=16000:a=0.1:c=brown "${O[@]}" "$TAKES/brown-0.1.wav"
  f -f lavfi -i sine=f=50:r=16000 -f lavfi -i anoisesrc=r=16000:a=0.005:c=white \
    -filter_complex "[0]volume=0.05[a];[a][1]amix=inputs=2:normalize=0" "${O[@]}" "$TAKES/hum-50hz.wav"
  python3 -I "$ROOT/research/bokfink/kenningar/takes.py" "$HOME/skald-testsett-nn" "$TAKES"
fi

if [ $# -gt 0 ]; then labels=("$@"); else labels=("${ORDER[@]}"); fi
mkdir -p "$OUT/silence"
cd "$TAKES"
for label in "${labels[@]}"; do
  model=$(file_for "$label")
  for language in bokmal nynorsk; do
    flag=()
    [ $language = nynorsk ] && flag=(--nynorsk)
    "$TRANSCRIBE" --model "$model" --vad "$VAD" ${flag[@]+"${flag[@]}"} --model-only ./*.wav \
      > "$OUT/silence/$label-$language-model-only.txt" 2>&1
    "$TRANSCRIBE" --model "$model" --vad "$VAD" ${flag[@]+"${flag[@]}"} ./*.wav \
      > "$OUT/silence/$label-$language-gate.txt" 2>&1
  done
  echo "$(date '+%H:%M:%S') $label done"
done
