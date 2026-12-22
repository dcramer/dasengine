"""Review boards. Private studies stay in the owner's model directory."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageOps
import os, sys

sys.dont_write_bytecode = True
from films import *

rounds = dict(votive="r2", sanctum="r3", spindle="r5", still="r3")


def group():
    # One light and true scale, with room for the small pieces against the court.
    rough = Path(os.environ.get("ROUGHNECK", out.parent / "outfit/roughneck.pack"))
    files = [out / (k + ".pack") for k in ("sanctum", "spindle", "still", "votive", "duelist")] + [rough]
    bodies = (
        origin,
        (-17, 0, -11, -21, 1),
        (21, 0, -4, 25, 1),
        (-1.5, 0, -21, -24, 1),
        (1.3, 0, -20.4, -3, 1),
        (-3.9, 0, -20, 5, 1),
    )
    frames = [
        still(
            out / "base.png",
            "passage",
            (1, 6, -49),
            (2, 9, 0),
            0.44,
            fov=0.702,
            bodies=bodies,
            sun=(-0.46, 0.88, -0.75),
        ),
        still(out / "base-high.png", "idle", (-6, 32, -57), (2, 4, -5), 0.56, fov=0.704, bodies=bodies),
    ]
    run(files, frames, (2688, 1512))


def boards():
    private = Path.home() / ".local/share/claimfall-models/comparisons"
    private.mkdir(exist_ok=True, mode=0o700)
    reference = Path.home() / ".local/share/claimfall-reference"
    all_images = []
    for name, r in rounds.items():
        k = 2 if name == "still" else 1
        left = Image.open(next((reference / name).glob(f"{k:02}*"))).convert("RGB")
        right = Image.open(out / name / r / "front.png").convert("RGB")
        board = Image.new("RGB", (1696, 736), "#15191c")
        for x, w, im in [(0, 668, left), (672, 1024, right)]:
            img = ImageOps.contain(im, (w, 692), Image.Resampling.LANCZOS)
            board.paste(img, (x + (w - img.width) // 2, (692 - img.height) // 2))
        draw = ImageDraw.Draw(board)
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 23)
        draw.text((20, 691), "Private study", font=font)
        draw.text((697, 691), "Halcyon   /   " + name.title(), font=font)
        board.save(private / (name + ".png"))
        all_images.append(board)
    contact = Image.new("RGB", (3392, 1472))
    for j, img in enumerate(all_images):
        contact.paste(img, ((j % 2) * 1696, (j // 2) * 736))
    contact.save(private / "first-base.png")


if __name__ == "__main__":
    if "group" in sys.argv:
        group()
    if "boards" in sys.argv:
        boards()
