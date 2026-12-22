"""Cameras in metres, one scene with the actual 1.9 m roughneck."""

import sys

sys.dont_write_bytecode = True
from films import *

root = out / "threshold" / sys.argv[1]
rough = Path(os.getenv("ROUGHNECK", str(out.parent / "outfit/roughneck.pack")))
packs = [out / "threshold.pack", rough]
hidden = (0, 0, 0, 0, 0)
guard = (-3.98, 0, -8.62, 12, 1)
lamps = [
    (0.6, 3.41, -0.08, 0.53, 0.81, 1, 16, 6),
    (1.86, 3, 4.91, 0.38, 0.82, 1, 24, 6),
    (-4.6, 3.4, -2.22, 1, 0.74, 0.45, 11, 5),
    (4.6, 3.4, -2.22, 1, 0.74, 0.45, 11, 5),
]
shots = []


def view(name, eye, to, clip="gate", time=1, man=hidden, fov=0.9, tint=blue, sun=(0.68, 0.96, -0.72)):
    shots.append(
        still(
            root / (name + ".png"),
            clip,
            eye,
            to,
            time,
            fov=fov,
            tint=tint,
            sun=sun,
            bodies=(origin, man),
            lamps=lamps,
        )
    )


def pictures():
    for name, az, el, d, clip in [
        ("front", -28, 24, 28, "idle"),
        ("wide", 28, 29, 28, "open"),
        ("rear", 150, 20, 28, "idle"),
        ("side", -88, 14, 24, "idle"),
        ("25m", -16, 21, 25, "gate"),
        ("above", 5, 72, 31, "idle"),
        ("high", 26, 48, 60, "idle"),
        ("flat", 26, 48, 60, "open"),
        ("back-open", -149, 26, 27, "open-gate"),
    ]:
        a = radians(az)
        view(
            name,
            orbit(az, el, d, (0, 6.1, 0)),
            (0, 6.1, 0),
            clip,
            man=guard,
            fov=1.08 if d <= 25 else 0.965,
            sun=(sin(a), 0.94, -cos(a)),
        )
    view("stairs", (-0.64, 2, -16.85), (0, 3.42, -4), man=guard)
    view("portal", (0, 2.67, -8.65), (0, 3, -1), fov=1.16)
    view("postern", (-12.9, 2.25, 4.72), (-6.2, 2.24, 3.9), sun=(-1, 0.5, 0.4))
    view("nave", (-0.1, 2.72, -3.95), (0.5, 3.05, 1), fov=1.12, man=(3.1, 1.02, -1.8, 18, 1))
    view("altar", (-2.32, 2.67, -1.37), (0.48, 2.73, 0.77), fov=1.28)
    view("heart", (-0.637, 2.72, 3.03), (1.86, 3, 4.91), fov=1.04)
    view("east", (4.22, 2.72, 4.11), (1.86, 3.1, 4.91), fov=1.25)
    view("return", (-3.5, 2.72, 2.31), (-1, 2.7, -4.1))
    view("door", (-7.65, 2.4, 3.91), (-5, 2.4, 3.91))
    view("scale", (6, 3.7, -17), (0, 3.2, -5), "idle", man=guard)
    view("fold", (2.8, 5.2, -14.5), (0.3, 3.2, -4.5), "idle")
    view("veil", (0, 12.1, -9.3), (0.48, 11.8, 0.84), "idle")
    view("stitch", (1.086, 0.64, -7.04), (1.086, 0.34, -6.64))
    view("hem", (0.932, 0.59, -7.53), (0.932, 0.19, -7.23))
    view("rail", (-1.375, 2.12, -0.19), (-1.40, 1.95, 0.28))
    view("tiles", (-2.1, 1.38, -2.25), (-2.1, 0.98, -1.95))
    view("finial", (-2.16, 2.96, 0.29), (-1.97, 2.65, 0.63))
    view("clasp", (-1.58, 3.32, -5.312), (-1.46, 3.32, -4.827), "idle")
    view("choir", (-1.8, 2.72, -4.08), (0.04, 3.01, 1.05), fov=1.26)
    view("rise", (1.18, 0.79, -6.82), (1.18, 0.49, -6.42))
    view("thread", (1.294, 0.57, -8.14), (1.294, 0.17, -7.84))
    view("through", (0, 2.72, -11), (0, 3, -1), man=guard)
    view("open-door", (0, 2.72, -11), (0, 3, -1), "open-gate", man=guard)
    view("roof", (1.32, 12.53, 16), (0, 5.4, 5), sun=(0.33, 1, 0.44))
    view("socket", (1.62, 1.85, 3.48), (1.62, 1.55, 3.88))
    view("scroll", (2.06, 1.5, -2.91), (3.25, 1.21, -2.11), "open-gate")
    view("inside", (-2.97, 2.72, -1.5), (0.88, 3, -0.03), fov=1.2)
    view("socket-eye", (1.86, 1.81, 3.81), (1.86, 1.51, 4.21))
    view("heart-cut", (1.53, 3.17, 3.77), (1.53, 3.17, 4.27))
    view("gilt", (-0.951, 3.27, -5.626), (-0.951, 3.27, -5.126), "idle")
    view("stone", (-2.3, 0.46, -7.55), (-2.3, 0.16, -7.15))
    view("match", orbit(-38, 30, 49, (0, 7, 0)), (0, 7, 0), "idle", fov=0.51, sun=(-0.61, 1, -0.64))
    view("gallery", (-5.96, 7.15, -9.8), (-2.19, 6.44, -5.71), "idle")
    view("statue", (-5.19, 3.27, -8), (-5.2, 3.01, -5.82), "idle")
    view("wicket", (-2.64, 2.49, -7.75), (-2.54, 2.25, -4.9), "idle")
    view("claws", (-13.84, 2.56, -6.27), (-7.9, 2.12, -2.88), "idle", sun=(-1, 0.74, -0.6))
    view("crown", (-6.71, 12.14, -2.95), (-4, 12, 1), "idle", sun=(-1, 0.84, -0.76))
    view("leaf-cut", (-0.92, 3.37, -5.6), (-0.96, 3.37, -5.10), "idle")
    view("icon", (0.28, 3.5, 0.137), (0.32, 3.5, 0.637))
    view("arris", (-5, 12.49, -0.84), (-5.03, 12.49, -0.34), "idle", sun=(-0.64, 0.86, -0.97))
    view("post", (-3.26, 6.36, -6.83), (-3.21, 6.36, -6.33), "idle")
    view("chasing", (-5.41, 5.8, -7.31), (-5.20, 5.51, -6.76), "idle")
    view("watch", (-5.29, 3.39, -6.86), (-5.29, 3.39, -6.36), "idle")
    view("stud", (-3.08, 2.15, -5.52), (-3.06, 2.17, -5.02), "idle")
    view("apse", (-2.92, 2.45, 12.8), (0, 3.6, 7.1), "idle", sun=(-0.45, 0.75, 1))
    for key, tint in [
        ("blue", blue),
        ("red", (0.97, 0.14, 0.1)),
        ("teal", (0.04, 0.83, 0.76)),
        ("yellow", (1, 0.85, 0.03)),
        ("neutral", (1, 1, 1)),
    ]:
        view(key, orbit(26, 48, 60, (0, 6.7, 0)), (0, 6.7, 0), "idle", tint=tint)
    run(packs, shots, (1056, 704))


