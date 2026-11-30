#!/usr/bin/env python3
"""Make takes with no speech, or almost none, from a test set recorded with `skald bench record`.

For each microphone (usb, built-in, distance) it writes:

- room-<mic>.wav: 5 s of the room as that microphone heard it, the quiet stretches before the speech in
  the set's takes put end to end. A stretch ends 200 ms before the level first stays 15 dB above the
  take's floor (its 10th percentile of 60 ms RMS readings) for 180 ms, and is used when it is 400 ms or
  longer.
- <mic>-<take>-<ms>ms.wav, for usb and built-in: the first 150, 250 or 400 ms of the speech of takes 3, 7
  and 12, faded in and out over 10 ms, laid into that room tone 1.5 s from its start.

Usage: takes.py SET OUT, with SET the test set's folder and OUT where the takes go. Standard library only.
"""

import math
import os
import struct
import sys
import wave

RATE = 16000
READING = 960  # 60 ms, as Skald's level meter reads


def read(path):
    with wave.open(path) as w:
        if (w.getnchannels(), w.getsampwidth(), w.getframerate()) != (1, 2, RATE):
            sys.exit(f"{path}: not 16-bit mono at {RATE} Hz")
        n = w.getnframes()
        return list(struct.unpack(f"<{n}h", w.readframes(n)))


def write(path, samples):
    with wave.open(path, "w") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(struct.pack(f"<{len(samples)}h", *samples))


def dbfs(chunk):
    mean = sum(v * v for v in chunk) / max(len(chunk), 1)
    return 10 * math.log10(mean / 32768**2) if mean > 0 else -100.0


def speech_onset(samples):
    """The sample where the level first stays 15 dB above the take's floor for three readings."""
    levels = [dbfs(samples[k:k + READING]) for k in range(0, len(samples) - READING, READING)]
    floor = sorted(levels)[len(levels) // 10]
    for k in range(len(levels) - 3):
        if all(level > floor + 15 for level in levels[k:k + 3]):
            return k * READING
    return None


def take(folder, mic, number):
    return os.path.join(folder, f"{mic}-{number:02d}.wav")


def room_tone(folder, mic):
    tone = []
    for number in range(1, 61):
        path = take(folder, mic, number)
        if not os.path.exists(path):
            continue
        samples = read(path)
        onset = speech_onset(samples)
        if onset is None:
            continue
        end = onset - RATE // 5
        if end >= RATE * 2 // 5:
            tone += samples[:end]
        if len(tone) >= RATE * 5:
            return tone[:RATE * 5]
    sys.exit(f"{mic}: less than 5 s of room tone in {folder}")


def fragment(samples, onset, ms):
    n = ms * RATE // 1000
    fade = RATE // 100
    return [int(v * min(1, k / fade, (n - 1 - k) / fade)) for k, v in enumerate(samples[onset:onset + n])]


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    folder, out = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    for mic in ("usb", "built-in", "distance"):
        room = room_tone(folder, mic)
        write(os.path.join(out, f"room-{mic}.wav"), room)
        if mic == "distance":
            continue
        start = RATE * 3 // 2
        for number in (3, 7, 12):
            samples = read(take(folder, mic, number))
            for ms in (150, 250, 400):
                part = fragment(samples, speech_onset(samples), ms)
                mixed = [max(-32768, min(32767, a + b)) for a, b in zip(part, room[start:])]
                write(
                    os.path.join(out, f"{mic}-{number:02d}-{ms}ms.wav"),
                    room[:start] + mixed + room[start + len(mixed):],
                )


if __name__ == "__main__":
    main()
