"""Level zero pack photographs. Camera-side lighting and the ground plane at zero."""

from math import sin, cos, radians
from pathlib import Path
import sys, os, time, subprocess, shlex

sys.dont_write_bytecode = True

root = Path("target/halcyon").resolve()
engine = Path(os.getenv("DAS_ENGINE_ROOT", "."))


def render(args):
    cmd = [os.environ["DAS_SHOT"]] if os.getenv("DAS_SHOT") else ["cargo", "das", "shot"]
    words = ["taskset", "-c", "24-29", *cmd, *args, "floor=-18" if air else "floor=0"]
    subprocess.run(["sg", "render", "-c", shlex.join(words)], cwd=engine, check=True)


air = sys.argv[1] == "kite"
walker = sys.argv[1] == "strider"
heavy = sys.argv[1] == "bulwark"
model = sys.argv.pop(1) if walker or heavy or air else "duelist"
folder = root / model / sys.argv[1]
folder.mkdir(exist_ok=True, parents=True)
os.environ.update(LP_NUM_THREADS="6", OMP_NUM_THREADS="6", CARGO_BUILD_JOBS="6", RAYON_NUM_THREADS="6")
size = int(os.getenv("SIZE", 384))


def view(name, angle, el, dist, aim, ratio=1, sun=32, tint=None, take=None):
    if sys.argv[2:] and name not in sys.argv[2:]:
        return
    az = 70
    yaw = az - 180 + angle
    c, s = cos(radians(yaw)), sin(radians(yaw))
    x, y, z = aim
    to = x * c + z * s, y, z * c - x * s
    a, e = radians(az), radians(el)
    at = tuple(t + dist * d for t, d in zip(to, (sin(a) * cos(e), sin(e), cos(a) * cos(e))))
    pose = f"base:0,{yaw},0"
    if name in ("step", "reverse", "lunge"):
        take = ("lunge" if name == "lunge" else "step", 0)

    def vector(p):
        return ",".join(f"{x:.7f}" for x in p)

    dims = (
        f"{int(size * ratio)}x{size}" if dist < 25 else "540x1080" if air else "400x1080" if heavy else "128x848"
    )
    print("Taking", name, flush=True)
    t = time.monotonic()
    if not tint and (os.getenv("BLUE") or heavy or air) and name != "neutral":
        tint = "0.16,0.4,0.85"
    render(
        [
            *(["tint=" + tint] if tint else []),
            f"pack={root}/{model}.pack",
            f"shape={model}",
            "level=0",
            *(["take=" + take[0], f"time={take[1]}"] if take else []),
            "at=" + vector(at),
            "to=" + vector(to),
            "size=" + dims,
            f"sun={sun}",
            "look=faded",
            "bend=" + pose,
            "name=halcyon-" + name,
        ],
    )
    path = engine / f"target/reports/halcyon-{name}.png"
    path.replace(folder / (name + ".png"))
    print(name, round(time.monotonic() - t, 1), "seconds", flush=True)


if air:
    view("front", 26, 39, 10.92, (0, 0, -0.61), 1.39, 46)
    view("overhead", 0, 87, 11.42, (0, 0, 0), 1.16, 57)
    view("back", 152, 20, 10.59, (0, 0, 0.16), 1.53)
    view("side", 88, 7, 9.81, (0, 0, 0), 1.56)
    for team, rgb in [
        ("blue", ".16,.4,.85"),
        ("red", ".97,.14,.10"),
        ("teal", ".04,.83,.76"),
        ("yellow", "1,.85,.03"),
    ]:
        view("under-" + team, 19, -61, 11.54, (0, 0, -0.43), 1.32, 14, rgb)
    view("below", 19, -61, 11.54, (0, 0, -0.43), 1.32, 14)
    view("25m", 29, 42, 25, (0, 0, -0.45), 1, 47)
    view("fly", 17, 42, 11.32, (0, 0, -0.46), 1.45, 50, take=("flight", 0.24))
    view("cannon", 12, 2, 0.5, (1.504, -0.341, -1.442), 1.3, 19)
    view("pilot", 31, 23, 0.5, (0, 0.826, -1.735), 1.31, 36)
    view("root", 24, 67, 0.5, (1.44, 0.714, 0.244), 1.32, 48)
    view("silk", 63, 32, 0.5, (4.229, -0.48, -1.513), 1.3, 49)
    view("deck", 21, 43, 3.25, (0, 0.423, -1.683), 1.37, 52)
    view("wing", 58, 41, 4.85, (2.735, -0.07, -0.511), 1.5, 47)
    view("tail", 141, 13, 3.4, (1.22, 0.24, 2.94), 1.4)
    view("iris", 17, -65, 0.5, (0, -0.959, -1.03), 1.25, 12)
    view("lift", 22, 8, 12.72, (0, -0.96, -0.39), 1.42, 36, take=("lift", 1))
    view("spin", 32, 15, 13.27, (0, 0, -0.19), 1.4, 30, take=("hover", 0.31))
