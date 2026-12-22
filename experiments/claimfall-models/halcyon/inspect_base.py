"""Stills and sampled takes on the engine renderer."""

import sys

sys.dont_write_bytecode = True
from films import *

name, version = sys.argv[1:3]
folder = out / name / version
file = out / (name + ".pack")
rough = Path(os.environ.get("ROUGHNECK", out.parent / "outfit/roughneck.pack"))
span, mid = {"votive": (1.5, 1), "sanctum": (36, 9), "spindle": (14, 6.4), "still": (16, 5.3)}[name]
centre = (0, mid, 0)
small = name == "votive"
lamps = []
if name == "sanctum":
    lamps = [
        (0, 4, -4, 0.55, 0.8, 1, 43, 10),
        (0, 4, 6, 0.42, 0.86, 1, 53, 10),
        (-6, 3, 1, 1, 0.7, 0.4, 21, 7),
        (6, 3, 1, 1, 0.7, 0.4, 21, 7),
    ]


def light(az):
    return (sin(radians(az)), 0.88, -cos(radians(az)))


def pictures():
    seq = []

    def view(label, az, el, d, clip="idle", time=0.48, to=centre, fov=0.86, tint=blue):
        seq.append(
            still(
                folder / (label + ".png"),
                "rest" if version == "outline" else clip,
                orbit(az, el, d, to),
                to,
                time,
                fov=fov,
                tint=(1, 1, 1) if version == "outline" else tint,
                sun=light(az),
                lamps=lamps,
            )
        )

    for label, a, e in [("front", -37, 24), ("side", 89, 10), ("rear", 142, 27), ("face", 0, 4), ("top", 22, 65)]:
        view(label, a, e, span * 1.38)
    if version != "outline":
        for col, tint in [
            ("blue", blue),
            ("red", (0.97, 0.14, 0.1)),
            ("teal", (0.04, 0.83, 0.76)),
            ("yellow", (1, 0.85, 0.03)),
        ]:
            view(col, 23, 48, 60, tint=tint)
        view("distance", -28, 20, 40)
        details = {
            "votive": [
                ("iris", -19, 6, (0, 0.916, -0.531)),
                ("cap", -42, 42, (-0.26, 1.14, -0.129)),
                ("bearing", 102, 20, (0.41, 0.89, 0)),
                ("felt", 16, -32, (0, 0.688, -0.44)),
            ]
        }
        for label, a, e, to in details.get(name, []):
            view(label, a, e, 0.53, to=to)
        special = {"votive": [("float", 0.36), ("polish", 0.6), ("dig", 3), ("call", 0.78), ("fall", 1.72)]}
        for clip, t in special.get(name, []):
            view(clip, -58, 16, span * 1.84, clip, t, (0, 0.72, -0.48) if small else centre)
        if small:
            view("pad", 21, 2, 0.55, "polish", 0.57, (0, 0.68, -0.88))
    run([file], seq, (1024, 704))
    x = 1.62 if small else {"sanctum": 7.5, "still": 3.8, "spindle": 3}[name]
    z = 0 if small else {"sanctum": -13, "still": -6, "spindle": -2}[name]
    bodies = [origin, (-x, 0, z, 0, 1), (x, 0, z, 0, 1)]
    to = (0, 1, 0) if small else centre
    seq = [
        still(
            folder / "scale.png",
            "rest" if version == "outline" else "idle",
            orbit(-9, 9, max(4.1, span * 1.36), to),
            to,
            0.22,
            bodies=bodies,
            lamps=lamps,
        )
    ]
    run([file, out / "duelist.pack", rough], seq, (1320, 820))


def movies(clips):
    base = folder / "films"
    seq = []
    paths = {}
    for clip, frames in clips:
        paths[clip] = []
        for suffix, az, el in [("", -31, 21), ("-side", -77, 9), ("-rear", 151, 18), ("-above", 18, 73)]:
            path = base / (clip + suffix)
            paths[clip].append(path)
            d = span * 1.46
            to = centre
            if small and clip in ("dig", "call", "polish", "fall"):
                d = 2.97 if clip != "fall" else 2.51
                to = (0, 0.769, -0.42 if clip != "fall" else 0)
            for i in range(frames):
                seq.append(
                    still(path / f"{i:03}.png", clip, orbit(az, el, d, to), to, i / 30, sun=light(az), lamps=lamps)
                )
    run([file], seq)
    for clip, frames in clips:
        sheet(sum([encode(path, frames) for path in paths[clip]], []), base / (clip + ".png"))


if __name__ == "__main__":
    if "films" in sys.argv:
        from services import services

        movies(services[name][1])
    else:
        pictures()
