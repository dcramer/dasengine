"""Original enamel, the porcelain kiln, and one unmatched celadon repair."""

import kiln, enamel, weather
from form import *

tint = {"side", "pile", "faded", "enamel"}
stock = dict(
    kiln.stock, **weather.stock, side=("ededed", 0.396, 0.08, 0.419), celadon=("9ebeb6", 0.244, 0.024, 0.24)
)
palette.update({k: v[0] for k, v in stock.items()})


def finish(key):
    if key in weather.stock:
        return weather.finish(key)
    if key == "side":
        return enamel.finish("side", "satin")
    if key != "celadon":
        return kiln.finish(key)
    glaze = kiln.stock["bisque"]
    try:
        kiln.stock["bisque"] = stock[key]
        mat = kiln.paint("bisque")
        mat.name = "repair celadon"
        return mat
    finally:
        kiln.stock["bisque"] = glaze
