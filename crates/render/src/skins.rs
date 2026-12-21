//! What imported models wear. All of it lies in two large stacks of textures, because a browser cannot switch textures
//! in the middle of drawing.

use crate::{
    Gpu,
    kit::{self, Slot, group, seen},
};
use das_asset::{FIRST_SKIN, SIZES, SKIN, Size, blocks};
use wgpu::{BindGroup, BindGroupLayout, BufferUsages, TextureFormat, TextureUsages};

/// So many are in one bank. A point has 192 numbers for them, of which the last few mean something else.
const BANK: usize = 188;
/// So many can be worn at the most.
const MOST: usize = 2 * BANK;
/// The shader counts materials from the first skin on, with a gap between the banks. See `skins_ready` in shape.wgsl.
const PLACES: usize = 256 + BANK;
/// One stack has room for this many pictures, if the card has. A skin with holes or glow takes two of them.
pub(crate) const LAYERS: u32 = 384;

/// Which material a skin is. A point has one byte for it, and that is not enough for a large game, so there are two banks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Number(u16);

impl Number {
    /// So many skins can be worn at the most.
    pub const MOST: usize = MOST;

    /// The number of the skin that came after `before` others.
    pub fn new(before: usize) -> Self {
        Self((before / BANK * 256 + before % BANK) as u16 + u16::from(FIRST_SKIN))
    }

    fn before(self) -> usize {
        let bank = usize::from(self.0 >> 8);
        bank * BANK + self.place() - bank * 256
    }

    fn place(self) -> usize {
        usize::from(self.0) - usize::from(FIRST_SKIN)
    }

    /// Changes how much of a metal a point is, and its material. It is a metal in steps of a 127th, and what is left says the bank.
    pub fn write(self, metal: &mut u8, material: &mut u8) {
        let bank = (self.0 >> 8) as u8;
        *metal = *metal & 254 | if cfg!(fault = "the_second_bank_wears_the_first") { 0 } else { bank };
        *material = (self.0 & 255) as u8;
    }
}

pub(crate) struct Skins {
    /// Colour with roughness, and slopes.
    stacks: [wgpu::Texture; 2],
    room: u32,
    /// How many layers are in use.
    pub count: u32,
    /// For each skin its layer and the finest size of it that has arrived, and the same for its holes and glow. 0 is all.
    ready: Vec<[f32; 4]>,
    ready_there: wgpu::Buffer,
    /// Whether the card reads packed textures itself.
    packed: bool,
}

/// What the binding of surfaces needs besides the skins.
pub(crate) struct Surfaces {
    pub stacks: [wgpu::TextureView; 2],
    pub again: wgpu::Sampler,
    /// Materials in layers. See [`das_model::layers`].
    pub layers: wgpu::Buffer,
}

pub(crate) const SLOTS: [(u32, Slot); 7] = [
    (0, Slot::PictureStack),
    (1, Slot::PictureStack),
    (2, Slot::Smooth),
    (3, Slot::PictureStack),
    (4, Slot::PictureStack),
    (5, Slot::Uniform),
    (6, Slot::Uniform),
];

impl Skins {
    pub fn new(gpu: &Gpu) -> Self {
        let packed = gpu.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let ready_there = kit::buffer(&gpu.device, "ready skins", PLACES as u64 * 16, BufferUsages::UNIFORM);
        // Something has to be there, even in a game without any. It is as small as can be.
        let stacks = stacks(gpu, packed, 1, 1);
        Self { stacks, room: 0, count: 0, ready: Vec::new(), ready_there, packed }
    }

    pub fn group(&self, gpu: &Gpu, on: &BindGroupLayout, surfaces: &Surfaces) -> BindGroup {
        let view = |stack: &wgpu::Texture| {
            stack.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        };
        let views = [view(&self.stacks[0]), view(&self.stacks[1])];
        let things = [
            (0, seen(&surfaces.stacks[0])),
            (1, seen(&surfaces.stacks[1])),
            (2, wgpu::BindingResource::Sampler(&surfaces.again)),
            (3, seen(&views[0])),
            (4, seen(&views[1])),
            (5, self.ready_there.as_entire_binding()),
            (6, surfaces.layers.as_entire_binding()),
        ];
        group(&gpu.device, on, &things)
    }

