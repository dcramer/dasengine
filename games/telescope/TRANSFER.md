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
- A separate import check matched each of the 32,080 vertices in the most detailed packed mesh to its nearest rest position in the Blender glTF. It posed each mesh with its own skin weights before gameplay transforms. Across 822 frames of the 12 handling clips the largest difference was under 0.274 mm. Both meshes use up to four influences per vertex. This checks the geometry of the imported poses. It leaves lighting and framing to visual review.
- At the two fitting positions, the skinned arms cleared the main tube cylinder by at least 29 mm for the finder and 99 mm for the eyepiece across every frame. The skin overlapped the smaller cylinders representing the finder and eyepiece by up to 0.74 mm and 1.92 mm respectively. These approximations omit the thumbscrews, shoe and focuser.

The collider audit covers static yard geometry inside the fence. Imported boxes approximate the equipment, with up to 40 mm surface error reported on the rocker. Carry tests include wall contact, an off-centre exit and a sweep of pitch angles. No full triangle-level contact audit of moving fingers, mating surfaces or two simultaneous players was performed.

### Light and sky

Eight shadowed sources include a split shed diffuser, shielded work lights, light from the house and two broad sources for moonlight and skylight. The lunar source follows the computed direction from the pad. This local approximation avoids the renderer's second, oversized solar disc. The yard uses reflected light, glass panes, shadows from the skinned arms, low haze, HDR adaptation and the engine's foliage pass. The magnified views disable adaptation and local haze. The star model already accounts for extinction.

For light sources, the engine gained a round additive point profile. It is also used for welding in Lowlight. The catalogue supplies 125,707 records, culled by horizon, magnitude, lunar occultation and view. The number drawn at once is smaller and varies with the view. The sky data and models are local. The one-date lunar surface still approximates earthshine and light from the foreground sky.

### Chrome measurements

The playthrough ran in Chrome 159 on Linux with WebGPU, a Ryzen AI Max+ 395 with Radeon 8060S and four CPU cores available. The viewport was 1728 × 1050 CSS pixels at DPR 2. Chrome recorded no requests to other origins.

Starting at the normal spawn, the run used held keys and mouse input to walk, assemble the instrument and centre the Moon on the finder crosshairs. Switching views without moving the mount gave three 3456 × 2100 captures at full internal resolution. A circle fitted to the lit limb gives an approximate diameter and centre. All measurements are in physical pixels. Offsets from the viewport centre are positive right and down. At 1× a single pixel spans about 6% of the lunar diameter.

| View | Diameter predicted | Diameter measured | Centre offset |
|---|---:|---:|---:|
| 1× sight | 16.18 | 16.77 | 0.00, +0.02 |
| 8× finder | 129.43 | 129.34 | −0.60, −0.43 |
| 37.5× eyepiece | 606.70 | 606.57 | −1.53, −0.98 |

Four stars in both magnified views gave a median ratio of 4.6863 for their distances from centre, against 37.5 / 8 = 4.6875. Median distance from the predicted pixel was 0.19 px. After the measurements, holding D for 2.52 seconds moved the Moon out of view. Holding A for the same duration brought it back.

Across 93 samples in about 94 seconds, the engine reported a median 60 frames/s. Internal width varied from 56% to 100% in the yard (75% in the yard screenshot) and from 75% to 100% while observing. The slowest frame in the first five samples took 546 ms. The slowest after startup took 66.1 ms on returning to the yard. The slowest while observing took 19.8 ms. This run includes stationary views and screenshot capture on one machine.
