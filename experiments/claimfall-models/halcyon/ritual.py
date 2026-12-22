"""Two looping states, each with a separate open/close cycle for the gate."""

from math import pi, sin, cos
from march import translated, pivot


def ritual(clip, frame, duration, rest):
    phase = frame / duration
    angle = 2 * pi * phase
    out = clip.startswith("open")
    doors = min(1, min(phase, 1 - phase) / 0.27) if clip.endswith("gate") else 0
    doors = doors**2 * (3 - 2 * doors)
    if clip == "passage":
        doors = 1

    def about(key, a, axis):
        return pivot(rest[key], a, axis)

    lift = translated(y=0.118 * sin(angle))
    if "wheel" not in rest:
        transforms = {
            "base": translated(),
            "heart": lift @ about("heart", 360 * phase, "Y"),
            "door.l": translated(x=-3.68 * doors),
            "door.r": translated(x=3.68 * doors),
        }
    else:
        axis = translated(y=-0.52 if out else 0.025) @ about("axis", 90 if out else 26, "X")
        transforms = {
            "base": translated(),
            "axis": axis,
            "wheel": axis @ about("wheel", phase * 360, "Z"),
            "lamp": axis @ translated(z=-0.145 * cos(angle)) @ about("lamp", -360 * phase, "Y"),
            "glory": translated(y=10.95 if out else 0) @ about("glory", -360 * phase, "Y"),
            "pulse": axis @ translated(z=-0.084 - 0.337 * cos(angle)),
            "heart": lift @ about("heart", 360 * phase, "Y"),
            "runner": translated(y=-2.2 if out else 0),
            "roll": (translated(3.39, 0.77, 1.75) @ pivot(rest["roll"], 90, "Y") if out else translated()),
        }
    for s, tag in [(-1, ".l"), (1, ".r")]:
        transforms["door" + tag] = translated(x=s * 3.68 * doors)
        transforms["mantle" + tag] = translated(x=s * 0.57 if out else 0) @ about(
            "mantle" + tag, -s * 20 if out else 0, "Z"
        )
    return transforms
