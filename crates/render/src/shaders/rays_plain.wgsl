// For water, instead of rays_looks.wgsl. A browser allows 16 textures and no more, so it has none for surfaces. Waves hide
// that things have only their plain colours in it.

fn ray_skin(layer: i32, uv: vec2f) -> vec4f { return vec4f(-1.0); }

fn ray_pattern(of_: i32, facing: vec3f, inside: vec3f) -> vec3f { return vec3f(1.0); }

fn worn(before: RaySurface, at: vec3f) -> RaySurface { return before; }
