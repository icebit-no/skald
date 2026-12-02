#!/usr/bin/env bash
# Fetches what docs/research/nb-whisper-quant.md needs from NbAiLab/nb-whisper-large at the revision Skald pins:
# the Transformers folder's small files, the headers of its two safetensors files (by range request, to check
# tensor names and shapes without the 6 GB of weights), and NbAiLab's own ggml-model-q5_0.bin, checked against
# the SHA-256 Hugging Face lists for it.
#
#   research/nb-whisper-quant/fetch.sh
set -euo pipefail

OUT=${OUT:-$HOME/skald-research-models/nb-whisper-quant}
REVISION=8c6249fdeeb4dcd05e5735a4c39640607eb6e4ac
BASE=https://huggingface.co/NbAiLab/nb-whisper-large/resolve/$REVISION
Q5_SHA256=feb5951ae694a62cfeb81fb501f6cfa8cc50d96bcddb1e4e8215f7006bac23a2

mkdir -p "$OUT/hf-config" "$OUT/nbailab-src"
cd "$OUT/hf-config"
for f in config.json config_hf.json generation_config.json preprocessor_config.json tokenizer.json \
  tokenizer_config.json vocab.json merges.txt added_tokens.json special_tokens_map.json \
  model.safetensors.index.json; do
  curl -sfL -o "$f" "$BASE/$f"
done
for s in model-00001-of-00002 model-00002-of-00002; do
  curl -sfL -r 0-7 -o "$s.len" "$BASE/$s.safetensors"
  n=$(python3 -I -c "import struct, sys; print(struct.unpack('<Q', open(sys.argv[1], 'rb').read())[0])" "$s.len")
  curl -sfL -r "8-$((7 + n))" -o "$s.header.json" "$BASE/$s.safetensors"
done

cd "$OUT/nbailab-src"
for _ in 1 2 3 4 5; do
  curl -sfL --http1.1 -C - -o ggml-model-q5_0.bin "$BASE/ggml-model-q5_0.bin" && break
done
echo "$Q5_SHA256  ggml-model-q5_0.bin" | shasum -a 256 -c -
