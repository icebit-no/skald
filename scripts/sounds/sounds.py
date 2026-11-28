#!/usr/bin/env python3
"""Renders Skald's sound sets into assets/sounds, or checks that the files there are what it renders.

    python3 scripts/sounds/sounds.py           write the files
    python3 scripts/sounds/sounds.py --check   render every sound twice and exit 1 when the two runs differ
                                               or the files differ from them
    python3 scripts/sounds/sounds.py --stats   print each sound's length, peak and loudness

Each set has three sounds: one as a take arms, one as its text is inserted, and a muted one for a take that
ends with nothing inserted, cancelled or «Hørte ingenting» (docs/design.md, Recording; D-64). Every sound is
synthesized here from sines, damped resonators and a seeded noise generator, so the files are Skald's own,
MIT like the rest, and render to the same bytes each time. Only Python's standard library is used.
"""

import argparse
import io
import math
import struct
import sys
import wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUTPUT = ROOT / "assets" / "sounds"

RATE = 48_000
EVENTS = ("armed", "inserted", "nothing")

# Lengths the design allows: the start under 200 ms, the end under 400 ms.
LONGEST = {"armed": 0.2, "inserted": 0.4, "nothing": 0.4}

# Loudness as the loudest 50 ms read through ITU-R BS.1770's K-weighting, in LUFS. macOS's Tink measures
# -18.7 and Pop -25.4 this way; the start sits a few dB under Tink, the end near Pop, and the muted sound well
# under both.
LOUDNESS = {"armed": -22.0, "inserted": -24.0, "nothing": -30.0}

# Sounds whose sharp attack makes them seem louder than the meter reads, set this many dB under the rest.
TRIM = {"runepinne-armed": -2.0}

# No sound may peak above this, in dBFS: well below full scale.
CEILING = -9.0


class Noise:
    """A seeded xorshift32 generator, so the noise in every sound is the same on every run and system."""

    def __init__(self, seed):
        self.state = seed & 0xFFFFFFFF or 1

    def next(self):
        x = self.state
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.state = x
        return x / 2_147_483_648.0 - 1.0


def silence(seconds):
    return [0.0] * round(seconds * RATE)


def mix(*tracks):
    out = [0.0] * max(len(track) for track in tracks)
    for track in tracks:
        for i, sample in enumerate(track):
            out[i] += sample
    return out


def delayed(track, seconds):
    return silence(seconds) + track


def scaled(track, gain):
    return [sample * gain for sample in track]


def lowpass(track, cutoff):
    """One pole."""
    a = math.exp(-2.0 * math.pi * cutoff / RATE)
    out, y = [], 0.0
    for x in track:
        y = (1.0 - a) * x + a * y
        out.append(y)
    return out


def highpass(track, cutoff):
    """One pole, one zero."""
    a = math.exp(-2.0 * math.pi * cutoff / RATE)
    out, x1, y = [], 0.0, 0.0
    for x in track:
        y = a * (y + x - x1)
        x1 = x
        out.append(y)
    return out


def burst(seed, seconds, decay, length):
    """Noise that dies away with time constant `decay`, cut off after `seconds`: the strike that sets wood,
    iron or skin ringing."""
    noise = Noise(seed)
    out = []
    for i in range(round(length * RATE)):
        t = i / RATE
        out.append(noise.next() * math.exp(-t / decay) if t < seconds else 0.0)
    return out


def pulse(seconds, length):
    """A raised-cosine bump: the soft strike of a finger or a felt beater."""
    width = round(seconds * RATE)
    out = [0.5 - 0.5 * math.cos(2.0 * math.pi * i / width) for i in range(width)]
    return out + silence(length - seconds)


def resonate(excitation, modes):
    """A bank of two-pole resonators, one per mode (frequency in Hz, decay time constant in s, gain), driven
    by the same strike: how a struck stick or plate rings."""
    out = [0.0] * len(excitation)
    for frequency, decay, gain in modes:
        r = math.exp(-1.0 / (decay * RATE))
        c = 2.0 * r * math.cos(2.0 * math.pi * frequency / RATE)
        r2 = r * r
        # Scaled so that a mode's gain is its level whatever its frequency and decay.
        g = gain * (1.0 - r2) * 0.5
        y1 = y2 = 0.0
        for i, x in enumerate(excitation):
            y = c * y1 - r2 * y2 + g * x
            out[i] += y
            y2, y1 = y1, y
    return out


