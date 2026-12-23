"""Build an alternate triangle budget from the most recent saved watch."""
from _relief import BELL,coatings,HOME
from _medlift_shop import derive
import sys

args=sys.argv[sys.argv.index("--")+2:]
if len(args)!=1 or not args[0].isdecimal() or int(args[0])<1:
    raise ValueError("Supply one positive triangle budget after relief_reduce.py")
with coatings(BELL):
    derive(int(args[0]),master=HOME/"roughneck-3/roughneck-3.blend",name="roughneck-3")
