"""Flight, street and postcard variations of the game's original waltz.

Run after score.py. All instruments here are synthesized from scratch.
Deliberately keep the celesta answer at the garden gate unchanged.
"""
from functools import lru_cache
import numpy as np
from scipy.signal import butter, sosfilt
from score import CHORDS, MELODY, RATE, TAU, encode, jingles, note, time

RNG = np.random.default_rng(20261224)


@lru_cache(maxsize=256)
def instrument(midi, length, voice):
    if voice not in ("reed", "chest", "pluck", "glass"):
        return note(midi, length, voice)
    t = time(length)
    hz = 440 * 2 ** ((midi - 69) / 12)
    phase = TAU * t * hz
    if voice == "reed":
        vibrato = phase + .31 * np.sin(TAU * 5.1 * t) * np.minimum(t * 2, 1)
        wave = np.sin(vibrato) + .15 * np.sin(vibrato * 2) + .18 * np.sin(vibrato * 3)
        wave += .08 * np.sin(phase * 1.003) + .03 * np.sin(phase * 5.002)
        env = (1 - np.exp(-22 * t)) * (.75 + .25 * np.sin(t * np.pi / length))
    elif voice == "chest":
        # Bass bow, a soft scrape at the beginning and a long singing tail.
        wave = sum(np.sin(phase * ratio + .16 * np.sin(31 * t)) / ratio ** 1.6
                   for ratio in [1, 2, 3.002, 4.005, 5.01])
        env = (1 - np.exp(-9 * t)) * np.exp(-.48 * t)
    elif voice == "pluck":
        wave = sum(np.cos((i+.0004*i*i)*phase) * np.exp(-(2.8+1.2*i)*t) / i
                   for i in range(1, 8))
        env = np.minimum(1., t * 150.)
    else:
        wave = sum(np.sin(phase * ratio) * np.exp(-decay * t) * volume
                   for ratio, decay, volume in [(1, 1.4, 1), (1.006, 1.9, .28),
                                                 (2.76, 3, .19), (5.4, 7, .08)])
        env = np.minimum(1., t * 82.)
    return wave * env * np.minimum(1, (length - t) / min(.18, length*.24))


