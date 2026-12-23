"""Projection copies. Movement is sampled at 30 frames per second."""

from cameras import *
from reel import encode as movie

takes = {"idle": 72, "walk": 30, "run": 14, "attack": 27, "bow": 60, "fall": 42}
views = [("", 14, 10), ("-side", -76, 6), ("-back", 151, 8), ("-above", 25, 66)]
base = folder / "films"


def films(draft):
    frames = []
    for key, n in takes.items():
        for suffix, a, e in views:
            for i in range(0, n, max(n // 4, 1)) if draft else range(n):
                d = 3.17 if suffix != "-above" else 4.11
                to = (0, 1.14, -0.19)
                if key == "run":
                    to = (0, 0.988, 0.10)
                    d += 0.38
                if key == "attack":
                    to = (0, 1.18, -0.52)
                if key == "fall":
                    k = min(1, max(0, (i - 5) / 24))
                    to = (0, 1.13 - 0.36 * k, -0.31)
                    d += k * 0.15
                frames.append(
                    still(
                        base / (key + suffix) / f"{i:03}.png",
                        key,
                        orbit(a, e, d, to),
                        to,
                        i / 30,
                        sun=orbit(a - 31, 37, 1, (0, 0, 0)),
                    )
                )
    run([pack], frames)
    for key, n in takes.items():
        samples = []
        for suffix, a, e in views:
            path = base / (key + suffix)
            if draft:
                samples += [str(path / f"{i:03}.png") for i in range(0, n, max(n // 4, 1))]
            else:
                samples += encode(path, n)
        sheet(samples, base / (key + ".png"))
    if draft:
        return
    clips = []
    for key in takes:
        dest = base / (key + "-four.mp4")
        filters = (
            "[0:v][1:v][2:v][3:v]xstack=inputs=4:layout=0_0|w0_0|0_h0|w0_h0,setsar=1,pad=1088:730:0:58:color=0x20171c,drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf:text='Duelist III   /   "
            + key
            + "':fontsize=23:x=25:y=15:fontcolor=0xecd5a3"
        )
        movie(
            *[z for s, _, _ in views for z in ("-threads", "1", "-i", str(base / (key + s + ".mp4")))],
            "-filter_complex",
            filters,
            "-threads",
            "4",
            "-c:v",
            "libx264",
            "-crf",
            "14",
            "-pix_fmt",
            "yuv420p",
            str(dest),
        )
        clips.extend([dest] * dict(walk=3, run=6, attack=2).get(key, 1))
    index = base / "takes.txt"
    index.write_text("".join(f"file '{p.name}'\n" for p in clips))
    target = str(out / "duelist-3/duelist-3.mp4")
    movie("-f", "concat", "-i", str(index), "-c", "copy", "-movflags", "+faststart", target)
    movie("-threads", "4", "-i", target, "-f", "null", "-")


if __name__ == "__main__":
    films("draft" in sys.argv)
