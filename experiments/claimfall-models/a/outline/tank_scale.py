from _anvil import *

for planted in (False,True):
    for scale in (False,True):
        name = "anvil-planted" if planted else "anvil"
        with stage(name+("-scale" if scale else ""),6.87 if planted else 3):
            anvil(planted)
            if scale:
                scale_figure((4.12,0,3.71),-42)
