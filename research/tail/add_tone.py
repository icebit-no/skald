"""Copies a test set with each take followed by room tone of its own microphone.

Usage: add_tone.py SET ROOMDIR OUT SECONDS. Each <mic>-<nn>.wav gets SECONDS of ROOMDIR/room-<mic>.wav
appended, taken from an offset that moves with the take number, faded in over 10 ms; the .txt files and
manifest.toml are copied. Standard library only.
"""
import sys, os, wave, array, shutil, glob
src, roomdir, out, seconds = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
RATE = 16000
os.makedirs(out, exist_ok=True)
rooms = {}
def read(p):
    w = wave.open(p); assert w.getframerate() == RATE and w.getnchannels() == 1 and w.getsampwidth() == 2
    return array.array('h', w.readframes(w.getnframes()))
def write(p, a):
    w = wave.open(p, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE); w.writeframes(a.tobytes()); w.close()
n = int(seconds * RATE); fade = RATE // 100
count = 0
for p in sorted(glob.glob(os.path.join(src, '*.wav'))):
    name = os.path.basename(p)[:-4]
    mic, number = name.rsplit('-', 1)
    if mic not in rooms:
        rooms[mic] = read(os.path.join(roomdir, f'room-{mic}.wav'))
    room = rooms[mic]
    offset = (int(number) * 7919) % (len(room) - n)
    tail = array.array('h', (int(v * min(1, k / fade)) for k, v in enumerate(room[offset:offset + n])))
    write(os.path.join(out, name + '.wav'), read(p) + tail)
    shutil.copy(os.path.join(src, name + '.txt'), os.path.join(out, name + '.txt'))
    count += 1
shutil.copy(os.path.join(src, 'manifest.toml'), os.path.join(out, 'manifest.toml'))
print(f'{count} takes written to {out}')
