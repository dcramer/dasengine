"""Compare successive exports with the same level, light and focal length."""

from math import sin, cos, radians
from pathlib import Path
from subprocess import run
import os
import shlex
import sys

engine = Path(os.getenv("DAS_ENGINE_ROOT", "."))
root = Path("target/glut").resolve()
model = os.environ.get("GLUT_MODEL", "nipper")
needler = model == "needler"
folder = root / model / sys.argv[1]
folder.mkdir(parents=True, exist_ok=True)
os.environ.update(LP_NUM_THREADS="8", CARGO_BUILD_JOBS="8", OMP_NUM_THREADS="8")
stride = (
    "upper.l:-42,0,0;fore.l:9,0,0;wrist.l:33,0,0;upper.r:24,0,8;fore.r:9,0,0;"
    "wrist.r:-21,0,0;femur.l:27,0,0;tibia.l:-32,0,0;heel.l:25,0,0;femur.r:-17,0,3;"
    "tibia.r:-10,0,0;heel.r:-6,0,0;pastern.r:25,0,0;lift.l:1,2,3;lift.r:6,-3,-3;hook.l:27,13,0;"
    "hook.r:13,-18,0;head:6,-3,0;jaw.r:-7,-8,0;jaw.l:-7,8,0;tail1:-9,20,0;tail2:9,14,0;"
)


recoil = (
    "lumbar:8,0,0;chest:12,-5,0;neck:-13,0,0;head:-6,0,0;jaw:-14,0,0;"
    "upper.r:-28,-6,7;fore.r:-12,4,0;upper.l:-12,8,-13;fore.l:8,0,0;"
    "gate.r:-31,16,52;gate.l:-31,-16,-52;barbs.r:-20,-14,7;barbs.l:-20,14,-7;"
)


def shot(label, angle, el, distance, aim, size="960x720", sun=34, extra=()):
    if sys.argv[2:] and label not in sys.argv[2:]:
        return
    if os.getenv("SMALL"):
        size = "x".join(str(int(int(v) * 0.67)) for v in size.split("x"))
    az = 82
    yaw = az - 180 + angle
    c, s = cos(radians(yaw)), sin(radians(yaw))
    x, y, z = aim
    target = x * c + z * s, y, z * c - x * s
    a, e = radians(az), radians(el)
    camera = tuple(t + distance * v for t, v in zip(target, (sin(a) * cos(e), sin(e), cos(a) * cos(e))))
    pose = (stride if label == "run" else recoil if label in ("fire", "open") else "") + f"base:0,{yaw},0"

    def vec(p):
        return ",".join(f"{v:.7f}" for v in p)

    args = [
        "taskset",
        "-c",
        "16-23",
        "cargo",
        "das",
        "shot",
        "pack=" + os.getenv("GLUT_PACK", str(root / (model + ".pack"))),
        f"shape={model}",
        "level=0",
        "floor=-6" if model == "skimmer" else "floor=0",
        "at=" + vec(camera),
        "to=" + vec(target),
        "size=" + size,
        f"sun={sun}",
        "look=faded",
        "bend=" + pose,
        "name=glut-" + label,
        *extra,
        *([os.environ["GLUT_TINT"]] if os.environ.get("GLUT_TINT") else []),
    ]
    print(label, flush=True)
    run(["sg", "render", "-c", shlex.join(args)], cwd=engine, check=True)
    src = engine / Path(f"target/reports/glut-{label}.png")
    dest = folder / (label + ".png")
    if label == "40m":
        run(["convert", src, "-gravity", "center", "-crop", "160x110+0+0", "+repage", dest], check=True)
    else:
        src.replace(dest)


if model == "old-hunger":
    teal = ["tint=0.03,0.94,0.82"]
    shot("front", 21, 8, 14.7, (0, 3.25, -1.43), "1320x1000")
    shot("low", -19, -9, 12.41, (0, 3.32, -1.75), "1392x960", 23, teal)
    shot("side", 90, 5, 14.86, (0, 3.42, -1.52), "1424x900")
    shot("back", 141, 21, 15.3, (0, 3.34, -1.31), "1184x865")
    shot("over", 33, 53, 15.55, (0, 3.43, -1.38), "1256x1024", 44, teal)
    shot("30m", 42, 24, 30, (0, 3.4, -1.46), "880x820", 35, teal)
    shot("head", 34, 1, 0.5, (0.87, 3.44, -4.56), "840x708", 21)
    shot("bite", 12, 0, 0.5, (0.2, 2.76, -4.86), "864x672", 19)
    shot("weapon", 79, 12, 0.5, (3.81, 1.25, -5.01), "880x688", 24)
    shot("foot", 32, 9, 0.5, (2.04, 0.39, -2.84), "872x680", 29)
    shot("leg", 82, 3, 0.5, (2.62, 1.26, -1.46), "864x688", 22)
    shot("spine", 112, 57, 0.5, (1.77, 6.43, 0.46), "816x624")
    shot("fore", -6, -3, 13.8, (0, 3.27, -1.77), "1432x992", 21, teal)
    shot("under", -72, -12, 0.5, (-2.19, 0.91, 1.75), "864x696", 17)
    shot("scar", 32, 0, 0.5, (0.65, 3.19, -4.76), "864x710", 19)
    shot("gate", 13, -12, 13.51, (0, 3.47, -1.48), "1472x1008", 18, teal)
    shot("fold", 73, -4, 0.5, (2.52, 1.64, -1.09), "864x692", 17)
    shot("tip", 38, 8, 0.5, (1.31, 1.54, -7.29), "860x698", 22)
    shot("hoof", 7, 17, 0.5, (1.94, 0.47, -2.73), "836x712", 23)
    shot("player", 86, -25, 4.63, (1.93, 3.4, -0.81), "920x1008", 23)
    shot("door", 77, 9, 2.12, (2.55, 4.44, 0.47), "832x816", 24)
    shot("sign", -58, 12, 2.42, (-3.16, 5.25, -1.47), "880x784", 29)
    shot("lice", 96, 7, 0.61, (2.71, 1.06, -1.64), "834x720", 18)
    shot("armour", 103, -4, 0.5, (2.89, 1.99, -1.32), "800x680", 27)
    for take in ["stand", "walk", "sweep", "charge"]:
        shot(take, 0, 0, 1, (0, 0, 0), "1616x960", 34, ["take=" + take, *teal])
    shot("strike", 19, 14, 15, (0, 3.34, -1.68), "1368x984", 32, ["take=sweep", "time=1.08", *teal])
