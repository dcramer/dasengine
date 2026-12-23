"""Make another field count from the compressed 82 master, with its window mapping."""
from _shaft_motion import BIND
from _shaft_finish import furnace
from _medlift_shop import derive, Path, art
import sys

args=sys.argv[sys.argv.index("--")+2:]
if len(args)!=1 or not args[0].isdecimal() or int(args[0])<1:
    raise art.ArtError("Give one positive triangle count after shaft_reduce.py")
master=Path.home()/".local/share/claimfall-models/roughneck-2/roughneck-2.blend"
with furnace(BIND["head"]):
    derive(int(args[0]),master=master,name="roughneck-2")
