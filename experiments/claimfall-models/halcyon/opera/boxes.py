"""Three nested frames at each of three stations. Square film gate, metric width."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from films import *
from math import atan
from PIL import Image, ImageDraw

name, edition = sys.argv[1:3]
actor = name == "duelist-2"
old = name[:-2]
folder = out / name / ("r" + edition)
pack = out / (name + ".pack")
mid = (0, 1.24, 0) if actor else (0, 6.5, 0)
width = 2.62 if actor else 13.75


def view(label, a, e, w, to=mid, clip="rest", t=0, dist=None, tint=blue, bodies=(origin,)):
    d = dist if dist else max(w * 1.48, 0.5)
    sun = orbit(a - 34, 36, 1, (0, 0, 0))
    return still(
        folder / (label + ".png"),
        clip,
        orbit(a, e, d, to),
        to,
        t,
        fov=2 * atan(w / (2 * d)),
        tint=tint,
        sun=sun,
        bodies=bodies,
    )


def plates():
    views = [
        view("whole", -5, 10, width * 1.51),
        view("back", 151, 6, width * 1.46),
        view("side", 83, 7, width * 1.46),
        view("top", -22, 60, width * 1.46),
    ]
    centres = (
        [
            ("mask", -6, 6, (0.023, 2.051, -0.149)),
            ("bridge", 7, 13, (0.02, 1.547, -0.15)),
            ("heel", 158, 9, (0.236, 0.072, -0.168)),
        ]
        if actor
        else [
            ("crown", -11, 12, (-1.548, 11.67, -0.47)),
            ("sound", 11, 8, (0.1975, 10.03, -0.437)),
            ("under", 180, 6, (0, 1.069, 1.389)),
        ]
    )
    for key, a, e, to in centres:
        for j, w in enumerate((width, width / 3, 0.19)):
            views.append(view(key + str(j), a, e, w, mid if not j else to))
    run([pack], views, (720, 720))
    for target, keys, n in [
        ("study", [key + str(j) for key, *_ in centres for j in range(3)], 3),
        ("shape", ["whole", "side", "back", "top"], 2),
    ]:
        sheet = Image.new("RGB", (n * 724, len(keys) // n * 724), "#212023")
        for i, key in enumerate(keys):
            sheet.paste(Image.open(folder / (key + ".png")), (i % n * 724, i // n * 724))
        sheet.save(folder / (target + ".jpg"), quality=97)


if __name__ == "__main__":
    plates()
