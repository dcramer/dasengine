# Repairs for the Halcyon

Use the modules in Blender with the repository root as the working directory. Put `halcyon/remnant`, `halcyon/opera` and `halcyon` on the Python path as in `trial.py`. The kit uses the same section lattices as the other Halcyon models. All lengths are millimetres until export. The functions in `repair.py` fit this one fighter. Only `wear.py` and `weather.py` supply common tools.

## On an existing plate

Construct `Surface(host)` while `form.side` still matches the part. The first coordinate is station along the part from 0 to 1. The second is angle around the section in radians, with 0 at the middle of the face. A positive height stands proud of the original surface. Surface takes a snapshot, so a backing can be recessed after measuring its outside. Keep the same sign through the operation.

```python
from wear import Surface

s = Surface(plate)
s.mend("old", .07, .94, 1.42, offset=9, thickness=16, gold=6)
```

Use a bronze bed under the four shards. The span is the half angle of the broken panel. Two irregular joints meet in the middle of the sheet. Chips in the exposed edges show the returns. For a puncture on another panel use `Surface(panel).plug(.68, .575, .156, .234)`. The last two arguments are the radii along and around the panel. It depresses the metal and fits a closed flanged patch with eight peened pins. Keep the footprint away from the end caps.

For a custom cut, `sheet(name, key, map_uv, height, depth, res)` accepts a mapping from a unit rectangle to station and angle. The mapping takes arrays, with station varying down the rows and angle across the columns. Height can be a scalar or a function of the two mapped coordinates. Use `at` for a point, `path` for a raised line following the original grid and `pin` to secure a repair.

## Cloth

`Drapery` replaces a folded host whose front and back correspond at equal sine of the section angle. Each seam is the shared boundary of two gores. Define widths from −1 to 1. Each opening lies on an interior seam and has a station, seam, radii along and across, and a flag for darning. Keep radii smaller than the space between seams. Leave several shipping rows across the smallest opening. The returned gores and yarn inherit the host bone. Supply the same weight function for both, as in `regent.hang`.

```python
from wear import Drapery

cloth = Drapery(host, [-1, -.45, .33, 1], [
    (.67, -.45, .022, .105, True),
    (.83, .33, .033, .143, False),
])
cloth.mend()
```

Darning weaves both ways across an actual opening, alternating the height at each crossing and burying the ends. `tuft` adds loose fibres at an existing edge. `padded` fits a quilt, two straps and a ladder of lacing to the back of a limb.

## Finishes

Use `defence.stock` and `defence.finish` with the metric UV layout in `opera/stage.py`. The six finishes in `weather.stock` use deterministic 1024² maps. Only `faded` velvet and `enamel` take the side tint among these six. `old` is yellowed glaze, `rubbed` is bronze polished by contact, `walnut` is furniture timber and `quilting` is padded wool. Keep the earlier kiln bisque for cared-for surfaces and oxide for inaccessible bronze. The source hash keys the generated finish cache.

Inspect the cuts with the actual importer's detail levels. Check the edge ratios after changing cloth, threads or trim, since the simplifier can place different weights close together.
