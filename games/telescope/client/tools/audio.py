"""Rebuild telescope.clips with FFmpeg 6.1.1, cargo das import and rustc.

Run from the repository root with a checkout of dcramer/telescope-simulator
(9ea996b325ed7095ad75fd3d13b00747de0c0198) and the Fal Lab WAV directory:
    taskset -c 0-3 python3 games/telescope/client/tools/audio.py /tmp/telescope-ref /tmp/telescope_fal_lab/audio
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
    "click": "rubberduck and BMacZero", "latch": "Kenney",
    "knob": "BMacZero", "rattle": "BMacZero and rubberduck",
    "thread": SARDIN, "creak": SARDIN,
    "switch-on": "FunnyDude", "switch-off": "FunnyDude", "switch-big": SARDIN,
    "door-open": SARDIN, "door-close": SARDIN,
}
# Keep the 68-slot bank. Drop the duplicate lightclunk from latch (also
# in click), and one alternate each from three well-covered impacts.
TAKES = {"latch": 2, "metal-big": 3, "glass": 3, "thud-soft": 2, "creak": 1, "thread": 1}
# Different periods keep the outdoor layers from repeating together.
LOOPS = {"crickets": 22, "crickets2": 19, "leaves": 21, "gusts": 16,
         "room": 17, "fridge": 11, "tube": 5}


def score(audio, stems, work):
    # Stretch the tree canopy into two complementary textures under the pads.
    for name, speed, high in [("cedar", 16000, 230), ("glass", 18000, 1500)]:
        ffmpeg = ["ffmpeg", "-nostdin", "-v", "error", "-i"]
        pcm = ["-ac", "1", "-ar", str(RATE), "-f", "f32le"]
        subprocess.run([*ffmpeg, stems / f"{name}.wav", *pcm, work / f"{name}.pcm"], check=True)
        filters = f"aresample={RATE},asetrate={speed},highpass=f={high},lowpass=f=5500"
        subprocess.run([*ffmpeg, audio / "leaves.mp3", "-af", filters,
                        *pcm, work / f"{name}-wind.pcm"], check=True)
    helper = work / "score"
    subprocess.run(["rustc", "--edition=2024", "-O", Path(__file__).with_name("score.rs"),
                    "-o", helper], check=True)
    subprocess.run([helper, work], check=True)
    for name in ("cedar", "glass"):
        result = subprocess.run([
            "ffmpeg", "-hide_banner", "-f", "f32le", "-ar", str(RATE), "-ac", "1",
            "-i", work / f"{name}-decoded.pcm", "-af", "loudnorm=print_format=json",
            "-f", "null", "-",
        ], capture_output=True, check=True, text=True)
        stats = json.loads(result.stderr[result.stderr.rindex("{"):])
        level = float(stats["input_i"])
        print(f"{name}: {level} LUFS, {stats['input_tp']} dBTP")
        if not -26 <= level <= -24:
            raise ValueError(f"{name} outside -26 to -24 LUFS. Check the WAV and trim in score.rs.")
    shutil.copyfile(work / "telescope.clips", OUT)


def build(audio, stems, work):
    manifest = json.loads((audio / "manifest.json").read_text())
    command = ["taskset", "-c", "0-3", "cargo", "das", "import", work / "effects.clips",
               f"rate={RATE}", "silence=keep"]

    def cut(bank, name, start, duration, credit):
        # Decode from the start for gapless MP3 trimming even on short transients.
        # Car and train exceed LONGEST_CLIP (30 s). Store their whole passes at
        # 21 kHz in 24 kHz WAVs. The recorded layers restore time and pitch at 7/8.
        rate = 21000 if name in ("car", "train") else RATE
        filters = f"atrim=start={start}:duration={duration},aresample={rate},asetrate={RATE}"
        # Keep heel impact while separating grass rustle, hard sole and floorboard body.
        eq = {"step_grass": (3200, 2), "step_stone": (1800, 1.5), "step_wood": (180, 2),
              "metal_small": (4200, 2), "switch_on": (2800, 2), "switch_off": (1600, 2)}
        for family, (hz, gain) in eq.items():
            if name == family or name.startswith(family + "_"):
                filters += f",equalizer=f={hz}:t=q:w=1:g={gain}"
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
            takes = manifest[bank]["clips"][key][:TAKES.get(key)]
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
    score(audio, stems, work)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path, help="telescope-simulator checkout")
    parser.add_argument("stems", type=Path, help="Fal Lab folder containing cedar.wav and glass.wav")
    args = parser.parse_args()
    audio = args.reference / "public/audio"
    if not (audio / "manifest.json").is_file():
        parser.error("Missing public/audio/manifest.json. Pass the telescope-simulator checkout root.")
    if not all((args.stems / name).is_file() for name in ("cedar.wav", "glass.wav")):
        parser.error("Pass the Fal Lab directory containing cedar.wav and glass.wav.")
    if not shutil.which("ffmpeg"):
        parser.error("Cannot find ffmpeg. Install FFmpeg 6.1.1 and put it on PATH.")
    with tempfile.TemporaryDirectory(prefix="telescope-audio-") as folder:
        build(audio, args.stems, Path(folder))
