//! Leaves out what is behind something else, on the graphics card.
//!
//! What is large and simple is drawn first: walls, floors, the land. From its depth the card works out how far one can see
//! in each part of the picture, asks that for everything with many triangles, and writes its own orders for drawing what is
//! left. All of it comes from the same picture, so nothing shows up late when somebody steps out from behind a corner.

#[allow(unused_imports)] // Only faults use it.
use crate::kit::planted;
use crate::{
    Gpu,
    copies::Packed,
    kit::{self, Growing, Slot, buffer, compute, group, layout, seen},
};
use das_math::Vec3;
use wgpu::{
    BindGroup, BindGroupLayout, Buffer, BufferUsages, ComputePipeline, Device, ShaderStages, TextureView,
};

/// With fewer triangles than this it would cost more than it saves. On an RTX 3080 Ti, 0.7 million take 0.20 ms to draw, and
/// 0.11 ms with most of them hidden and all questions asked.
pub const WORTH_IT: u64 = 300_000;
/// Things of up to so many triangles are drawn without asking, and hide others.
pub const SIMPLE: u32 = 400;
/// Without bones, whatever fills so much of the view hides others as well: how far it reaches, as a part of how far away it
/// is.
pub const LARGE: f32 = 0.5;
const ORDER_WORDS: usize = 5;
const SIZE_BYTES: u64 = 32;

/// A thing that may be hidden.
pub struct Asked {
    pub at: Vec3,
    pub reach: f32,
    pub which: [u32; 2],
    pub run: u32,
}

/// What is drawn together if any of it can be seen.
pub struct Ordered {
    /// Its first place in its own list.
    pub first: u32,
    pub reach: f32,
    pub points: u32,
    pub first_point: u32,
}

/// What is asked in one picture.
pub struct Questions {
    pub asked: Vec<Asked>,
    /// The runs of bodies, and those of copies.
    pub bodies: Vec<Ordered>,
    pub woods: Vec<Ordered>,
    /// How many copies there are in those.
    pub copies: u32,
}

struct Pipelines {
    first_level: ComputePipeline,
    next_level: ComputePipeline,
    bodies: ComputePipeline,
    copies: ComputePipeline,
}

struct Layouts {
    first_level: BindGroupLayout,
    next_level: BindGroupLayout,
    bodies: BindGroupLayout,
    copies: BindGroupLayout,
}

/// The pictures of how far one can see, for one size of the view.
struct Levels {
    furthest: Buffer,
    sizes: Vec<Buffer>,
    groups: Vec<BindGroup>,
    size: (u32, u32),
}

pub struct Hidden {
    layouts: Layouts,
    pipelines: Pipelines,
    levels: Levels,
    asked: Growing,
    firsts: Growing,
    orders: Growing,
    /// What is left of the bodies, as [`Asked::which`], and of the copies.
    pub seen: Growing,
    pub seen_copies: Growing,
    bodies: u32,
    copies: u32,
    counts: [u32; 2],
}

fn sizes_of(size: (u32, u32)) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let (mut wide, mut tall) = size;
    while out.is_empty() || wide > 1 || tall > 1 {
        (wide, tall) = (wide.div_ceil(2), tall.div_ceil(2));
        out.push((wide, tall));
    }
    out
}

impl Layouts {
    fn new(device: &Device) -> Self {
        use Slot::{Depth, Read, Uniform, Write};
        let make = |name: &str, slots: &[(u32, Slot)]| layout(device, name, ShaderStages::COMPUTE, slots);
        Self {
            first_level: make("first level", &[(1, Uniform), (2, Depth), (3, Write)]),
            next_level: make("next level", &[(1, Uniform), (3, Write)]),
            bodies: make(
                "hidden bodies",
                &[(0, Uniform), (1, Uniform), (3, Write), (4, Read), (5, Write), (6, Write), (7, Read)],
            ),
            copies: make(
                "hidden copies",
                &[
                    (0, Uniform),
                    (1, Uniform),
                    (3, Write),
                    (5, Write),
                    (7, Read),
                    (8, Read),
                    (9, Read),
                    (10, Write),
                ],
            ),
        }
    }
}

