"""Rebuild telescope.clips with FFmpeg 7.0.2 and cargo das import.

Run from the repository root with a checkout of dcramer/telescope-simulator
(9ea996b325ed7095ad75fd3d13b00747de0c0198) as the only argument:
    taskset -c 0-3 python3 games/telescope/client/tools/audio.py /tmp/telescope-ref
"""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

RATE = 24000
OUT = "games/telescope/client/assets/telescope.clips"
SARDIN = "Joseph Sardin, BigSoundBank"
FX = {
    "step-grass": SARDIN, "step-stone": SARDIN, "step-concrete": SARDIN,
    "step-wood": SARDIN, "step-deck": SARDIN,
    "grip": "Kenney", "foam": "Kenney", "thud-wood": "Kenney", "thud-soft": "Kenney",
    "metal-big": "rubberduck", "metal-small": "rubberduck", "glass": "rubberduck",
    "click": "rubberduck and BMacZero", "latch": "Kenney and BMacZero",
    "knob": "BMacZero", "rattle": "BMacZero",
    "switch-on": "FunnyDude", "switch-off": "FunnyDude", "switch-big": SARDIN,
    "door-open": SARDIN, "door-close": SARDIN,
}
# Different periods keep the outdoor layers from repeating together.
LOOPS = {"crickets": 22, "crickets2": 19, "leaves": 21, "gusts": 16,
         "room": 17, "fridge": 11, "tube": 5}


def build(audio, work):
    manifest = json.loads((audio / "manifest.json").read_text())
    command = ["taskset", "-c", "0-3", "cargo", "das", "import", OUT,
               f"rate={RATE}", "silence=keep"]

    def cut(bank, name, start, duration, credit):
        # Decode from the start for gapless MP3 trimming even on short transients.
        # Car and train exceed LONGEST_CLIP (30 s). Store their whole passes at
        # 21 kHz in 24 kHz WAVs. The recorded layers restore time and pitch at 7/8.
        rate = 21000 if name in ("car", "train") else RATE
        filters = f"atrim=start={start}:duration={duration},aresample={rate},asetrate={RATE}"
        wav = work / f"{name}.wav"
        subprocess.run([
            "ffmpeg", "-nostdin", "-v", "error", "-i", audio / f"{bank}.mp3",
            "-af", filters, "-ac", "1", "-c:a", "pcm_s16le", wav,
        ], check=True)
        source = f"{credit}, telescope-simulator/public/audio/{bank}.mp3, see games/telescope/AUDIO_CREDITS.md"
        command.extend([f"source={source}", f"{name}={wav}"])

    for bank, authors in [("fx", FX), ("far", {"dog": SARDIN, "car": SARDIN, "train": SARDIN}),
                          ("owl", {"owl": "Michael & Katie LaTour, Great Horned Owl XC450919"})]:
        licence = "CC BY-SA 4.0" if bank == "owl" else "CC0 1.0"
        for key, author in authors.items():
            takes = manifest[bank]["clips"][key]
            if key.startswith("step-"):
                takes = takes[:3 if key == "step-deck" else 4]
            for i, (start, duration) in enumerate(takes, 1):
                name = key.replace("-", "_")
                if len(takes) > 1:
                    name += f"_{i}"
                cut(bank, name, start, duration, f"{author}, {licence}")

    for key, seconds in LOOPS.items():
        loop = manifest["loops"][key]
        # Dasengine crossfades the final quarter second into the start.
        length = min(seconds, loop["len"]) + 0.25
        cut(key, "tube_hum" if key == "tube" else key, loop["pad"], length, f"{SARDIN}, CC0 1.0")
    subprocess.run(command, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path, help="telescope-simulator checkout")
    audio = parser.parse_args().reference / "public/audio"
    if not (audio / "manifest.json").is_file():
        parser.error("Missing public/audio/manifest.json. Pass the telescope-simulator checkout root.")
    if not shutil.which("ffmpeg"):
        parser.error("Cannot find ffmpeg. Install FFmpeg 7.0.2 and put it on PATH.")
    with tempfile.TemporaryDirectory(prefix="telescope-audio-") as folder:
        build(audio, Path(folder))
