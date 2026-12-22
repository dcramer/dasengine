"""Compare successive exports with the same level, light and focal length."""

from math import sin, cos, radians
from pathlib import Path
from subprocess import run
import os
import sys

engine = Path(os.getenv("DAS_ENGINE_ROOT", "."))
root = Path("target/glut").resolve()
folder = root / "nipper" / sys.argv[1]
folder.mkdir(parents=True, exist_ok=True)
os.environ.update(LP_NUM_THREADS="8", CARGO_BUILD_JOBS="8", OMP_NUM_THREADS="8")
stride = (
    "upper.l:-42,0,0;fore.l:9,0,0;wrist.l:33,0,0;upper.r:24,0,8;fore.r:9,0,0;"
    "wrist.r:-21,0,0;femur.l:27,0,0;tibia.l:-32,0,0;heel.l:25,0,0;femur.r:-17,0,3;"
    "tibia.r:-10,0,0;heel.r:-6,0,0;pastern.r:25,0,0;lift.l:1,2,3;lift.r:6,-3,-3;hook.l:27,13,0;"
    "hook.r:13,-18,0;head:6,-3,0;jaw.r:-7,-8,0;jaw.l:-7,8,0;tail1:-9,20,0;tail2:9,14,0;"
)


def shot(label, angle, el, distance, aim, size="960x720", sun=34):
    if sys.argv[2:] and label not in sys.argv[2:]:
        return
    if os.getenv("SMALL"):
        size = "x".join(str(int(int(v) * 0.67)) for v in size.split("x"))
    az = 82
    yaw = az - 180 + angle
    c, s = cos(radians(yaw)), sin(radians(yaw))
    x, y, z = aim
    target = x * c + z * s, y + 0.0448, z * c - x * s
    a, e = radians(az), radians(el)
    camera = tuple(t + distance * v for t, v in zip(target, (sin(a) * cos(e), sin(e), cos(a) * cos(e))))
    pose = (stride if label == "run" else "") + f"base:0,{yaw},0;base:180,0,0;stage:180,0,0"

    def vec(p):
        return ",".join(f"{v:.7f}" for v in p)

    args = [
        "taskset",
        "-c",
        "16-23",
        "cargo",
        "das",
        "shot",
        f"pack={root}/nipper.pack",
        "shape=nipper",
        "level=0",
        "at=" + vec(camera),
        "to=" + vec(target),
        "size=" + size,
        f"sun={sun}",
        "look=faded",
        "bend=" + pose,
        "name=glut-" + label,
    ]
    print(label, flush=True)
    run(args, cwd=engine, check=True)
    src = engine / Path(f"target/reports/glut-{label}.png")
    dest = folder / (label + ".png")
    if label == "40m":
        run(["convert", src, "-gravity", "center", "-crop", "160x110+0+0", "+repage", dest], check=True)
    else:
        src.replace(dest)


shot("front", 29, 15, 2.02, (0.03, 0.505, 0.10), "1136x852")
shot("side", 90, 9, 1.94, (0.045, 0.552, 0.193), "1064x720")
shot("back", 141, 16, 2.12, (0.06, 0.488, 0.212))
shot("head", 24, 1, 0.5, (0.04, 0.368, -0.631), "832x624", 18)
shot("scythe", 76, 7, 0.5, (0.505, 0.846, -0.516), "928x776")
shot("foot", -48, 14, 0.5, (-0.28, 0.132, -0.45), "776x600", 23)
shot("spine", 148, 76, 0.5, (0, 0.757, -0.099), "896x680")
shot("run", 58, 12, 2.34, (0.028, 0.615, 0.114), "1120x768")
shot("40m", 51, 19, 40, (0, 0.524, 0.144), "256x1440")
