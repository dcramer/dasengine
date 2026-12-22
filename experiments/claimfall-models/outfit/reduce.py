"""Re-export the saved masters. Pass the two requested triangle counts after this filename."""
import sys
import _mill

args = sys.argv[sys.argv.index("--")+2:]
if len(args)!=2 or any(not value.isdecimal() or int(value)<1 for value in args):
    raise _mill.art.ArtError("Pass positive suit and rifle triangle counts after reduce.py")
_mill.export(*map(int,args),review=False)
