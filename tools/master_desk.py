"""Master the offline Pip takes and build the original Parcel Desk cues.

Run from the checkout with a single directory of unedited desk_cache takes.
The clicks, tuner, station bells and braking sounds are synthesized here.
The bell and latch use the existing licensed source clips. No station pack.
"""
import json
from pathlib import Path
import sys

import numpy as np
from scipy.signal import butter, resample_poly, sosfilt
import soundfile as sf

RATE = 24000
OUT = Path("desk")
RNG = np.random.default_rng(877)


def clock(seconds):
    return np.arange(round(seconds*RATE))/RATE


def fade(y, attack=.006, release=.022):
    t = clock(len(y)/RATE)
    return y*np.minimum(1, t/attack)*np.minimum(1, (t[-1]-t)/release)


def bed(seconds, *layers):
    result = clock(seconds)*0
    for delay, layer in layers:
        i = round(delay*RATE)
        j = min(len(result), i+len(layer))
        result[i:j] += layer[:j-i]
    return fade(result)


def note(freq, seconds, decay=4, bright=.4):
    t = clock(seconds)
    phase = 2*np.pi*freq*t
    wave = np.sin(phase)+bright*np.sin(phase*2.007)+.16*np.sin(phase*3.012)
    return fade(wave*np.exp(-decay*t))


def noise(seconds, low, high):
    signal = RNG.standard_normal(len(clock(seconds)))
    band = butter(3, [low, high], btype="bandpass", fs=RATE, output="sos")
    return fade(sosfilt(band, signal))


def source(name, pitch=1):
    y, rate = sf.read(Path("sounds")/(name+".ogg"))
    if y.ndim == 2:
        y = y.mean(axis=1)
    y = resample_poly(y, RATE, round(rate*pitch))
    return y/max(abs(y))


def output(key, y):
    assert 0 < len(y) < 20*RATE and np.isfinite(y).all() and abs(y).max() > .01
    # Keep the speech and foley paths distinct on case-insensitive systems.
    if key.islower():
        key = "fx-" + key
    sf.write(OUT/(key+".wav"), np.clip(y, -.94, .94), RATE, subtype="PCM_16")


def takes(path):
    script = (path/"script.json").read_bytes()
    for take in json.loads(script):
        if take["voice"] != "bm_fable":
            continue
        key = take["name"]
        y, rate = sf.read(path/(key+".wav"))
        assert rate == RATE and y.ndim == 1
        audible = np.flatnonzero(abs(y) > .002)
        begin = max(0, audible[0]-int(.064*RATE))
        end = min(len(y), audible[-1]+int(.077*RATE))
        y = fade(y[begin:end])
        # Keep the consonants. Gently limit peaks instead of letting an
        # individual plosive set the loudness of a whole phone conversation.
        y = sosfilt(butter(2, 75, btype="highpass", fs=RATE, output="sos"), y)
        gain = np.clip(.099/np.sqrt(np.mean(y*y)), .70, 1.45)
        y = .94*np.tanh(y*gain/.94)
        pause = {"DEPARTMENT": .23, "NEXT": .15, "CLAIM": .20, "ID": .05}.get(key, .04)
        output(key, np.pad(y, (int(RATE*pause), 0)))
    (OUT/"script.json").write_bytes(script)


def effects():
    click = fade(noise(.042, 510, 5100), .0005)*.103 + .14*note(393, .042, 30)
    output("private", bed(.43, (0, click), (.083, click*.78),
                          (.095, noise(.27, 320, 3900)*.019), (.119, .087*note(587, .28, 11))))
    output("off", bed(.52, (0, .088*note(440, .18, 12)), (.10, click),
                      (.18, .03*noise(.16, 190, 2300))))
    # Bicycle cable, pad chirp, a box sliding on painted metal and its impact.
    t = clock(.41)
    scrape = noise(.53, 160, 1880)*np.sqrt(np.linspace(.01, 1, round(.53*RATE)))
    brake = fade(np.sin(2*np.pi*(1190*t-600*t*t))*.048+noise(.41, 950, 3600)*.052, .04, .15)
    output("brake", bed(2.03, (0, click), (.045, brake), (.27, scrape*.15),
                         (.78, note(110, .23, 18)*.26), (.81, source("bell", 1.24)*.325)))
    ring = source("doorbell", .92)
    output("gate", bed(2.02, (0, source("chest_open")*.245),
                        (.26, ring*.34), (.83, ring*.25)))
    output("letter", bed(.72, (0, source("post_paper", 1.25)*.24),
                          (.11, noise(.38, 700, 6800)*.034)))
    output("choir", bed(1.76, *[(i*.39, .105*note(freq, .90, 2.8, .29))
                                for i, freq in enumerate([330, 494, 330])]))
    # Three bell pickups, a plucked bass answer and the tuning hiss falling away.
    chimes = [(i*.147, .085*note(freq, .83, 4.2, .38))
              for i, freq in enumerate([660, 880, 1109, 988])]
    output("theme", bed(1.29, (.0, .031*noise(.18, 640, 3800)),
                         (.28, .12*note(220, .86, 3.4)), *chimes))


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    takes(Path(sys.argv[1]))
    effects()
