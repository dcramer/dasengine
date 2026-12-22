"""Read DAS1, compare every byte of the shared skin mips and photograph joins."""

from films import *
from struct import unpack_from
import gzip, hashlib, collections
from PIL import Image, ImageDraw

sizes = {
    "duelist": (1.1, 2.65),
    "strider": (1.55, 5),
    "bulwark": (2, 6.8),
    "kite": (0, 11),
    "threshold": (7, 26),
    "threshold-solid": (4, 20),
    "votive": (1, 1.5),
    "sanctum": (10, 36),
    "spindle": (6.5, 14),
    "still": (5.6, 16),
}


def read(model):
    path = out / (model + ".pack")
    skins = collections.defaultdict(hashlib.sha256)
    with gzip.open(path, "rb") as f:
        assert f.read(4) == b"DAS1"
        while True:
            kind, n = unpack_from("<BI", f.read(5))
            if kind == 9:
                break
            chunk = f.read(n)

            def u(i):
                return unpack_from("<I", chunk, i)[0]

            if kind == 0:
                offset = 4
                slots = u(0)
                for _ in range(slots):
                    offset += 4 + u(offset)
                assert u(offset) == 1
                offset += 8 + u(offset + 4) + 24
                errors = unpack_from("<" + "f" * u(offset), chunk, offset + 4)
            if kind == 1:
                skins[u(0)].update(chunk[4:])
            if kind == 4:
                name = chunk[8 : 8 + u(4)].decode()
                if name == "float":
                    print("Float speed", unpack_from("<f", chunk, 12 + u(4))[0])
    assert len(skins) == slots
    return {digest.digest() for digest in skins.values()}, errors


def joins(name, errors):
    folder = out / name / "joins"
    mid, span = sizes[name]
    labels, shots = [], []
    for level, err in enumerate(errors[1:]):
        # OFF in crates/render/src/pack.rs. Hold the camera at the
        # boundary and force each side. Narrow the lens for distant detail.
        distance = 1500 * err
        labels.append(f"{level} / {level + 1}   {distance:.2f} m")
        target = (0, mid, 0)
        fov = min(2.7, 2 * __import__("math").atan(0.67 * span / max(distance, 0.01)))
        for i in [level, level + 1]:
            shots.append(
                still(
                    folder / f"{len(shots):02}.png",
                    f"rest@{i}",
                    orbit(32, 26, max(0.01, distance), target),
                    target,
                    0,
                    floor=-12 if name == "kite" else 0,
                    fov=fov,
                )
            )
    if not shots:
        return
    run([out / (name + ".pack")], shots, (400, 320))
    paper = Image.new("RGB", (800, len(labels) * 340), "#222323")
    pen = ImageDraw.Draw(paper)
    for j, label in enumerate(labels):
        for k in range(2):
            paper.paste(Image.open(folder / f"{2 * j + k:02}.png"), (400 * k, 340 * j))
        pen.text((300, 340 * j + 323), label)
    paper.save(folder / "sheet.png")


def actual(name, errors):
    # Match the angular scale of a 1440-line frame with 0.9 radian vertical field.
    # Narrow the sensor instead of enlarging the object.
    from math import atan, tan

    folder = out / name / "joins"
    mid, span = sizes[name]
    width = 224
    focal = 720 / tan(0.45)
    fov = 2 * atan(width / (2 * focal))
    shots = []
    entries = []
    for level, err in enumerate(errors[1:]):
        distance = 1500 * err
        if distance < span * 8:
            continue
        target = (0, mid, 0)
        entries.append((level, distance))
        for i in (level, level + 1):
            shots.append(
                still(
                    folder / f"at-{len(shots):02}.png",
                    f"rest@{i}",
                    orbit(32, 26, distance, target),
                    target,
                    0,
                    floor=-12 if name == "kite" else 0,
                    fov=fov,
                )
            )
    if not shots:
        return
    run([out / (name + ".pack")], shots, (width, width))
    paper = Image.new("RGB", (width * 2, len(entries) * (width + 22)), "#222323")
    pen = ImageDraw.Draw(paper)
    for j, (level, d) in enumerate(entries):
        for k in (0, 1):
            paper.paste(Image.open(folder / f"at-{j * 2 + k:02}.png"), (k * width, j * (width + 22)))
        pen.text((10, j * (width + 22) + width + 4), f"{name}   {level} / {level + 1}   {d:.2f} m")
    paper.save(folder / "actual.png")


if __name__ == "__main__":
    known = set()
    for name in sys.argv[1:]:
        skins, errors = read(name)
        print(
            name,
            len(skins),
            "unique,",
            len(skins - known),
            "new, joins at",
            *[round(e * 1500, 3) for e in errors[1:]],
        )
        known.update(skins)
        if os.getenv("JOINS"):
            joins(name, errors)
        if os.getenv("ACTUAL"):
            actual(name, errors)