elif heavy:
    view("front", 28, 18, 7.83, (0, 1.53, 0), 1.22)
    view("side", 90, 7, 6.51, (0, 1.72, 0), 1.2)
    view("back", 146, 21, 7.87, (0, 1.62, 0), 1.25)
    view("overhead", 24, 53, 7.96, (0, 1.64, 0), 1.2, 51)
    view("25m", 25, 31, 25, (0, 2, 0))
    view("gun", 21, 4, 0.5, (1.567, 3.179, -1.226), 1.24, 23)
    view("face", 14, 12, 0.5, (0, 2.46, -0.934), 1.24, 29)
    view("foot", 44, 6, 0.5, (1.9, 0.15, -1.613), 1.36, 23)
    view("joint", 4, 6, 0.5, (1.056, 1.43, -1.321), 1.28, 18)
    view("plinth", 137, 34, 0.5, (0.402, 2.164, 1.048), 1.27, 42)
    view("plate", 37, 35, 0.5, (2.06, 3.333, -0.17), 1.24, 38)
    view("mantle", 68, 33, 2.93, (1.69, 3.18, 0), 1.32)
    view("helm", 2, 11, 7.21, (0, 1.77, 0), 1.25)
    view("hinge", 67, 24, 1.9, (1.35, 1.45, -1.15), 1.22)
    view("run", 39, 10, 7.74, (0, 1.62, 0), 1.3, take=("run", 0.16))
    view("stride", 66, 8, 7.4, (0, 1.77, 0), 1.3, take=("walk", 1.75))
    view("blast", 41, 13, 8.11, (0, 1.64, -0.32), 1.29, take=("shot", 0.2))
elif walker:
    view("run", 54, 9, 5.88, (0, 1.26, -0.05), 1.45, take=("run", 0.12))
    view("walking", 54, 9, 5.88, (0, 1.26, -0.05), 1.45, take=("walk", 0.2))
    if "valve" in sys.argv:
        view("valve", 78, 27, 1.88, (0.4, 2.07, -0.03), 1.24)
    view("front", 19, 13, 4.78, (0, 1.24, -0.11), 1.22)
    view("side", 90, 6, 4.64, (0, 1.24, -0.16), 1.10)
    view("back", 151, 13, 4.93, (0, 1.22, 0), 1.2)
    view("40m", 24, 29, 40, (0, 1.5, 0))
    view("eye", 11, 4, 0.5, (0, 1.704, -0.81), 1.32, 18)
    view("hood", 63, 21, 0.5, (0.596, 2.097, -0.25), 1.23, 33)
    view("lance", 58, 8, 0.5, (0.087, 0.889, -0.88), 1.39, 22)
    view("foot", 20, 8, 0.5, (1.19, 0.178, -1.143), 0.92, 24)
    view("plume", 72, 17, 0.5, (0.057, 2.875, 0.702), 1.43, 25)
    if "step" in sys.argv:
        view("step", 29, 7, 4.92, (0, 1.29, 0), 1.25)
    if "reverse" in sys.argv:
        view("reverse", 127, 6, 4.99, (0, 1.39, 0), 1.2)
    if "bearing" in sys.argv:
        view("bearing", -44, 3, 0.5, (0.475, 0.851, -0.614), 1.23, 19)
    if "knee" in sys.argv:
        view("knee", 38, 8, 0.5, (1.051, 1.435, -0.996), 1.21, 28)
else:
    view("run", 57, 9, 3.68, (0, 0.97, 0.08), 1.5, take=("run", 0.12))
    view("walking", 57, 9, 3.62, (0, 1.02, 0.08), 1.4, take=("walk", 0.3))
    if "thigh" in sys.argv:
        view("thigh", 40, 10, 0.5, (0.291, 0.952, -0.24), 1.28, 23)
    if "chest" in sys.argv[2:]:
        view("chest", 28, 7, 0.5, (0.078, 1.61, -0.21), 1.4, 24)
    view("front", 24, 10, 3.05, (-0.11, 1.09, -0.10), 1.18)
    view("face", 18, 2, 0.5, (0, 2.02, -0.21), 1, 18)
    view("shoulder", 57, 26, 0.5, (0.4, 1.80, -0.119), 1.28)
    view("hand", 17, -11, 0.5, (0.73, 1.06, -0.359), 1.4, 19)
    view("side", 90, 6, 2.76, (0, 1.12, -0.25), 1.06)
    view("back", 145, 11, 2.95, (0.09, 1.09, -0.11), 1.1)
    view("foot", 41, 9, 0.5, (0.337, 0.148, -0.321), 1.22, 24)
    view("sash", -14, 6, 0.5, (0, 0.848, -0.25), 0.85)
    view("40m", 28, 23, 40, (0, 1.1, -0.10))
    if "lunge" in sys.argv:
        view("lunge", -49, 15, 3.45, (0, 1.12, -0.87), 1.4)

