"""Works ambulance, two banks of four rescue cradles."""
from _bus import *

art.BONES.clear()
art.ENDS.clear()
art.BONES.extend((k,p,tuple(centre(k))) for k,(p,_) in REST.items())
if art._export.__name__=="_export":
    from _medlift_shop import save
    art._export=save
with asset("medlift",bend=35),bone("base"):
    hull()
    inside()
    cab()
    tail()
    door()
    projector()
    for s,k in SIDES_NAMED:
        foil(s)
        engine(s,k)
        bogies(s,k)
        row(s,k)
