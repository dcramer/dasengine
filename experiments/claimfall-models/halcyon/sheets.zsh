#!/bin/zsh
# Assemble the engine views and the small value studies after views.py.
set -eu
cd target/halcyon
p=bulwark/r5
export MAGICK_THREAD_LIMIT=4
montage duelist/fields3/values.png strider/fields3/values.png $p/values.png -tile 1x3 -geometry '640x320+0+1' -background '#444' $p/lineup.png
montage duelist/fields3/front.png strider/fields3/front.png $p/front.png -tile 3x1 -geometry '430x350+2+0' -background '#232325' $p/kin.png
montage $p/{front,back,mantle,blast}.png -tile 2x2 -geometry '606x490+2+2' -background '#232325' $p/bulwark.png
convert $p/{blue,red,teal,yellow}-60m.png -gravity center -crop 182x172+0+0 +repage +append $p/colours.png
convert $p/25m.png -gravity center -crop 380x343+0+0 +repage $p/range.png
convert $p/foot.png -gravity center -crop 220x248+0-30 +repage $p/fist.png
frames=()
for i in {00..15}; do
    frames+=(-delay $((12 + 10#$i % 2)) "$p/pace-$i.png")
done
convert -loop 0 "${frames[@]}" -layers Optimize $p/walk.gif
montage $p/pace*.png -tile 4x4 -geometry '308x228+1+1' -background '#232325' $p/walk-strip.png