    /// Makes room for one more, with a second picture for its `holes` and glow or without, and says which material it is.
    /// The binding has to be made again.
    pub fn add(&mut self, gpu: &Gpu, holes: bool) -> Result<Number, String> {
        let (first, count) = (self.count, self.count + 1 + u32::from(holes));
        let number = self.ready.len();
        let layers = gpu.device.limits().max_texture_array_layers.min(LAYERS);
        if number >= MOST || count > layers {
            return Err(format!(
                "{} skins in {count} pictures are too many. {MOST} fit, and {layers} pictures, of which those with holes or glow take two. Leave some out, or let models share",
                number + 1
            ));
        }
        if count > self.room {
            let room = count.next_multiple_of(16).min(layers);
            let new = stacks(gpu, self.packed, room, SIZES as u32);
            if first > 0 {
                let mut work = gpu.device.create_command_encoder(&Default::default());
                for (old, new) in self.stacks.iter().zip(&new) {
                    for mip in 0..SIZES as u32 {
                        let at = |texture| wgpu::TexelCopyTextureInfo {
                            texture,
                            mip_level: mip,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        };
                        let wide = SKIN as u32 >> mip;
                        let size = wgpu::Extent3d { width: wide, height: wide, depth_or_array_layers: first };
                        work.copy_texture_to_texture(at(old), at(new), size);
                    }
                }
                gpu.queue.submit([work.finish()]);
            }
            self.stacks.iter().for_each(wgpu::Texture::destroy);
            (self.stacks, self.room) = (new, room);
        }
        self.count = count;
        // Nothing of the new ones has arrived.
        let none = SIZES as f32;
        self.ready.push([first as f32, none, first as f32 + f32::from(u8::from(holes)), none]);
        self.tell(gpu);
        Ok(Number::new(number))
    }

    fn tell(&self, gpu: &Gpu) {
        let mut all = vec![[0.0, SIZES as f32, 0.0, SIZES as f32]; PLACES];
        for (before, ready) in self.ready.iter().enumerate() {
            all[Number::new(before).place()] = *ready;
        }
        gpu.queue.write_buffer(&self.ready_there, 0, kit::bytes(&all));
    }

    /// One size of a skin, or of its `holes`, has arrived. They come from small to large.
    pub fn fill(&mut self, gpu: &Gpu, (material, holes): (Number, bool), number: usize, size: &Size) {
        let skin = material.before();
        let own = if holes && !cfg!(fault = "glow_is_painted_over_the_skin") { 2 } else { 0 };
        let Some(layer) = self.ready.get(skin).map(|ready| ready[own] as u32) else { return };
        let wide = SKIN as u32 >> number;
        let blocks = (wide as usize / 4).pow(2);
        if number >= SIZES || size.color.len() != blocks * 16 {
            return;
        }
        let unpack = |data: &[u8], slopes: bool| {
            let per_row = wide as usize * 4;
            let mut out = vec![0_u8; per_row * wide as usize];
            for (i, block) in data.as_chunks::<16>().0.iter().enumerate() {
                let pixels = if slopes {
                    blocks::unpack_pair(block).map(|[x, y]| [x, y, 0, 255])
                } else {
                    blocks::unpack_color(block)
                };
                let (bx, by) = (i % (wide as usize / 4), i / (wide as usize / 4));
                for (k, pixel) in pixels.iter().enumerate() {
                    let at = (by * 4 + k / 4) * per_row + (bx * 4 + k % 4) * 4;
                    out[at..at + 4].copy_from_slice(pixel);
                }
            }
            out
        };
        for (which, data) in [&size.color, &size.slope].into_iter().enumerate() {
            let whole = if self.packed { None } else { Some(unpack(data, which == 1)) };
            // A row of packed blocks is as many bytes as a row of points: 16 for 4 of them.
            let bytes_per_row = wide * 4;
            let rows = if self.packed { wide / 4 } else { wide };
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.stacks[which],
                    mip_level: number as u32,
                    origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                    aspect: wgpu::TextureAspect::All,
                },
                whole.as_deref().unwrap_or(data),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(rows),
                },
                wgpu::Extent3d { width: wide, height: wide, depth_or_array_layers: 1 },
            );
        }
        let ready = &mut self.ready[skin][own + 1];
        *ready = ready.min(number as f32);
        self.tell(gpu);
    }
}

fn stacks(gpu: &Gpu, packed: bool, layers: u32, mips: u32) -> [wgpu::Texture; 2] {
    let wide = if mips == 1 { 4 } else { SKIN as u32 };
    let make = |label, format| {
        gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: wide, height: wide, depth_or_array_layers: layers },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    if packed {
        [make("skins", TextureFormat::Bc7RgbaUnormSrgb), make("slopes", TextureFormat::Bc5RgUnorm)]
    } else {
        [make("skins", TextureFormat::Rgba8UnormSrgb), make("slopes", TextureFormat::Rgba8Unorm)]
    }
}

