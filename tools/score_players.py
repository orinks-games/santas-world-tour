"""Expressive playback of a small verified set of CC0 instrument recordings."""
from collections import defaultdict
from functools import lru_cache
import hashlib
import json
from pathlib import Path

import numpy as np
from scipy.signal import correlate, resample_poly
import soundfile as sf

from score import RATE

NOTE = {name: index for index, name in enumerate(("C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"))}
SUSTAIN = {"violin", "viola", "bow_bass", "flute"}
ALIASES = {
    "viola": "viola",
    "chest": "bow_bass",
    "fiddle": "violin",
    "flute": "flute",
    "hum": "flute",
    "glass": "glock",
    "celesta": "glock",
    "glock": "glock",
    "marimba": "wood",
    "piano": "keys",
    "bass": "pizz_bass",
    "pluck": "pizz",
    "lute": "harp",
    "harp": "harp",
}


def tuning(wave, label):
    """Identify the octave and fine pitch from the recording itself."""
    # The selected recordings use the libraries' octave convention (C3 is
    # MIDI 60). Constrain fine tuning to that register so a noisy attack or a
    # bright first overtone can't move one sample to a different octave.
    expected = 12 * (int(label[-1]) + 2) + NOTE[label[:-1]]
    if wave.size < RATE // 8:
        return expected
    hz = 440 * 2**((expected-69)/12)
    start = min(round(.19*RATE), len(wave)//4)
    excerpt = wave[start:start+int(.36*RATE):3].copy()
    excerpt -= np.mean(excerpt)
    n = len(excerpt)
    corr = correlate(excerpt, excerpt, mode="full", method="fft")[n-1:]
    normalizer = np.concatenate([[0.], np.cumsum(excerpt**2)])
    guess = (RATE / 3) / hz
    lo, hi = max(3, round(guess*.967)), min(n//4, round(guess*1.034)+1)
    if hi <= lo:
        return expected
    indices = np.arange(lo, hi)
    scale = np.sqrt(normalizer[n-indices] * (normalizer[n]-normalizer[indices]))
    c = corr[lo:hi] / np.maximum(1e-12, scale)
    k = int(np.argmax(c))
    if c[k] < .44 or k in (0, len(c)-1):
        return expected
    lag = float(lo+k)
    den = c[k-1] - 2*c[k] + c[k+1]
    if den < -1e-8:
        lag += .5 * (c[k-1]-c[k+1]) / den
    return 69 + 12 * np.log2((RATE / 3) / lag / 440)


class Palette:
    def __init__(self, directory, manifest):
        self.banks = defaultdict(list)
        for row in json.loads(Path(manifest).read_text(encoding="utf-8")):
            path = directory / row["file"]
            if hashlib.sha256(path.read_bytes()).hexdigest() != row["sha256"]:
                raise ValueError(f"Instrument source differs from the pinned recording: {row['file']}")
            wave, rate = sf.read(path, always_2d=True)
            wave = wave.mean(axis=1)
            if rate != RATE:
                wave = resample_poly(wave, RATE, rate)
            width = RATE//100
            blocks = wave[:len(wave)//width*width].reshape(-1, width)
            rms = np.sqrt(np.mean(blocks**2, axis=1))
            active = np.flatnonzero(rms > max(.00025, rms.max()*.039))
            if not active.size:
                raise ValueError(f"Silent instrument source: {row['file']}")
            # Leave the start of the bow or breath in place. Use a stable
            # note level while retaining the original articulation shape.
            wave = wave[max(0, (active[0]-2)*width):(active[-1]+4)*width]
            wave -= np.mean(wave)
            wave /= max(.003, np.percentile(rms[active], 83)) / .22
            if row["note"]:
                pitch = tuning(wave, row["note"])
            else:
                pitch = 0.
            self.banks[row["bank"]].append((pitch, wave))
        self.used = set()

    def play(self, room, voice, pitch, length, when, gain, pan, take, *, ensemble=False):
        bank = ALIASES.get(voice)
        if voice == "viola" and not ensemble:
            bank = "violin"
        if bank == "violin" and length < .34:
            bank = "short_bow"
        # Do not let pitched percussion dominate the rest of the section.
        weight = {"glock": .46, "short_bow": .80, "violin": 1.13, "flute": .92, "harp": .78}.get(bank, 1.)
        if not self.banks.get(bank):
            raise ValueError(f"No recorded instrument for {voice}")
        data = self.note(bank, pitch, round(length * 100), take % 12)
        self.used.add(bank)
        room.add(data, when, gain * weight, pan)

    @lru_cache(maxsize=128)
    def note(self, bank, pitch, centiseconds, take):
        closest = sorted(self.banks[bank], key=lambda entry: abs(entry[0] - pitch))
        nearest = abs(closest[0][0] - pitch)
        choices = [entry for entry in closest if abs(entry[0] - pitch) <= nearest+1.24]
        anchor, wave = choices[take % len(choices)]
        n = max(1, round(RATE * centiseconds / 100))
        ratio = 2.**((pitch-anchor)/12)
        reach = int(n*ratio)+1
        # Only bows and winds need an extended sustain. Crossfade a steady
        # mid-note segment instead of retriggering its attack.
        if bank in SUSTAIN and reach > len(wave):
            begin = min(len(wave)//3, RATE//2)
            end = max(begin+1, len(wave)-RATE//8)
            chunk = wave[begin:end]
            overlap = min(RATE//14, len(chunk)//4)
            out = wave[:end].copy()
            while overlap and len(out) < reach:
                blend = np.linspace(0.,1.,overlap)
                out[-overlap:] = out[-overlap:]*(1-blend) + chunk[:overlap]*blend
                out = np.concatenate([out, chunk[overlap:]])
            wave = out
        out = np.interp(np.arange(n)*ratio, np.arange(len(wave)), wave, right=0.)
        attack = min(len(out)//5, int(RATE*(.033 if bank in SUSTAIN else .006)))
        release = min(len(out)//3, int(RATE*(.16 if bank in SUSTAIN else .093)))
        if attack:
            out[:attack] *= np.sin(np.linspace(0., np.pi/2, attack))**2
        if release:
            out[-release:] *= np.cos(np.linspace(0., np.pi/2, release))**2
        if bank in SUSTAIN:
            phase = np.linspace(0., 1., n)
            swell = .79+.21*np.sin(np.pi*phase) if take % 3 else .83+.17*phase
            out *= swell
        return out

    def percussion(self, room, bank, when, gain, pan, take):
        clips = self.banks[bank]
        wave = clips[take % len(clips)][1][:RATE]
        self.used.add(bank)
        room.add(wave, when, gain, pan)
