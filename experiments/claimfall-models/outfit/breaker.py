"""Breaker, a blast suit built around a pair of pneumatic bores."""
from _breaker_parts import *

set_bones()
if art._export.__name__=="_export":
    from _breaker_shop import save
    art._export=save
with asset("breaker",bend=37):
    frame()
    helmet()
    for sign,suffix in SIDES_BY_NAME:
        drum(sign)
        drill(sign,suffix)
        lower(sign,suffix)