def ring(length, partials, glide=None):
    """Decaying sines (frequency in Hz, decay time constant in s, amplitude), each starting at zero phase;
    `glide(t)` scales every frequency, for a drum skin whose pitch settles after the strike."""
    out = [0.0] * round(length * RATE)
    for frequency, decay, amplitude in partials:
        phase = 0.0
        for i in range(len(out)):
            t = i / RATE
            out[i] += amplitude * math.exp(-t / decay) * math.sin(phase)
            phase += 2.0 * math.pi * frequency * (glide(t) if glide else 1.0) / RATE
    return out


def horn(length, pitch, envelope, seed, harmonics=7, rolloff=1.6, breath=0.04):
    """A wooden horn: harmonics of `pitch(t)` that grow brighter as `envelope(t)` swells, with a little
    breath noise. The pitch starts a little flat and settles, as a player's lips do."""
    noise = Noise(seed)
    out = []
    phase = 0.0
    breathy = 0.0
    for i in range(round(length * RATE)):
        t = i / RATE
        level = envelope(t)
        settle = 1.0 - 0.025 * math.exp(-t / 0.018)
        frequency = pitch(t) * settle
        sample = 0.0
        for n in range(1, harmonics + 1):
            # The upper harmonics need more breath to speak, so a soft note is mellow.
            sample += level ** (1.0 + 0.45 * (n - 1)) * math.sin(n * phase) / n**rolloff
        breathy = 0.82 * breathy + 0.18 * noise.next()
        out.append(sample + breath * level * breathy)
        phase += 2.0 * math.pi * frequency / RATE
    return out


def envelope(attack, hold, release):
    """Rises in `attack`, holds, then falls in `release`, each a half cosine."""

    def level(t):
        if t < attack:
            return 0.5 - 0.5 * math.cos(math.pi * t / attack)
        if t < attack + hold:
            return 1.0
        if t < attack + hold + release:
            return 0.5 + 0.5 * math.cos(math.pi * (t - attack - hold) / release)
        return 0.0

    return level


def glide_between(start, end, at, over):
    """A pitch that holds `start`, then slides to `end` over `over` seconds from `at`."""

    def pitch(t):
        if t <= at:
            return start
        if t >= at + over:
            return end
        x = (t - at) / over
        return start + (end - start) * (0.5 - 0.5 * math.cos(math.pi * x))

    return pitch


# --- The sets ---------------------------------------------------------------------------------------------


def runepinne(event):
    """A rune stick of dry oak: a knife's tap as a take arms, a soft knock of the knuckle as its text is
    inserted, a dull knock through a sleeve for nothing."""
    if event == "armed":
        length = 0.12
        strike = burst(11, 0.0015, 0.0004, length)
        body = resonate(
            strike,
            [(1150, 0.020, 0.45), (1870, 0.016, 1.0), (2940, 0.011, 0.7), (4120, 0.007, 0.5), (5650, 0.004, 0.3)],
        )
        tip = scaled(highpass(burst(12, 0.0008, 0.0002, length), 3000), 0.12)
        return mix(scaled(body, 40.0), tip)
    if event == "inserted":
        length = 0.27
        strike = mix(lowpass(burst(21, 0.006, 0.0015, length), 2200), scaled(pulse(0.004, length), 0.3))
        body = resonate(
            strike,
            [(260, 0.055, 0.5), (430, 0.045, 1.0), (1010, 0.030, 0.6), (1690, 0.019, 0.4), (2460, 0.011, 0.22)],
        )
        return body
    length = 0.2
    strike = mix(lowpass(burst(31, 0.008, 0.002, length), 900), scaled(pulse(0.006, length), 0.4))
    return resonate(strike, [(310, 0.030, 1.0), (720, 0.017, 0.4), (1150, 0.009, 0.18)])