impl Pipelines {
    fn new(gpu: &Gpu, on: &Layouts) -> Self {
        let text = include_str!("shaders/hidden.wgsl");
        #[cfg(fault = "a_gap_hides_what_is_behind_it")]
        let text =
            &planted!(text, "shaders/hidden.wgsl", "min(min(a, b), min(c, d))", "max(max(a, b), max(c, d))");
        #[cfg(fault = "nothing_is_hidden")]
        let text = &planted!(text, "shaders/hidden.wgsl", "return far >", "return far * 0.0 >");
        let code = kit::shader(&gpu.device, "hidden.wgsl", &[include_str!("shaders/common.wgsl"), text]);
        Self {
            first_level: compute(gpu, &code, "first_level", &[&on.first_level]),
            next_level: compute(gpu, &code, "next_level", &[&on.next_level]),
            bodies: compute(gpu, &code, "choose_bodies", &[&on.bodies]),
            copies: compute(gpu, &code, "choose_copies", &[&on.copies]),
        }
    }
}

impl Levels {
    fn new(device: &Device, on: &Layouts, depth: &TextureView, size: (u32, u32)) -> Self {
        let all = sizes_of(size);
        let floats: u64 = all.iter().map(|(wide, tall)| u64::from(*wide) * u64::from(*tall)).sum();
        let furthest = buffer(device, "furthest", floats * 4, BufferUsages::STORAGE);
        let sizes: Vec<Buffer> =
            all.iter().map(|_| buffer(device, "sizes", SIZE_BYTES, BufferUsages::UNIFORM)).collect();
        let groups = sizes.iter().enumerate().map(|(i, sizes)| {
            let (sizes, furthest) = (sizes.as_entire_binding(), furthest.as_entire_binding());
            match i {
                0 => group(device, &on.first_level, &[(1, sizes), (2, seen(depth)), (3, furthest)]),
                _ => group(device, &on.next_level, &[(1, sizes), (3, furthest)]),
            }
        });
        let groups = groups.collect();
        Self { furthest, sizes, groups, size }
    }
}

impl Hidden {
    pub fn new(gpu: &Gpu, depth: &TextureView, size: (u32, u32)) -> Self {
        let device = &gpu.device;
        let layouts = Layouts::new(device);
        let pipelines = Pipelines::new(gpu, &layouts);
        let levels = Levels::new(device, &layouts, depth, size);
        let (read, points) = (BufferUsages::STORAGE, BufferUsages::STORAGE | BufferUsages::VERTEX);
        let orders = BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_SRC;
        Self {
            levels,
            pipelines,
            layouts,
            asked: Growing::new(device, "asked", 1024 * 32, read),
            firsts: Growing::new(device, "firsts", 256 * 8, read),
            orders: Growing::new(device, "orders", 256 * 20, orders),
            seen: Growing::new(device, "seen", 1024 * 8, points),
            seen_copies: Growing::new(device, "seen copies", 1024 * 32, points),
            bodies: 0,
            copies: 0,
            counts: [0; 2],
        }
    }

    /// Makes the pipelines and uses none, see [`Renderer::ask_for_pipelines`](crate::Renderer::ask_for_pipelines).
    pub fn ask_for_pipelines(gpu: &Gpu) {
        let _ = Pipelines::new(gpu, &Layouts::new(&gpu.device));
    }

    /// There is another picture of the depth.
    pub fn fit(&mut self, device: &Device, depth: &TextureView, size: (u32, u32)) {
        self.levels = Levels::new(device, &self.layouts, depth, size);
    }

    /// Writes what is asked in this picture. The runs of copies come after those of bodies.
    pub fn write(&mut self, gpu: &Gpu, questions: &Questions) {
        let Questions { asked, bodies, woods: copied, copies } = questions;
        let copies = *copies;
        (self.bodies, self.copies) = (asked.len() as u32, copies);
        self.counts = [bodies.len() as u32, copied.len() as u32];
        let asked: Vec<[u32; 8]> = asked
            .iter()
            .map(|one| {
                let [x, y, z] = one.at.to_array().map(f32::to_bits);
                [x, y, z, one.reach.to_bits(), one.which[0], one.which[1], one.run, 0]
            })
            .collect();
        let all = || bodies.iter().chain(copied);
        let firsts: Vec<[u32; 2]> = all().map(|run| [run.first, run.reach.to_bits()]).collect();
        let orders: Vec<[u32; ORDER_WORDS]> =
            all().map(|run| [run.points, 0, run.first_point, 0, 0]).collect();
        self.asked.write(gpu, &asked);
        self.firsts.write(gpu, &firsts);
        self.orders.write(gpu, &orders);
        self.seen.room(gpu, u64::from(self.bodies) * 8);
        self.seen_copies.room(gpu, u64::from(copies) * size_of::<Packed>() as u64);
        let (wide, tall) = self.levels.size;
        let levels = self.levels.sizes.len() as u32;
        for (level, sizes) in self.levels.sizes.iter().enumerate() {
            let [first_run, runs] = self.counts;
            let all = [wide, tall, level as u32, levels, self.bodies, copies, runs, first_run];
            gpu.queue.write_buffer(sizes, 0, kit::bytes(&all));
        }
    }

