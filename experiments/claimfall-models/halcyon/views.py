"""Level zero pack photographs. Camera-side lighting and the ground plane at zero."""

from math import sin, cos, radians
from pathlib import Path
import sys, os, time, subprocess, shlex

sys.dont_write_bytecode = True

root = Path("target/halcyon").resolve()
engine = Path(os.getenv("DAS_ENGINE_ROOT", "."))


def render(args):
    cmd = [os.environ["DAS_SHOT"]] if os.getenv("DAS_SHOT") else ["cargo", "das", "shot"]
    words = ["taskset", "-c", "24-29", *cmd, *args, "floor=0"]
    subprocess.run(["sg", "render", "-c", shlex.join(words)], cwd=engine, check=True)


walker = sys.argv[1] == "strider"
model = sys.argv.pop(1) if walker else "duelist"
folder = root / model / sys.argv[1]
folder.mkdir(exist_ok=True, parents=True)
os.environ.update(LP_NUM_THREADS="6", OMP_NUM_THREADS="6", CARGO_BUILD_JOBS="6", RAYON_NUM_THREADS="6")
size = int(os.getenv("SIZE", 384))
from pose import stride, step


def view(name, angle, el, dist, aim, ratio=1, sun=32, tint=None):
    if sys.argv[2:] and name not in sys.argv[2:]:
        return
    az = 70
    yaw = az - 180 + angle
    c, s = cos(radians(yaw)), sin(radians(yaw))
    x, y, z = aim
    to = x * c + z * s, y, z * c - x * s
    a, e = radians(az), radians(el)
    at = tuple(t + dist * d for t, d in zip(to, (sin(a) * cos(e), sin(e), cos(a) * cos(e))))
    pose = (step if name in ("step", "reverse") else stride if name == "lunge" else "") + f"base:0,{yaw},0"

    def vector(p):
        return ",".join(f"{x:.7f}" for x in p)

    dims = f"{int(size * ratio)}x{size}" if dist < 40 else "128x848"
    print("Taking", name, flush=True)
    t = time.monotonic()
    if not tint and os.getenv("BLUE"):
        tint = "0.16,0.4,0.85"
    render(
        [
            *(["tint=" + tint] if tint else []),
            f"pack={root}/{model}.pack",
            f"shape={model}",
            "level=0",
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


if walker:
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
    if walker:
        view("neutral", 24, 19, 4.78, (0, 1.24, -0.11), 1.22)
    else:
        view("neutral", 24, 10, 3.05, (-0.11, 1.09, -0.1), 1.18)
for team, rgb in [
    ("blue", "0.16,0.4,0.85"),
    ("red", ".97,.14,.10"),
    ("teal", ".04,.83,.76"),
    ("yellow", "1,.85,.03"),
]:
    if team in sys.argv[2:]:
        if walker:
            view(team, 20, 31, 4.98, (0, 1.24, -0.11), 1.13, 41, rgb)
            continue
        view(team, 28, 21, 3.18, (-0.07, 1.07, -0.11), 1.13, 35, rgb)
if "palm" in sys.argv[2:]:
    view("palm", -42, -14, 0.5, (0.62, 1.035, -0.348), 1.26, 21)

if walker and "straighten" in sys.argv[2:]:
    # In take mode shot supplies its own side and front cameras and
    # places four copies in each quadrant, eight frames per angle.
    render(
        [
            f"pack={root}/strider.pack",
            "shape=strider",
            "take=straighten",
            "level=0",
            "size=1280x640",
            "look=faded",
            "sun=32",
            "name=halcyon-straighten",
        ],
    )
    (engine / "target/reports/halcyon-straighten.png").replace(folder / "straighten.png")
