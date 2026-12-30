"""Makes every picture of the icon from icon.svg and mark.svg. Needs Chrome and Pillow: python3 docs/brand/make.py"""
import pathlib
import subprocess
import tempfile

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
FAVICON = HERE.parents[1] / "crates/client/page/favicon.ico"
LARGE = 2048


def draw(svg, folder):
    """The drawing as a large picture, with nothing behind it."""
    page, picture = folder / "page.html", folder / "picture.png"
    page.write_text(f"<style>body{{margin:0}}svg{{display:block;width:{LARGE}px}}</style>{svg}")
    subprocess.run(
        ["google-chrome", "--headless", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
         f"--user-data-dir={folder / 'chrome'}", "--default-background-color=00000000",
         f"--window-size={LARGE},{LARGE}", f"--screenshot={picture}", page.as_uri()],
        check=True, capture_output=True)
    return Image.open(picture).convert("RGBA").crop((0, 0, LARGE, LARGE))


def at(picture, size):
    return picture.resize((size, size), Image.LANCZOS)


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
    folder = pathlib.Path(folder)
    text = (HERE / "icon.svg").read_text()
    icon = draw(text, folder)
    # Phones cut the corners themselves, so theirs is filled to the edge.
    full = draw(text.replace(' rx="14"', ""), folder)
    mark = draw((HERE / "mark.svg").read_text(), folder)

for size in (16, 32, 48, 64, 128, 256, 512, 1024):
    at(icon, size).save(HERE / f"icon-{size}.png", optimize=True)
for size in (180, 192, 512):
    at(full, size).convert("RGB").save(HERE / f"icon-full-{size}.png", optimize=True)
at(mark, 512).save(HERE / "mark-512.png", optimize=True)
sizes = [16, 32, 48]
small = [at(icon, size) for size in sizes]
small[-1].save(FAVICON, sizes=[(size, size) for size in sizes], append_images=small[:-1])