    /// Asks for everything that was written.
    pub fn find(
        &self,
        device: &Device,
        pass: &mut wgpu::ComputePass,
        view: &Buffer,
        items: &Buffer,
        copied: &Buffer,
    ) {
        let on = &self.pipelines;
        for (level, (own, (wide, tall))) in
            self.levels.groups.iter().zip(sizes_of(self.levels.size)).enumerate()
        {
            pass.set_pipeline(if level == 0 { &on.first_level } else { &on.next_level });
            pass.set_bind_group(0, own, &[]);
            pass.dispatch_workgroups(wide.div_ceil(8), tall.div_ceil(8), 1);
        }
        let sizes = &self.levels.sizes[0];
        let furthest = &self.levels.furthest;
        let (orders, firsts) = (&self.orders.buffer, &self.firsts.buffer);
        if self.bodies > 0 {
            let things = [
                (0, view.as_entire_binding()),
                (1, sizes.as_entire_binding()),
                (3, furthest.as_entire_binding()),
                (4, self.asked.buffer.as_entire_binding()),
                (5, orders.as_entire_binding()),
                (6, self.seen.buffer.as_entire_binding()),
                (7, firsts.as_entire_binding()),
            ];
            pass.set_pipeline(&on.bodies);
            pass.set_bind_group(0, &group(device, &self.layouts.bodies, &things), &[]);
            pass.dispatch_workgroups(self.bodies.div_ceil(64), 1, 1);
        }
        if self.copies > 0 {
            let things = [
                (0, view.as_entire_binding()),
                (1, sizes.as_entire_binding()),
                (3, furthest.as_entire_binding()),
                (5, orders.as_entire_binding()),
                (7, firsts.as_entire_binding()),
                (8, items.as_entire_binding()),
                (9, copied.as_entire_binding()),
                (10, self.seen_copies.buffer.as_entire_binding()),
            ];
            pass.set_pipeline(&on.copies);
            pass.set_bind_group(0, &group(device, &self.layouts.copies, &things), &[]);
            pass.dispatch_workgroups(self.copies.div_ceil(64), 1, 1);
        }
    }

    /// Draws what is left of a run. The points and their order must be set.
    pub fn draw(&self, pass: &mut wgpu::RenderPass, run: usize) {
        pass.draw_indexed_indirect(&self.orders.buffer, (run * ORDER_WORDS * 4) as u64);
    }

    /// Where the runs of copies start.
    pub fn first_of_copies(&self) -> usize {
        self.counts[0] as usize
    }

    /// Of how many bodies and copies the last picture asked if they are hidden, and how many of them it drew.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn count(&self, gpu: &Gpu) -> [[u32; 2]; 2] {
        let runs = self.counts.iter().sum::<u32>() as usize;
        let size = (runs.max(1) * ORDER_WORDS * 4) as u64;
        let copy = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("orders to read"),
            size,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut work = gpu.device.create_command_encoder(&Default::default());
        work.copy_buffer_to_buffer(&self.orders.buffer, 0, &copy, 0, size);
        gpu.queue.submit([work.finish()]);
        copy.slice(..).map_async(wgpu::MapMode::Read, |_| ());
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let Ok(data) = copy.slice(..).get_mapped_range() else { return [[0; 2]; 2] };
        let count = |run: usize| {
            let at = (run * ORDER_WORDS + 1) * 4;
            data.get(at..at + 4).map_or(0, |four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
        };
        let bodies = self.first_of_copies();
        let sum = |runs: std::ops::Range<usize>| runs.map(count).sum::<u32>();
        [[self.bodies, sum(0..bodies)], [self.copies, sum(bodies..runs)]]
    }
}

#[test]
fn every_level_covers_the_one_before() {
    for size in [(1, 1), (2, 1), (1584, 805), (1920, 1080), (333, 7)] {
        let all = sizes_of(size);
        let mut before = size;
        for level in &all {
            assert!(level.0 * 2 >= before.0 && level.1 * 2 >= before.1);
            before = *level;
        }
        assert_eq!(all.last(), Some(&(1, 1)));
    }
}
