"""Compose the first-tour score using the game's synthesized instruments.

Each tune has two eight-bar strains, contrasting accompaniment, a developed
return and a cadence that loops into the opening. No samples are imported.
Run from the project root with the normal local score dependencies.
"""
from dataclasses import dataclass
from pathlib import Path
import argparse

from arrange import Room
from score import jingles
from season_score import degree, tone


@dataclass(frozen=True)
class Tune:
    root: int
    bpm: int
    meter: int
    lead: str
    reply: str
    texture: str
    harmony: tuple
    first: str
    bridge: str


# Harmony is written as degrees. A plus on the dominant adds a seventh.
# A period holds the previous eighth and a dash leaves a rest.
PIECES = {
    "first_street": Tune(
        62, 114, 4, "piano", "celesta", "swing", (1, 6, 2, 5, 3, 6, 2, 5, 4, 4, 1, 6, 2, 5, 5, 1),
        "1-356-53 6..86-53 24.6-864 5-725..- 3..58-53 6-83A.86 4.264.23 5.789.5-",
        "68.A.8.6 4.68.64. 5.3.1.35 6.8.A..8 4-62.46. 5.79.75. 2.4.7.5. 8..531..",
    ),
    "first_tasman": Tune(
        62, 94, 4, "viola", "celesta", "bowed", (1, 3, 6, 4, 2, 6, 4, 5, 6, 4, 1, 5, 2, 4, 5, 1),
        "1..35.6. 5..3.2.. 6...85.3 4..6.8.. 2...4..6 6.8.A.8. 4...62.4 5...7...",
        "6.89.A.. 8..64... 5..3.5.. 7...2.5. 4..6.8.. 9..8.6.. 5..7.9.7 8...3...",
    ),
    "first_north": Tune(
        58, 102, 3, "fiddle", "flute", "bowed", (6, 4, 1, 5, 6, 2, 4, 5, 4, 1, 6, 3, 2, 4, 5, 1),
        "6.83.5 4..68. 5.3.15 7..2.5 6.8.9A 9.64.2 4.68.6 5..7..",
        "8..A.8 5.3.1. 6..83. 5.7.9. 4.6.84 6.4.62 5..27. 8...3.",
    ),
    "first_south": Tune(
        65, 104, 4, "lute", "marimba", "syncopated", (1, 4, 3, 6, 2, 4, 5, 5, 6, 3, 4, 1, 2, 4, 5, 1),
        "3.56-853 4-68.643 5.3.5-79 8-6A.8.6 2.4-68.4 4.6.8.64 5-79.2.5 7.5...3-",
        "6-8A.B.A 9.75.7.9 8.64-686 5..31.35 4.628.64 6-84.6.2 5.7.97.5 8..5.13.",
    ),
    "first_ice": Tune(
        60, 84, 4, "glass", "hum", "hushed", (1, 6, 4, 1, 2, 6, 4, 5, 6, 4, 1, 3, 2, 4, 5, 1),
        "1...3.5. 6...85.. 4...6.8. 5....... 2...4.6. 6..8.... 4...6... 5..7....",
        "6...8.9. 8...6.4. 5...3... 7...5... 4...6.8. A...8.6. 5...7... 8...3...",
    ),
    "first_parcels": Tune(
        60, 112, 4, "marimba", "pluck", "pizzicato", (1, 5, 6, 4, 2, 6, 4, 5, 4, 3, 2, 5, 6, 4, 5, 1),
        "135-3.5. 2-57.52. 6.83-6.8 4.68.6.4 2.46-842 6.8A.86. 4.64.2.4 5.72.57.",
        "4-68.A.8 5.7.9.75 4.6.8.64 7.5.2.75 6-83.5.6 4.8.6.42 5.27.975 8..31.3.",
    ),
    "first_home": Tune(
        62, 98, 4, "piano", "harp", "hushed", (1, 5, 6, 3, 4, 5, 2, 5, 6, 4, 1, 3, 2, 4, 5, 1),
        "1.358.9. 8..5.27. 6.83.5.3 6.....5. 4.683.5. 7..5.2.. 6.78.2.4 5.......",
        "A..9.8.6 8..6.4.. 8.35.1.. 7..5.7.. 4.6.8..9 8.6.4..2 5..7.9.7 8...3...",
    ),
}


