"""Bake the two street bands and the playable sounds for the five stopovers.

Run after score.py and field.py. Dependencies as in field.py. See CREDITS.md
for the small recorded samples reused here. No bundled instrument libraries.
"""
from math import gcd

import numpy as np
from scipy.signal import butter, resample_poly, sosfilt

from arrange import Room
from score import CHORDS, MELODY, RATE, ROOT, TAU, encode, jingles, note, time

rng = np.random.default_rng(24122026)


def played(name, duration, speed=1., decay=.055):
    from field import read
    data = read(ROOT / (name + ".ogg"))
    denom = gcd(round(speed*1000), 1000)
    data = resample_poly(data, 1000//denom, round(speed*1000)//denom)
    data = data[:round(duration*RATE)].copy()
    t = np.arange(len(data)) / RATE
    return data*np.minimum(1., 360*t)*np.minimum(1., (len(data)/RATE-t)/decay)


def solo(key, length, horn=False):
    """Bent attacks, vibrato on the long notes, overblown upper partials."""
    t = time(length)
    hz = 440 * 2**((key-69)/12)
    vibrato = np.minimum(1., t*3) * .004 * np.sin(TAU * 5.25*t)
    pitch = hz*(1. - .034*np.exp(-58*t) + vibrato)
    phase = TAU*np.cumsum(pitch)/RATE
    wave = np.zeros_like(t)
    partials = ([1., .44, .21, .13, .11, .05] if horn else
                [.84, .51, .42, .17, .22, .086, .068, .045])
    for n, amp in enumerate(partials, start=1):
        wave += np.sin(n*phase)*amp*(1.-np.exp(-t*(38.+n*8)))
    grain = sosfilt(butter(2, [1700, 3800], fs=RATE, btype="bandpass", output="sos"),
                    rng.standard_normal(len(t)))
    env = np.minimum(1., t/.035)*np.minimum(1., (length-t)/.092)
    return (wave+grain*(.015 if horn else .055))*env*(.74+.26*np.exp(-t*5))


def orchestra():
    # Spread the melody over three lilting beats, with a slightly early
    # second beat. Low pizzicato, short inner bows and a leading violin.
    beat = 60 / 148
    room = Room(48*beat, True)
    for i, ((bass, a, b, c), melody) in enumerate(zip(CHORDS, MELODY)):
        t = 3*i*beat
        room.play("pluck", bass, 1.06, t, .62, -.34)
        room.play("chest", bass+12, .71, t, .38, .13)
        for stretch in [.89, 2.02]:
            for j, pitch in enumerate([a, b, c]):
                room.play("viola", pitch, .37, t+stretch*beat+.013*j, .4, -.43+.29*j)
        starts = [j for j, pitch in enumerate(melody) if pitch] + [6]
        for j, stop in zip(starts, starts[1:]):
            length = (stop-j)*beat*.5+.04
            room.add(solo(melody[j], length), t+j*beat*.5, .32, -.24)
            if i >= 8:
                room.play("viola", melody[j]-12, length+.13, t+j*beat*.5, .43, .32)
        if i % 2 == 0:
            room.add(jingles(), t+beat*2, .16, .33)
    room.finish("strings", .46)

    # A street brass quartet answers in four, away from the river waltz.
    beat = 60 / 102
    bars = [(38, 54, 57, (62, 66, 69, 69)), (43, 55, 59, (71, 69, 67, 0)),
            (40, 55, 59, (64, 67, 71, 74)), (45, 57, 61, (73, 69, 0, 0)),
            (35, 54, 59, (71, 74, 78, 76)), (43, 55, 59, (74, 71, 67, 0)),
            (45, 52, 57, (64, 69, 73, 69)), (38, 54, 57, (62, 0, 0, 0))]
    room = Room(32*beat, True)
    for i, (bass, a, b, melody) in enumerate(bars):
        t = 4*i*beat
        for j, k in enumerate(melody):
            when = t + j*beat
            if j % 2 == 0:
                room.add(solo(bass+7*(j//2), .58, True), when, .31, -.18)
            else:
                for v, pan in [(a, .41), (b, -.41)]:
                    room.add(solo(v, .32, True), when-.045, .22, pan)
                room.add(jingles(), when, .18, .55)
            if k:
                length = (.74 if j==0 else .47) if j==3 or melody[j+1] else 1.11
                room.add(solo(k, length, True), when, .34, .11)
    room.finish("brass", .47)


def token_sounds():
    def tap(freq, length=.3):
        t = time(length)
        modes = sum(np.sin(TAU*freq*ratio*t)*gain*np.exp(-d*t)
                    for ratio, gain, d in [(1, 1., 24), (2.7, .7, 36), (4.31, .4, 58)])
        snap = rng.standard_normal(len(t))*np.exp(-155*t)
        return (modes + .42*snap) * np.minimum(1., t*1400)

    def taps(name, notes, duration, peak):
        sound = time(duration)*0.
        for when, pitch, gain in notes:
            start = round(when*RATE)
            x = tap(pitch)
            sound[start:start+len(x)] += gain*x
        encode(name, sound, peak)

    taps("knock", [(0., 184, 1.), (.255, 169, .86)], .71, .65)
    taps("mallet", [(0., 407, .72), (.14, 534, .48), (.42, 358, 1.)], .84, .61)
    taps("trot", [(0., 314, .72), (.1, 209, .81), (.29, 272, .58), (.43, 189, .93)], .81, .62)
    phrase = Room(1.19)
    for when, pitch in [(0., 74), (.205, 78), (.38, 81), (.578, 78)]:
        phrase.add(solo(pitch, .235 if when < .5 else .49), when, .59, 0.)
    phrase.finish("fiddle", .52)
    t = time(.88)
    song = np.zeros_like(t)
    for start, length, hz, sweep in [(0, .24, 1510, 2440), (.27, .17, 1710, -1220),
                                      (.47, .28, 1320, 1980)]:
        age = np.clip(t-start, 0., length)
        phase = TAU*(hz*age+.5*sweep*age**2) + 1.26*np.sin(111*age)
        song += (np.sin(phase) + .14*np.sin(phase*2)) * np.sin(np.pi*age/length)**2
    encode("lark", song, .21)
    encode("bowl", played("bell", .89, 1.84, .44), .56)
    encode("rhythm", played("rails", 1.06, 1.47, .24), .65)
    encode("whistle", played("ferry", .855, 1.02, .22), .55)
    encode("wash", played("wake", 1.16, 1.41, .45), .62)
    encode("doorbell", played("bell", 1.17, 1., .59), .51)


def streets():
    # Four hoof pairs moving past the listener. Pitched footfalls and light
    # harness jingles retain a short gap before the music box answers.
    coach = Room(3.48)
    for j in range(7):
        advance = j/6
        gain = .47+.53*np.sin(np.pi*advance)
        for step, speed, start in [("step_stone1", 1.52, .0), ("step_stone2", 1.3, .137)]:
            coach.add(played(step, .22, speed), start+.418*j, gain, -.51+advance)
        coach.add(jingles(), .418*j+.05, .26*gain, -.51+advance)
    for i in range(4):
        coach.add(played("trot", .74, 1.04), i*.79, .49, -.44+.3*i)
    coach.finish("coach", .52)
    bus = Room(3.36)
    bus.add(played("air", 1.48, 1.18, .32), .25, .45, .24)
    bus.add(played("express", 2.85, 1.19, .83), .1, .61, -.33)
    for at in [.85, 1.19]:
        bus.add(played("chime", 1.13, 1.41), at, .42, .15)
    bus.finish("bus", .51)


if __name__ == "__main__":
    orchestra()
    token_sounds()
    streets()
