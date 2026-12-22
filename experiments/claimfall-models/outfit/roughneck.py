"""Generate both working masters and derive the field meshes from those files."""
from _miner import *
import os
import _mill

build = art._export.__name__ == "_export"
if build:
    art._export = _mill.scene

with shape(_mill.GUN):
    for name in ("slide1","slide2","magazine"):
        art.BONES.append((name,"base",(0,-.055,-.159)))
    rifle(True)
with shape(_mill.SUIT,warden=True):
    for s,k in [(-1,".l"),(1,".r")]:
        art.BONES.append(("shell"+k,"chest",(s*.42,1.57,-.05)))
    worker()
if build:
    if not os.getenv("CAGES_ONLY"):
        _mill.export(880000,170000)
