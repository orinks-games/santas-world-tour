"""Render the six game layers from independent public recordings.

Place the files named in SOURCES in a local directory and pass its path.
The source pages and attribution are in CREDITS.md. FFmpeg, NumPy and SciPy
are required. Freesound inputs are the uploader pages' official HQ previews.
"""
import argparse
from hashlib import sha256
from pathlib import Path
import subprocess

import numpy as np

from field import band, cut
from score import encode, RATE

SOURCES = {
    "bike.mp3": "e331fcb3bd3d70596ba29cb9067d1977f2121430501d074055971be9399c9706",
    "pull.mp3": "93d56efbd1efdc7d2808aeeabe07bf68d0adff8881178c8003600fa3548ae777",
    "coast.mp3": "f897c4b8071e88fd833a3de8926a63735241867879da213ec6a108be14574dc6",
    "jet.mp3": "b84231709ef789fced8dc70a52b17932cace44ba43928275b550205500d4492e",
    "peal.oga": "3806b261ef18613f4be2e69c35973c1224421384fc7e5435699d67dc1a3ab60a",
    "cicadas.ogg": "f30fbcf00a38ebd3180fa20ef07956ab98f1a5489ce79a42daf78b4c1820d80c",
}


def read_source(folder, name):
    path = folder / name
    if sha256(path.read_bytes()).hexdigest() != SOURCES[name]:
        raise ValueError(f"Unexpected recording: {path}")
    data = subprocess.check_output([
        "ffmpeg", "-v", "error", "-nostdin", "-i", str(path),
        "-ar", str(RATE), "-ac", "1", "-f", "f32le", "-",
    ])
    return np.frombuffer(data, dtype="<f4")


def render(folder):
    sources = {Path(name).stem: read_source(folder, name) for name in SOURCES}
    idle = band(sources["bike"][round(6.1 * RATE):round(11.2 * RATE)], 40, 2800)
    overlap = round(0.36 * RATE)
    phase = np.linspace(0, np.pi / 2, overlap)
    join = np.cos(phase) * idle[-overlap:] + np.sin(phase) * idle[:overlap]
    encode("bike", np.concatenate([join, idle[overlap:-overlap]]), .75)
    cut("pull", sources["pull"], 33.2, 35.15, .15, .42, 75, 2550, .63)
    cut("coast", sources["coast"], .18, 3.62, .16, .94, 85, 1700, .63)
    cut("peal", sources["peal"], 28.9, 35.8, .44, 1.36, 115, 6600, .61)
    cut("jet", sources["jet"], 23.4, 28.85, .64, 1.0, 55, 3500, .60)
    cut("cicadas", sources["cicadas"], 9.2, 14.4, .6, .85, 950, 7800, .39)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    render(parser.parse_args().source)
