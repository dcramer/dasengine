"""Prepare the comparison plate, details and a timed silent movement reel."""

import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from reel import encode, out

dest = out / "opera"
casts = {
    "duelist-2": ("r5", ["mask", "bridge", "heel"], "idle walk run bow lunge fall"),
    "spindle-2": ("r5", ["crown", "sound", "under"], "lit dark"),
}
font = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"


def plates():
    pairs = Image.new("RGB", (1728, 1976), "#191821")
    close = Image.new("RGB", (2168, 1560), "#191821")
    for row, (model, (edition, spots, _)) in enumerate(casts.items()):
        root = out / model / edition
        pairs.paste(Image.open(root / "compare.png"), (0, 60 + row * 988))
        for j, key in enumerate(spots):
            close.paste(Image.open(root / (key + "2.png")), (724 * j, 60 + row * 780))
        title = model.split("-")[0].title()
        for plate, text, x in [
            (pairs, title + "     /     First casting", 24),
            (pairs, title + "     /     Theatre trial", 888),
            (close, title + "     /     19 cm across", 24),
        ]:
            ImageDraw.Draw(plate).text(
                (x, 11 + row * plate.height // 2), text, font=ImageFont.truetype(font, 29), fill="#f4e6ce"
            )
    pairs.save(dest / "compare.jpg", quality=97)
    close.save(dest / "hands.jpg", quality=97)


def film():
    clips = []
    for model, (edition, _, takes) in casts.items():
        base = out / model / edition / "films"
        for take in takes.split():
            path = dest / (model + "-" + take + ".mp4")
            paths = [base / (take + suffix + ".mp4") for suffix in ("", "-side", "-back", "-above")]
            caption = model.split("-")[0].title() + "     /     " + take
            grid = (
                "[0:v][1:v][2:v][3:v]xstack=inputs=4:layout=0_0|w0_0|0_h0|w0_h0,"
                "setsar=1,pad=1088:732:0:60:color=0x191821,"
                f"drawtext=fontfile={font}:text='{caption}':x=24:y=16:fontsize=24:fontcolor=0xf4e6ce"
            )
            encode(
                *[x for p in paths for x in ["-threads", "1", "-i", str(p)]],
                "-filter_complex",
                grid,
                "-threads",
                "4",
                "-c:v",
                "libx264",
                "-crf",
                "15",
                "-pix_fmt",
                "yuv420p",
                str(path),
            )
            clips.extend([path] * {"walk": 3, "run": 6, "lunge": 2}.get(take, 1))
    index = dest / "programme.txt"
    index.write_text("".join(f"file '{p.name}'\n" for p in clips))
    reel = str(dest / "opera.mp4")
    encode("-f", "concat", "-i", str(index), "-c", "copy", "-movflags", "+faststart", reel)
    encode("-threads", "4", "-i", reel, "-f", "null", "-")


if __name__ == "__main__":
    plates()
    film()