class Room:
    def __init__(self, seconds, loop=False):
        self.notes = np.zeros((round(seconds * RATE), 2))
        self.loop = loop

    def add(self, sample, when, gain, pan):
        start = round(when * RATE)
        stereo = sample[:, None] * gain * np.sqrt([.5 - pan / 2, .5 + pan / 2])
        if self.loop:
            start %= len(self.notes)
        if start >= len(self.notes):
            return
        n = min(len(self.notes) - start, len(stereo))
        self.notes[start:start+n] += stereo[:n]
        if self.loop and n < len(stereo):
            self.notes[:len(stereo)-n] += stereo[n:]

    def play(self, voice, pitch, length, when, gain, pan=0.):
        self.add(instrument(pitch, length, voice), when, gain, pan)

    def finish(self, name, peak=.52):
        mix = self.notes.copy()
        for delay, amp in [(.063, .154), (.106, .13), (.183, .095), (.271, .076),
                           (.41, .05), (.55, .046), (.69, .022), (.91, .018)]:
            lag = round(delay * RATE)
            mix[lag:] += self.notes[:-lag, ::-1] * amp
            if self.loop:
                mix[:lag] += self.notes[-lag:, ::-1] * amp
        if not self.loop:
            mix[-RATE//3:] *= np.linspace(1, 0, RATE//3)[:, None]
        encode(name, np.tanh(.84 * mix), peak)


# A reply to the theme over a different bass, then a four-bar home turn.
BRIDGE = [
    (35, 54, 59, 62, [71, 0, 74, 0, 78, 0]), (43, 55, 59, 62, [79, 0, 78, 0, 74, 0]),
    (38, 54, 57, 62, [76, 78, 81, 0, 78, 0]), (45, 52, 57, 61, [76, 0, 73, 0, 0, 0]),
    (40, 55, 59, 64, [71, 0, 76, 0, 79, 0]), (42, 54, 57, 61, [81, 0, 78, 0, 73, 0]),
    (43, 55, 59, 62, [74, 76, 79, 0, 83, 0]), (45, 55, 57, 61, [81, 0, 0, 0, 0, 0]),
]
THEME = [(*chord, line) for chord, line in zip(CHORDS, MELODY)]


def journey(name, bars, bpm, street=False, north=False):
    beat = 60 / bpm
    room = Room(len(bars) * beat * 3, True)
    for i, (bass, a, b, c, melody) in enumerate(bars):
        start = i * beat * 3
        turn = i // 4
        chord = (a, b, c)
        strong = turn % 4 in (1, 2)
        bow = "bass" if street else "chest"
        room.play(bow, bass, beat * 2.7, start, .61 if strong else .51, -.11)
        for j, pitch in enumerate(chord):
            if not street:
                room.play("viola", pitch, beat * 3.4, start + j*.027,
                          .32 if strong else .22, (j-1)*.51)
            if street or strong:
                for n in (1, 2):
                    room.play("pluck", pitch + (12 if j == 0 and street else 0),
                              .53, start + n * beat + j*.012, .32 if n == 1 else .25, -.27)
        for j, pitch in enumerate(melody):
            when = start + j * beat / 2
            if pitch:
                if street:
                    room.play("pluck", pitch, 1.1, when, .68, .31)
                else:
                    room.play("glass" if north else "celesta", pitch, 1.94,
                              when + .011, .62 if j == 0 else .47, .21)
                if strong and j % 2 == 0:
                    room.play("reed", pitch - 12, beat*.96, when + .041, .39, -.21)
                if j == 0 and i % 2 == 0:
                    room.play("celesta", pitch + 12, 1.66, when, .23, -.34)
            if not street and (turn % 3 != 0 or j % 2 == 0):
                k = (5-j if turn % 2 else j)
                room.play("harp", chord[k%3] + 12 * (k//3), 1.52,
                          when, .36, -.56 + .22*j)
            if j in (2, 4) and (street or turn % 3 != 0):
                room.add(jingles(), when - .012, .14 if j == 2 else .1, .42)
        if i % 4 == 3:
            # A music-box response in the rests.
            for j, pitch in enumerate((c+12, a+12, b+12)):
                room.play("celesta", pitch, 1.6, start+beat*(1.5+j*.5), .38, -.42)
    room.finish(name)


def fanfares():
    # The upward arpeggio starts once the two mechanical locks have closed.
    room = Room(7.62)
    for when, pitches in [(0, (38, 45, 54)), (2.48, (43, 55, 59)), (4.46, (45, 57, 61)),
                          (5.72, (38, 54, 62, 69))]:
        for j, pitch in enumerate(pitches):
            room.play("chest" if not j else "viola", pitch, 2.22, when+.026*j,
                      .37 if not j else .31, -.5+.29*j)
    for i, pitch in enumerate([55, 59, 62, 67, 71, 74, 76, 81, 85, 88, 90]):
        start = 2.61 + .32*i - .007*i*i
        room.play("harp", pitch, 1.87, start, .53, -.6 + .12*i)
        room.play("glass", pitch+12, 1.1, start+.082, .21, .59-.12*i)
    for i, pitch in enumerate((74, 78, 81, 86)):
        room.play("celesta", pitch, 2.13, 5.55+i*.18, .51, .24-i*.15)
    room.finish("ascent", .55)
    for name, melody in [("arrival", [81, 78, 76, 74]), ("find", [69, 74, 78, 76]),
                         ("parcel", [74, 76, 78, 81]), ("carousel", [81, 69, 74])]:
        delay = .46 if name == "carousel" else 0.
        room = Room(3.7 + delay)
        for j, p in enumerate(melody):
            room.play("celesta", p, 2.05, delay+j * .24, .48, -.28+j*.18)
            room.play("harp", p-12, 1.49, delay+j * .24+.012, .34, .28-j*.18)
        for j, p in enumerate([38, 57, 62, 66]):
            room.play("viola", p, 1.57, delay+.7 + j*.025, .28)
        room.add(jingles(), delay+.8, .17, -.26)
        room.finish(name, .44)
    room = Room(4.65)
    for j, p in enumerate([88, 85, 81, 76, 73, 69, 64]):
        room.play("glass", p, 1.28, .07 + j*.22, .48, .56-.16*j)
    for j, p in enumerate([45, 52, 57]):
        room.play("viola", p, 2.26, j*.07, .26)
    room.finish("descent", .41)


def effects():
    t = time(1.06)
    # Low fork compression, a soft squeak, then tread over cobbles.
    spring = np.sin(TAU*(82*t + .68*(1-np.exp(-40*t))))*np.exp(-21*t)
    tread = sosfilt(butter(2, [73, 860], fs=RATE, btype="bandpass",
                            output="sos"), RNG.standard_normal(len(t)))
    hiss = np.sin(TAU*(530*t + 1140*t*t - 3200*t**3))*np.exp(-((t-.088)/.061)**2)
    texture = (1. + .19*np.cos(95*t - 22*t*t))*tread*np.exp(-2.9*t)
    audio = .47*spring + .6*texture + .064*hiss
    encode("contact", np.minimum(1, 41*t)*audio*np.minimum(1, 12*(1.06-t)), .52)
    # A stylised two-phrase call through the radio, not a field recording.
    t = time(3.13)
    call = np.zeros_like(t)
    for start, length, centre, glide in [(0., 1.91, 169, 152), (1.62, 1.43, 230, -109)]:
        u = np.clip((t-start)/length, 0., 1.)
        phase = TAU*np.cumsum(centre + glide*np.sin(np.pi*u) + 4*np.sin(17*t)) / RATE
        call += np.sin(np.pi*u)**1.7 * (np.sin(phase) + .28*np.sin(phase*2+.31))
    encode("song", call, .51)
    t = time(3.35)
    air = RNG.standard_normal(len(t))
    low = sosfilt(butter(2, [75, 530], fs=RATE, btype="bandpass", output="sos"), air)
    high = sosfilt(butter(2, [820, 2300], fs=RATE, btype="bandpass", output="sos"), air)
    rush = (low * (1 - t/3.35) + high * t*.11) * np.sin(t*np.pi/3.35)**2
    encode("slipstream", rush, .64)
    t = time(1.53)
    horn = sum(np.sin(TAU * t * f) for f in [349, 440, 698, 880])
    encode("taxi", horn*(np.exp(-((t-.25)/.089)**6)+.84*np.exp(-((t-.64)/.16)**6)), .52)


if __name__ == "__main__":
    journey("passage", THEME[:8]+BRIDGE+THEME, 107)
    journey("north", BRIDGE+THEME[8:]+THEME[:8]+BRIDGE, 94, north=True)
    journey("market", THEME[:8]+BRIDGE, 126, street=True)
    fanfares()
    effects()
