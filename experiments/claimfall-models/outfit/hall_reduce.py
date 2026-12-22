"""Re-cut the saved assembly, keeping the same actions and material keys."""
import sys
import _hall as shop
args=sys.argv[sys.argv.index("--")+2:]
if len(args)!=1 or not args[0].isdecimal() or int(args[0])<1:
    raise shop.art.ArtError("Pass a positive triangle count after hall_reduce.py")
shop.derive(int(args[0]),master=shop.MASTER,name="muster-hall")
