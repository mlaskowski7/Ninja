"""Synthesise every sound and music loop in the game into assets/audio/*.wav.

Usage: python3 tools/make_audio.py   (needs numpy)
Output is deterministic, so rebuilding without edits changes nothing.
"""
import wave
from pathlib import Path

import numpy as np

SR = 44100
OUT = Path(__file__).resolve().parent.parent / "assets" / "audio"
rng = np.random.default_rng(7)


# --- building blocks -------------------------------------------------------

def t(dur):
    return np.arange(int(SR * dur)) / SR


def noise(dur):
    return rng.uniform(-1, 1, int(SR * dur))


def band(x, lo, hi):
    """Zero-phase band-pass with soft edges, done in the frequency domain."""
    f = np.fft.rfftfreq(len(x), 1 / SR)
    gain = 1 / (1 + (f / hi) ** 6)
    if lo > 0:
        gain *= 1 - 1 / (1 + (f / lo) ** 6)
    return np.fft.irfft(np.fft.rfft(x) * gain, len(x))


def sweep(f0, f1, dur, curve=4.0):
    """Sine whose pitch falls (or rises) exponentially from f0 to f1."""
    x = t(dur)
    f = f1 + (f0 - f1) * np.exp(-curve * x / dur)
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def decay(n, rate, attack=0.002):
    x = np.arange(n) / SR
    return np.minimum(x / attack, 1) * np.exp(-rate * x)


def hump(n, peak=0.35):
    """Smooth rise and fall, for whooshes."""
    x = np.linspace(0, 1, n)
    return np.where(x < peak, x / peak, (1 - x) / (1 - peak)) ** 2


def mix(*parts):
    """Sum (offset_seconds, signal) pairs."""
    n = max(int(o * SR) + len(s) for o, s in parts)
    out = np.zeros(n)
    for o, s in parts:
        i = int(o * SR)
        out[i:i + len(s)] += s
    return out


def ring(freqs, dur, rate):
    x = t(dur)
    s = sum(np.sin(2 * np.pi * f * x) * np.exp(-rate * (1 + i * 0.5) * x) / (i + 1)
            for i, f in enumerate(freqs))
    return s * np.minimum(x / 0.001, 1)


def save(name, x, peak=0.8, fade=0.005):
    x = np.asarray(x, dtype=float)
    if fade:
        n = int(SR * fade)
        x[..., -n:] *= np.linspace(1, 0, n)
    x = x / np.max(np.abs(x)) * peak
    pcm = (x.T * 32767).astype("<i2")
    with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
        w.setnchannels(1 if x.ndim == 1 else 2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())


# --- sound effects ---------------------------------------------------------

def whoosh(dur, lo, hi, peak=0.35):
    n = noise(dur)
    return band(n, lo, hi) * hump(len(n), peak)


def thud(f0, f1, dur, rate):
    s = sweep(f0, f1, dur, 7)
    return s * decay(len(s), rate)


def burst(dur, lo, hi, rate):
    n = noise(dur)
    return band(n, lo, hi) * decay(len(n), rate, 0.0008)


