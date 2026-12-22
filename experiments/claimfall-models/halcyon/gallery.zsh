#!/bin/zsh
# Uses only original engine pictures and the GLB value studies.
set -eu
cd target/halcyon
b=bulwark/r8
k=kite/k5
export MAGICK_THREAD_LIMIT=4
halcyon_pair() {
    montage "$@" -tile 2x -geometry '600x480+2+2' -background '#242729' "$destination"
}
if [[ -e bulwark/r5/front.png && -e bulwark/r5/back.png ]]; then
    destination=$b/revision.png
    halcyon_pair bulwark/r5/front.png $b/front.png bulwark/r5/back.png $b/back.png
fi
destination=$k/kite.png
halcyon_pair $k/{front,below,pilot,root}.png
destination=$k/poses.png
halcyon_pair $k/{spin,lift}.png
montage duelist/pace/values.png strider/pace/values.png $b/values.png $k/values.png -tile 2x2 -geometry '640x320+1+1' -background '#bbb' $k/lineup.png
montage duelist/pace/front.png strider/pace/front.png $b/front.png $k/front.png -tile 2x2 -geometry '560x470+1+1' -background '#242729' $k/kin.png
for p in $k $b; do
    size=288
    if [[ $p == $b ]]; then size=174; fi
    convert $p/{blue,red,teal,yellow}-60m.png -gravity center -crop ${size}x${size}+0+0 +repage +append $p/colours.png
    convert $p/25m.png -gravity center -crop 530x520+0+0 +repage $p/range.png
done
convert $k/root.png -gravity center -crop 195x195+65-65 +repage $k/fist.png
for film in $k/films/{hover,lift,flight} $b/films/run strider/pace/films/run duelist/pace/films/charge; do
    ffmpeg -loglevel error -y -threads 3 -i $film.mp4 -filter_complex_threads 3 -filter_complex '[0:v]fps=15,scale=464:-1,split[v][c];[c]palettegen[p];[v][p]paletteuse' -loop 0 $film.gif
done
