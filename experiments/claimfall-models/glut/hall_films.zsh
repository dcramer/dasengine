#!/bin/zsh
# Use the same pack and camera path as the stills. Keep the source PNG frames.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
dest=target/glut/nest/films
HALL=film zsh "$0:h/sides.zsh" hall films
for name in {breathe,chew,gate}-{front,above,rear} walk; do
    fps=15
    if [[ $name == walk ]]; then fps=24; fi
    ffmpeg -loglevel error -y -framerate $fps -i "$dest/$name-%03d.png" \
        -vcodec libx264 -threads 8 -crf 16 -pix_fmt yuv420p -movflags +faststart "$dest/$name.mp4"
    montage $dest/$name-*.png -geometry 141x88+1+1 -tile 10 "$dest/$name-sheet.jpg"
done
