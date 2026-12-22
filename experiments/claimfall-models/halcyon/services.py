"""Local services of the first base. Matrices are world transforms in metres."""

from math import sin, cos, pi

if __name__ == "services" and "bpy" in __import__("sys").modules:
    from march import translated, pivot


def ease(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


support = {}


def votive(clip, i, n, p):
    t = i / n
    a = 2 * pi * t
    run = clip == "float"
    stroke = ease(min(t, 1 - t) * 5)
    polish = stroke if clip == "polish" else 0
    beam = stroke if clip in ("dig", "call") else 0
    fall = t if clip == "fall" else 0
    rock = 2 * sin(a)
    root = translated(z=-6 * i / 30 if run else 0)
    drop = min(1, (fall / 0.59) ** 2) - 0.132 * max(0, sin((fall - 0.59) * pi / 0.21)) * (fall > 0.59)
    bob = 0.032 * sin(a) * (1 - fall)
    body = (
        root
        @ translated(y=bob - 0.523 * drop)
        @ pivot(p["heart"], rock + 72 * ease(fall / 0.72), "Z")
        @ pivot(p["heart"], (-13 if run else -4 * beam) + 2 * sin(a), "X")
    )
    r = {
        "base": root,
        "heart": body,
        "focus": body @ pivot(p["focus"], 15 * sin(a) * (1 - beam), "Y"),
        "impeller": body @ pivot(p["impeller"], (1080 if run else 360) * t, "Z"),
    }
    for s, tag in [(-1, ".l"), (1, ".r")]:
        key = "fin" + tag
        r[key] = (
            body
            @ pivot(p[key], s * (6 * sin(a + 1) - 18 * beam + 24 * drop), "Z")
            @ pivot(p[key], -38 if run else 0, "X")
        )
    r["summons"] = (
        translated(0, -0.865 * beam, -1.39 * beam) @ pivot(p["summons"], 720 * t, "Y") if clip == "call" else body
    )
    for j in range(3):
        key = "slide" + str(j)
        r[key] = body @ translated(
            0.014 * j * polish * cos(4 * a), 0.012 * j * polish * sin(4 * a), -0.135 * (j + 1) * polish
        )
    r["buff"] = (
        body
        @ translated(
            0.043 * polish * cos(4 * a), 0.039 * polish * sin(4 * a), -0.405 * polish + 0.184 * (1 - polish)
        )
        @ pivot(p["buff"], -72 * (1 - polish), "X")
        @ pivot(p["buff"], 1440 * t if clip == "polish" else 0, "Z")
    )
    for j in range(7):
        key = "ray" + str(j)
        ray = pivot(p[key], -27 + 2 * sin(a), "X")
        ray = pivot(p[key], 24 * sin(a) if clip == "call" else 4 * sin(3 * a), "Y") @ ray
        r[key] = body @ ray @ translated(z=-(0.29 + 0.168 * j) * beam)
    if clip == "fall":
        import numpy as np

        # Evaluate support against actual heel and shell samples after roll.
        floor = min((points @ np.asarray(r[key])[1, :3] + r[key][1][3]).min() for key, points in support.items())
        delta = translated(y=(max(0, 0.53 * (1 - drop)) + 0.001 - floor) * ease(t / 0.55))
        for key in r:
            if key != "base":
                r[key] = delta @ r[key]
    return r


services = {
    "votive": (votive, [("idle", 60), ("float", 30), ("polish", 60), ("dig", 180), ("call", 45), ("fall", 54)])
}


def sanctum(clip, i, n, p):
    t = i / n
    a = 2 * pi * t
    doors = 1 if clip == "passage" else ease(min(t, 1 - t) * 3) if clip == "gate" else 0
    r = {"base": translated(), "works": translated(y=0.113 * sin(a)) @ pivot(p["works"], 360 * t, "Y")}
    for s, tag in [(-1, ".l"), (1, ".r")]:
        r["leaf" + tag] = translated(x=s * 4.14 * doors)
    if "star" in p:
        r.update(
            star=translated(y=0.163 * sin(a)) @ pivot(p["star"], -360 * t, "Y"),
            orbit=pivot(p["orbit"], 360 * t, "Y"),
            shaft=pivot(p["shaft"], 720 * t, "Y"),
        )
    return r


services["sanctum"] = services["sanctum-solid"] = (sanctum, [("idle", 60), ("gate", 60), ("passage", 60)])


def spindle(clip, i, n, p):
    t = i / n
    a = t * 2 * pi
    dark = clip == "dark"
    turn = 61 * ease(min(t, 1 - t) * 3) if clip == "visit" else 0
    crystal = translated(y=0 if dark else -0.081 + 0.081 * cos(a)) @ pivot(
        p["crystal"], 0 if dark else t * 360, "Y"
    )
    return {
        "base": translated(),
        "host": pivot(p["host"], turn, "Y"),
        "crystal": crystal,
        "glow": translated(y=-0.221 if dark else 0) @ pivot(p["glow"], -360 * t, "Y"),
        "crown": crystal @ translated(y=-0.52 if dark else 0),
        "root": crystal @ translated(y=0.28 if dark else 0),
    }


services["spindle"] = (spindle, [("idle", 120), ("visit", 75), ("dark", 30)])


def still(clip, i, n, p):
    t = i / n
    a = t * 2 * pi
    serve = clip == "serve"
    slide = ease(min(t - 0.36, 0.97 - t) * 5.6) if serve else 0
    flow = ease(min(t - 0.024, 0.354 - t) * 9) if serve else 0
    r = {"base": translated(), "salver": translated(z=-0.471 * slide)}
    opening = ease(min(t, 0.39 - t) * 11) if serve else 0
    r["valve"] = pivot(p["valve"], 83 * opening, "Y")
    for j in range(4):
        r["pour" + str(j)] = translated(y=(0.093 + 0.073 * j) * (1 - flow))
    for j, tag in enumerate([".l", ".r", ".high"]):
        for layer in range(2):
            key = "smoke" + str(layer) + tag
            turn = (1 - 2 * layer) * 360 * t
            r[key] = (
                translated(y=-0.092 + 0.079 * cos(2 * a + j + layer))
                @ pivot(p[key], turn, "Y")
                @ pivot(p[key], 5 * sin(2 * a + layer + j), "Z")
            )
    return r


services["still"] = (still, [("idle", 75), ("serve", 90)])
