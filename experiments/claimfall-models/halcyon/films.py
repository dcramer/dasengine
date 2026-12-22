"""Feed a sequence of camera positions to the engine with one renderer per pack."""

from pathlib import Path
from math import sin, cos, radians
import subprocess, sys, os, shlex

out = Path("target/halcyon")
blue = (0.16, 0.4, 0.85)
origin = (0, 0, 0, 0, 1)


def run(packs, frames, size=(544, 336)):
    command = ["taskset", "-c", "24-29", str(out / "review"), *map(str, size), *map(str, packs)]
    subprocess.run(["sg", "render", "-c", shlex.join(command)], input="".join(frames), text=True, check=True)


def still(
    path, clip, eye, to, seconds=0, floor=0, fov=0.9, tint=blue, sun=(0.71, 0.7, -0.65), bodies=(origin,), lamps=()
):
    path.parent.mkdir(exist_ok=True, parents=True)
    values = [path, clip, *eye, *to, *tint, *sun, seconds, floor, fov]
    for item in (*bodies, *lamps):
        values.extend(item)
    return " ".join(map(str, values)) + "\n"


def encode(folder, length, fps=30):
    subprocess.run(
        [
            "ffmpeg",
            "-loglevel",
            "error",
            "-y",
            "-threads",
            "3",
            "-framerate",
            str(fps),
            "-i",
            str(folder / "%03d.png"),
            "-frames:v",
            str(length),
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            "libx264",
            "-threads",
            "4",
            "-crf",
            "14",
            str(folder.with_suffix(".mp4")),
        ],
        check=True,
    )
    # Show eight equally spaced samples from each angle together.
    return [str(folder / f"{i * length // 8:03}.png") for i in range(8)]


def sheet(samples, path):
    subprocess.run(
        ["montage", *samples, "-tile", "4x", "-geometry", "260x176+1+1", "-background", "#28282b", str(path)],
        check=True,
    )


def orbit(angle, el, dist, to):
    a, e = radians(angle), radians(el)
    return tuple(v + dist * d for v, d in zip(to, (sin(a) * cos(e), sin(e), -cos(a) * cos(e))))


def all_views(name):
    rd, y, d, clips = {
        "duelist": ("pace", 1, 3.72, dict(walk=30, run=14, lunge=3)),
        "strider": ("pace", 1.32, 5.64, dict(walk=36, run=14, straighten=30, step=3)),
        "bulwark": ("r8", 1.66, 7.6, dict(stand=60, walk=60, run=18, shot=30)),
        "threshold-solid": ("proxy", 5.85, 27.8, dict(idle=60, open=60, gate=60, **{"open-gate": 60}, passage=60)),
        "kite": ("k7", -0.38, 13.62, dict(hover=60, flight=30, lift=60)),
    }[name]
    root = out / name / rd / "films"
    target = (0, y, -0.38 if name == "kite" else 0)
    seq = []
    views = {}
    for clip, n in clips.items():
        if clip == "lunge":
            target = (0, 1.0, -0.82)
            d = 4.6
        views[clip] = []
        for key, a, e in [("", 32, 34 if name == "kite" else 13), ("-rear", 158, 11), ("-above", 21, 76)]:
            folder = root / (clip + key)
            views[clip].append(folder)
            for i in range(n):
                seq.append(
                    still(
                        folder / f"{i:03}.png",
                        clip,
                        orbit(a, e, d, target),
                        target,
                        i / 30,
                        -18 if name == "kite" else 0,
                        sun=(0.6, 0.76, 0.65 if key == "-rear" else -0.65),
                    )
                )
    run([out / (name + ".pack")], seq)
    for clip, n in clips.items():
        sheet(sum([encode(folder, n) for folder in views[clip]], []), root / (clip + ".png"))


if __name__ == "__main__":
    for name in sys.argv[1:]:
        all_views(name)