def compose(name, tune, palette=None):
    first, bridge = tune.first.split(), tune.bridge.split()
    bars = first + bridge + first + bridge
    harmony = tune.harmony + tune.harmony
    assert len(bars) == len(harmony) and all(len(bar) == tune.meter * 2 for bar in bars)
    beat = 60. / tune.bpm
    room = Room(len(bars) * tune.meter * beat, loop=True)
    slow = tune.texture in ("bowed", "hushed")
    swing = .157 if tune.texture == "swing" else 0.
    bell = jingles()
    take = 0

    def play(voice, pitch, length, when, gain, pan, *, ensemble=False, lead=False):
        nonlocal take
        take += 1
        if palette:
            timing = max(0., when + .004*((take*13)%7-3))
            phrasing = 1. + .031*((take*5)%7-3)
            palette.play(room, voice, pitch, length, timing, gain*phrasing, pan,
                         take, ensemble=ensemble)
        elif lead:
            room.add(tone(voice, pitch, length), when, gain, pan)
        else:
            room.play(voice, pitch, length, when, gain, pan)

    for i, (phrase, chord) in enumerate(zip(bars, harmony)):
        start = i * tune.meter * beat
        section = i // 8
        size = tune.meter * beat
        parts = [degree(tune.root - 12, chord + d) for d in (0, 2, 4)]
        root = parts[0] - 12
        if slow:
            play("chest", root, size * .91, start, .58, -.1)
            for part, pan in zip(parts, (-.4, .09, .38)):
                play("viola", part, size * 1.13, start, .30 if section in (1, 2) else .24, pan, ensemble=True)
        else:
            # Warm double bass and gently brushed bells. Accents move between
            # phrases, and the last two bars leave room for the answer.
            for n in (0, 2):
                play("bass", root + (7 if n and section % 2 else 0),
                          beat * .79, start + beat*n, .53, -.18)
            for n in ((.5, 1.5, 2.5, 3.25) if tune.texture == "syncopated" else (1, 2.5, 3)):
                if n >= tune.meter or (i % 8 == 7 and n > 2):
                    continue
                for j, pitch in enumerate(parts):
                    play("pluck", pitch + (12 if j == 0 else 0),
                              beat*.66, start + beat*n + .017*j, .23, -.41+.38*j)
            if i % 8 != 7 and palette:
                palette.percussion(room, "bells", start + beat * (1.53 if section % 2 else .53),
                                    .051, .32, i)
                if i % 2 or tune.texture == "swing":
                    palette.percussion(room, "shaker", start + beat * 2.56, .038, -.31, i)
            elif i % 8 != 7:
                room.add(bell, start + beat * (.5 if section % 2 else 1.5), .065, .34)
                room.add(bell, start + beat * 2.5, .048, -.31)
        lead, answer = (tune.reply, tune.lead) if section == 2 else (tune.lead, tune.reply)
        for j, note in enumerate(phrase):
            if note in "-.":
                continue
            end = j + 1
            while end < len(phrase) and phrase[end] == ".":
                end += 1
            at = start + (j/2 + (swing if j % 2 else 0)) * beat
            length = (end - j) * beat / 2
            pitch = degree(tune.root, int(note, 16))
            if palette and name == "first_tasman" and section == 2:
                # The returning theme keeps its shape without sounding like
                # a sequence of landing calls. The bells only colour a turn.
                colour = "flute" if i % 4 < 3 else "harp"
                play(colour, pitch, length + .2, at, .53, .16, lead=True)
                if j == 0 and i % 4 == 0:
                    play("glock", pitch + 12, .71, at + .023, .20, -.29)
            else:
                play(lead, pitch, length + (.2 if slow else .10), at, .64, .19, lead=True)
            if section == 1 and j % 2 == 0:
                colour = "flute" if palette and slow and j in (2, 6) else answer
                play(colour, pitch - (0 if colour == "flute" and palette else 12),
                     length*.84 + .14, at + .03, .25, -.38, lead=True)
            if section == 3 and j == 0 and i % 2 == 0:
                if name == "first_home":
                    play("viola", pitch - 12, 1.37, at+.035, .24, -.26, ensemble=True)
                else:
                    room.play("celesta", pitch + 12, .75, at, .18, -.27)
        if i % 4 == 3:
            for j, pitch in enumerate(parts[1:] + parts[:1]):
                play("harp", pitch + 12, 1.16, start + size - .82 + .17*j, .23, -.47+.33*j)
    room.finish(name, .53)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--instruments", type=Path, help="directory with the pinned WAVs; omit for synth")
    parser.add_argument("--only", choices=PIECES)
    args = parser.parse_args()
    palette = None
    if args.instruments:
        from score_players import Palette
        palette = Palette(args.instruments, Path(__file__).with_name("instrument_sources.json"))
    for title, piece in PIECES.items():
        if args.only and args.only != title:
            continue
        compose(title, piece, palette)
        print(f"{title}: {32*piece.meter*60/piece.bpm:.2f} seconds", flush=True)
    if palette:
        print("Recorded instruments used:", ", ".join(sorted(palette.used)))
