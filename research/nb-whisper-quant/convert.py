#!/usr/bin/env python3
"""Runs transcribe.cpp's `scripts/convert-whisper.py` unchanged, with NB-Whisper Large added to its table of
display names. The converter refuses a variant slug it does not list; the slug and the name are metadata only
(`stt.variant`, `general.name`) and change nothing the engine does.

    python3 -I convert.py $TC/scripts/convert-whisper.py hf-from-bin/ nb-whisper-large-F32.gguf \
        --repo-id NbAiLab/nb-whisper-large --variant nb-whisper-large
"""

import runpy
import sys

script = sys.argv[1]
converter = runpy.run_path(script, run_name="convert_whisper")
converter["VARIANT_DISPLAY_NAMES"]["nb-whisper-large"] = "NB-Whisper Large"
raise SystemExit(converter["main"]([script, *sys.argv[2:]]))