def smidd_jern(event):
    """Wrought iron: a small, bright anvil ping as a take arms, a lower clink as its text is inserted, and a
    clank damped by the hand for nothing. Each ring has a twin mode a few hertz off, which gives iron its
    shimmer."""
    if event == "armed":
        length = 0.19
        f = 1980.0
        partials = [
            (f, 0.060, 1.0),
            (f + 5.0, 0.055, 0.6),
            (f * 2.32, 0.040, 0.45),
            (f * 4.25, 0.022, 0.2),
            (f * 6.63, 0.012, 0.08),
        ]
        hammer = scaled(highpass(burst(41, 0.001, 0.0003, length), 2500), 0.2)
        return mix(ring(length, partials), hammer)
    if event == "inserted":
        length = 0.38
        f = 1320.0
        partials = [
            (f, 0.105, 1.0),
            (f + 3.5, 0.095, 0.55),
            (f * 2.756, 0.060, 0.4),
            (f * 5.404, 0.032, 0.16),
            (f * 8.933, 0.015, 0.05),
        ]
        hammer = scaled(highpass(burst(51, 0.0015, 0.0004, length), 1800), 0.15)
        return mix(ring(length, partials), hammer)
    length = 0.16
    f = 780.0
    partials = [(f, 0.030, 1.0), (f + 2.0, 0.026, 0.5), (f * 2.756, 0.018, 0.35), (f * 5.404, 0.010, 0.12)]
    hammer = scaled(lowpass(burst(61, 0.003, 0.0008, length), 2500), 0.25)
    return mix(ring(length, partials), hammer)


D4, G4, D5 = 293.66, 392.00, 587.33


def lur(event):
    """A wooden horn: a short soft note as a take arms, the same note falling to the fifth below as its text is
    inserted, so the end sounds settled, and a low breathy puff for nothing."""
    if event == "armed":
        length = 0.19
        return horn(length, lambda t: D5, envelope(0.025, 0.085, 0.075), seed=71)
    if event == "inserted":
        length = 0.38
        return horn(length, glide_between(D5, G4, 0.06, 0.14), envelope(0.025, 0.215, 0.135), seed=81)
    length = 0.22
    return horn(
        length, lambda t: D4, envelope(0.035, 0.06, 0.12), seed=91, harmonics=4, rolloff=2.2, breath=0.35
    )


# A circular membrane's modes as multiples of its lowest.
MEMBRANE = (1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156)


def tap(length, f, amplitudes, decay, seed, slap):
    """A frame drum struck with a finger: the membrane's modes, highest damped first, whose pitch drops a
    little as the skin settles, and the slap of the skin."""
    partials = [
        (f * ratio, decay / (1.0 + 0.45 * k), amplitude)
        for k, (ratio, amplitude) in enumerate(zip(MEMBRANE, amplitudes))
    ]
    skin = ring(length, partials, glide=lambda t: 1.0 + 0.03 * math.exp(-t / 0.015))
    return mix(skin, scaled(lowpass(highpass(burst(seed, 0.006, 0.0015, length), 900), 3500), slap))


def tromme(event):
    """A frame drum: a soft tap near the rim as a take arms, a double tap as its text is inserted, and a tap
    with the hand resting on the skin for nothing."""
    if event == "armed":
        return tap(0.17, 180.0, (0.5, 0.9, 0.8, 0.6, 0.5, 0.35, 0.25), 0.075, seed=101, slap=0.35)
    if event == "inserted":
        first = scaled(tap(0.38, 170.0, (0.5, 0.85, 0.75, 0.55, 0.45, 0.3, 0.2), 0.07, seed=111, slap=0.3), 0.7)
        second = tap(0.27, 165.0, (0.9, 0.8, 0.6, 0.45, 0.35, 0.2, 0.12), 0.08, seed=112, slap=0.25)
        return mix(first, delayed(second, 0.11))
    return tap(0.15, 150.0, (0.9, 0.6, 0.35, 0.25, 0.15, 0.08, 0.04), 0.028, seed=121, slap=0.15)


SETS = {"runepinne": runepinne, "smidd-jern": smidd_jern, "lur": lur, "tromme": tromme}


# --- Finishing ----------------------------------------------------------------------------------------------


def biquad(track, b, a):
    out, x1, x2, y1, y2 = [], 0.0, 0.0, 0.0, 0.0
    for x in track:
        y = b[0] * x + b[1] * x1 + b[2] * x2 - a[1] * y1 - a[2] * y2
        x2, x1, y2, y1 = x1, x, y1, y
        out.append(y)
    return out