def effects():
    for i, (lo, hi) in enumerate([(900, 5000), (1200, 6500), (600, 4200)], 1):
        save(f"slash{i}", mix((0, whoosh(0.2, lo, hi) * 2),
                              (0.03, ring([hi * 0.55, hi * 0.83], 0.18, 26) * 0.12)), 0.55)
    save("hit", mix((0, burst(0.12, 700, 7000, 45)), (0, thud(190, 55, 0.22, 16) * 0.9)), 0.8)
    save("kill", mix((0, burst(0.25, 400, 6000, 18)), (0, thud(150, 38, 0.5, 8)),
                     (0.02, whoosh(0.45, 300, 2400, 0.1) * 1.4)), 0.85)
    save("hurt", mix((0, thud(240, 70, 0.3, 11)), (0, burst(0.2, 200, 1800, 20) * 1.3)), 0.8)
    save("deflect", mix((0, ring([2210, 3340, 4875, 6120], 0.7, 7)),
                        (0, burst(0.05, 3000, 12000, 90))), 0.6)
    save("throw", whoosh(0.16, 2200, 9000, 0.2), 0.45)
    save("stick", mix((0, burst(0.05, 900, 5000, 80)), (0, ring([720, 1130], 0.12, 40) * 0.5)), 0.5)
    save("jump", mix((0, whoosh(0.18, 300, 1600, 0.2)), (0, sweep(180, 330, 0.12) * hump(int(SR * 0.12)) * 0.2)), 0.4)
    save("land", mix((0, thud(110, 45, 0.16, 26)), (0, burst(0.1, 200, 1500, 45) * 0.8)), 0.45)
    for i in range(1, 4):
        save(f"step{i}", mix((0, burst(0.06, 250 + 90 * i, 1900, 70)), (0, thud(95 + 9 * i, 55, 0.07, 45) * 0.5)), 0.22)
    save("slide", whoosh(0.42, 500, 3200, 0.12), 0.4)
    save("dash", mix((0, whoosh(0.32, 250, 3800, 0.15)), (0, sweep(620, 90, 0.3) * decay(int(SR * 0.3), 11) * 0.35)), 0.6)
    save("ember", mix(*[(i * 0.045, ring([f, f * 2.01], 0.4, 11)) for i, f in enumerate([880, 1175, 1760])]), 0.35)
    save("shrine", mix((0, ring([220, 441, 663, 1108, 1490], 3.2, 1.3)),
                       (0.02, whoosh(1.2, 300, 2600, 0.2) * 0.5)), 0.6)
    save("unlock", mix(*[(i * 0.11, ring([f, f * 2, f * 3.01], 1.4, 3)) for i, f in enumerate([294, 392, 440, 587, 880])]), 0.55)
    groan = sum(np.sin(2 * np.pi * np.cumsum(82 * k * (1 + 0.06 * np.sin(2 * np.pi * 3.1 * t(0.9)))) / SR) / k
                for k in range(1, 9))
    save("groan", band(groan, 90, 900) * hump(len(groan), 0.4) + band(noise(0.9), 200, 900) * hump(len(groan)) * 0.6, 0.4)
    save("alert", ring([1318, 1976], 0.22, 18), 0.35)
    save("shot", mix((0, sweep(1500, 190, 0.2, 6) * decay(int(SR * 0.2), 18)), (0, burst(0.08, 800, 6000, 45))), 0.5)
    save("charge", sweep(140, 900, 0.7, -2) * np.linspace(0, 1, int(SR * 0.7)) ** 2, 0.3)
    save("explode", mix((0, burst(0.9, 30, 1400, 5) * 1.6), (0, thud(120, 28, 0.9, 4))), 0.9)
    save("slam", mix((0, thud(95, 27, 0.8, 5)), (0, burst(0.5, 60, 900, 8) * 1.3)), 0.95)
    save("ui_move", ring([660], 0.08, 45), 0.25)
    save("ui_ok", mix((0, ring([587, 1174], 0.25, 14)), (0.06, ring([880, 1760], 0.3, 12))), 0.35)
    save("death", mix((0, thud(130, 30, 1.2, 3)), (0.1, ring([147, 156, 294], 2.2, 1.6) * 0.6)), 0.7)


# --- music -----------------------------------------------------------------
# D in-sen / hirajoshi colour: D Eb G A Bb. Degrees may run past the octave.

SCALE = [0, 1, 5, 7, 8]


def hz(degree, octave=4):
    o, d = divmod(degree, 5)
    return 293.665 * 2 ** ((SCALE[d] + 12 * (o + octave - 4)) / 12)


def koto(f, dur=1.6, bright=0.5):
    """Karplus-Strong pluck, computed one period at a time.

    The delay line is a whole number of samples, so the result is resampled
    slightly to land on the exact pitch.
    """
    period = max(2, int(SR / f))
    buf = band(rng.uniform(-1, 1, period), 0, 2500 + 6000 * bright)
    rows = []
    for _ in range(int(SR * dur / period) + 2):
        rows.append(buf)
        buf = 0.996 * (0.5 * buf + 0.5 * np.roll(buf, 1))
    raw = np.concatenate(rows)
    true = SR / (period + 0.5)
    pos = np.arange(int(SR * dur)) * (f / true)
    s = np.interp(pos[pos < len(raw) - 1], np.arange(len(raw)), raw)
    return s / (np.max(np.abs(s)) + 1e-9) * np.exp(-1.6 * np.arange(len(s)) / SR)


