"""Long takes from a test set, each ending its speech just before Whisper's 30-second window ends.

Usage: long_takes.py SET ROOMDIR OUT. For each microphone, the set's takes in order are cut to their speech
(an energy threshold, 15 dB over the take's floor, with 150 ms kept on each side) and joined with that
microphone's room tone between them, after 1 s of room tone, so the last speech ends at a target time:
29.0, 29.3, 29.6, 29.8 or 29.9 s, in turn. 1.5 s of room tone follows. References are joined with spaces.
Standard library only.
"""
import sys, os, wave, array, glob, math, statistics, shutil
src, roomdir, out = sys.argv[1:4]
RATE = 16000
TARGETS = [29.0, 29.3, 29.6, 29.8, 29.9]
os.makedirs(out, exist_ok=True)

def read(p):
    w = wave.open(p); return array.array('h', w.readframes(w.getnframes()))
def write(p, a):
    w = wave.open(p, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE); w.writeframes(a.tobytes()); w.close()
def speech_span(a):
    step = RATE // 50
    db = []
    for i in range(0, len(a) - step + 1, step):
        seg = a[i:i + step]; m = sum(x * x for x in seg) / len(seg)
        db.append(10 * math.log10(m / 32768 ** 2 + 1e-12))
    floor = statistics.median(sorted(db)[:max(5, len(db) // 10)])
    sp = [i for i, d in enumerate(db) if d > floor + 15]
    pad = RATE * 15 // 100
    return max(0, sp[0] * step - pad), min(len(a), (sp[-1] + 1) * step + pad)

rooms = {}
def tone(mic, n, seed):
    room = rooms.setdefault(mic, read(os.path.join(roomdir, f'room-{mic}.wav')))
    out = array.array('h')
    off = (seed * 7919) % len(room)
    while len(out) < n:
        take = room[off:off + (n - len(out))]; out.extend(take); off = 0
    fade = RATE // 100
    for k in range(min(fade, n)):
        out[k] = int(out[k] * k / fade); out[n - 1 - k] = int(out[n - 1 - k] * k / fade)
    return out

by_mic = {}
for p in sorted(glob.glob(os.path.join(src, '*.wav'))):
    name = os.path.basename(p)[:-4]
    mic = name.rsplit('-', 1)[0]
    a = read(p); s, e = speech_span(a)
    ref = open(os.path.join(src, name + '.txt')).read().strip()
    by_mic.setdefault(mic, []).append((name, a[s:e], ref))

manifest = ['language = "nynorsk"', '[microphones]']
made = 0
for mic, takes in by_mic.items():
    manifest.append(f'"{mic}-*" = "{mic}"')
    i, n = 0, 0
    while i < len(takes):
        target = TARGETS[n % len(TARGETS)]
        head = RATE
        parts, total = [], head
        # Takes with a 0.4 s gap until the next would pass the target.
        while i < len(takes) and total + len(takes[i][1]) + (RATE * 4 // 10 if parts else 0) <= target * RATE:
            if parts: total += RATE * 4 // 10
            parts.append(takes[i]); total += len(takes[i][1]); i += 1
        if len(parts) < 2:
            break
        spare = int(target * RATE) - total
        gaps = len(parts) - 1
        gap = RATE * 4 // 10 + spare // gaps
        if gap > 3 * RATE:
            break  # too few takes left to fill the window with natural pauses
        audio = tone(mic, head, n)
        for k, (_, speech, _) in enumerate(parts):
            if k: audio.extend(tone(mic, gap, n * 31 + k))
            audio.extend(speech)
        audio.extend(tone(mic, RATE * 3 // 2, n * 17 + 5))
        name = f'{mic}-{n + 1:02d}'
        write(os.path.join(out, name + '.wav'), audio)
        open(os.path.join(out, name + '.txt'), 'w').write(' '.join(r for *_, r in parts) + '\n')
        print(f'{name}: {len(parts)} takes, speech ends {(len(audio) - RATE * 3 // 2) / RATE:.2f} s, gap {gap / RATE:.2f} s')
        n += 1; made += 1
open(os.path.join(out, 'manifest.toml'), 'w').write('\n'.join(manifest) + '\n')
print(made, 'long takes')
