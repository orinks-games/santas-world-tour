"""Render the original Christmas waltz, flight variation, and designed effects.

Run from the project root with Python 3, NumPy, SciPy and ffmpeg. No samples,
model, network, or API key. The rendered Ogg files are already in the game.
"""
from pathlib import Path
import argparse
import subprocess

import numpy as np
from scipy.signal import butter, sosfilt

RATE = 44100
TAU = 2 * np.pi
RNG = np.random.default_rng(1224)
ROOT = Path(__file__).resolve().parents[1] / "sounds"


def time(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def encode(name, wave, peak):
    normalized = np.asarray(wave * (peak / np.max(abs(wave))), dtype="<f4")
    lanes = 1 if normalized.ndim == 1 else 2
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE),
                    "-ac", str(lanes), "-i", "-", "-c:a", "libvorbis", "-q:a", "5",
                    ROOT / (name + ".ogg")], input=normalized.tobytes(), check=True)


def snowfall():
    """A soft, periodic snowfall bed without tyre crunch or a restart transient."""
    rng = np.random.default_rng(12703)
    count = 24 * RATE
    frequencies = np.fft.rfftfreq(count, 1 / RATE)
    # Smooth, broad bands below the harsh snow crunch, with no pitched comb.
    texture = (1 - np.exp(-(frequencies / 270) ** 2)) * np.exp(-(frequencies / 1240) ** 2)
    air = np.fft.irfft(np.fft.rfft(rng.normal(size=count)) * texture, n=count)
    seconds = time(24)
    breeze = 1 + .12 * np.sin(TAU * seconds / 24) + .07 * np.cos(TAU * 3 * seconds / 24)
    encode("snow", air * breeze, .48)


def note(tone, duration, voice):
    t = time(duration)
    hz = 440 * 2 ** ((tone - 69) / 12)
    phase = TAU * t * hz
    if voice == "celesta":
        wave = sum(g * np.sin(r * phase) * np.exp(-k * t)
                   for r, g, k in [(1, 1, 2.5), (1.003, .25, 3), (2.01, .25, 4),
                                   (2.97, .07, 8), (4.15, .2, 9), (6.95, .1, 12)])
        attack, release = .006, .16
    elif voice == "harp":
        wave = sum(np.sin(i * phase) * (.54 ** (i - 1)) * np.exp(-(1.9 + i) * t)
                   for i in range(1, 8))
        attack, release = .01, .18
    elif voice == "viola":
        wave = np.zeros_like(t)
        for d, wobble in [(-.003, 4.71), (.002, 5.2), (0., 5.54)]:
            mod = phase * (1 + d) + .19 * np.sin(TAU * wobble * t)
            wave += sum(.33 * np.sin(i * mod) / i ** 1.65 for i in range(1, 7))
        attack, release = .19, .28
    else:
        wave = np.sin(phase) + .17 * np.sin(phase * 2.001) + .05 * np.sin(phase * 3)
        wave *= np.exp(-1.7 * t)
        attack, release = .023, .33
    return wave * np.minimum(1, t / attack) * np.minimum(1, (duration - t) / release)


def jingles():
    t = time(.39)
    bells = np.zeros_like(t)
    for _ in range(14):
        start = RNG.uniform(0, .05)
        wave = np.sin((t - start) * TAU * RNG.uniform(3200, 9700))
        bells += np.where(t > start, wave * np.exp(-21 * (t - start)), 0)
    return bells * .16


# All pitches are MIDI notes. Repeated pitches are rearticulated, rests are 0.
# Each row has six eighths in 3/4. A breath in bar eight leaves room for the
# descending response in the second half.
MELODY = [
    [74, 0, 78, 81, 83, 0], [81, 0, 76, 0, 73, 0],
    [71, 74, 78, 0, 76, 74], [71, 0, 0, 0, 69, 0],
    [67, 0, 71, 74, 78, 0], [76, 0, 73, 0, 69, 0],
    [71, 73, 74, 0, 76, 0], [69, 0, 0, 0, 0, 0],
    [86, 0, 85, 83, 81, 0], [78, 0, 76, 0, 73, 0],
    [74, 76, 78, 0, 81, 0], [83, 0, 0, 0, 81, 0],
    [79, 0, 78, 76, 74, 0], [73, 0, 71, 0, 69, 0],
    [66, 69, 74, 0, 78, 0], [74, 0, 0, 0, 0, 0],
]
CHORDS = [
    (38, 57, 62, 66), (37, 57, 61, 64), (35, 54, 59, 62), (42, 54, 57, 61),
    (43, 55, 59, 62), (45, 52, 57, 61), (40, 55, 59, 64), (45, 52, 57, 61),
    (47, 54, 59, 62), (42, 57, 61, 66), (38, 54, 57, 62), (43, 55, 59, 62),
    (40, 55, 59, 64), (45, 55, 57, 61), (38, 54, 57, 62), (38, 54, 59, 62),
]


