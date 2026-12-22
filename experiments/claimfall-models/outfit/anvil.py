"""Both shapes come from the same articulated casting patterns."""
from _quarry import *
from _jacks import braces
from _battery import battery
from _tread import running

bones_for(REST)
if art._export.__name__=="_export":
    from _foundry import save
    art._export=save
with asset("anvil",bend=34),bone("base"):
    battery()
    braces()
    running()
