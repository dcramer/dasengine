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
