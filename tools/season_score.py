"""Score for the second letters. Python 3, NumPy, SciPy and ffmpeg.
Music and toy sounds are original synthesis. Ambiences also use CC0 field
recordings from the game. See CREDITS.md. Run from the repository root.
The character of each piece comes from the people and toys in the story.
"""
from functools import lru_cache
import subprocess

import numpy as np
from scipy.signal import butter, sosfilt

from arrange import Room, instrument
from score import RATE, ROOT, TAU, encode, jingles, time
from travel_score import solo

RNG = np.random.default_rng(241225)
# Key centre, quarter notes/minute, first and answering voice, harmony,
# and two strains. Each character is an eighth. Degrees above 9 use letters.
# A period sustains a note and a dash leaves air. Bars may be in 3 or 4.
TUNES = {
    "nairobi": (63, 108, "marimba", "steel", "16425151",
                "3.56.8.5 6.9.86.4 4.6.5.31 2..5.4.. 5.7.9.7. 8.6.5..3 4.2.7.5. 8...3..."),
    "cape": (57, 96, "pluck", "whistle", "14625151",
             "1..3.53. 4.6.8... 6..8.96. 2.46.5.. 5..7.52. 8.6.5... 2.4.7.5. 8...1..."),
    "rio": (65, 120, "lute", "marimba", "12516451",
            "35.6.5.3 4.24.6.4 5.79.75. 83.5.6.8 6.46.86. 4.68.64. 57.2.57. 8..531.."),
    "buenos": (60, 88, "reed", "piano", "61432516",
               "6..8.36. 5.31.3.. 4..6.84. 3.5.7..5 2..4.62. 5.72.5.. 8.65.31. 6...3..."),
    # Auckland. An uneven little cart, with a music-box answer.
    "cart": (62, 122, "marimba", "celesta", "1564452156142451",
             "1.35.6 5.27.. 6.531. 4..6.. 86.45. 7.2.5. 3.653. 2..5.. "
             "6.89.A 98.75. 8.531. 4..6.. 2.46.8 65.43. 7..2.7 8..-53"),
    # Wellington. Hum and four strings on a slowly swaying cable car.
    "duet": (60, 108, "hum", "steel", "1462255141162451",
             "3.5.-653 4..68... 6..3.53. 2...-2.3 4..6.86. 7.5...2. 5...-532 3....... "
             "8...6.4. 5.3..135 8..5.3.. 6..-65.3 4.6.-468 6.48.64. 7..2.5.. 3...-1.2"),
    # Sydney. The ferry answers a jaunty whistle from shore.
    "quay": (62, 115, "whistle", "marimba", "1144516514362511",
             "5.-3.5.3 8..5.-3. 4.6.-864 6...-42. 7.-2.7.5 8.5.-31. 6..3.6.. 5...-23. "
             "8.-5.89. A.6.-4.6 7..5.-3. 6.3.16.. 4..6.-42 7.5.-27. 8.53.1.. -...-35."),
    # Tokyo. Alternating mallets, quiet wheels and a reading lamp.
    "library": (62, 115, "harp", "glass", "1164342514612451",
                "3..52.1. -..235.. 6..83.5. 4...-6.. 7..53.2. 6.4.8... 9..643.. 5...-2.. "
                "8.3.5..3 6..48... A..96.8. 5...3... 4..62..4 6.8.6.4. 5.7.9..5 8...-32."),
    # Manila. Quick plucked threads against a sustained lantern light.
    "parol": (65, 134, "bandurria", "flute", "1451662514524351",
              "31.35. 68.64. 52.75. 8..35. 6.8.A. 9.8653 4.2.46 5...-5 "
              "85.38. 64.68. 97.52. 6.4.2. 4.68.6 753.2. 5.7297 8...-1"),
    # Istanbul. A phrase of three, three and two in the ferry cabin.
    "tea": (60, 104, "reed", "lute", "6243256564325616",
            "6..38.76 4..62.34 6..84.62 3...-5.. 4..24.68 7.52..35 6..38.76 5...32.. "
            "6..86.35 4.68..96 7..53..2 4..62... 5..72.35 6..86.3. 5..31.32 6...-53."),
    # Vienna. The apprentice's hand-cranked street organ.
    "press": (62, 140, "pipe", "marimba", "1541255156142151",
              "3.135. 7.52.. 4.68.6 5.31.. 246.86 5.72.. 9.75.2 3...-5 "
              "6.8A.8 7.59.7 8.53.5 6.48.. 4.62.4 5.31.3 2.75.7 8...-1"),
    # London. Acorns tipping over, then a miniature ballet.
    "boots": (60, 119, "flute", "pluck", "1451255163242451",
              "5.-13. 6.-46. 7.5.2. 3.-... 24.62. 35.72. 9.7.5. 8...-5 "
              "A.9.8. 7.5.3. 4.26.8 6...-4 2.4.6. 86.46. 7.92.5 8...-3"),
    # New York. Swung eighths, walking bass and a very small pit band.
    "puppet": (58, 128, "horn", "piano", "1625144516322511",
               "3.-5.6.5 8..6.-3. 4.6.42.4 5..7.-2. 3..58..5 6...-4.6 8.6.48.. 7..5.-25 "
               "8.A..985 6..3.-16 7.5..327 6..4.-26 4.2..468 7.-5.2.7 8..53..1 -...-123"),
    # Montréal. A fiddle jig with a little snap on the second group.
    "sled": (62, 151, "fiddle", "flute", "1141552166432451",
             "1358.5 3135.3 4686.4 5313.5 2579.7 5257.5 2464.2 3...35 "
             "68A9.8 6356.8 4864.2 3575.3 2468.9 8646.4 7257.9 8...53"),
    # Reykjavík. Hold the chords open across the fold of the book.
    "pages": (62, 84, "glass", "hum", "6241562114652451",
              "6...3. 4...2. 6.8... 5...-. 7...5. 8...6. 4.2... 3...-. "
              "5...8. 6.4.8. A...8. 9...-. 6.4... 8...6. 7.5... 8...-."),
    # Vancouver. The two banks trade a phrase over a slow brass pedal.
    "ships": (58, 91, "horn", "chest", "1451642514452651",
              "1..35. 6...4. 5..72. 3...-. 6..83. 4...6. 2.46.. 5...-. "
              "8..53. 6.48.. 6..42. 5...-. 4.6.8. A...6. 75.27. 8...-."),
    # Honolulu. A sliding upper voice over off-beat guitar and a bass duet.
    "radio": (60, 100, "steel", "hum", "1144516514622511",
              "3...5..3 8.5...35 6...4..6 8...-6.4 7.5.2... 3..5.8.. 6.3...1. 2...-2.5 "
              "8...5..3 6.8...46 A...8..6 4..2.6.. 8.6.4... 7..5.27. 8...5.3. 1...-123"),
}


