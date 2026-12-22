"""The two hands move to the grips under engine bone turns in views.py."""
from _worker import *

with stage("roughneck",1.9,True):
    worker()
with stage("roughneck-rifle",.4):
    rifle()
for scale in (False,True):
    with stage("carry-scale" if scale else "carry",1.9,True):
        worker()
        with move(CARRY):
            rifle()
        if scale:
            scale_figure((.871,0,.784),-42)