/// How the shader finds out how much of a skin one pixel covers.
pub(crate) fn reach() -> String {
    let text = include_str!("shaders/skin_reach.wgsl");
    #[cfg(fault = "slanted_skins_read_what_is_not_there")]
    let text = kit::planted!(
        text,
        "shaders/skin_reach.wgsl",
        "sqrt(max(middle - apart, least * least))",
        "sqrt(max(middle - apart, 0.0))"
    );
    format!("{text}\n{}", include_str!("shaders/skin_number.wgsl"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wait;
    use das_math::{Random, cos, sin};

    /// The long and the narrow side of the oval that two steps span.
    fn sides([a, b, c, d]: [f32; 4]) -> [f32; 2] {
        let (sum, area) = (a * a + b * b + c * c + d * d, (a * d - b * c).abs());
        let (more, less) = ((sum + 2.0 * area).sqrt(), (sum - 2.0 * area).max(0.0).sqrt());
        [(more + less) / 2.0, (more - less) / 2.0]
    }

    /// Lets the graphics card change each of what is `given` by `main`.
    fn worked_out(gpu: &Gpu, main: &str, given: &[[f32; 4]]) -> Vec<[f32; 4]> {
        let code = kit::shader(&gpu.device, "skin_reach.wgsl", &[&reach(), main]);
        let pipeline = gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &code,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let size = (given.len() * 16) as u64;
        let usage = BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC;
        let all = kit::buffer(&gpu.device, "steps", size, usage);
        let copy = kit::buffer(&gpu.device, "copy", size, BufferUsages::COPY_DST | BufferUsages::MAP_READ);
        gpu.queue.write_buffer(&all, 0, kit::bytes(given));
        let on = group(&gpu.device, &pipeline.get_bind_group_layout(0), &[(0, all.as_entire_binding())]);
        let mut work = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &on, &[]);
            pass.dispatch_workgroups(given.len().div_ceil(64) as u32, 1, 1);
        }
        work.copy_buffer_to_buffer(&all, 0, &copy, 0, size);
        gpu.queue.submit([work.finish()]);
        copy.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = copy.slice(..).get_mapped_range().unwrap().to_vec();
        let numbers = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect::<Vec<_>>();
        numbers.as_chunks::<4>().0.to_vec()
    }

    /// What is written into a point is what the shader reads, for every skin that fits and for plain materials.
    #[test]
    fn every_skin_has_a_number_of_its_own() {
        let mut points = Vec::new();
        for before in 0..MOST {
            for metal in [0, 1, 254, 255] {
                let (mut to, mut material) = (metal, 0);
                Number::new(before).write(&mut to, &mut material);
                points.push((
                    [0, to, 0, material],
                    f32::from(metal / 2) / 127.0,
                    Number::new(before).place() + 64,
                ));
                assert_eq!(Number::new(before).before(), before);
            }
        }
        // Plain materials and ground keep all of their metal.
        points.extend([0, 21, 63, 255].map(|kind| ([0, 201, 0, kind], 201.0 / 255.0, usize::from(kind))));
        let gpu = wait(Gpu::without_screen()).unwrap();
        let main = "@group(0) @binding(0) var<storage, read_write> all: array<vec4f>;
            @compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
                if (id.x < arrayLength(&all)) { all[id.x] = vec4f(metal_and_material(all[id.x]), 0.0, 0.0); }
            }";
        let given =
            points.iter().map(|(point, ..)| point.map(|byte| f32::from(byte) / 255.0)).collect::<Vec<_>>();
        let found = worked_out(&gpu, main, &given);
        for ((point, metal, material), [is, number, ..]) in points.iter().zip(&found) {
            assert_eq!(*number, *material as f32, "{point:?}");
            assert!((is - metal).abs() < 0.001, "{point:?} is a metal by {metal}, and the shader says {is}");
        }
    }

    /// A picture cannot show this here: the software renderer looks at the shorter step, and a real card at the oval.
    #[test]
    fn a_slanted_skin_never_asks_for_a_size_that_is_not_there() {
        const COUNT: usize = 512;
        const LEAST: f32 = 0.002;
        let mut random = Random::new(3);
        let steps: Vec<[f32; 4]> = (0..COUNT)
            .map(|i| {
                let way = random.between(0.0, std::f32::consts::TAU);
                // Many go almost the same way, and some exactly.
                let other = way + random.between(-1.0, 1.0) * [0.0, 0.01, 0.3, 3.0][i % 4];
                let long = [random.between(0.0002, 0.02), random.between(0.0002, 0.02)];
                [cos(way) * long[0], sin(way) * long[0], cos(other) * long[1], sin(other) * long[1]]
            })
            .collect();
        let gpu = wait(Gpu::without_screen()).unwrap();
        let main = format!(
            "@group(0) @binding(0) var<storage, read_write> all: array<vec4f>;
            @compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {{
                let m = no_finer(all[id.x].xy, all[id.x].zw, {LEAST:?});
                all[id.x] = vec4f(m[0], m[1]);
            }}"
        );
        let found = worked_out(&gpu, &main, &steps);
        for (before, after) in steps.iter().zip(&found) {
            let (wants, is) = (sides(*before).map(|side| side.max(LEAST)), sides(*after));
            // What is large enough stays as it is, so a skin seen from the side is as sharp as before.
            let off = wants.iter().zip(is).map(|(a, b)| (a - b).abs() / a).fold(0.0, f32::max);
            assert!(off < 0.02, "{before:?} covers {wants:?}, and the shader says {is:?}");
        }
    }
}