SCALE = (0, 2, 4, 5, 7, 9, 11)


def degree(root, n):
    octave, offset = divmod(n-1, 7)
    return root + 12*octave + SCALE[offset]


@lru_cache(maxsize=640)
def tone(voice, midi, length):
    """Sustained instruments, struck wood and plucked double courses."""
    length = max(length, .14)
    if voice == "horn":
        return solo(midi, length, True)
    if voice == "whistle":
        t = time(length)
        pitch = 880 * 2**((midi-69)/12) * (1.-.082*np.exp(-43*t)+.005*np.sin(33*t))
        wave = np.sin(TAU*np.cumsum(pitch)/RATE)
        return wave*np.minimum(1., 23*t)*np.minimum(1., (length-t)/.08)*.72
    if voice == "fiddle":
        t = time(length)
        hz = 440 * 2**((midi-69)/12)
        phase = TAU*np.cumsum(hz*(1.+.004*np.sin(t*TAU*5.)-.018*np.exp(-48*t)))/RATE
        hair = noise(length, 2600, 6600, 11.)
        body = sum(np.sin(phase*k)/k**1.09 for k in range(1, 14))
        bow = np.minimum(1., t*42)*np.minimum(1., (length-t)/.067)
        return .47*solo(midi, length)+.49*body*bow+.16*hair
    if voice not in ("marimba", "piano", "steel", "lute", "bandurria", "hum", "flute", "pipe"):
        return instrument(midi, length, voice)
    t = time(length)
    hz = 440 * 2**((midi-69)/12)
    phase = TAU * hz * t
    if voice in ("hum", "flute", "pipe"):
        vib = .0035*np.minimum(1., t*3)*np.sin(TAU*t*5.39)
        freq = hz * (1+vib-.027*np.exp(-45*t))
        p = TAU*np.cumsum(freq)/RATE
        partials = {
            "hum": (.98, .44, .071, .022, .08, .016),
            "flute": (.88, .14, .04, .041),
            "pipe": (.88, .25, .28, .046, .15, .052),
        }[voice]
        signal = sum(v*np.sin((j+1)*p) for j, v in enumerate(partials))
        if voice == "flute":
            signal += .017*RNG.standard_normal(len(t))*np.exp(-13*t)
        if voice == "hum":
            signal += .31*np.sin(p*.998)+.16*np.sin(p*2.005)
        if voice == "pipe":
            signal += .12*np.sin(.5*p)+.115*np.sin(p*1.006)
        start = {"flute": .048, "hum": .084, "pipe": .026}[voice]
        env = (1.-np.exp(-t*3/start))*(.84+.16*np.cos(t*4))
        tail = .12
    elif voice == "marimba":
        signal = np.sin(phase)+.43*np.sin(phase*4.07)*np.exp(-17*t)
        signal += .15*np.sin(phase*9.99)*np.exp(-51*t)
        env = np.minimum(t*440, 1.) * np.exp(-6.3*t)
        tail = .09
    else:
        decay = {"piano": 1.2, "steel": 1.55, "lute": 3.75, "bandurria": 4.1}[voice]
        detune = {"piano": 1.0014, "steel": 1.003, "lute": .997, "bandurria": 1.005}[voice]
        if voice == "steel":
            # Portamento to the fret, followed by a loose vibrato.
            pitch = hz*(1.-.082*np.exp(-18*t)+.005*np.sin(TAU*t*5.1)*np.minimum(t*3., 1.))
            phase = TAU*np.cumsum(pitch)/RATE
        signal = np.zeros_like(t)
        for j in range(1, 9):
            p = phase*j*(1. + .00015*j*j)
            signal += (.73*np.sin(p)+.34*np.sin(detune*p))*np.exp(-1.83*(j-1)*t)/j**1.31
        env = np.minimum(t*240., 1.)*np.exp(-decay*t)
        tail = .125
    return signal * env * np.minimum(1., (length-t)/min(.43*length, tail))


