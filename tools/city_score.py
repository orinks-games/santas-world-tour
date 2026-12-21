"""Short performances and moving parts for the city adventures.

All music, choral vowels, mechanical and animal sounds produced here
are original synthesis. The game layers the existing credited recordings
itself. Run with the same tools as season_score.py. No external service.
"""
import numpy as np

from arrange import Room
from score import RATE, TAU, encode, jingles, time
from season_score import degree, humming, noise, tone

# Each pair of city outcomes has its own short cadence. The objects and
# people in front of it change with the player's decisions. Sydney trades
# an entire verse, so that city has two different arrangements below.
# Root, tempo, lead, answering voice, bass degrees, eighth-note score.
PIECES = {
    "picnic": (60, 128, "steel", "marimba", "1451",
               "3.56-5 4.68-6 5.72.7 8....."),
    "kite": (62, 113, "flute", "glass", "1651",
             "1-3.5.8. A..98.6. 5-27-972 3...1..."),
    "gloves": (62, 122, "marimba", "celesta", "14651",
               "13-53. 46-86. 68-A96 5.27.2 1....."),
    "supper": (65, 131, "bandurria", "lute", "16251",
               "531.53 86-369 64.296 5.72.7 8....."),
    "arcade": (60, 115, "lute", "reed", "62456",
               "6..89753 469.6.2. 48.64.32 5.7.9572 3.6....."),
    "sieve": (62, 142, "fiddle", "pipe", "145251",
              "3.53.1 4.68.6 7.52.5 4.6986 5..2.7 8....."),
    "sill": (60, 91, "glass", "hum", "1451",
             "3.5.8. 6.8.4. 5.279. 8....."),
    "rooftop": (58, 142, "piano", "horn", "16251",
                "3..535.1 6.3.8..6 4.24-692 5..72..7 8......."),
    "rink": (64, 122, "harp", "fiddle", "14651",
             "3.56.5 486.46 8.6986 752.57 8....."),
    "flotilla": (58, 100, "horn", "flute", "1451",
                 "5.31.3 4.68.4 2.75.7 8....."),
    "lei": (60, 99, "steel", "hum", "1251",
            "5..31.3. 4..62..4 7.5.29.7 8......."),
}


