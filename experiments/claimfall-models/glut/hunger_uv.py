"""Balance coverage of the huge upper shell against the eye-level detail."""

import numpy as np
import os
from carve import read

# Proofs combine regions to make colour and form checks cheap.
grade = float(os.getenv("HUNGER_SCALE", 1))


def atlas(high, key, p, ids):
    x, y, z = p.T

    def solid(label):
        return np.full(len(p), label)

    focus = key.startswith(("ivory.", "teeth", "shank.fore", "toes.fore", "salvage", "web", "brow", "gum"))
    if grade < 0.50 or (grade < 0.78 and not focus):
        if key.startswith("lice"):
            return solid("lice")
        if key.startswith("salvage"):
            return solid("salvage")
        if key.startswith("web"):
            return solid("web" + key[-2:])
        if key in ("eyes", "muzzle", "bascinet", "breaker", "chin", "tongue", "salvage"):
            return solid(key)
        for category in ["ivory.", "toes.", "hide.", "vault", "shank.", "teeth", "socket.", "arch", "knee."]:
            if key.startswith(category):
                return solid(category + ("r" if x.mean() > 0 else "l"))
        if key.startswith(("brow", "jaw", "gum", "hook", "orbit", "fang", "temple")):
            return solid("bite")
        return solid("barrel" + str(int(z.mean() + 4) // 2))
    if key.startswith("ivory."):
        t = read(high.data.attributes["length"].data, "value", 1)[:, 0][ids].mean(1)
        stations = [0.19, 0.28, 0.39, 0.51, 0.64, 0.78] if "great" in key else [0.23, 0.41, 0.65]
        return np.char.add(key, np.searchsorted(stations, t).astype(str))
    if key == "muzzle":
        return np.select([z > -3.96, x < 0], ["nape", "face.l"], "face.r")
    for prefix in (
        "edge",
        "spike",
        "rib",
        "ridge",
        "crest",
        "apron",
        "socket.",
        "knee.",
        "denticles.",
    ):
        if not key.startswith(prefix):
            continue
        if prefix in ("edge", "spike", "ridge", "crest", "apron"):
            return solid(prefix + str(int(key[len(prefix)]) // 2))
        if prefix == "rib":
            return solid("rib" + key[3:5])
        if prefix == "knee.":
            return solid(key[:-1])
        if prefix == "socket.":
            return solid(key[:-1] + ("rim" if key[-1] == "2" else ""))
        if prefix == "denticles.":
            return solid("burr" + key[-2:])
    if key.startswith("hide.fore"):
        return np.select(
            [y < 0.68, y < 1.3, y < 1.92, y < 2.84], [key + "foot", key + "ankle", key + "shin", key + "bend"], key
        )
    if key.startswith("hide."):
        return np.select([y < 0.68, y < 1.79], [key + "foot", key + "shin"], key)
    return solid(key)


def cost(key):
    if key.startswith(("ridge", "belly", "vault", "knee", "rib", "apron", "strut", "arch", "edge", "yoke", "temple")):
        return 0.54
    if key.startswith(("ivory", "muzzle", "toes", "chin", "brow", "web", "jaw", "shank")):
        return 1.86
    if key.startswith(("gum", "teeth", "eyes", "salvage", "lice")):
        return 2.9
    return 1.0
