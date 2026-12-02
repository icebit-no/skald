#!/usr/bin/env python3
"""Rebuild a Hugging Face Whisper folder from a whisper.cpp `ggml-model.bin`, so that transcribe.cpp's own
`scripts/convert-whisper.py` turns it into a GGUF that `transcribe-quantize` can read.

transcribe-quantize reads GGUF only, and transcribe.cpp converts Whisper from a Hugging Face folder. This writes
the tensors of the `.bin` under their Hugging Face names into one `model.safetensors`, as stored in the `.bin`
(F16, and F32 for the small tensors whisper.cpp's converter keeps in F32, all rounded to F16 by that converter).
It copies the folder's other files from `--config` and puts the `.bin`'s own mel filterbank into
`preprocessor_config.json`, so the GGUF computes the same features as the `.bin`. Names and shapes are checked
against the safetensors headers of the Hugging Face repository (`--headers`).

    python3 -I bin_to_safetensors.py ggml-model.bin hf-config/ out-dir/ \
        --headers hf-config/model-00001-of-00002.header.json --headers hf-config/model-00002-of-00002.header.json
"""

import argparse
import json
import shutil
import struct
import sys
from pathlib import Path

import numpy as np
from safetensors.numpy import save_file

MAGIC = 0x67676D6C
GGML_TYPES = {0: np.float32, 1: np.float16}

# whisper.cpp's layer names (OpenAI's) to Transformers' layer names: the inverse of the map in NbAiLab's
# convert-h5-to-ggml.py.
LAYER_PARTS = {
    "attn.query": "self_attn.q_proj",
    "attn.key": "self_attn.k_proj",
    "attn.value": "self_attn.v_proj",
    "attn.out": "self_attn.out_proj",
    "attn_ln": "self_attn_layer_norm",
    "cross_attn.query": "encoder_attn.q_proj",
    "cross_attn.key": "encoder_attn.k_proj",
    "cross_attn.value": "encoder_attn.v_proj",
    "cross_attn.out": "encoder_attn.out_proj",
    "cross_attn_ln": "encoder_attn_layer_norm",
    "mlp.0": "fc1",
    "mlp.2": "fc2",
    "mlp_ln": "final_layer_norm",
}
TOP_LEVEL = {
    "encoder.ln_post.bias": "encoder.layer_norm.bias",
    "encoder.ln_post.weight": "encoder.layer_norm.weight",
    "encoder.positional_embedding": "encoder.embed_positions.weight",
    "decoder.ln.bias": "decoder.layer_norm.bias",
    "decoder.ln.weight": "decoder.layer_norm.weight",
    "decoder.positional_embedding": "decoder.embed_positions.weight",
    "decoder.token_embedding.weight": "decoder.embed_tokens.weight",
}


def hf_name(name: str) -> str:
    parts = name.split(".")
    if len(parts) > 3 and parts[1] == "blocks":
        side, _, index = parts[:3]
        middle, last = ".".join(parts[3:-1]), parts[-1]
        return f"model.{side}.layers.{index}.{LAYER_PARTS[middle]}.{last}"
    return "model." + TOP_LEVEL.get(name, name)


def read_bin(path: Path):
    """Yields the hyperparameters, the mel filterbank and (name, array) for each tensor, the arrays as
    read-only maps of the file."""
    data = np.memmap(path, dtype=np.uint8, mode="r")
    offset = 0

    def ints(count):
        nonlocal offset
        values = struct.unpack_from(f"<{count}i", data, offset)
        offset += 4 * count
        return values

    (magic,) = struct.unpack_from("<I", data, 0)
    offset = 4
    if magic != MAGIC:
        raise ValueError(f"{path} is not a whisper.cpp .bin (magic {magic:#x})")
    keys = ["n_vocab", "n_audio_ctx", "n_audio_state", "n_audio_head", "n_audio_layer", "n_text_ctx",
            "n_text_state", "n_text_head", "n_text_layer", "n_mels", "ftype"]
    hparams = dict(zip(keys, ints(11)))
    n_mel, n_fft = ints(2)
    mel = np.frombuffer(data, dtype="<f4", count=n_mel * n_fft, offset=offset).reshape(n_mel, n_fft)
    offset += 4 * n_mel * n_fft
    (n_tokens,) = ints(1)
    for _ in range(n_tokens):
        (length,) = ints(1)
        offset += length
    tensors = []
    while offset < len(data):
        n_dims, name_len, ttype = ints(3)
        ne = ints(n_dims)
        name = bytes(data[offset:offset + name_len]).decode()
        offset += name_len
        dtype = GGML_TYPES[ttype]
        shape = tuple(reversed(ne))
        count = int(np.prod(shape))
        array = np.frombuffer(data, dtype=dtype, count=count, offset=offset).reshape(shape)
        offset += count * np.dtype(dtype).itemsize
        tensors.append((name, array))
    return hparams, mel, tensors


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("bin", type=Path)
    p.add_argument("config", type=Path, help="the Hugging Face folder's JSON and tokenizer files")
    p.add_argument("out", type=Path)
    p.add_argument("--headers", type=Path, action="append", default=[],
                   help="a safetensors header (JSON) of the Hugging Face repository, to check names and shapes")
    args = p.parse_args(argv[1:])

    hparams, mel, tensors = read_bin(args.bin)
    print(f"{args.bin}: {hparams}, mel {mel.shape}, {len(tensors)} tensors")

    out = {}
    for name, array in tensors:
        target = hf_name(name)
        if name in ("encoder.conv1.bias", "encoder.conv2.bias"):
            array = array.reshape(array.shape[0])
        out[target] = array

    expected = {}
    for header in args.headers:
        for key, value in json.loads(header.read_text()).items():
            if key != "__metadata__":
                expected[key] = tuple(value["shape"])
    if expected:
        missing = sorted(set(expected) - set(out))
        extra = sorted(set(out) - set(expected))
        wrong = sorted(k for k in set(out) & set(expected) if tuple(out[k].shape) != expected[k])
        if missing or extra or wrong:
            print(f"missing {missing[:5]}, extra {extra[:5]}, wrong shape {wrong[:5]}", file=sys.stderr)
            return 1
        print(f"names and shapes match the {len(expected)} tensors of the Hugging Face headers")

    args.out.mkdir(parents=True, exist_ok=True)
    for f in args.config.iterdir():
        if f.suffix in (".json", ".txt") and not f.name.endswith(".header.json") \
                and f.name not in ("model.safetensors.index.json", "config.json"):
            shutil.copy(f, args.out / f.name)
    # config.json at this revision is Transformers' config merged with CTranslate2's; config_hf.json is
    # Transformers' alone.
    shutil.copy(args.config / "config_hf.json", args.out / "config.json")
    preprocessor = json.loads((args.config / "preprocessor_config.json").read_text())
    preprocessor["mel_filters"] = mel.astype(np.float32).tolist()
    (args.out / "preprocessor_config.json").write_text(json.dumps(preprocessor))

    counts = {}
    for array in out.values():
        counts[str(array.dtype)] = counts.get(str(array.dtype), 0) + 1
    print(f"writing {len(out)} tensors ({counts}) to {args.out / 'model.safetensors'}")
    save_file({k: np.ascontiguousarray(v) for k, v in out.items()}, str(args.out / "model.safetensors"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