def noise(duration, lo, hi, decay):
    t = time(duration)
    b = butter(2, [lo, hi], btype="bandpass", fs=RATE, output="sos")
    samples = sosfilt(b, RNG.standard_normal(len(t)))
    return samples * np.exp(-t*decay)*np.minimum(t*245., 1.)*np.minimum(1., (duration-t)/.02)


def miniature(name, tune):
    root, bpm, voice, second, bassline, written = tune
    bars = written.split()
    count = len(bars[0])
    if name in ("nairobi", "cape", "rio", "buenos"):
        bars += bars[4:7] + bars[:5]
        bassline += bassline[4:7] + bassline[:5]
    assert len(bars) == len(bassline) == 16 and all(len(b) == count for b in bars)
    unit = 30. / bpm
    room = Room(16 * count * unit, True)
    swing = .28 if name == "puppet" else 0.
    brush = noise(.32, 3300, 10700, 15)
    ring = jingles()
    for n, (bar, digit) in enumerate(zip(bars, bassline)):
        chord = int(digit)
        time0 = n * count * unit
        bass = degree(root-24, chord)
        if bass < 35:
            bass += 12
        mid = [degree(root-12, chord+k) for k in (0, 2, 4)]
        mid = sorted(p+12 if p < root-6 else p for p in mid)
        # Upper voices exchange phrases on the second strain, with room
        # for the original melody in the last two bars.
        answer = (8 <= n < 14) or (name in ("duet", "ships", "puppet") and n%4 == 3)
        part = second if answer else voice

        def hit(colour, pitch, offset, sustain, gain, pan=0.):
            when = time0 + unit * (offset + (swing if offset % 2 == 1 else 0.))
            room.add(tone(colour, pitch, round(unit*sustain, 4)), when, gain, pan)

        def chord_at(what, offset, gain, length=1.6, spread=.04):
            for j, key in enumerate(mid):
                hit(what, key, offset+j*spread, length, gain, .22*(j-1))

        sustain = name in ("ships", "pages", "tea")
        hit("chest" if sustain else "pluck", bass, 0, 5.8 if sustain else 3.8, .48, -.07)
        if name == "cart":
            for j in (1, 2, 4, 5):
                hit("pluck", mid[j%3], j, 2, .28, .32)
            hit("marimba", bass+7, 3, 2, .48)
            chord_at("viola", 0, .158, 6)
        elif name in ("duet", "radio"):
            for j in ([0, 3., 4.97, 7.] if name == "duet" else [1, 3, 5, 7]):
                chord_at("lute", j, .23 if j == 3 else .16, 2., .047)
                room.add(brush, time0+unit*j, .071, .43)
            hit("pluck", bass+7, 4, 3.8, .46)
            if name == "radio":
                hit("harp", mid[1]+12, 6, 3.8, .22, .33)
        elif name == "quay":
            # Three soft wakes under the whistle, then a low ferry horn.
            hit("pluck", bass+7, 4, 3.8, .44)
            chord_at("harp", 1., .26, 2.1)
            chord_at("harp", 4., .22, 2.5)
            hit("horn", mid[1], 6, 1.82, .242, -.34)
            for j in (0,3,6):
                room.add(brush, time0+j*unit, .106, .35)
        elif name == "puppet":
            for j in range(1, 4):
                index = [0, 1, 2, 1]
                hit("pluck", mid[index[j]]-12, j*2, 2.5, .44)
            for j in (1., 4., 7.):
                chord_at("piano", j, .174, 1.9)
            for j in (2, 6):
                room.add(brush, time0+j*unit, .23, .35)
        elif name == "library":
            for j in range(1, 8, 2):
                hit("marimba", mid[(j//2)%3], j, 2., .32, .38)
            if n%2 == 0:
                hit("glass", mid[1]+12, 4.01, 4.9, .114, -.51)
            chord_at("viola", 0, .139, 7.9)
        elif name == "parol":
            for j in range(6):
                hit("lute", mid[(0, 2, 1, 0, 1, 2)[j]], j, 2.6, .255, .34)
            hit("pluck", bass+7, 3, 3., .44)
            chord_at("viola", 0, .148, 6)
        elif name == "tea":
            for j in (0, 3, 6):
                hit("lute", mid[0 if j == 0 else 2], j, 2.9, .43, -.36)
                hit("lute", mid[1], j+1, 2.7, .3, .38)
                room.add(brush, time0+j*unit, .119, .38)
        elif name in ("press", "boots"):
            for j in [1.87, 4.02]:
                chord_at("pipe" if name == "press" else "pluck", j, .163, 1.26)
            if name == "boots":
                hit("chest", mid[0], 0, 2., .26, .16)
            else:
                hit("marimba", bass+12, 3, 1.9, .46)
        elif name == "sled":
            hit("pluck", bass+7, 3, 2.5, .59)
            for j in (.98, 4.02):
                chord_at("lute", j, .23, 1.93, .034)
                room.add(brush, time0+j*unit, .15, .22)
        elif name in ("ships", "pages"):
            chord_at("viola", 0, .16, 6.9, .23)
            hit("harp", mid[2], 3, 3.7, .315, .4)
            if name == "pages":
                hit("celesta", mid[0]+12, 5, 3.6, .139, .42)
            else:
                hit("horn", mid[1], 4, 2, .145, .38)
        starts = [j for j, ch in enumerate(bar) if ch != "."] + [count]
        for j, stop in zip(starts, starts[1:]):
            if bar[j] == "-":
                continue
            pitch = degree(root, int(bar[j], 16))
            span = stop-j+swing*((stop%2)-(j%2))
            duration = span+.18 if part in ("hum", "horn", "flute", "fiddle", "chest", "whistle") else span+1.
            if part == "pipe":
                duration = span*.93
            gain = .398 if part in ("horn", "fiddle", "pipe", "glass", "hum") else .514
            gain *= 1. if j == 0 else .88
            if part == "bandurria" and span > 1.5:
                for k in range(int(span*2)):
                    hit(part, pitch, j+k*.5+.036*(k%2), 1.35, gain*(.8-.25*(k%2)), -.18 + k%2*.22)
            else:
                hit(part, pitch, j, duration, gain, .16 if answer else -.16)
            if answer and (name in ("parol", "cart", "library", "radio") or (j == 0 and n%2)):
                hit(voice, pitch-12, duration*.03+j, duration, .157, -.39)
        if n%4 == 3 or (name in ("cart", "sled", "press") and n%2 == 0):
            room.add(ring, time0+unit*(count-2), .133, .43)
    room.finish("tune_"+name, .485)


def humming(pitch, duration, part):
    # A toy choir, synthesized entirely here. Tilt the harmonic spectrum
    # through nasal and rounded vowel resonances as each note opens.
    t = time(duration)
    opened = 1-np.exp(-9*t)
    flutter = .009*np.sin(TAU*t*(5.12+.095*part)+.37*part)
    freq = 440*2**((pitch-69)/12)
    f = freq*(1+flutter*opened-.069*np.exp(-24*t)+.002*(part-2))
    phase = TAU*np.cumsum(f)/RATE
    vowel = np.zeros_like(t)
    for n in range(1, min(39, int(10800/freq))):
        harmonic = n*f
        s = .085 + .87*np.exp(-((harmonic-315)/146)**2)
        s += opened*(1.22*np.exp(-((harmonic-605-15*part)/101)**2)
                     +.83*np.exp(-((harmonic-1090+12*part)/127)**2)
                     +.34*np.exp(-((harmonic-2590)/231)**2))
        vowel += s*np.sin(n*phase+.131*n)/n**.62
    air = noise(duration, 850, 3700, 3.)
    return (vowel+.034*air)*np.minimum(1., t/.045)*np.minimum(1., (duration-t)/.11)


def toys():
    RNG.bit_generator.state = np.random.default_rng(224121).bit_generator.state
    # One unambiguous short knock. Runtime schedules each tap separately.
    t = time(.15)
    tap = sum(np.sin(TAU*t*f)*np.exp(-t*k)*v for f, k, v in
              [(293, 37, .95), (821, 59, .57), (1301, 53, .41), (2081, 75, .23)])
    tap += noise(.15, 760, 6500, 108)
    encode("post_tap", tap*np.minimum(1, 740*t)*np.minimum(1., (.15-t)/.03), .62)
    paper = noise(.53, 740, 10900, 2.8)
    t = time(.53)
    rustle = (.44+.38*np.sin(34*t+.71*np.sin(73*t)))*np.sin(t*np.pi/.53)
    encode("post_paper", paper*rustle, .49)
    t = time(1.13)
    spoon = sum(np.sin(TAU*t*f)*np.exp(-t*k)*v for f, k, v in
                [(785, 4., .85), (1399, 6., .51), (2123, 11., .33), (3825, 22., .27)])
    encode("post_glass", spoon*np.minimum(t*540., 1.)*np.minimum(1., (1.13-t)/.17), .41)
    encode("post_cello", tone("chest", 45, 1.65), .48)
    # Separate recordings on Tui's musical toy. Both start on the same
    # beat, so the player can decide which one leads the final duet.
    for name in ("hum", "strum", "choir"):
        music = np.zeros(round(2.28*RATE))
        for i, key in enumerate([64, 67, 69, 67]):
            start = i*.42
            if name == "strum":
                pitches = [[67,60,64,69], [67,60,64,72], [69,60,65,69], [67,60,64,67]][i]
            elif name == "choir":
                pitches = [key, [60,64,65,64][i], [55,60,60,60][i], key-12, key]
            else:
                pitches = [key]
            for n, pitch in enumerate(pitches):
                offset = round((start+n*.016)*RATE)
                if name == "strum":
                    part = tone("lute", pitch, .68)
                else:
                    part = humming(pitch, .485 if i<3 else .9, n)
                music[offset:offset+len(part)] += part*(.67 if n else 1.)
        encode("post_"+name, music, .51)


def background():
    """Quiet indoor and garden textures. Keep musical pitches on the music
    bus and distinct taps on the effects bus so they can be muted separately.
    """
    RNG.bit_generator.state = np.random.default_rng(241014).bit_generator.state
    length = 27
    t = time(length)

    @lru_cache(maxsize=8)
    def source(name, size, low, high):
        raw = subprocess.check_output(["ffmpeg", "-v", "error", "-i", ROOT/(name+".ogg"),
                                       "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"])
        s = np.frombuffer(raw, dtype="<f4")[:int(size*RATE)]
        wave = sosfilt(butter(2, [low, high], fs=RATE, btype="bandpass", output="sos"), s)
        fades = np.minimum(1., np.arange(len(s)) / min(len(s)*.35, RATE*1.2))
        return wave*fades*fades[::-1]/np.max(abs(wave))

    def add(buf, fragment, gain, when):
        start = int(when*RATE)
        buf[(np.arange(len(fragment))+start) % len(buf)] += fragment*gain

    # Low fire and a handful of irregular crackles. Give the pages space.
    for key in ("hearth", "works", "garden", "hall"):
        bed = np.zeros_like(t)
        breeze = source("wind", 7, 75, 1140)
        for j in range(5):
            add(bed, breeze, .057 if key in ("hall", "works") else .134, 5.4*j)
        if key == "hearth":
            bed += noise(length, 115, 660, 0.)*.086
            for _ in range(312):
                shot = noise(.071, 320, RNG.uniform(2400,7900), RNG.uniform(65,174))
                add(bed, shot, RNG.uniform(.004,.088), RNG.uniform(0,length))
        elif key == "works":
            hum = source("motor", 6., 240, 920)
            for j in range(6):
                add(bed, hum, .168, 4.5*j)
            for start in [1.1, 13.5, 21.3]:
                add(bed, source("crank", 2.7, 690, 2230), .048, start)
        elif key == "garden":
            # Brief designed bird calls, with a different distance on each.
            for start in (1., 7.9, 19.41):
                for j in range(3):
                    v = time(.29)
                    f = 1450. + 290*j + 568*np.sin(14*v+.73*j)
                    call = np.sin(TAU*np.cumsum(f)/RATE)*np.sin(v*np.pi/.29)**3
                    add(bed, call, .052-.011*j, start+j*.349)
        else:
            for start in (0., 8.7, 18.5):
                add(bed, source("street", 10, 140, 900), .158, start)
            for _ in range(20):
                add(bed, noise(.57, 490, 1690, 5.), .059, RNG.uniform(0,length))
        encode("post_"+key, bed, .284)


if __name__ == "__main__":
    for label, score in TUNES.items():
        miniature(label, score)
    toys()
    background()
