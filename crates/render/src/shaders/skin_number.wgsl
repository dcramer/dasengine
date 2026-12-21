// A point says its material in one byte. Skins are in 16 banks, each 256 higher, and the lowest four bits of how much of a
// metal the point is say which. See `Number` in skins.rs. Gives how much of a metal it is, and its material.
fn metal_and_material(stuff: vec4f) -> vec2f {
    let material = round(stuff.w * 255.0);
    if (material < 63.5 || material > 254.5) { return vec2f(stuff.y, material); }
    let metal = round(stuff.y * 255.0);
    let bank = metal - 16.0 * floor(metal / 16.0);
    return vec2f((metal - bank) / 240.0, material + bank * 256.0);
}
