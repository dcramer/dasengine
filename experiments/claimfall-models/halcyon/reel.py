"""Single viewing copy at the original speed. Keep all four source views."""

from compare import rounds, out
import subprocess

jobs = {
    "votive": "idle float polish dig call fall",
    "sanctum": "idle gate passage walkthrough",
    "spindle": "idle visit dark",
    "still": "idle serve service",
}
temp = out / "reel"
temp.mkdir(exist_ok=True)


def encode(*args):
    subprocess.run(
        [
            "ffmpeg",
            "-nostdin",
            "-y",
            "-v",
            "error",
            "-xerror",
            "-filter_threads",
            "4",
            "-filter_complex_threads",
            "4",
            *args,
        ],
        check=True,
    )


if __name__ == "__main__":
    clips = []
    font = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    for model, actions in jobs.items():
        for action in actions.split():
            folder = out / model / rounds[model] / "films"
            dest = temp / (model + "-" + action + ".mp4")
            clips.append(dest)
            single = action in ["walkthrough", "service"]
            suffixes = [""] if single else ["", "-side", "-rear", "-above"]
            inputs = [x for s in suffixes for x in ["-threads", "1", "-i", str(folder / (action + s + ".mp4"))]]
            grid = (
                "scale=1088:672:flags=lanczos"
                if single
                else "[0:v][1:v][2:v][3:v]xstack=inputs=4:layout=0_0|w0_0|0_h0|w0_h0"
            )
            caption = f"{model.title()}    /    {action}"
            filters = (
                grid
                + f",setsar=1,pad=1088:732:0:60:color=0x15191c,drawtext=fontfile={font}:text='{caption}':x=24:y=18:fontsize=23:fontcolor=0xebe4ca"
            )
            encode(
                *inputs,
                "-filter_complex",
                filters,
                "-threads",
                "4",
                "-c:v",
                "libx264",
                "-crf",
                "15",
                "-pix_fmt",
                "yuv420p",
                str(dest),
            )
    index = temp / "cuts.txt"
    index.write_text("".join(f"file '{p.name}'\n" for p in clips))
    reel = str(out / "first-base.mp4")
    encode("-f", "concat", "-i", str(index), "-c", "copy", "-movflags", "+faststart", reel)
    encode("-threads", "4", "-i", reel, "-f", "null", "-")
