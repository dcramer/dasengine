"""Generate both working masters and derive the field meshes from those files."""
from _miner import *
import _mill

build = art._export.__name__ == "_export"
if build:
    art._export = _mill.scene

with shape(_mill.GUN):
    rifle()
with shape(_mill.SUIT,warden=True):
    worker()
if build:
    _mill.export(785000,170000)
