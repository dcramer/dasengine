#!/bin/zsh
# All sources are engine views of our packs and projections of the exported mesh.
set -eu
export MAGICK_THREAD_LIMIT=4
cd target/halcyon
k=kite/k7
q=threshold/${1:-h10}
halcyon_board() {
    local destination=$1
    shift
    montage "$@" -tile 2x -geometry '640x434+1+1' -background '#242729' $destination
}
if [[ $# == 0 && -f kite/k5/below.png && -f kite/k5/wing.png ]]; then
    halcyon_board $k/revision.png kite/k5/below.png $k/below.png kite/k5/wing.png $k/wing.png
    halcyon_board $k/fields.png $k/under-{blue,red,teal,yellow}.png
fi
halcyon_board $q/states.png $q/{front,wide,stairs,open-door}.png
halcyon_board $q/inside-review.png $q/{portal,altar,postern,heart}.png
halcyon_board $q/details.png $q/{hem,rail,socket-eye,heart-cut}.png
montage duelist/pace/values.png strider/pace/values.png bulwark/r8/values.png $k/values.png $q/values.png -tile 2x -geometry '490x244+1+1' -background '#ddd' $q/lineup.png
convert $q/{blue,red,teal,yellow}.png -gravity center -crop 342x319+0+0 +repage +append $q/colours.png
convert $q/rail.png -gravity center -crop 205x209+32+0 +repage $q/fist.png
if [[ -f threshold/h6/front.png ]]; then
    halcyon_board $q/revision.png threshold/h6/front.png $q/front.png threshold/h6/fold.png $q/fold.png
fi
halcyon_board $q/foot.png $q/{gallery,statue,wicket,claws}.png
halcyon_board $q/crystal.png $q/{leaf-cut,icon,heart-cut,veil}.png
films=($q/films/{walkthrough,gate,open-gate,ring,leaves})
if [[ $# == 0 ]]; then films+=($k/films/hover); fi
for f in $films; do
    ffmpeg -y -loglevel error -threads 3 -i $f.mp4 -filter_complex_threads 3 -filter_complex '[0:v]fps=12,scale=520:-1,split[v][c];[c]palettegen[p];[v][p]paletteuse' -loop 0 $f.gif
done