def score(flight):
    """Fold note tails and room reflections over the loop boundary."""
    beat = 60 / (98 if flight else 120)
    size = round(RATE * beat * 48)
    buf = np.zeros((size, 2))

    def add(sample, start, gain, pan):
        ix = round(start * RATE) % size
        stereo = sample[:, None] * gain * np.sqrt([.5 - pan / 2, .5 + pan / 2])
        n = min(len(sample), size - ix)
        buf[ix:ix + n] += stereo[:n]
        if n < len(sample):
            buf[:len(sample) - n] += stereo[n:]

    for bar, (melody, chord) in enumerate(zip(MELODY, CHORDS)):
        offset = bar * beat * 3
        add(note(chord[0], beat * 2.5, "bass"), offset, .53, 0.)
        for i, pitch in enumerate(chord[1:]):
            add(note(pitch, beat * 3 + .26, "viola"), offset + .04 * i,
                .25 if flight else .145, (i - 1) * .5)
        for i, pitch in enumerate(melody):
            start = offset + beat * i / 2
            if pitch and (not flight or i % 2 == 0):
                add(note(pitch, 1.72, "celesta"), start, .65 if i == 0 else .52, .12)
                if i == 0 and bar % 2 == 0:
                    add(note(pitch + 12, 1.5, "celesta"), start + .018, .16, -.31)
            if flight:
                add(note(chord[1 + i % 3] + (12 if i >= 3 else 0), 1.5, "harp"),
                    start + .019, .24, -.6 + i * .24)
            elif i in [2, 4]:
                add(jingles(), start - .023, .086, .52)
                for p in chord[1:]:
                    add(note(p, .54, "harp"), start + RNG.uniform(0, .018), .25, -.3)
        if not flight and bar % 4 == 3:
            for j in range(3):
                add(note(chord[j+1]+12, 1.1, "celesta"), offset+beat*(1.5+.5*j), .26, -.45)
    dry = buf.copy()
    for d, gain in [(.071, .15), (.121, .12), (.192, .09), (.267, .063),
                    (.338, .045), (.425, .034), (.584, .025)]:
        buf += gain * np.roll(dry[:, ::-1], int(d * RATE), axis=0)
    return buf


def effects():
    # A double harbour whistle. The two pipes drift apart as pressure falls.
    t = time(2.5)
    bells = np.zeros_like(t)
    for start, end in [(0., .63), (.88, 1.92)]:
        u = np.maximum(0, t - start)
        env = (1 - np.exp(-28 * u)) * np.exp(-12 * np.maximum(0, t-end))
        for hz in (186, 246, 371):
            phase = TAU * hz * (u + .0006 * np.sin(u * 17) - .0007 * u * u)
            bells += env * (np.sin(phase) + .17 * np.sin(phase * 2) + .1 * np.sin(phase * 3))
    encode("ferry", bells, .64)
    # A dry hinge. Irregular stick-slip pulses through two wooden resonances.
    t = time(.92)
    phase = TAU * np.cumsum(19 + 15 * np.sin(t * 4) + 5 * np.sin(t * 26)) / RATE
    wave = np.sin(phase) ** 12 * RNG.normal(size=len(t))
    env = np.sin(t * np.pi / .92)
    squeak = sum(sosfilt(butter(2, [hz - 30, hz + 30], fs=RATE, btype="bandpass",
                              output="sos"), wave) for hz in (332, 681, 1400))
    encode("hinge", env * (squeak + .009 * np.sin(phase * 18)), .58)
    snowfall()
    # A short answer to the real gate bell.
    chord = np.zeros_like(time(4.))
    for beat, pitch in enumerate([62, 69, 74, 78, 81, 86]):
        a = round(beat * .195 * RATE)
        sample = note(pitch, 2.8, "celesta")
        chord[a:a+len(sample)] += sample * (.64 + .2 * (beat % 2))
    encode("family", chord, .61)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snow-only", action="store_true")
    if parser.parse_args().snow_only:
        snowfall()
    else:
        effects()
        encode("waltz", score(False), .38)
        encode("crossing", score(True), .32)
