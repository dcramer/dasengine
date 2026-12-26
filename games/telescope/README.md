# Telescope Simulator

From the repository root, run `taskset -c 0-3 cargo das play telescope` and open the printed address in Chrome with WebGPU. Click the game to capture the mouse.

## First observation

1. Walk with WASD and look with the mouse. Go straight into the lit shed, look down at the Big Tub 8 and press E. Let the character line up and lift it.
2. Turn around. Carry the tube through the centre of the open doors. Look down at the wooden rocker on the paving and press E to seat it.
3. Turn right to the red-lit case. Use E to pick up the white finder, then look back at the telescope and use E to attach it. Do the same with the small black eyepiece.
4. Use E at the telescope to enter the 8×50 finder. Move the crosshairs to the Moon with the mouse or WASD. Hold Shift for fine adjustments. Use E to switch between finder and eyepiece, V to sight along the tube at 1× and Q to step away.

The one shared instrument starts close to the Moon at 213° azimuth and 17° altitude. The sky is fixed over Boulder at 02:15 UTC on 22 October 2020. Aiming changes the physical mount. Changing optics keeps that aim. Both magnified views are inverted. The 1× sight lets you compare the same axis without the inversion.

## What's in this sample

- The server owns the instrument and assembly sequence. The engine walker takes the player to a work position before the authored clips run. The source exports, import steps and licences are in [Credits](CREDITS.md).
- The model and collision boxes share the same socket transforms. The yard builds its visible pieces and colliders together. During free carry, a swept cylinder gives the instrument room to turn. It is deliberately conservative near doorposts.
- All 45,310 bright catalogue entries and nine local tiles with another 80,397 records ship with the game. The Moon uses a surface and light bake specific to this observation. Planets are points. The sample uses the engine's sky, depth-tested sprites, adaptation and sound synthesis. No remote sky, model or audio service is needed.
- The 203 mm Newtonian has 1,200 mm focal length. Its 32 mm Plössl gives 37.5× with a 1⅓° field. The finder gives 8× with a 7° field. Each view uses the same camera projection with the tangent of the vertical half-angle divided by power. A separate circular stop limits the field.
- See [Transfer](TRANSFER.md) for engine gaps and the deferred work. This slice stops at observation. It has no free drop, second mount, time controls, alignment lesson, house interior or working watch.

## Checks

Run `taskset -c 0-3 cargo test --release -p telescope_shared -p telescope_server -p telescope_client`. The play tests send held keys and relative look input through the game from the normal spawn. The wrist test decodes the shipped pack and compares the imported contact frames to the Blender action table.

For the visual check, use 1728 × 1050 CSS pixels at device scale 2. Centre the lunar disc in the finder and switch views without moving the mouse. At 3456 × 2100 output the geometric diameters are 16.18, 129.43 and 606.70 pixels. Check the illuminated limb in each capture. The 1× measurement is particularly sensitive to pixel rounding. Check the renderer's internal resolution separately from canvas size.
