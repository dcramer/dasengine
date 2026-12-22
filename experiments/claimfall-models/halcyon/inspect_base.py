"""Stills and sampled takes on the engine renderer."""

import sys

sys.dont_write_bytecode = True
from films import *

name, version = sys.argv[1:3]
folder = out / name / version
file = out / (name + ".pack")
rough = Path(os.environ.get("ROUGHNECK", out.parent / "outfit/roughneck.pack"))
span, mid = {
    "votive": (1.5, 1),
    "sanctum-solid": (36, 9),
    "sanctum": (36, 9),
    "spindle": (14, 6.4),
    "still": (16, 5.3),
}[name]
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
            "still": [
                ("glass", 0, 7, (0.286, 1.33, -5.35)),
                ("tap", 21, 7, (0, 1.81, -5.2)),
                ("mouth", 3, 21, (4.45, 5.35, -2.4)),
                ("dome", 0, 16, (0, 3.5, -4.15)),
                ("boss", 3, 0, (1.85, 5.5, -1.04)),
            ],
            "spindle": [
                ("cloud", 0, 3, (0, 9, -0.81)),
                ("joint", 47, 12, (1.22, 4.5, -1.22)),
                ("toe", 4, 0, (0, 2, -1.84)),
                ("ring", 8, 34, (0.23, 0.08, -1.5)),
            ],
            "votive": [
                ("iris", -19, 6, (0, 0.916, -0.531)),
                ("cap", -42, 42, (-0.26, 1.14, -0.129)),
                ("bearing", 102, 20, (0.41, 0.89, 0)),
                ("felt", 16, -32, (0, 0.688, -0.44)),
            ],
        }
        for label, a, e, to in details.get(name, []):
            view(label, a, e, 0.53, to=to)
        special = {"votive": [("float", 0.36), ("polish", 0.6), ("dig", 3), ("call", 0.78), ("fall", 1.72)]}
        for clip, t in special.get(name, []):
            view(clip, -58, 16, span * 1.84, clip, t, (0, 0.72, -0.48) if small else centre)
        if name == "still":
            view("serve", 9, 11, 2.81, "serve", 1.84, (0, 1.48, -5.44))
            view("pour", 16, 4, 0.966, "serve", 0.421, (0, 1.501, -5.26))
            view("vent", -29, 28, 5.9, to=(-4.46, 5.6, -0.86))
        if name == "spindle":
            view("dark", -37, 24, span * 1.38, "dark")
            view("visit", -37, 24, span * 1.38, "visit", 0.94)
            view("table", -29, 11, 4.6, to=(0, 9.5, 0))
            view("base", 0, 12, 6, to=(0, 4.6, 0))
        if small:
            view("pad", 21, 2, 0.55, "polish", 0.57, (0, 0.68, -0.88))
    if name == "sanctum" and version != "outline":
        for label, eye, to in [
            ("approach", (1, 2.5, -20), (0, 3, -9)),
            ("stairs", (0.4, 9.5, -13), (0, 9, -8)),
            ("west", (-15, 2, -3.4), (-8, 1.7, -3.4)),
            ("hall", (0, 1.794, -9.89), (0, 2.81, 0)),
            ("desk", (-2.4, 1.79, -3.8), (0.3, 2, 0.1)),
            ("court", (-4.65, 1.79, -1.95), (-4.66, 2.4, 2.46)),
            ("works", (-3.6, 1.79, 3.61), (0, 3.16, 5.93)),
            ("wall", (-8.26, 1.93, -1.89), (-8.76, 1.93, -1.89)),
            ("teller", (0.37, 0.715, -1.771), (0.37, 0.715, -1.271)),
            ("rise", (0.62, 0.604, -2.05), (0.62, 0.104, -1.96)),
            ("door", (-1.18, 1.41, -10.34), (-1.18, 1.41, -9.84)),
            ("crest", (-10.7, 9, -12.1), (-10.38, 8.92, -11.78)),
            ("beam", (-4.6, 17, -6), (0, 17, 0)),
        ]:
            seq.append(
                still(
                    folder / (label + ".png"),
                    "idle" if label == "door" else "passage",
                    eye,
                    to,
                    0.5,
                    lamps=lamps,
                    fov=1.19,
                    sun=(-0.64, 0.76, -0.65),
                )
            )
        view("25m", -21, 21, 25, "passage", to=(0, 8, 0), fov=1.47)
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
        if name == "still" and clip == "serve":
            # The cups are 21 cm across and disappear in the wide views.
            path = base / "service"
            paths[clip].append(path)
            for i in range(frames):
                to = (0, 1.49, -5.4)
                seq.append(still(path / f"{i:03}.png", clip, orbit(16, 11, 1.97, to), to, i / 30))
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


def walkthrough():
    from route import court, follow

    path = folder / "films" / "walkthrough"
    seq = []
    count = 300
    for i in range(count):
        t = max(0, min(1, (i - 30) / (count - 57)))
        x, y, z = follow(court, t)
        z -= 3.5 * max(0, 1 - i / 30)
        a, _, b = follow(court, t + 0.15)
        k = min(1, max(0, (t - 0.69) * 4))
        k = k * k * (3 - 2 * k)
        to = (a * (1 - k), 2.21 + k * 0.97, b * (1 - k) + 5.93 * k)
        seq.append(
            still(
                path / f"{i:03}.png",
                "passage" if i >= 30 else "gate",
                (x, y + 1.7, z),
                to,
                (i % 60) / 30,
                fov=1.28,
                lamps=lamps,
            )
        )
    run([file], seq, (800, 496))
    sheet(encode(path, count), path.with_suffix(".png"))


if __name__ == "__main__":
    if "films" in sys.argv:
        from services import services

        movies(services[name][1])
        if name == "sanctum":
            walkthrough()
    else:
        pictures()
