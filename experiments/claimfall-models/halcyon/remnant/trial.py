"""Use in Blender from the repository root, starting with an empty scratch scene."""

import sys
import runpy
import io
import contextlib
from pathlib import Path

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
sys.path[:0] = [str(here), str(here.parent / "opera"), str(here.parent)]
import stage

name = "duelist-3"


def master(edition=9):
    return stage.build(name, edition)


def export(budget=998000):
    """Run once per build or on a fresh working copy of a stored master."""
    return stage.ship_trial(budget)


def verify(edition=9):
    """After round.zsh, read the new GLB and pack in the same session."""
    folder = Path("target/halcyon") / name / f"r{edition}"
    old = sys.argv
    try:
        for file, checks in [
            ("proof.log", [(here.parent / "proof.py", [f"r{edition}"]), (here.parent / "contact.py", [])]),
            ("floor.log", [(here / "clearance.py", [])]),
        ]:
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                for path, args in checks:
                    sys.argv = ["blender", "--", name, *args]
                    runpy.run_path(str(path), run_name="__main__")
            (folder / file).write_text(output.getvalue())
    finally:
        sys.argv = old
