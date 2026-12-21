"""Recreate the field layers offline. See CREDITS.md for attribution.

python3 tools/field.py path/to/ESC-50/audio path/to/freight-fate-rail/sounds
Requires NumPy, SciPy, soundfile and ffmpeg. The inputs are checked before use.
"""
from hashlib import sha256
from pathlib import Path
import sys

import numpy as np
from scipy.signal import butter, sosfilt, resample_poly
import soundfile as sf

from score import encode, RATE, ROOT

SOURCES = {
    "2-102852-A-11.wav": "88e893f0db59886dd96f9b2c0f839eaad0364e9d2ec948eca3ef6af1a66e64b5",
    "2-125966-A-11.wav": "86643b7df512575db786b21b70092f27050b81e01f459f7fcbcb862314827e51",
    "engine/diesel_start.ogg": "c41734ccc2703dcfc3541ac7c31032258ce1f8e24f664a1934877381d7063e09",
    "rolling/joints.ogg": "4e3df307cb900945206e6df26b41d0817845049982ea6b0a97e9b46b84542db8",
    "world/passing_train.ogg": "713bab298e9bd3f009f121a564de19a2605fe2a8cccdbc62b066455fe46987b8",
    "radio/squelch.ogg": "5efa18998d03bda813c00173291f2afc4aeefa6da7a19ce144fac6c9b9d501f4",
}


def read(path):
    wave, hz = sf.read(path)
    if wave.ndim > 1:
        wave = wave.mean(axis=1)
    return resample_poly(wave, RATE, hz) if hz != RATE else wave


def source(name):
    path = Path(sys.argv[2 if "/" in name else 1]) / name
    if sha256(path.read_bytes()).hexdigest() != SOURCES[name]:
        raise ValueError(f"Unexpected field recording: {path}")
    return read(path)


def band(wav, low, high):
    return sosfilt(butter(2, [low, high], fs=RATE, btype="bandpass", output="sos"), wav)


def cut(name, data, begin, end, fade_in, fade_out, low, high, peak=.63):
    wav = band(data[round(begin * RATE):round(end * RATE)], low, high)
    a, b = round(fade_in * RATE), round(fade_out * RATE)
    wav[:a] *= np.linspace(0, 1, a)
    wav[-b:] *= np.linspace(1, 0, b)
    encode(name, wav, peak)


def bed(name, seconds, recordings, seed, low, high, peak):
    """Overlap irregular cuts with complementary raised-cosine skirts.

    A loop of one breaker at regular intervals gives away the seam. Use
    different starting points, rates, lengths and distances. Overlap the
    last and first cuts too so that there is no discontinuity at the seam.
    """
    rng = np.random.default_rng(seed)
    size = round(seconds * RATE)
    out = np.zeros(size)
    weight = np.zeros_like(out)
    i = 0
    while i < size:
        data, gain = recordings[rng.integers(len(recordings))]
        rate = rng.uniform(.74, 1.16)
        n = int(min(len(data) / rate - 2, RATE * rng.uniform(2.4, 5.8)))
        start = rng.uniform(0, len(data) - n * rate - 1)
        wave = np.interp(start + np.arange(n) * rate, np.arange(len(data)), data)
        window = np.hanning(n)
        dest = np.arange(i, i + n) % size
        out[dest] += wave * gain * window
        weight[dest] += window ** 2
        i += int(n * rng.uniform(.22, .38))
    out /= np.sqrt(np.maximum(.3, weight))
    # Start the filter a second earlier to carry the tail across the join.
    filtered = band(np.r_[out[-RATE:], out], low, high)[RATE:]
    encode(name, filtered, peak)


if __name__ == "__main__":
    cut("crank", source("engine/diesel_start.ogg"), .09, 2.28, .12, .7, 52, 2000)
    cut("rails", source("rolling/joints.ogg"), 0, 2.98, .13, .22, 75, 4900)
    cut("express", source("world/passing_train.ogg"), 6., 13., 1.1, 1.6, 60, 3700)
    cut("tunein", source("radio/squelch.ogg"), 0., .26, .012, .13, 700, 3400)
    inlet = source("2-125966-A-11.wav")
    sea = source("2-102852-A-11.wav")
    cut("wake", sea, 0, 4.8, .7, 1.35, 60, 5400)
    cut("pier", inlet, .07, 4.82, .44, .9, 60, 4800)
    bed("coastline", 37.1, [(inlet, .55), (sea, .8), (read(ROOT / "surf.ogg"), 1.)],
        407, 70, 5000, .54)
    bed("aloft", 39.7, [(read(ROOT / "wind.ogg"), 1.)], 291, 105, 3900, .47)
