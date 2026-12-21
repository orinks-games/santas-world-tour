"""Three original D major answers to the gate waltz. Short fully
cadenced pieces. Recorded props are cued by the game, separately.
Run from the root with the same Python environment as season_score.py.
"""
import subprocess

import numpy as np
from arrange import Room
from score import RATE, ROOT, encode, jingles
from season_score import tone, humming

# Each pair is a MIDI note and its length in eighths. In the lighthouse
# piece the falling and rising three notes answer Nell's radio message.
MAKER = [
    (38, 54, 57, 62, [(74, 2), (78, 1), (81, 1), (83, 2)]),
    (37, 52, 57, 61, [(81, 1), (76, 1), (73, 2), (69, 1), (73, 1)]),
    (35, 54, 59, 62, [(74, 1), (78, 1), (83, 1), (81, 1), (78, 2)]),
    (43, 55, 59, 62, [(79, 3), (74, 1), (71, 2)]),
    (40, 55, 59, 64, [(76, 1), (79, 1), (83, 2), (86, 1), (83, 1)]),
    (45, 55, 57, 61, [(85, 2), (83, 1), (81, 1), (79, 2)]),
    (42, 54, 57, 62, [(78, 1), (81, 1), (86, 1), (81, 1), (78, 2)]),
    (43, 55, 59, 62, [(79, 2), (78, 1), (76, 1), (74, 2)]),
    (45, 52, 57, 61, [(73, 2), (76, 1), (81, 1), (85, 2)]),
    (38, 54, 57, 62, [(86, 6)]),
]
KEEPER = [
    (43, 55, 59, 62, [(79, 2), (71, 2), (74, 2)]),
    (38, 54, 57, 62, [(78, 4), (74, 2)]),
    (40, 55, 59, 64, [(76, 2), (67, 2), (71, 2)]),
    (35, 54, 59, 62, [(74, 4), (73, 1), (71, 1)]),
    (43, 55, 59, 62, [(79, 3), (78, 1), (76, 1), (74, 1)]),
    (45, 55, 57, 61, [(76, 2), (81, 2), (79, 2)]),
    (45, 54, 57, 62, [(78, 2), (69, 1), (74, 1), (73, 2)]),
    (38, 54, 57, 62, [(74, 6)]),
]
CHOIR = [
    (38, 54, 57, 62, [(62, 2), (66, 1), (69, 1), (71, 2)]),
    (45, 52, 57, 61, [(69, 3), (64, 1), (61, 2)]),
    (35, 54, 59, 62, [(62, 2), (66, 2), (71, 2)]),
    (43, 55, 59, 62, [(67, 4), (66, 1), (62, 1)]),
    (40, 55, 59, 64, [(64, 1), (67, 1), (71, 2), (74, 2)]),
    (45, 55, 57, 61, [(73, 2), (69, 2), (67, 2)]),
    (45, 54, 57, 62, [(66, 2), (64, 2), (61, 2)]),
    (38, 54, 57, 62, [(62, 6)]),
]


def perform(name, bars, bpm):
    pulse = 30/bpm
    room = Room((6*len(bars)+2)*pulse+2.)
    pen = 0.
    for i, (bass, low, mid, high, melody) in enumerate(bars):
        beat = pulse*(1. if i < len(bars)-2 else 1.12)
        last = i == len(bars)-1
        bar = beat*6
        assert sum(d for _, d in melody) == 6

        def add(voice, key, tick, span, gain, pan):
            room.add(tone(voice, key, beat*span), pen+tick*beat, gain, pan)

        add("chest", bass, 0, 6.2, .33, -.08)
        for j, key in enumerate([low, mid, high]):
            pan = -.43+j*.27
            add("viola", key, .08*j, 6.3, .108, pan)
            if name == "maker":
                add("pluck", key, .09*j if last else j*2+.05, 3.8, .193, pan)
                if not last:
                    add("marimba", key+12, j*2+1., 1.4, .165, -.29)
            elif name == "keeper":
                add("harp", key+12, j*.88, 4., .156, pan)
                if i in (1, 3, 7):
                    add("glass", key+12, j*.36+2, 4.5, .132, .38)
            else:
                if i > 0:
                    room.add(humming(key, bar+.05, j), pen+.025*j, .154, pan)
                add("piano", key, j*.17, 5.1, .202, pan)
        if name == "maker" and i in (2, 6, 9):
            room.add(jingles(), pen, .145, .4)
        if name == "keeper" and i % 2:
            add("horn", low, 1.25, 4.3, .173, .26)
        tick = 0.
        for pitch, duration in melody:
            if name == "maker":
                add("celesta", pitch, tick, duration+1.84, .344, -.16)
                add("lute", pitch-12, tick+.04, 2.7, .22, .21)
            elif name == "keeper":
                add("flute", pitch-12, tick, duration+.1, .38, -.26)
                if i > 3:
                    add("fiddle", pitch-12, tick+.07, duration, .193, .14)
            else:
                room.add(humming(pitch, beat*(duration+.12), 4), pen+tick*beat, .366, .13)
                add("glass", pitch+12, tick+.03, duration+1.75, .172, -.35)
            tick += duration
        pen += bar
    # Ease the sustained voices out together, before adding room reflections.
    if name != "maker":
        last = round((pen-.69)*RATE)
        t = np.arange(len(room.notes)-last)/RATE
        room.notes[last:] *= np.cos(np.minimum(1., t/.79)*np.pi*.5)[:, None]**2
    room.finish("home_"+name, .60)


def radio_lesson():
    # The recorded motor's strongest peak is 147 Hz, D3. Pip makes
    # a heroic entry and settles about 38 cents below it.
    raw = subprocess.check_output(["ffmpeg", "-v", "error", "-i", ROOT/"motor.ogg",
                                   "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"])
    engine = np.frombuffer(raw, dtype="<f4")[:int(1.24*RATE)]
    t = np.arange(len(engine))/RATE
    engine = engine/np.max(abs(engine))*np.minimum(1., t/.084)*np.clip((1.24-t)/.43, 0, 1)
    voice = humming(49.62, 1.23, 2)
    start = int(.81*RATE)
    line = np.zeros(start+len(voice))
    line[:len(engine)] += .76*engine
    line[start:] += .56*voice/np.max(abs(voice))
    encode("lesson", line, .60)


if __name__ == "__main__":
    radio_lesson()
    perform("maker", MAKER, 129)
    perform("keeper", KEEPER, 81)
    perform("choir", CHOIR, 92)