if __name__ == "__main__" and len(sys.argv) == 2:
    pictures()


def procession():
    seq = []
    folders = {}
    base = root / "films"
    # Capture the door and ring with the Roughneck at true scale.
    for clip in ("idle", "gate", "open", "open-gate", "passage"):
        folders[clip] = []
        for suffix, angle, elev, dist in [("", -22, 21, 29), ("-rear", 152, 17, 30), ("-above", 12, 63, 31)]:
            target = (0, 6.4, 0)
            folder = base / (clip + suffix)
            folders[clip].append(folder)
            for i in range(60):
                seq.append(
                    still(
                        folder / f"{i:03}.png",
                        clip,
                        orbit(angle, elev, dist, target),
                        target,
                        i / 30,
                        bodies=(origin, guard),
                        sun=(sin(radians(angle)), 0.9, -cos(radians(angle))),
                        lamps=lamps,
                    )
                )
    run(packs, seq)
    for clip, dirs in folders.items():
        sheet(sum([encode(p, 60) for p in dirs], []), base / (clip + ".png"))
    walkway()


def walkway():
    from route import nave, follow

    base = root / "films"
    folder = base / "walkthrough"
    seq = []
    # The take opens once. The ring then turns and breathes as the camera walks.
    n = 270
    for i in range(n):
        t = i / (n - 1)
        progress = min(0.965, t / 0.94)
        x, y, z = follow(nave, progress)
        # Smooth the head over the six step rises. Look towards the next
        # bend, then turn to the stone as its setting comes into view.
        lookx, _, lookz = follow(nave, progress + 0.155)
        mix = min(1, max(0, (progress - 0.703) * 5.2))
        mix = mix * mix * (3 - 2 * mix)
        tx = lookx * (1 - mix) + 1.86 * mix
        tz = lookz * (1 - mix) + 4.91 * mix
        eye = x, y + 1.7, z
        target = tx, 2.89 + 0.16 * mix, tz
        clip = "gate" if i < 30 else "passage"
        seq.append(
            still(
                folder / f"{i:03}.png",
                clip,
                eye,
                target,
                (i % 60) / 30,
                fov=1.23,
                bodies=(origin, hidden),
                lamps=lamps,
            )
        )
    run(packs, seq, (800, 496))
    sheet(encode(folder, n), folder.with_suffix(".png"))


