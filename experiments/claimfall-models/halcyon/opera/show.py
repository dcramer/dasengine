"""The film negative and the comparison with our previous casting."""

from boxes import *
from math import pi


def show():
    actor_takes = {"idle": 72, "walk": 32, "run": 16, "lunge": 36, "bow": 66, "fall": 48}
    takes = actor_takes if actor else {"lit": 144, "dark": 90}
    base = folder / "films"
    seq = []
    preview = "rehearse" in sys.argv
    for clip, length in takes.items():
        for suffix, a, e in [("", -21, 12), ("-side", 78, 8), ("-back", 153, 16), ("-above", -28, 67)]:
            path = base / (clip + suffix)
            for i in range(0, length, max(1, length // 3)) if preview else range(length):
                d = 4.08 if actor else 17.24
                at = mid
                if actor and clip in ("run", "lunge", "bow", "fall"):
                    at = (0, 1.147, -0.49)
                    if clip == "fall":
                        at = (0, 0.79, -0.16)
                if suffix == "-above":
                    d = 4.96 if actor else 17.84
                seq.append(
                    still(
                        path / f"{i:03}.png",
                        clip,
                        orbit(a, e, d, at),
                        at,
                        i / 30,
                        sun=orbit(a - 32, 37, 1, (0, 0, 0)),
                    )
                )
    run([pack], seq)
    for clip, length in takes.items():
        samples = []
        for suffix in ("", "-side", "-back", "-above"):
            path = base / (clip + suffix)
            if preview:
                samples += [str(path / f"{i:03}.png") for i in range(0, length, max(1, length // 3))]
            else:
                samples += encode(path, length)
        if preview:
            subprocess.run(
                ["montage", *samples, "-tile", "4x", "-geometry", "282x174+1+1", str(base / (clip + ".png"))],
                check=True,
            )
        else:
            sheet(samples, base / (clip + ".png"))


def strings():
    # Ride with the turntable to isolate the modes of the longer strings.
    path = folder / "films" / "strings"
    frames = []
    for i in range(144):
        a = i * 360 / 144
        to = orbit(a - 57, 0, 0.623, (0, 5.856, 0))
        frames.append(
            still(
                path / f"{i:03}.png",
                "lit",
                orbit(a - 4, 6, 3.25, to),
                to,
                i / 30,
                fov=0.549,
                sun=orbit(a + 18, 26, 1, (0, 0, 0)),
            )
        )
    run([pack], frames, (800, 464))
    sheet(encode(path, 144), path.with_suffix(".png"))


def lobby():
    scale = 3.76 if actor else 14.31
    shots = [view("gallery", -7, 13, scale * 1.12), view("40m", 25, 21, 40, dist=40)]
    if not actor:
        shots.extend([view("dark", -17, 14, 15, clip="dark"), view("turn", 0, 5, 15, clip="lit", t=0.82)])
    else:
        shots.extend(
            [
                view(clip, az, 10, w, to=(0, 1.105, -0.31), clip=clip, t=t)
                for clip, az, t, w in [
                    ("lunge", 47, 0.46, 4.63),
                    ("bow", -37, 0.95, 3.54),
                    ("run", -40, 0.342, 3.46),
                    ("fall", 51, 1.55, 4.21),
                ]
            ]
        )
    if actor:
        for index, width_ in enumerate([0.87, 0.19]):
            shots.append(view("guard" + str(index), 77, 26, width_, to=(0.55, 1.225, -0.405)))
    else:
        shots.append(view("cup", -24, -9, 0.19, to=(-0.675, 7.706, -1.934)))
        shots.append(view("pendant", -22, 8, 3.38, to=(-0.3, 7.91, -0.9)))
    for label, tint in [
        ("blue", blue),
        ("red", (0.96, 0.14, 0.11)),
        ("teal", (0.04, 0.86, 0.72)),
        ("yellow", (1, 0.84, 0.025)),
    ]:
        shots.append(view(label, 23, 48, 60, dist=60, tint=tint))
    run([pack], shots, (1120, 1120))
    x = 1.514 if actor else 3.08
    target = (0, 1.17, 0) if actor else (0, 6.6, 0)
    d = 6.24 if actor else 24.1
    run(
        [pack, out / (old + ".pack")],
        [
            still(
                folder / "compare.png",
                "rest",
                orbit(-5, 9, d, target),
                target,
                fov=0.597,
                bodies=((-x, 0, 0, 0, 1), (x, 0, 0, 0, 1)),
                sun=(-0.51, 0.74, -0.82),
            )
        ],
        (1728, 928),
    )
    w = 78 if actor else 291
    subprocess.run(
        [
            "convert",
            *[str(folder / (k + ".png")) for k in ("blue", "red", "teal", "yellow")],
            "-gravity",
            "center",
            "-crop",
            f"{w}x{w}+0+0",
            "+repage",
            "+append",
            str(folder / "colours.png"),
        ],
        check=True,
    )


if __name__ == "__main__":
    if "lobby" in sys.argv:
        lobby()
    if "rehearse" in sys.argv or "films" in sys.argv:
        show()
    if "strings" in sys.argv and not actor:
        strings()
