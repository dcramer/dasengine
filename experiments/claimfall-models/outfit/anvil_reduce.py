"""From the animated master, make both field stops at one triangle target."""
import sys
import _foundry
args=sys.argv[sys.argv.index("--")+2:]
if len(args)!=1 or not args[0].isdecimal() or int(args[0])<1:
    raise _foundry.art.ArtError("Pass a positive triangle count after anvil_reduce.py")
_foundry.derive(int(args[0]))
