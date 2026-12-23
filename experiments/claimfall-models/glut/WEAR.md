# Glut wear

Use metres in the engine frame. Choose the event first. A cut across a vane should interrupt the outer horn and both skins, and a wound below should follow the same bite direction. Carry a split along the wood grain and bind it across the grain. On limbs attach repairs to the local bone. Reserve a contact test for the foot after losing a claw. A second pass of noise cannot make these choices.

## Sculpt and reduction

`wear.py` needs NumPy. Apply its displacement fields to the sculpt and the same control points after reduction. Pass copies when using advanced NumPy indexing and assign the result back. `stray_body.py` shows an example.

* `fracture(points, hinge, axis, limit, keep)` folds the broken end towards the hinge along a normalised growth vector. Pass a scalar cut distance or one value per point. A small positive remainder avoids crushing a whole rim to one coordinate.
* `notch(along, width, depth, skew)` returns an indentation along an edge. The width is the distance from the centre to the undamaged edge. Multiply by a smooth depth mask so it bites only the exposed rim.
* `contract(distance, width, depth)` takes signed distances on the surface. It returns a shift towards the scar and a displacement along the outward normal.
* `scar`, `fray` and `binding` take a stroke constructor as their first argument. The adapter must accept bone, material, points, radius or radii, longitudinal and radial resolution, optional section axis and irregularity, as in `graft.cord`. Use `healed`, `hide`, `brand` and `rivets` or map those names to an existing finish in the adapter. Supply a centreline on the surface for scar tissue, an anchor function along a damaged hem for fibres, and a step per turn and two radial vectors for coiled wire.

## Finishes

`dry(roughness, exposure)` works in linear roughness on a 0–1 scale. Zero exposure preserves the original film. `wear_maps.weather` acts on the local glTF model after selecting the retained materials. It edits each retained packed occlusion, roughness and metallic map, skipping sheltered material names. It can combine groups of four independent non-repeating maps of the same tint mode into one sheet. Each quadrant has 488 pixels of image and a 12-pixel gutter. Use separate UV accessors and image sources for the four inputs. `graft.save` does the same for small new parts, mapping each whole grid into one slot. Leave large tiling surfaces at full density.

Run `nice -n 10 taskset -c 16-23 uv run --offline --no-project --with numpy --with pillow --with scipy python3 -B experiments/claimfall-models/glut/test_wear.py` for the synthetic probes. Inspect the near views and the movement tests on each animal as well.

For a scar across UV seams or joints, `wear_maps.transfer` bakes a surface mask onto the existing islands before deformation. Supply the original points, a vectorised mask function returning values from zero to one, and the target colour in byte RGB. Include a falloff wide enough to reach at least one vertex in each affected triangle. The function evaluates the mask again at the texel positions, so the result can contain finer lines than the reduced mesh. For side-coloured skin choose a muted neutral value. Call it before joining sheets, with no NumPy views holding the model's mutable buffer open. The sculpt uses the same mask on its point pigments.
