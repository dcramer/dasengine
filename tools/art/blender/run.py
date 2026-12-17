"""Runs one script, and says what was wrong in one line. `cargo das art` calls it."""

import os
import runpy
import sys
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
sys.stdout.reconfigure(line_buffering=True)
script = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
try:
    import das_art
    if script.endswith(".blend"):
        das_art.from_file(script)
    else:
        sys.path.insert(1, os.path.dirname(script))
        runpy.run_path(script, run_name="__main__")
    if not das_art.MADE:
        raise das_art.ArtError("it made nothing. Put the parts inside of: with asset(\"name\"):")
except BaseException as problem:
    own = [f for f in traceback.extract_tb(problem.__traceback__) if f.filename == script]
    where = f"{script}:{own[-1].lineno}: " if own else f"{script}: "
    if type(problem).__name__ != "ArtError":
        traceback.print_exc()
    inner = traceback.extract_tb(problem.__traceback__)[-1]
    inner = "" if type(problem).__name__ == "ArtError" else f" (at {os.path.basename(inner.filename)}:{inner.lineno})"
    print(f"FAILED {where}{type(problem).__name__}: {problem}{inner}")
    sys.exit(3)