if "neutral" in sys.argv:
    if air:
        view("neutral", 26, 39, 10.92, (0, 0, -0.61), 1.39, 46)
    elif heavy:
        view("neutral", 28, 18, 7.83, (0, 1.53, 0), 1.22)
    elif walker:
        view("neutral", 24, 19, 4.78, (0, 1.24, -0.11), 1.22)
    else:
        view("neutral", 24, 10, 3.05, (-0.11, 1.09, -0.1), 1.18)
for team, rgb in [
    ("blue", "0.16,0.4,0.85"),
    ("red", ".97,.14,.10"),
    ("teal", ".04,.83,.76"),
    ("yellow", "1,.85,.03"),
]:
    if (heavy or air) and "distance" in sys.argv[2:]:
        sys.argv.append(team + "-60m")
        view(team + "-60m", 18, 48, 60, (0, 0 if air else 2, 0), 1.0, 47, rgb)
    if team in sys.argv[2:]:
        if air:
            view(team, 19, 55, 12.32, (0, 0, -0.48), 1.36, 51, rgb)
            continue
        if heavy:
            view(team, 24, 33, 8.21, (0, 1.61, 0), 1.22, 39, rgb)
            continue
        if walker:
            view(team, 20, 31, 4.98, (0, 1.24, -0.11), 1.13, 41, rgb)
            continue
        view(team, 28, 21, 3.18, (-0.07, 1.07, -0.11), 1.13, 35, rgb)
if "palm" in sys.argv[2:]:
    view("palm", -42, -14, 0.5, (0.62, 1.035, -0.348), 1.26, 21)

if heavy and "cycle" in sys.argv[2:]:
    # Fixed camera in the walker's frame. Ground travel is measured by contact.py.
    for i in range(16):
        name = f"pace-{i:02}"
        sys.argv.append(name)
        view(name, 62, 9, 7.68, (0, 1.66, 0), 1.35, take=("walk", i / 8))

for label in ["stand", "walk", "shot"] if heavy else ["straighten"] if walker else []:
    if label in sys.argv[2:]:
        render(
            [
                f"pack={root}/{model}.pack",
                f"shape={model}",
                "take=" + label,
                "level=0",
                "tint=0.16,0.4,0.85",
                "size=2048x1024",
                "look=faded",
                "sun=32",
                "name=halcyon-" + label,
            ]
        )
        (engine / f"target/reports/halcyon-{label}.png").replace(folder / (label + ".png"))

if "films" in sys.argv:
    # Camera rides with the root, just as shot's take preview does.
    # One image per stored moment, no second interpolation by the encoder.
    films = folder / "films"
    films.mkdir(exist_ok=True)
    if air:
        clips = {"hover": 60, "flight": 30, "lift": 60}
        angle, el, distance, target = 25, 34, 13.65, (0, -0.46, -0.43)
    elif heavy:
        clips = {"stand": 60, "walk": 60, "run": 18, "shot": 30}
        angle, el, distance, target = 54, 11, 7.26, (0, 1.63, 0)
    elif walker:
        clips = {"walk": 36, "run": 14, "straighten": 30}
        angle, el, distance, target = 35, 13, 5.58, (0, 1.33, -0.1)
    else:
        clips = {"walk": 30, "run": 14, "charge": 14}
        angle, el, distance, target = 27, 13, 3.53, (0, 1.0, 0)
    for clip, count in clips.items():
        if os.getenv("CLIPS") and clip not in os.environ["CLIPS"].split(","):
            continue
        folder = films / clip
        folder.mkdir(exist_ok=True)
        for i in range(count):
            frame = f"{i:03}"
            sys.argv.append(frame)
            view(
                frame,
                151 if clip == "charge" else 32 if clip in ("stand", "shot") else angle,
                el,
                distance,
                target,
                1.6,
                34,
                "0.16,0.4,0.85",
                ("run" if clip == "charge" else clip, i / 30),
            )
        subprocess.run(
            [
                "ffmpeg",
                "-loglevel",
                "error",
                "-y",
                "-framerate",
                "30",
                "-i",
                str(folder / "%03d.png"),
                "-c:v",
                "libx264",
                "-threads",
                "4",
                "-crf",
                "14",
                "-pix_fmt",
                "yuv420p",
                str(films / (clip + ".mp4")),
            ],
            check=True,
        )
