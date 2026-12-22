"""Re-export a new count from an Outfit master, e.g. rigger 390000."""
from _medlift_shop import derive, Path, art
import sys

args=sys.argv[sys.argv.index("--")+2:]
if len(args)!=2 or not args[1].isdecimal() or int(args[1])<1:
    raise art.ArtError("Give the model name and a positive triangle count after claim_reduce.py")
name,count=args
master=Path.home()/".local/share/claimfall-models"/name/(name+".blend")
derive(int(count),master=master,name=name)