def loudness(track):
    """The loudest 50 ms through BS.1770's K-weighting at 48 kHz, in LUFS."""
    k = biquad(
        track,
        (1.53512485958697, -2.69169618940638, 1.19839281085285),
        (1.0, -1.69065929318241, 0.73248077421585),
    )
    k = biquad(k, (1.0, -2.0, 1.0), (1.0, -1.99004745483398, 0.99007225036621))
    window = round(0.05 * RATE)
    k += [0.0] * max(0, window - len(k))
    power = sum(v * v for v in k[:window])
    loudest = power
    for i in range(window, len(k)):
        power += k[i] * k[i] - k[i - window] * k[i - window]
        loudest = max(loudest, power)
    return -0.691 + 10.0 * math.log10(loudest / window)


def finish(track, event, trim):
    """Takes out any offset, fades the first millisecond in and the last 30 ms out so neither end clicks, and
    sets the loudness."""
    track = highpass(track, 30.0)
    fade_in = round(0.001 * RATE)
    fade_out = round(0.03 * RATE)
    n = len(track)
    for i in range(fade_in):
        track[i] *= 0.5 - 0.5 * math.cos(math.pi * i / fade_in)
    for i in range(fade_out):
        track[n - 1 - i] *= 0.5 - 0.5 * math.cos(math.pi * i / fade_out)
    gain = 10.0 ** ((LOUDNESS[event] + trim - loudness(track)) / 20.0)
    return [sample * gain for sample in track]


def encode(track):
    """16-bit mono PCM in a WAV file; the wave module writes no date or other varying field."""
    frames = struct.pack("<%dh" % len(track), *(round(sample * 32767.0) for sample in track))
    buffer = io.BytesIO()
    with wave.open(buffer, "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(frames)
    return buffer.getvalue()


class Failure(Exception):
    pass


def render():
    """Every sound as {file name: (WAV bytes, length in s, peak in dBFS, loudness in LUFS)}."""
    rendered = {}
    for name, make in SETS.items():
        for event in EVENTS:
            track = finish(make(event), event, TRIM.get(f"{name}-{event}", 0.0))
            file = f"{name}-{event}.wav"
            length = len(track) / RATE
            peak = 20.0 * math.log10(max(abs(sample) for sample in track))
            if length >= LONGEST[event]:
                raise Failure(f"{file} is {length * 1000:.0f} ms, longer than {LONGEST[event] * 1000:.0f} ms")
            if peak > CEILING:
                raise Failure(f"{file} peaks at {peak:.1f} dBFS, above {CEILING} dBFS")
            data = encode(track)
            if data[44:46] != b"\0\0" or data[-2:] != b"\0\0":
                raise Failure(f"{file} does not start and end at zero")
            rendered[file] = (data, length, peak, loudness(track))
    return rendered


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--check", action="store_true", help="fail when two runs or the files differ")
    parser.add_argument("--stats", action="store_true", help="print each sound's length, peak and loudness")
    arguments = parser.parse_args()
    try:
        rendered = render()
    except Failure as failure:
        print(f"sounds: {failure}", file=sys.stderr)
        return 1
    if arguments.stats:
        for file, (_, length, peak, loud) in rendered.items():
            print(f"{file:24} {length * 1000:4.0f} ms  peak {peak:6.1f} dBFS  {loud:6.1f} LUFS")
    if arguments.check:
        again = render()
        failed = False
        for file, (data, *_) in rendered.items():
            if again[file][0] != data:
                print(f"sounds: {file} renders to different bytes on a second run", file=sys.stderr)
                failed = True
            path = OUTPUT / file
            if not path.exists() or path.read_bytes() != data:
                print(f"sounds: assets/sounds/{file} differs from what the script renders", file=sys.stderr)
                failed = True
        written = {path.name for path in OUTPUT.glob("*.wav")}
        for extra in sorted(written - set(rendered)):
            print(f"sounds: assets/sounds/{extra} is not a sound the script renders", file=sys.stderr)
            failed = True
        if failed:
            print("sounds: run python3 scripts/sounds/sounds.py and commit assets/sounds", file=sys.stderr)
            return 1
        return 0
    if arguments.stats:
        return 0
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for file, (data, *_) in rendered.items():
        (OUTPUT / file).write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