def cadence(name, piece):
    root, tempo, first, answer, chords, melody = piece
    unit = 30 / tempo
    bars = melody.split()
    width = len(bars[0])
    assert len(chords) == len(bars) and all(len(bar) == width for bar in bars)
    r = Room(unit * width * len(chords) + .93)
    for k, (bar, ch) in enumerate(zip(bars, chords)):
        start = k * unit * width
        base = int(ch)
        final = k == len(bars)-1
        # Light off-beats, different walking and triple bass patterns.
        bass = degree(root-12, base)
        r.add(tone("chest", bass, unit * (width if final else 3.2)), start, .21, .09)
        r.add(tone("pluck", bass, .76), start, .31, -.08)
        if not final and width == 8:
            r.add(tone("pluck", bass+7, .6), start+4*unit, .28, -.12)
        for beat in range(1, width//2):
            if final and beat > 1:
                break
            for v in [2, 4]:
                pitch = degree(root, base+v)
                r.add(tone("piano" if name == "rooftop" else "harp", pitch-12, .66),
                      start+unit*(2*beat + (v-2)*.039), .13, -.36 if v == 2 else .29)
            if beat == 2:
                r.add(jingles(), start+unit*3.96, .036, .31)
        i = 0
        voice = answer if (k == 1 or k == len(bars)-2) else first
        while i < len(bar):
            j = i+1
            while j < len(bar) and bar[j] == ".":
                j += 1
            if bar[i] != "-":
                n = int(bar[i], 16)
                pitch = degree(root, n)
                swing = .29 if i%2 and name == "rooftop" else 0.
                onset = start + (i+swing)*unit
                length = unit * (j-i-.02-swing)
                if voice in ("marimba", "bandurria", "glass", "lute", "harp", "celesta", "piano"):
                    length += .41
                negative = voice in ("horn", "hum")
                amp = .25 if voice in ("fiddle", "reed", "hum") else .31
                r.add(tone(voice, pitch-12 if negative else pitch, length),
                      onset, amp, -.21 if voice == first else .21)
                if final and i == 0:
                    for p, off, side in [(pitch, .02, .2), (degree(root, base+9), .15, -.26)]:
                        r.add(tone("celesta", p, 1.6), onset + off, .143, side)
            i = j
    r.finish("reply_" + name, .51)


def choir(quay):
    """One singer and the waiting chorus, or a call and response across water."""
    r = Room(9.1 if quay else 8.2)
    def sing(notes, start, duration, gain, pan):
        for n, pitch in enumerate(notes):
            for voice, offset in enumerate((-.057, .073)):
                part = 2*n+voice
                r.add(humming(pitch, duration, part), start+.013*part, gain,
                      pan + offset + .073*n)

    if quay:
        # This is the low, high, low phrase assembled in the puzzle.
        # The two hoots in the game fall in the rest between lines.
        for i, pitch in enumerate((50, 57, 50)):
            sing([pitch, pitch+12], .08+i*.53, .492, .118, -.34)
        for notes, when in [([57, 62, 66], 2.85), ([55, 59, 67], 3.53),
                            ([54, 62, 69], 4.24), ([52, 61, 67], 5.14),
                            ([57, 61, 64], 5.78), ([50, 57, 66], 6.43)]:
            sing(notes, when, 1.77 if when > 6 else .77, .107, .22)
        for n, pitch in enumerate([62, 67, 66, 64, 61, 62]):
            sing([pitch], 2.96+n*.694, 1.58 if n == 5 else .71, .087, -.32)
        start = 3.04
    else:
        # The solo is sustained as different parts join it from above.
        sing([50], .06, 2.94, .205, -.09)
        for j, p in enumerate([57, 62, 66]):
            sing([p], .82+.58*j, 2.27-.58*j, .127, -.32+.29*j)
        for j, chord in enumerate([[55, 59, 67], [54, 57, 66], [52, 61, 64], [50, 57, 62]]):
            sing(chord, 3.11+.87*j, 1.78 if j == 3 else .94, .134, -.16)
        start = 1.35
    for i, pitch in enumerate([62, 69, 74, 71, 69, 64, 69, 62]):
        r.add(tone("harp", pitch, .9), start+.48*i, .11, -.26)
    for j, pitch in enumerate([74, 78, 81]):
        r.add(tone("glass", pitch, 1.68), 5.81+.15*j+(.65 if quay else 0), .084, .25)
    r.finish("reply_quay" if quay else "reply_june", .54)


def wick():
    """The lobby fitting and a toy clockwork answer from the cellar."""
    room = Room(7.75)
    for p, when in [(76, 0), (83, .29), (81, .72),
                                  (79, 1.06), (74, 1.68), (76, 2.19)]:
        room.add(tone("glass", p, 1.67), when, .19, -.21)
        room.add(tone("harp", p-12, 1.03), when+.36, .17, .24)
        room.add(tone("celesta", p+12, .87), when+.47, .055, .29)
    for p, when in [(48, .01), (55, 1.59), (53, 2.95), (55, 4.23), (48, 5.38)]:
        room.add(tone("chest", p, 1.87), when, .132, -.09)
        room.add(tone("harp", p+7, 1.8), when+.15, .117, .09)
    for i, p in enumerate([69, 72, 76, 77, 79, 74, 71, 67, 72]):
        when = 2.96+i*.303
        room.add(tone("celesta", p, 1.63), when, .141, -.13)
        room.add(tone("harp", p-12, 1.41), when+.116, .108, .16)
    room.finish("reply_wicket", .48)


def effect(name, duration, layers, peak=.42):
    y = np.zeros_like(time(duration))
    for start, sample, gain in layers:
        i = round(start * RATE)
        n = min(len(sample), len(y)-i)
        if n > 0:
            y[i:i+n] += gain * sample[:n]
    y *= np.minimum(1., (duration-time(duration))/.081)
    encode(name, np.tanh(y), peak)


def rasp():
    """A turning drum. Pawl, ratchet and rope, then the brake bites."""
    taps = []
    for j, at in enumerate([.01, .161, .277, .368, .45, .53, .615, .71, .836, 1., 1.19]):
        t = time(.114)
        tooth = np.minimum(1., t*1400)*np.exp(-47*t)
        click = .76*noise(.114, 730, 6300, 63)
        for p in (402, 740, 1280, 1890):
            click += .192*np.sin(TAU*p*t*(1+.013*(j%3))) * tooth
        taps.append((at, click, .88 if j%3 else 1.21))
    for at, length, root in [(.11, .41, 287), (.57, .51, 336)]:
        t = time(length)
        u = t/length
        freq = root*(1+.25*np.sin(np.pi*u)+.067*np.sin(92*t)+.012*np.sin(674*t))
        phase = TAU*np.cumsum(freq)/RATE
        stick = (.61+.39*np.sin(phase*.071)) * np.sin(np.pi*u)**.5
        squeak = (np.sin(phase)+.48*np.sin(2.07*phase)+.34*np.sin(3.21*phase))*stick
        taps.extend([(at, squeak, .169), (at, noise(length, 280, 2900, 1.33), .163)])
    taps.append((1.24, noise(.3,174,570,22),.62))
    effect("quay_winch", 1.67, taps, .57)


def taproom():
    """An open door, two wordless, overlapping opinions and a chair."""
    rng = np.random.default_rng(122425)
    phrases = []
    for speaker, start, root, line in [
        (0, .08, 110, [1., .84, 1.11, 1.51, .93]),
        (1, .41, 182, [1.02, 1.19, 1.33, 1.07, .92, 1.13]),
        (0, 1.11, 120, [1.06, 1.27, .86]),
        (2, .37, 124, [.9, .87, .94, .96, .88, 1.03, 1.1]),
    ]:
        when = start
        for j, p in enumerate(line):
            length = rng.uniform(.135,.23)
            t = time(length)
            f = root*p*(.94+.123*np.sin(t/length*np.pi)+.009*np.sin(t*108))
            a = TAU*np.cumsum(f)/RATE
            # Move a vowel between two formants. No words or voice samples.
            y = np.zeros_like(t)
            for k in range(1, 17):
                hz = k*p*root
                g = .09+1.1*np.exp(-((hz-430-100*(j%3))/191)**2)
                g += .55*np.exp(-((hz-1420+226*(j%2))/208)**2)
                y += g*np.sin(a*k+k*.25)/k**.61
            y += .13*noise(length, 760, 3150, 8)
            phrases.append((when,y*np.sin(t*np.pi/length)**.65,.26 if speaker<2 else .12))
            when += length*.841
    for j in range(15):
        phrases.append((.1+j*.108, noise(.234, 120, 730, 3.6), .253))
    effect("quay_room", 1.995, phrases, .41)


def small_sounds():
    # Uneven trills and two quiet breaths. A single periodic tone sounds
    # too much like an idling engine on speakers with little bass.
    t = time(2.24)
    p = TAU*np.cumsum(25.4+1.9*np.sin(t*5.3)+.4*np.sin(63*t))/RATE
    breath = .53-.47*np.cos(t*5.68)
    pulse = (np.maximum(0.,np.cos(p))**5+.39*np.maximum(0.,np.cos(p+2.7))**8)
    fur = noise(2.24, 110, 870, .05)
    purr = (pulse*(fur+.11*np.sin(5*p))+.077*fur)*breath
    effect("city_purr",2.29,[(0,purr,.88)],.48)

    # A board flexes under a step. Uneven wood fibres slip in succession.
    rng = np.random.default_rng(4153)
    wood=[]
    for i in range(29):
        t=time(.073)
        freq=565+75*np.sin(i*.15)+rng.normal(0,44)
        phase=TAU*t*freq
        y=(np.sin(phase)+.32*np.sin(phase*2.19)+.15*np.sin(phase*3.57))
        y*=np.exp(-69*t)*np.minimum(1.,t*900.)
        wood.append((.026+i**1.23*.0104+rng.uniform(0,.006),y,.093+.031*np.sin(i)))
    wood.append((.07,noise(.52,104,910,4.2),.125))
    wood.append((.32,noise(.36,742,1690,5.),.067))
    effect("attic_step",.78,wood,.265)

    t=time(1.18)
    edge=np.sin(t*np.pi/1.18)**.76
    dust=noise(1.18,2370,7810,.19)+.74*noise(1.18,462,1610,.22)
    skate=edge*(dust+.143*np.sin(TAU*(618*t+71*t**2)))
    effect("rink_glide",1.25,[(0,skate,.55)],.44)


if __name__ == "__main__":
    for key, song in PIECES.items():
        cadence(key, song)
    for shore in (False, True):
        choir(shore)
    wick()
    rasp()
    taproom()
    small_sounds()
