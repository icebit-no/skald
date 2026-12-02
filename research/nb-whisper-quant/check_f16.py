#!/usr/bin/env python3
"""Checks that a GGUF holds the same weights as a whisper.cpp `ggml-model.bin`: every tensor's values, upcast
to float32, hashed, and the two sets of hashes compared, so names and layouts need no mapping. The GGUF's mel
filterbank is compared with the `.bin`'s as well.

    python3 -I check_f16.py ggml-model.bin nb-whisper-large-F16.gguf
"""

import hashlib
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from gguf import GGUFReader

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bin_to_safetensors import read_bin  # noqa: E402

FRONTEND = ("frontend.mel_filterbank", "frontend.window")


def digest(array) -> str:
    return hashlib.sha256(np.ascontiguousarray(array, dtype=np.float32).tobytes()).hexdigest()


def main(argv):
    _, mel, tensors = read_bin(Path(argv[1]))
    reader = GGUFReader(argv[2])
    gguf = {t.name: t for t in reader.tensors}

    from_bin = Counter(digest(array) for _, array in tensors)
    weights = [t for name, t in gguf.items() if name not in FRONTEND]
    types = Counter(t.tensor_type.name for t in weights)
    from_gguf = Counter(digest(t.data) for t in weights)
    print(f".bin: {len(tensors)} tensors; GGUF: {len(weights)} weight tensors {dict(types)}")
    same = from_bin == from_gguf
    print("weights: identical values" if same else
          f"weights differ: {sum((from_bin - from_gguf).values())} tensors of the .bin not found in the GGUF")

    filterbank = np.asarray(gguf["frontend.mel_filterbank"].data, dtype=np.float32).reshape(mel.shape)
    mel_same = np.array_equal(filterbank, mel)
    print("mel filterbank: identical" if mel_same else
          f"mel filterbank differs, largest difference {np.abs(filterbank - mel).max():.3g}")
    return 0 if same and mel_same else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
