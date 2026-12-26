# Telescope Simulator transfer

Use [the browser game at ba17116](https://github.com/dcramer/telescope-simulator/tree/ba17116) as a read-only reference. Stop after one playable observation, before choosing the next lesson or building more equipment.

1. Bring the bright star file and relevant faint tiles across unchanged with their credits. Keep the browser game's site, optical prescriptions, test observations and yard dimensions. Use Astronomy Engine offline for a single dated sky and derive a lunar disc from the NASA maps. Ship the results locally.
2. Port the coordinate transforms, refraction, night brightness, mount and optics to Rust first. Compare with Horizons and the old tests. Put walking and aiming in shared prediction, and ownership and fitting on the server. Try the first lesson's Big Tub 8, Dobsonian base, 8×50 and 32 mm Plössl. Leave hands and detailed gear for the incoming Blender work.
3. Play from the yard through the shed and back. Measure a real target through each view in Chrome at 1728 × 1050, DPR 2. Check steering, obstructions and small targets with actual input.
4. After review, extend the ephemeris and catalogue coverage, then revisit the other mounts, weights, polar error, focus, the controller, lessons and Field Guide. Keep survey builders offline. Bring each map, recording and model with its licence as it gains a use.

## Fit with the engine

| Need | What exists and what to try |
|---|---|
| Distant sky and optical cameras | One scene eye with a vertical angle. Switch eyes, share the physical axis and divide the tangent of the half-angle by power. Keep sky directions relative to the eye. Simultaneous views through a lens would need another render target. |
| Hundred thousand stars | The stock shader scatters invented stars. Turn it off. Cull the real catalogue by brightness and direction, then use depth-tested additive puffs. The GPU speck system handles large swarms but has no indexed star catalogue or astronomical point spread function. Measure before scaling up. |
| HDR and adaptation | The renderer has floating-point light, tone mapping and Look adaptation. Night vision and the threshold for seeing a star still belong to the game. |
| Mirrors and glass | Traced mirrors and whole-item glass work with limits on distance and detail. Separate window panes on import (gap E18). Neither simulates the optics of an eyepiece. |
| Hands | Imported bones, clips and blending exist. Test grips, reach, foot placement and first-person framing with the authored rig when available. |
| Picking and outlines | Space rays and sweeps can reject occluded targets. The game must score small parts. No general visible-silhouette pass found. |
| Carrying and falling | Walkers, colliders and rigid bodies exist. Allow space for the tube through doorways. Grip constraints, safe placement, slams and recovery still need rules. |
| Large data | Packs stream levels and skins (gap B4). Arbitrary survey tiles need a loader and eviction strategy. Start with a bounded local subset. |

GLSL and Three.js scene graphs need replacing. Use the engine's native scene and shaders first. Defer custom star, deep-sky and planet shaders until the common projection is proven.

## First observation results

The Blender exports arrived during the port. The sample now uses five equipment groups, 95 generated collision boxes and 42-joint arms with 14 clips. Dasengine plays the skin directly. Retargeting with `das_motion::fit` takes an explicit bone map. No automatic Unreal mannequin mapping was verified.

### Carry and contact

The character walks to a mark and faces the work. The server times the action from the same table as the animation. The eyes follow the lift and the arms move as a single rig. There is no procedural bending of individual joints. Two padded supports leave 120 mm under the end rings for the palms. Both rings lift over the stops before the step back.

The import doubles the clip time base before the engine's 30 Hz resampling and compensates on playback. This keeps all 60 Hz contact keys. Two early exports matched the wrist positions while still looking wrong. The first rested both palms on top. The second had a 124.94° forearm twist in a single frame. Both now fail regression tests.

- With the corrected clips, the largest joint step across all 14 takes was 7.36° or less. The worst wrist error at 16 contacts was 0.021 mm. At 94 load-bearing keys both hands had skin within 0.40 mm of the underside of the barrel.
- In a separate import check, match each of the 32,080 finest packed mesh vertices to its nearest rest position in the Blender glTF. Pose both meshes with their own skin weights, before gameplay transforms. Across 822 frames of the 12 handling clips the largest difference was 0.274 mm or less. Both meshes use up to four influences per vertex. This compares exported geometry with the engine, not rendered lighting.

### Light and sky

Eight shadowed sources include a split shed diffuser, shielded work lights, light from the house and two broad sources for moonlight and skylight. The lunar source follows the computed direction from the pad. This local approximation avoids the renderer's second, oversized solar disc. The yard uses reflected light, glass panes, shadows from the skinned arms, low haze, HDR adaptation and the engine's foliage pass. The magnified views disable adaptation and local haze. The star model already accounts for extinction.

For light sources, the engine gained a round additive point profile. It is also used for welding in Lowlight. The catalogue supplies 125,707 records, culled by horizon, magnitude, lunar occultation and view. The number drawn at once is smaller and varies with the view. The sky data and models are local. The one-date lunar surface still approximates earthshine and light from the foreground sky.

### Chrome measurements

Chrome 159 on Linux with WebGPU, Ryzen AI Max+ 395 with Radeon 8060S, four CPU cores available to the run. The viewport was 1728 × 1050 CSS pixels at DPR 2. The three measurements below use full internal resolution and 3456 × 2100 captures after steering back to the Moon with held keys. A circle fitted to the lit limb gives an approximate diameter and centre. Offsets are physical pixels from the viewport centre, positive right and down.

| View | Diameter predicted | Diameter measured | Centre offset |
|---|---:|---:|---:|
| 1× sight | 16.18 | 16.38 | +0.20, +0.09 |
| 8× finder | 129.43 | 129.26 | −0.64, −0.40 |
| 37.5× eyepiece | 606.70 | 606.68 | −1.50, −0.92 |

Four stars in both magnified views gave a median ratio of 4.6872 for their distances from centre, against 37.5 / 8 = 4.6875. Median distance from the predicted pixel was 0.19 px. The instrument retains the same axis in the held-input test.

The engine reported a median 60 frames/s after loading. Internal width varied from 56% to 100% while walking, and from 75% to 100% while observing. The slowest sampled frame was 333 ms during startup and 57 ms after loading. This run includes stationary views and screenshot capture. It is a play check on one machine.

The collider audit covers static yard geometry inside the fence. Imported boxes approximate the equipment, with up to 40 mm surface error reported on the rocker. Carry tests include wall contact, an off-centre exit and a sweep of pitch angles. No full triangle-level contact audit of moving fingers, mating surfaces or two simultaneous players was performed.
