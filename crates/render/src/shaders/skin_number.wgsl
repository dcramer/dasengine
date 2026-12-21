// A point says its material in one byte. Skins from the second bank are 256 higher, which is the lowest bit of how much of a
// metal the point is. See `Number` in skins.rs. Gives how much of a metal it is, and its material.
fn metal_and_material(stuff: vec4f) -> vec2f {
    let material = round(stuff.w * 255.0);
    if (material < 63.5 || material > 254.5) { return vec2f(stuff.y, material); }
    let metal = round(stuff.y * 255.0);
    let bank = metal - 2.0 * floor(metal * 0.5);
    return vec2f((metal - bank) / 254.0, material + bank * 256.0);
}
