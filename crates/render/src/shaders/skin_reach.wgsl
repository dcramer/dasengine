// What one pixel covers of a skin, but nowhere narrower than `least`. A card takes the size that suits the narrow side, and
// two long steps that go almost the same way are narrow too. So it is the oval that counts, and not each step.
fn no_finer(ux: vec2f, uy: vec2f, least: f32) -> mat2x2f {
    let xx = ux.x * ux.x + uy.x * uy.x;
    let yy = ux.y * ux.y + uy.y * uy.y;
    let xy = ux.x * ux.y + uy.x * uy.y;
    let middle = (xx + yy) * 0.5;
    let apart = sqrt((xx - yy) * (xx - yy) * 0.25 + xy * xy);
    // Of the two ways to say where the long side points, the one that is not almost nothing.
    let long = select(vec2f(xy, middle + apart - xx), vec2f(middle + apart - yy, xy), xx > yy);
    let way = select(vec2f(1.0, 0.0), long / max(length(long), 1e-30), dot(long, long) > 1e-30);
    let wide = sqrt(max(middle + apart, least * least));
    let narrow = sqrt(max(middle - apart, least * least));
    return mat2x2f(way * wide, vec2f(-way.y, way.x) * narrow);
}