def flute(f, dur):
    """Breathy shakuhachi: late vibrato, scooped attack, air noise."""
    x = t(dur)
    vib = 1 + 0.007 * np.sin(2 * np.pi * 5.1 * x) * np.clip(x / 0.5 - 0.4, 0, 1)
    f_t = f * vib * (1 - 0.035 * np.exp(-x * 16))
    ph = 2 * np.pi * np.cumsum(f_t) / SR
    s = np.sin(ph) + 0.28 * np.sin(2 * ph) + 0.1 * np.sin(3 * ph)
    s = s + band(noise(dur), f * 0.9, f * 3)[:len(s)] * 0.35
    return s * np.minimum(x / 0.09, 1) * np.minimum((dur - x) / 0.18, 1) * 0.5


def taiko(f=68, dur=0.9, rate=6):
    return mix((0, thud(f * 2.1, f, dur, rate)), (0, burst(0.05, 200, 2500, 70) * 0.35))


def pad(f, dur):
    x = t(dur)
    s = sum(np.sin(2 * np.pi * f * k * d * x + k) / k ** 1.6
            for k in range(1, 6) for d in (0.997, 1.0, 1.004))
    return s * np.sin(np.pi * x / dur) ** 0.7 * 0.18


class Loop:
    """Stereo canvas whose tails wrap to the start, so it loops seamlessly."""

    def __init__(self, bpm, bars):
        self.beat = 60 / bpm
        self.n = int(round(self.beat * 4 * bars * SR))
        self.buf = np.zeros((2, self.n))

    def add(self, beat, s, vol=1.0, pan=0.0):
        idx = (int(beat * self.beat * SR) + np.arange(len(s))) % self.n
        for ch, g in enumerate((np.sqrt((1 - pan) / 2), np.sqrt((1 + pan) / 2))):
            np.add.at(self.buf[ch], idx, s * vol * g)

    def reverb(self, wet=0.25, secs=2.2):
        """Circular convolution, so the room tail wraps too."""
        n = int(SR * secs)
        for ch in range(2):
            ir = np.zeros(self.n)
            ir[:n] = rng.normal(size=n) * np.exp(-5.5 * np.arange(n) / n)
            ir /= np.sqrt(np.sum(ir ** 2))
            w = np.fft.irfft(np.fft.rfft(self.buf[ch]) * np.fft.rfft(ir), self.n)
            self.buf[ch] += wet * band(w, 150, 6000)

    def save(self, name, peak=0.7):
        self.reverb()
        x = np.tanh(self.buf / np.max(np.abs(self.buf)) * 1.6)
        save(name, x, peak, fade=0)


def melody(loop, voice, notes, octave, vol, pan=0.0, start=0.0):
    """notes: list of (degree or None for rest, beats)."""
    b = start
    for deg, beats in notes:
        if deg is not None:
            loop.add(b, voice(hz(deg, octave), beats), vol, pan)
        b += beats


def flute_voice(loop):
    return lambda f, beats: flute(f, beats * loop.beat * 0.97)


def music_title():
    m = Loop(66, 8)
    for bar, d in enumerate([0, 0, 3, 2, 0, 4, 3, 0]):
        m.add(bar * 4, pad(hz(d, 2), m.beat * 5.5), 0.8)
        for i, step in enumerate([0, 2, 3, 5]):
            m.add(bar * 4 + i * 0.5, koto(hz(d + step, 3), 2.6), 0.33, -0.3 + 0.2 * i)
    melody(m, flute_voice(m), [(5, 3), (4, 1), (3, 4), (None, 4), (2, 1), (3, 1), (5, 2),
                              (6, 3), (5, 1), (3, 2), (4, 2), (3, 3), (2, 1), (0, 4)], 4, 0.5, 0.15)
    m.save("music_title", 0.6)