elif model == "skimmer":
    teal = ["tint=0.03,0.94,0.82"]
    shot("front", 32, 6, 6.02, (0, 1.76, 0), "1344x950", 34, teal)
    shot("side", 88, 5, 6.09, (0, 1.68, 0), "1032x881")
    shot("back", 153, 15, 6.59, (0, 1.8, 0), "1308x907")
    shot("over", 23, 62, 6.6, (0, 1.88, 0), "1200x909", 45, teal)
    shot("hunt", 19, -7, 5.89, (0, 2.13, 0), "1672x1296", 21, ["take=hover", "time=0.141", *teal])
    shot("sky", 41, -69, 6.34, (0, 1.79, 0), "1352x992", 61)
    shot("rise", -48, -22, 6.58, (0, 2.18, 0), "1512x1092", 41, ["take=hover", "time=0.129", *teal])
    shot("below", -36, -39, 6.55, (0, 1.79, 0), "1284x914", 59, teal)
    shot("25m", 17, 43, 25, (0, 1.8, 0), "958x897", 37, teal)
    shot("elbow", 28, -8, 0.5, (2.18, 2.578, -0.266), "830x688", 20)
    shot("wrist", 17, 24, 0.5, (1.298, 2.682, -0.574), "830x688", 29)
    shot("eye", 43, 2, 0.5, (0.265, 2.166, -1.035), "830x688", 22)
    shot("plume", -49, 10, 0.5, (-0.09, 1.786, -1.414), "836x688", 31)
    shot("mouth", -8, -2, 0.5, (0, 1.94, -1.1), "830x694", 19)
    shot("tail", 23, 5, 0.5, (0.049, 0.624, -0.897), "812x670", 27)
    shot("skin", 11, 62, 0.5, (1.93, 2.639, 0.203), "856x700", 40, teal)
    shot("digit", 172, 8, 0.5, (2.32, 2.112, 1.49), "876x722", 24)
    shot("backplate", 122, 25, 0.5, (0.387, 2.295, 0.361), "904x698", 33)
    for take in ["hover", "flight", "throw"]:
        t = {"hover": 0.18, "flight": 0.28, "throw": 0.868}[take]
        shot(
            take,
            47 if take == "throw" else 27,
            9,
            7.34,
            (0, 1.96, -0.45 if take == "throw" else 0),
            "1224x894",
            26,
            ["take=" + take, "time=" + str(t), *teal],
        )
elif needler:
    shot("front", 26, 12, 3.06, (0, 1.064, -0.042), "994x968")
    shot("side", 90, 4, 3.11, (0, 1.073, -0.018), "1056x948")
    shot("back", 143, 16, 3.21, (0, 1.02, 0.042), "992x948")
    shot("head", 27, 3, 0.5, (0.058, 1.396, -0.751), "960x720", 18)
    shot("scythe", 70, 4, 0.5, (0.728, 1.043, -0.792), "896x784", 26)
    shot("foot", -56, 13, 0.5, (-0.521, 0.124, 0.265), "816x664", 23)
    shot("spine", 132, 28, 0.5, (0.33, 1.466, 0.236), "912x740")
    shot("hood", 12, 48, 0.5, (0.015, 1.834, -0.407), "864x740", 40)
    for take in ["crawl", "slither"]:
        shot(take, 0, 0, 1, (0, 0, 0), "1504x868", 32, ["take=" + take])
    shot("fire", 61, 14, 3.38, (0, 1.166, 0.131), "1080x960")
    shot("open", 117, 20, 1.54, (0.18, 1.48, 0.412), "1144x850")
    shot("40m", 43, 20, 40, (0, 1, 0.075), "256x1440")
else:
    shot("front", 29, 15, 2.02, (0.03, 0.505, 0.10), "1136x852")
    shot("side", 90, 9, 1.94, (0.045, 0.552, 0.193), "1064x720")
    shot("back", 141, 16, 2.12, (0.06, 0.488, 0.212))
    shot("head", 24, 1, 0.5, (0.04, 0.368, -0.631), "960x720", 12)
    shot("scythe", 76, 7, 0.5, (0.505, 0.846, -0.516), "928x776")
    shot("foot", -48, 14, 0.5, (-0.28, 0.132, -0.45), "776x600", 23)
    shot("spine", 148, 76, 0.5, (0, 0.757, -0.099), "896x680")
    for take in ["walk", "run"]:
        shot(take + "-sheet", 0, 0, 1, (0, 0, 0), "1504x868", 32, ["take=" + take])
    shot("run", 58, 12, 2.34, (0.028, 0.615, 0.114), "1120x768")
    shot("40m", 51, 19, 40, (0, 0.524, 0.144), "256x1440")
