"""Rotor, two independently hinged wings and six silk links per side."""

from math import sin, cos, pi
from march import translated, pivot


def soar(clip, frame, duration, rest):
    t = frame / duration
    a = 2 * pi * t
    fast = clip == "flight"
    # Settle into the lifting pose, hold it, then unwind for the loop.
    focus = min(1, min(t, 1 - t) / 0.36) if clip == "lift" else 0
    open_wide = min(1, focus * 1.5)
    open_wide = open_wide**2 * (3 - 2 * open_wide)
    focus = focus * focus * (3 - 2 * focus)
    root = translated(z=-48 * frame / 30 if fast else 0)
    craft = root @ translated(y=(0.042 if fast else 0.151) * sin(a))
    craft = (
        craft
        @ pivot(rest["heart"], (-5 if fast else 2.6) * cos(a), "X")
        @ pivot(rest["heart"], (13 if fast else 4) * sin(a), "Z")
    )
    roll = 360 * t if clip == "hover" else 11 * sin(a) if fast else 0
    rotor = craft @ pivot(rest["ring"], roll, "Z")
    m = {
        "base": root,
        "heart": craft,
        "ring": rotor,
        "collector": craft @ translated(y=-0.39 * focus),
        "helm": craft @ pivot(rest["helm"], 13 * sin(a) - 5 * focus, "Y") @ pivot(rest["helm"], -16 * focus, "X"),
    }
    for sign, tag in [(1, ".r"), (-1, ".l")]:
        wing = "wing" + tag
        m[wing] = (
            rotor
            @ translated(sign * 0.56 * open_wide, -0.1 * focus)
            @ pivot(rest[wing], -sign * (56 * focus + 4 * sin(2 * a)), "Z")
            @ pivot(rest[wing], -15 * focus, "X")
        )
        engine = "engine" + tag
        m[engine] = craft @ pivot(rest[engine], (3 if fast else 8) * cos(a) - 16 * focus, "X")
        link = m[wing]
        for j in range(6):
            key = f"silk{j}" + tag
            pitch = (6 if fast else 14) * sin(2 * a - 0.89 * j) + (-2 if fast else 3)
            yaw = sign * (4 if fast else 9) * cos(2 * a - 0.67 * j)
            link = link @ pivot(rest[key], pitch, "X") @ pivot(rest[key], yaw, "Y")
            m[key] = link
    return m