def music_forest():
    m = Loop(104, 16)
    roots = [0, 0, 3, 3, 4, 4, 3, 2] * 2
    for bar, d in enumerate(roots):
        b = bar * 4
        m.add(b, taiko(62), 0.9)
        m.add(b + 2.5, taiko(74, 0.6, 9), 0.5, 0.2)
        if bar % 2:
            m.add(b + 3.5, taiko(92, 0.4, 13), 0.4, -0.2)
        for i, step in enumerate([0, 3, 5, 3, 2, 5, 3, 2]):
            m.add(b + i * 0.5, koto(hz(d + step, 3), 1.2, 0.4), 0.27 + 0.08 * (i % 4 == 0), -0.35)
        m.add(b, pad(hz(d, 2), m.beat * 4.6), 0.5)
    tune = [(5, 1.5), (6, .5), (5, 1), (3, 1), (4, 3), (None, 1), (3, 1), (5, 1), (7, 1.5), (6, .5), (5, 4)]
    melody(m, flute_voice(m), tune, 4, 0.42, 0.25, start=16)
    melody(m, flute_voice(m), tune[:-1] + [(8, 2), (5, 2)], 4, 0.42, 0.25, start=48)
    m.save("music_forest")


def music_rooftops():
    m = Loop(122, 16)
    for bar, d in enumerate([0, 0, 4, 4, 2, 2, 3, 1] * 2):
        b = bar * 4
        for hit in (0, 1.5, 3):
            m.add(b + hit, taiko(58 if hit == 0 else 78, 0.6, 9), 0.9 if hit == 0 else 0.55, 0.1)
        for i in range(8):
            m.add(b + i * 0.5, burst(0.05, 5000, 12000, 80), 0.16 if i % 2 else 0.07, 0.4)
            m.add(b + i * 0.5, koto(hz(d, 2), 0.5, 0.7), 0.3)
        for i, step in enumerate([5, 3, 2, 5, 7, 5]):
            m.add(b + i * 0.75, koto(hz(d + step, 3), 0.9, 0.8), 0.24, -0.4)
    melody(m, flute_voice(m), [(7, 2), (6, 1), (5, 1), (6, 3), (5, 1), (3, 2), (5, 2), (4, 4)] * 2, 4, 0.36, 0.3, start=32)
    m.save("music_rooftops")


def music_keep():
    m = Loop(112, 16)
    for bar, d in enumerate([0, 0, 1, 1, 0, 0, 4, 3] * 2):
        b = bar * 4
        for hit in (0, 1, 2, 2.5, 3):
            m.add(b + hit, taiko(50, 0.8, 7), 0.85 if hit in (0, 2) else 0.45)
        for hit in (1, 3):
            m.add(b + hit, ring([523, 811, 1377, 2140], 0.5, 12), 0.13, 0.45)
        m.add(b, pad(hz(d, 1), m.beat * 4.5), 1.0)
        m.add(b, pad(hz(d + 3, 2), m.beat * 4.5), 0.4)
        for i, step in enumerate([0, 0, 1, 0, 3, 0, 1, 2]):
            m.add(b + i * 0.5, koto(hz(d + step, 2), 0.6, 0.9), 0.34, -0.25)
    melody(m, flute_voice(m), [(3, 4), (4, 2), (3, 2), (1, 6), (None, 2), (3, 2), (5, 2), (6, 4), (5, 8)], 4, 0.34, 0.2, start=32)
    m.save("music_keep")


def music_boss():
    m = Loop(144, 16)
    for bar, d in enumerate([0, 0, 0, 1, 4, 4, 3, 1] * 2):
        b = bar * 4
        for hit, v in ((0, 1), (0.75, .5), (1.5, .75), (2, .5), (2.5, .5), (3, .9), (3.5, .6)):
            m.add(b + hit, taiko(56 if v > .7 else 84, 0.6, 9), v * 0.8, 0.15 if v < .7 else 0)
        for i in range(8):
            m.add(b + i * 0.5, koto(hz(d + [0, 0, 5, 0, 3, 0, 6, 5][i], 2), 0.6, 1.0), 0.38, -0.3 + 0.6 * (i % 2))
        m.add(b, pad(hz(d, 1), m.beat * 4.4), 0.9)
    melody(m, flute_voice(m), [(5, 1), (6, 1), (8, 2), (7, 1), (6, 1), (5, 2), (3, 1), (5, 1), (6, 4), (None, 2)] * 2, 5, 0.26, 0.2, start=32)
    m.save("music_boss", 0.75)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    effects()
    for make in (music_title, music_forest, music_rooftops, music_keep, music_boss):
        make()
    files = sorted(OUT.glob("*.wav"))
    print(f"{len(files)} files, {sum(f.stat().st_size for f in files) / 1e6:.1f} MB")
