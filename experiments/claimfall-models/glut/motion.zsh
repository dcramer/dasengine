#!/bin/zsh
# The take= sheets show poses. For foot contact show them moving in world space.
set -eu
if [[ $(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status) != 16-23 ]]; then
    exec taskset -c 16-23 zsh "$0" "$@"
fi
export GLUT_MODEL=${GLUT_MODEL:-old-hunger}
folder=${1:-motion}
dest=target/glut/$GLUT_MODEL/$folder
CONTACT_ONLY=1 MOTION=1 zsh "$0:h/sides.zsh" "$folder"
case "$GLUT_MODEL" in
    old-hunger) clips=(stand walk sweep charge);;
    nipper) clips=(walk run);;
    needler) clips=(crawl slither);;
    skimmer) clips=(hover flight throw);;
esac
for take in $clips; do
    ffmpeg -hide_banner -loglevel error -y -threads 8 -framerate 30 -i "$dest/$take-%03d.png" \
        -filter_complex_threads 8 -filter_complex 'split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3' \
        -loop 0 "$dest/$take.gif"
    montage $dest/$take-*.png -geometry 162x109+1+1 -tile 8 "$dest/$take-sheet.jpg"
done
