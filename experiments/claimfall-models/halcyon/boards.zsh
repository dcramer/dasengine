#!/bin/zsh
set -eu
export MAGICK_THREAD_LIMIT=5
cd target/halcyon
for pair in votive/r2 sanctum/r3 spindle/r5 still/r3; do
    x=$pair
    montage $x/{front,rear,top,scale}.png -tile 2x -geometry '680x461+1+1' -background '#242729' $x/shape.png
    w=426
    case $x in
        votive/*) w=45;;
        spindle/*) w=196;;
        still/*) w=229;;
    esac
    convert $x/{blue,red,teal,yellow}.png -gravity center -crop ${w}x${w}+0+0 +repage +append $x/colours.png
done
montage {votive/r2,sanctum/r3,spindle/r5,still/r3}/values.png -tile 2x -geometry '591x296+1+1' -background '#ddd' base-values.png
montage sanctum/r3/{approach,hall,desk,west,court,works}.png -tile 2x -geometry '612x417+1+1' -background '#242729' sanctum/r3/rooms.png
for clip in {votive/r2,sanctum/r3,sanctum-solid/proxy,spindle/r5,still/r3}/films/*.mp4; do
    ffmpeg -v error -xerror -threads 4 -i "$clip" -f null -
    echo Decoded "$clip"
done
