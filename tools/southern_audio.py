"""Arrange the existing credited effects for the southern and Santa scenes."""
from functools import lru_cache
import subprocess

import numpy as np

from score import RATE, ROOT, encode


@lru_cache
def clip(name):
    result = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(ROOT / (name + ".ogg")),
        "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-",
    ])
    return np.frombuffer(result, dtype="<f4")


def mix(name, *layers):
    full = np.zeros(2 * RATE)
    length = 0
    for clip_name, when, crop, duration, pitch, gain in layers:
        source = clip(clip_name)
        start = round(RATE * when)
        indices = RATE * crop + np.arange(round(RATE * duration)) * pitch
        data = np.interp(indices, np.arange(len(source)), source, right=0.)
        fade = 0.009 * RATE
        envelope = np.minimum(1., np.minimum(np.arange(len(data)) / fade,
                                              np.arange(len(data))[::-1] / fade))
        stop = start + len(data)
        full[start:stop] += data * envelope * gain
        length = max(length, stop)
    encode(name, full[:length], .63)


if __name__ == "__main__":
    for key in ("nairobi", "cape", "rio", "buenos"):
        music = clip("tune_" + key)[RATE * 7:RATE * 12].copy()
        music *= np.minimum(1., np.arange(len(music)) / (RATE * .23))
        music *= np.minimum(1., np.arange(len(music))[::-1] / RATE)
        encode("reply_" + key, music, .68)
    mix("santa_claw", ("quay_winch", 0, 0.07, .61, 1.53, 1), ("block", .65, 0, .16, 1.3, .65))
    mix("santa_mic", ("post_tap", 0, 0, .13, .98, .42), ("chime", .21, 0, .56, 1.25, 1))
    mix("santa_dice", ("block", 0, 0, .14, 1.14, .86), ("post_tap", .15, 0, .13, 1.3, 1),
        ("block", .27, 0, .14, .97, .7), ("post_tap", .36, 0, .15, 1.32, .64))
    mix("santa_paper", ("post_paper", 0, 0, .33, 1.19, .78), ("post_paper", .28, .03, .42, .91, 1),
        ("post_glass", .67, 0, .71, .89, .28))
    mix("santa_rink", ("rink_glide", 0, .14, .78, 1.07, .84), ("whistle", .60, 0, .38, 1.51, .62))
    mix("polar_bell", ("doorbell", 0, 0, .68, .78, 1), ("bowl", .38, 0, .54, .82, .45))
    mix("polar_zip", ("post_paper", 0, .11, .42, 1.16, .73), ("quay_winch", .10, .19, .23, 2.1, .42),
        ("post_tap", .39, 0, .13, 1.5, .52))