def same_light():
    others = [out / (name + ".pack") for name in ("duelist", "strider", "bulwark", "kite")]
    bodies = [
        origin,
        (-1.78, 0, -10, 13, 1),
        (-4.1, 0, -10, 7, 1),
        (3.91, 0, -10, 12, 1),
        (8, 0, -9, 6, 1),
        (-11.7, 10, -9, -41, 1),
    ]
    seq = [
        still(root / "family.png", "idle", (2, 15, -43), (-1, 6, -1), 0.23, fov=0.60, bodies=bodies, lamps=lamps),
        still(
            root / "family-high.png", "gate", (3, 26, -35), (0, 5, -2), 1.0, fov=0.71, bodies=bodies, lamps=lamps
        ),
    ]
    run([*packs, *others], seq, (2160, 1296))


if __name__ == "__main__" and "films" in sys.argv:
    procession()
if __name__ == "__main__" and "set" in sys.argv:
    same_light()


def focus():
    # The eight-fold symmetry of the wheel can hide the turn on a sheet of
    # eight views. Follow individual teeth through the peak of the pulse.
    base = root / "films"
    seq = []
    for clip, folder, target, el, dist in [
        ("idle", "ring", (0.48, 11.78, 0.84), 23, 10.6),
        ("gate", "leaves", (0, 3.21, -4), 1, 10.3),
    ]:
        for i in range(60):
            seq.append(
                still(
                    base / folder / f"{i:03}.png",
                    clip,
                    orbit(-12, el, dist, target),
                    target,
                    i / 30,
                    bodies=(origin, guard),
                    lamps=lamps,
                )
            )
    run(packs, seq, (800, 496))
    for folder in ("ring", "leaves"):
        encode(base / folder, 60)
        sheet([str(base / folder / f"{i:03}.png") for i in range(0, 60, 5)], base / (folder + ".png"))


if __name__ == "__main__" and "walkthrough" in sys.argv:
    walkway()
if __name__ == "__main__" and "focus" in sys.argv:
    focus()
