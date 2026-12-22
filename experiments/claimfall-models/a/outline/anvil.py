from _anvil import *

for planted in (False,True):
    with shape("anvil-planted" if planted else "anvil"):
        anvil(planted)
