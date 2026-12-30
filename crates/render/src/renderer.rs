#[cfg(not(target_arch = "wasm32"))]
use crate::Picture;
#[allow(unused_imports)] // Only faults use it.
use crate::kit::planted;
use crate::{
    Body, Gpu, Light, Mesh, MeshId, Scene, SkinNumber,
    copies::{self, CopyRun, Region, Sight},
    gpu::Stopwatch,
    hidden::{Asked, Hidden, LARGE, Ordered, Questions, SIMPLE, WORTH_IT},
    kit::{self, DEPTH, Growing, LIGHT, PAIR, Paint, Shape, Slot, group, layout, seen},
    lamps::{self, Job, Lamps, place_stamp, stirred},
    material,
    mesh::{Loaded, load, load_model, load_shaped, rounded_box, sharp_box},
    rays::{Rays, Shape as RayShape},
    sea,
    skins::{SLOTS, Skins, Surfaces},
    specks::{MOST_SPECKS, SPECK_BYTES, SpeckPlan, Specks, TABLE_FLOATS},
    volume::{GRID, Refill, Volume},
};
use das_asset::{POINT_BYTES, Packed};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_model::layers;
use std::{
    collections::{BTreeMap, HashMap},
    hash::{BuildHasherDefault, Hasher},
};
use wgpu::{
    BindGroup, BindGroupLayout, BufferUsages, ComputePipeline, RenderPipeline, ShaderStages, TextureView,
};

/// Among the ways to draw, the first for models with holes. The next is for copies of them.
const WITH_HOLES: usize = 3;
const NEAR: f32 = 0.05;
const SUN_SIZE: u32 = 2048;
/// Metres from the eye that each of the sun's shadow maps reaches.
const SUN_REACHES: [f32; 3] = [12.0, 42.0, 160.0];
const SUN_DEPTH: f32 = 400.0;
/// The map for hills and woods far away. One of its pixels is over a metre wide, and it is drawn again only now and then.
const FAR_SUN_REACH: f32 = 1200.0;
const FAR_SUN_DEPTH: f32 = 5000.0;
/// Each map of the sun is drawn once in so many pictures, and they take turns. What is far away moves little on the screen from
/// one picture to the next, and so does its shadow.
const SUN_EVERY: [u32; 4] = [1, 2, 4, 8];
const SUN_TURNS: [u32; 4] = [0, 0, 1, 3];
/// How far the eye may go before a map is drawn again before its turn, in metres.
const SUN_LEAVES: [f64; 4] = [0.0, 1.5, 6.0, 100.0];
const FAR_SUN: usize = 3;
/// The maps of the sun, and the one of the rain.
const SKY_MAPS: usize = 5;
/// As far as roofs keep the rain off, and how many drops there are in the hardest.
const RAIN_REACHES: f32 = 30.0;
const DROPS: f32 = 30_000.0;
const SPLASHES: f32 = 9_000.0;
const MOST_LIGHTS: usize = 256;
const ITEM_FLOATS: usize = 32;
const VIEW_FLOATS: usize = 284;
const LOOK_FLOATS: usize = 32;
/// Cells that the view is cut into, and the words of lamps in each. The same as in common.wgsl.
/// Lists of lamps for the cells of the view, and for the blocks of the world around it. See common.wgsl.
const CELL_WORDS: u64 = (16 * 9 * 24 + 24 * 12 * 24) * 8;
const AIR: [u32; 3] = [128, 72, 64];
/// Sizes of the maps of the sky: how much gets through, light scattered often, the sky itself, and the far air.
const THIN: [u32; 2] = [192, 48];
const SPREAD: [u32; 2] = [32, 32];
const DOME: [u32; 2] = [96, 128];
const FAR_AIR: [u32; 3] = [32, 24, 32];
/// The noise that clouds are made of, their shadows, and how the whole sky looks with them.
const CLOUD_NOISE: u32 = 64;
const CLOUD_MAP: [u32; 2] = [384, 384];
const CLOUD_DOME: [u32; 2] = [96, 64];
/// Metres around the eye that have shadows of clouds, on a world too large for one map.
const CLOUD_REACH: f32 = 6000.0;
const GLOW_STEPS: usize = 6;
/// How many pixels a level of detail may be off. Less than one, so that nobody sees it change.
const OFF: f32 = 0.7;
/// The block that says how bright each part of the picture is, and the side of a tile for traces of movement. The same as in
/// lens.wgsl.
const LEVELS: [u32; 3] = [32, 18, 16];
const TRACE_TILE: u32 = 16;
/// A step of the eye longer than this many metres is a cut and not a movement.
const CUT: f64 = 12.0;
/// Pictures without movement before something counts as still.
const STILL_AFTER: u32 = 20;

/// What the steps before painting need to know about an item or a body.
pub(crate) struct Thing {
    pub at: Vec3,
    pub turn: Quat,
    pub size: Vec3,
    pub color: Vec3,
    pub glow: f32,
    /// Nothing of it is further from `at`.
    pub reach: f32,
    pub still: bool,
    pub is_box: bool,
    pub casts: bool,
    /// Others can be seen through it.
    pub clear: bool,
    /// Only mirrors and shadows show it.
    pub hidden: bool,
    /// Changes whenever anything about it does.
    pub stamp: u64,
}

/// What the last picture knew about something.
struct Was {
    at: Vec3,
    turn: Quat,
    bones: f32,
    anchor: DVec3,
    moved: u32,
    picture: u32,
    /// What this picture was told about the one before.
    back: (Vec3, Quat, f32),
}

/// A run of the same shape.
#[derive(Clone, Copy)]
struct Run {
    kind: Kind,
    first: u32,
    count: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Sharp,
    Round,
    /// With its level of detail.
    Model(MeshId, u8),
    /// The same on a part of its pixels, while another mesh takes its place.
    Fading(MeshId, u8),
}

/// How much the shaders do. A graphics card needs seconds to get the full ones ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Everything but rays. Mirrors only show what is in the picture.
    Quick,
    Full,
}

struct Pipelines {
    first: [RenderPipeline; 5],
    shadow: [RenderPipeline; 5],
    wipe: RenderPipeline,
    paint: [RenderPipeline; 3],
    clear: [RenderPipeline; 2],
    silhouettes: [RenderPipeline; 2],
    clear_silhouettes: [RenderPipeline; 2],
    sky: RenderPipeline,
    puffs: RenderPipeline,
    smoke_shadow: RenderPipeline,
    smoke_before_lamp: RenderPipeline,
    specks: RenderPipeline,
    make_specks: ComputePipeline,
    move_specks: ComputePipeline,
    marks: RenderPipeline,
    /// Drops, and where they burst.
    rain: [RenderPipeline; 2],
    sea_moved: RenderPipeline,
    sea: RenderPipeline,
    stream: RenderPipeline,
    find_lamps: ComputePipeline,
    find_lamps_around: ComputePipeline,
    light_faces: ComputePipeline,
    gather: ComputePipeline,
    forget: ComputePipeline,
    light_air: ComputePipeline,
    add_air: ComputePipeline,
    /// Each step of the sky, in order.
    sky_steps: [ComputePipeline; 5],
    make_noise: ComputePipeline,
    cloud_maps: [ComputePipeline; 2],
    find_clouds: RenderPipeline,
    add_clouds: RenderPipeline,
    find_shade: RenderPipeline,
    trace_mirrors: RenderPipeline,
    smooth_mirrors: RenderPipeline,
    add_mirrors: RenderPipeline,
    smooth_shade: RenderPipeline,
    steady: RenderPipeline,
    glow_down: RenderPipeline,
    glow_up: RenderPipeline,
    get_used: ComputePipeline,
    find_levels: ComputePipeline,
    smooth_levels: ComputePipeline,
    focus: RenderPipeline,
    find_fastest: RenderPipeline,
    trace: RenderPipeline,
    rim: RenderPipeline,
    halve: RenderPipeline,
    blur: RenderPipeline,
    develop: RenderPipeline,
}

struct Layouts {
    scene: BindGroupLayout,
    materials: BindGroupLayout,
    light: BindGroupLayout,
    puffs: BindGroupLayout,
    specks: BindGroupLayout,
    move_specks: BindGroupLayout,
    marks: BindGroupLayout,
    sea: BindGroupLayout,
    cells: BindGroupLayout,
    bounce: BindGroupLayout,
    air: BindGroupLayout,
    add_air: BindGroupLayout,
    sky_view: BindGroupLayout,
    sky_steps: [BindGroupLayout; 5],
    make_noise: BindGroupLayout,
    cloud_maps: BindGroupLayout,
    find_clouds: BindGroupLayout,
    add_clouds: BindGroupLayout,
    find_shade: BindGroupLayout,
    smooth_shade: BindGroupLayout,
    trace_mirrors: BindGroupLayout,
    trace_light: BindGroupLayout,
    smooth_mirrors: BindGroupLayout,
    add_mirrors: BindGroupLayout,
    steady: BindGroupLayout,
    glow: BindGroupLayout,
    get_used: BindGroupLayout,
    find_levels: BindGroupLayout,
    smooth_levels: BindGroupLayout,
    focus: BindGroupLayout,
    find_fastest: BindGroupLayout,
    trace: BindGroupLayout,
    rim: BindGroupLayout,
    blur: BindGroupLayout,
    develop: BindGroupLayout,
}

/// Pictures between the first and the last, all of one size.
struct Targets {
    depth: TextureView,
    facing: TextureView,
    marks_on: BindGroup,
    moved: TextureView,
    light: TextureView,
    /// Everything but the sea, for looking through it, and what the sea needs. Only once there is one.
    behind: Option<(TextureView, BindGroup)>,
    clouds: Option<CloudTargets>,
    steady: [TextureView; 2],
    shade: [TextureView; 2],
    /// What is mirrored, and how much of it reaches the eye. Then the smooth ones, which take turns.
    mirrors: [TextureView; 2],
    /// What rough ones show, at half size.
    half_mirrors: TextureView,
    trace_mirrors: BindGroup,
    smooth_mirrors: [TextureView; 2],
    smooth_mirrors_groups: [BindGroup; 2],
    add_mirrors_groups: [BindGroup; 2],
    glow: Vec<TextureView>,
    // For each of the two pictures that take turns.
    light_groups: [BindGroup; 2],
    trace_light: [BindGroup; 2],
    move_specks: BindGroup,
    steady_groups: [BindGroup; 2],
    glow_groups: [BindGroup; 2],
    /// The two steady pictures, focus and motion, then the outlined and blurred pictures.
    rim_groups: [BindGroup; 4],
    blur_groups: [BindGroup; 5],
    smaller: Vec<BindGroup>,
    develop_groups: [BindGroup; 6],
    lens: [TextureView; 2],
    fastest: TextureView,
    focus_groups: [BindGroup; 2],
    find_fastest: BindGroup,
    /// From each of the two, and from what the lens made.
    trace_groups: [BindGroup; 3],
    find_levels: BindGroup,
    smooth_levels: BindGroup,
    find_shade: BindGroup,
    smooth_shade: BindGroup,
    glow_steps: Vec<BindGroup>,
    get_used: BindGroup,
}

/// Clouds as the eye sees them, at half size: this picture and the last one take turns.
struct CloudTargets {
    light: [TextureView; 2],
    /// Metres to them, and to what is solid behind them.
    far: [TextureView; 2],
    find: [BindGroup; 2],
    add: [BindGroup; 2],
}

/// What does not depend on the size of the picture.
struct Fixed {
    view: wgpu::Buffer,
    near_lamps: wgpu::Buffer,
    probes: wgpu::Buffer,
    moved_volume: wgpu::Buffer,
    rays: Rays,
    eye: wgpu::Buffer,
    look: wgpu::Buffer,
    sea: wgpu::Buffer,
    cells: wgpu::Texture,
    lamp_maps: TextureView,
    sun_maps: TextureView,
    sun_layers: Vec<TextureView>,
    air_sum: TextureView,
    compare: wgpu::Sampler,
    smooth: wgpu::Sampler,
    materials: BindGroup,
    surfaces: Surfaces,
    specks: wgpu::Buffer,
    speck_table: wgpu::Buffer,
    speck_group: BindGroup,
    skins: Skins,
    cells_group: BindGroup,
    bounce_group: BindGroup,
    air_groups: [BindGroup; 2],
    add_air_groups: [BindGroup; 2],
    sides: wgpu::Buffer,
    thin: TextureView,
    spread: TextureView,
    /// The sky, and its clouds.
    domes: TextureView,
    far_air: TextureView,
    sky_view: BindGroup,
    sky_groups: [BindGroup; 5],
    again: wgpu::Sampler,
    cloud_noise: TextureView,
    cloud_map: TextureView,
    make_noise: BindGroup,
    cloud_groups: [BindGroup; 2],
}

/// The wide map of the sun, and from where it was drawn.
#[derive(Clone, Copy, Debug)]
struct FarSun {
    matrix: Matrix,
    eye: DVec3,
    sun: Vec3,
    picture: u32,
}

impl FarSun {
    /// The same map for an eye that has moved on.
    fn seen_from(&self, eye: DVec3) -> Matrix {
        let by = (eye - self.eye).narrow().to_array();
        let mut out = self.matrix;
        #[cfg(not(fault = "far_shadows_go_along"))]
        for row in 0..3 {
            out[12 + row] += (0..3).map(|column| self.matrix[column * 4 + row] * by[column]).sum::<f32>();
        }
        out
    }
}

/// A model whose shape for rays somebody else works out. See [`Renderer::shape_elsewhere`].
pub struct Unshaped {
    pub id: MeshId,
    /// Goes back with the shape, because the model may have been replaced since.
    pub version: u32,
    pub mesh: Packed,
}

/// A picture in memory. Draw to its `view`, and then [`read`](Renderer::read) it.
#[cfg(not(target_arch = "wasm32"))]
pub struct Sheet {
    pub view: TextureView,
    texture: wgpu::Texture,
}

/// Turns a [`Scene`] into a picture.
pub struct Renderer {
    gpu: Gpu,
    format: wgpu::TextureFormat,
    /// The size of the finished picture.
    size: (u32, u32),
    /// The size that light is worked out at, as a part of that.
    scale: f32,
    pipelines: Pipelines,
    /// The quick ones, while the full ones draw.
    quick: Option<Pipelines>,
    /// The full ones, while it draws with the quick ones again.
    full: Option<Pipelines>,
    layouts: Layouts,
    fixed: Fixed,
    targets: Targets,
    hidden: Hidden,
    /// Whether to look for what is hidden at all.
    skips_hidden: bool,
    items: Growing,
    bones: Growing,
    maps: Growing,
    lights: Growing,
    puffs: Growing,
    marks: Growing,
    marks_group: BindGroup,
    which: Growing,
    copied: Growing,
    scene_group: BindGroup,
    carry: Option<crate::carry::Carry>,
    puff_group: BindGroup,
    specks: Specks,
    streams: Growing,
    stream_group: BindGroup,
    sharp: Loaded,
    round: Loaded,
    models: Vec<Loaded>,
    /// Those that the game made while it runs, by its own numbers.
    made: HashMap<u32, Loaded>,
    versions: u32,
    /// New models of which nobody has worked out what rays hit, if others do that.
    unshaped: Option<Vec<Unshaped>>,
    lamps: Lamps,
    /// The maps of the sun that are kept from picture to picture. The first never is.
    far_suns: [Option<FarSun>; 4],
    volume: Volume,
    was: HashMap<u64, Was, BuildHasherDefault<Mixed>>,
    bones_before: Vec<crate::Bone>,
    eye_before: Option<(crate::Eye, [f32; 16])>,
    seconds_before: f64,
    sky_turn_before: Quat,
    /// How far rain has fallen since the start. The wind changes, so it cannot be worked out from the time.
    rain_moved: DVec3,
    /// The air that the maps which stay were made for.
    air_before: Option<[f32; 11]>,
    /// Making the noise of clouds takes a moment, so it waits for the first cloud.
    has_noise: bool,
    /// Worn over the look of every scene.
    look: Option<crate::Look>,
    triangles: u64,
    /// From where it was last found out how fine skins should be, and how many pictures ago.
    looked_from: Option<(DVec3, u32)>,
    /// Pictures so far, and pictures since the last cut.
    picture: u32,
    since_cut: u32,
    /// An id that two things had at once, and whether somebody was told.
    shared: Option<(u64, bool)>,
    clock: Option<fn() -> f64>,
    prepared_at: f64,
    stopwatch: Option<Stopwatch>,
}

type Matrix = [f32; 16];

fn view_matrix(eye: &crate::Eye, wide: f32, tall: f32, jitter: (f32, f32)) -> Matrix {
    let back = eye.turn.inverse();
    let mut out = [0.0; 16];
    for (i, axis) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
        let v = back.turn(axis);
        let column = [v.x / wide - jitter.0 * v.z, v.y / tall - jitter.1 * v.z, 0.0, -v.z];
        out[i * 4..i * 4 + 4].copy_from_slice(&column);
    }
    out[14] = NEAR;
    out
}

/// One of the six maps of a lamp.
fn lamp_matrix(at: Vec3, reach: f32, [ahead, right, up]: [Vec3; 3], wide: f32) -> Matrix {
    let (right, up) = (right * (1.0 / wide), up * (1.0 / wide));
    let (a, b) = (reach / (reach - lamps::NEAR), -reach * lamps::NEAR / (reach - lamps::NEAR));
    let mut out = [0.0; 16];
    for i in 0..3 {
        let part = |v: Vec3| v.to_array()[i];
        out[i * 4..i * 4 + 4].copy_from_slice(&[part(right), part(up), part(ahead) * a, part(ahead)]);
    }
    let deep = at.dot(ahead);
    out[12..].copy_from_slice(&[-at.dot(right), -at.dot(up), -deep * a + b, -deep]);
    out
}

/// The halves of `2, 3` and so on, which fill a square evenly.
fn halton(mut i: u32, base: u32) -> f32 {
    let (mut part, mut out) = (1.0, 0.0);
    while i > 0 {
        part /= base as f32;
        out += part * (i % base) as f32;
        i /= base;
    }
    out
}

const NO_BLEND: Option<wgpu::BlendState> = None;

impl Layouts {
    fn new(device: &wgpu::Device) -> Self {
        let all = ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE;
        let (paint, compute) = (ShaderStages::FRAGMENT, ShaderStages::COMPUTE);
        let make = |label, stages, slots: &[(u32, Slot)]| layout(device, label, stages, slots);
        use Slot::*;
        Self {
            scene: make(
                "scene",
                all,
                &[
                    (0, Uniform),
                    (1, Read),
                    (2, Read),
                    (3, Read),
                    (4, Read),
                    (5, Uniform),
                    (6, Picture),
                    (7, Picture),
                    (8, PictureStack),
                    (9, Slot::Volume),
                    (10, Smooth),
                    (11, Picture),
                    (13, Smooth),
                ],
            ),
            materials: make("surfaces", paint, &SLOTS),
            light: make(
                "light",
                ShaderStages::VERTEX_FRAGMENT,
                &[
                    (0, Read),
                    (1, Read),
                    (2, Depth),
                    (3, DepthStack),
                    (4, Compare),
                    (5, Smooth),
                    (6, Picture),
                    (7, Slot::Volume),
                    (8, Picture),
                    (9, Depth),
                    (10, Read),
                ],
            ),
            puffs: make("puffs", ShaderStages::VERTEX_FRAGMENT, &[(0, Read)]),
            specks: make("specks", ShaderStages::VERTEX_FRAGMENT, &[(0, Read), (1, Uniform)]),
            move_specks: make(
                "move specks",
                compute,
                &[
                    (0, Read),
                    (1, Read),
                    (2, Depth),
                    (3, DepthStack),
                    (4, Compare),
                    (5, Smooth),
                    (6, Depth),
                    (7, Write),
                    (8, Uniform),
                ],
            ),
            marks: make("marks", paint, &[(0, Picture)]),
            sea: make("sea", paint, &[(0, Uniform), (1, Picture)]),
            cells: make("cells", compute, &[(0, Write)]),
            bounce: make("bounce", compute, &[(0, Slot::Volume), (1, Write), (2, Write), (3, Uniform)]),
            air: make(
                "air",
                compute,
                &[
                    (0, Read),
                    (1, Read),
                    (2, Depth),
                    (3, DepthStack),
                    (4, Compare),
                    (5, Smooth),
                    (6, Slot::Volume),
                    (7, StoreVolume(LIGHT)),
                    (9, Slot::Volume),
                ],
            ),
            add_air: make("add air", compute, &[(7, StoreVolume(LIGHT)), (8, Slot::Volume)]),
            sky_view: make("sky view", compute, &[(0, Uniform)]),
            sky_steps: [
                make("thin", compute, &[(0, Store(LIGHT)), (5, Picture), (8, Smooth)]),
                make("spread", compute, &[(1, Store(LIGHT)), (5, Picture), (6, Picture), (8, Smooth)]),
                make("dome", compute, &[(2, Store(LIGHT)), (5, Picture), (6, Picture), (8, Smooth)]),
                make("far air", compute, &[(3, StoreVolume(LIGHT)), (5, Picture), (6, Picture), (8, Smooth)]),
                make("sides", compute, &[(4, Write), (7, Picture), (8, Smooth), (9, Picture)]),
            ],
            make_noise: make("make noise", compute, &[(0, StoreVolume(wgpu::TextureFormat::Rgba8Unorm))]),
            cloud_maps: make(
                "cloud maps",
                compute,
                &[
                    (0, Slot::Volume),
                    (1, Smooth),
                    (2, Picture),
                    (3, Picture),
                    (4, Smooth),
                    (5, Uniform),
                    (6, Store(LIGHT)),
                ],
            ),
            find_clouds: make(
                "find clouds",
                paint,
                &[(0, Slot::Volume), (2, Depth), (3, Picture), (4, Picture)],
            ),
            add_clouds: make("add clouds", paint, &[(2, Depth), (5, Picture), (6, Picture)]),
            find_shade: make("find shade", paint, &[(0, Depth), (1, Picture)]),
            smooth_shade: make("smooth shade", paint, &[(2, Picture)]),
            trace_mirrors: make("trace mirrors", paint, &[(1, Picture)]),
            // A shader may read 16 pictures, so this one goes without the shade.
            trace_light: make(
                "trace light",
                paint,
                &[
                    (0, Read),
                    (1, Read),
                    (2, Depth),
                    (3, DepthStack),
                    (4, Compare),
                    (5, Smooth),
                    (7, Slot::Volume),
                    (8, Picture),
                    (9, Depth),
                    (10, Read),
                ],
            ),
            smooth_mirrors: make(
                "smooth mirrors",
                paint,
                &[
                    (0, Depth),
                    (1, Picture),
                    (2, Picture),
                    (3, Picture),
                    (4, Picture),
                    (5, Picture),
                    (6, Smooth),
                    (7, Picture),
                ],
            ),
            add_mirrors: make("add mirrors", paint, &[(2, Picture), (3, Picture)]),
            steady: make(
                "steady",
                paint,
                &[(0, Depth), (3, Picture), (4, Picture), (5, Picture), (6, Smooth)],
            ),
            glow: make("glow", paint, &[(3, Picture), (6, Smooth)]),
            get_used: make("get used", compute, &[(3, Picture), (7, Write), (8, Uniform)]),
            find_levels: make("find levels", compute, &[(1, Picture), (6, StoreVolume(LIGHT)), (8, Read)]),
            smooth_levels: make("smooth levels", compute, &[(6, StoreVolume(LIGHT)), (7, Slot::Volume)]),
            focus: make("focus", paint, &[(0, Depth), (1, Picture), (5, Uniform)]),
            find_fastest: make("find fastest", paint, &[(0, Depth), (2, Picture), (5, Uniform)]),
            trace: make(
                "trace",
                paint,
                &[(0, Depth), (1, Picture), (2, Picture), (3, Picture), (5, Uniform)],
            ),
            rim: make("rim", paint, &[(1, Picture), (9, Picture)]),
            blur: make("blur", paint, &[(1, Picture), (4, Smooth), (5, Uniform)]),
            develop: make(
                "develop",
                paint,
                &[(3, Picture), (6, Smooth), (8, Uniform), (9, Read), (10, Picture), (11, Slot::Volume)],
            ),
        }
    }
}

impl Pipelines {
    fn new(gpu: &Gpu, on: &Layouts, format: wgpu::TextureFormat, detail: Detail) -> Self {
        let device = &gpu.device;
        let common = include_str!("shaders/common.wgsl");
        let shape = include_str!("shaders/shape.wgsl");
        #[cfg(fault = "tints_colour_bare_metal")]
        let shape =
            &planted!(shape, "shaders/shape.wgsl", "if (is_metal) { out.tint /=", "if (false) { out.tint /=");
        #[cfg(fault = "skin_is_as_hard_as_paint")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "number / 100.0, number < 100.5", "0.0, true");
        #[cfg(fault = "bumps_are_upside_down")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "t * s.x - b * s.y", "t * s.x + b * s.y");
        #[cfg(fault = "paint_never_wears_off")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "max(edge, 0.0) * 1.1", "0.0");
        #[cfg(fault = "snow_sticks_to_what_was_up")]
        let shape = &planted!(
            shape,
            "shaders/shape.wgsl",
            "dot(n, view.sky_up.xyz)",
            "dot(p.inside_facing, view.sky_up.xyz)"
        );
        #[cfg(fault = "bricks_are_painted_on")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "return q + slide * gone;", "return q;");
        #[cfg(fault = "pictures_wait_for_their_finest_size")]
        let shape = &planted!(
            shape,
            "shaders/shape.wgsl",
            "if (finest > 8.5) { return Surface(",
            "if (finest > 0.5) { return Surface("
        );
        #[cfg(fault = "skins_stay_soft_up_close")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "if (p.mix.w > -0.5 ||", "if (true ||");
        #[cfg(fault = "large_models_stay_soft")]
        let shape = &planted!(
            shape,
            "shaders/shape.wgsl",
            "for (var k = 0; k < 5; k++)",
            "for (var k = 2; k < 5; k++)"
        );
        #[cfg(fault = "straps_take_the_tint")]
        let shape =
            &planted!(shape, "shaders/shape.wgsl", "number > 250.5 && number < 252.5)", "number > 300.0)");
        #[cfg(fault = "a_red_coat_makes_a_red_face")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "number > 0.5 && number < 100.5;", "false;");
        #[cfg(fault = "ground_shines_through_grass")]
        let shape = &planted!(shape, "shaders/shape.wgsl", "0.68 * under", "0.0 * under");
        let shape = &format!("{shape}\n{}", crate::skins::reach());
        let light_read = include_str!("shaders/light_read.wgsl");
        #[cfg(fault = "every_light_is_a_point")]
        let light_read =
            &planted!(light_read, "shaders/light_read.wgsl", "+ lamp.more.z * lamp.more.z", "+ 0.0");
        #[cfg(fault = "a_near_wall_is_white")]
        let light_read =
            &planted!(light_read, "shaders/light_read.wgsl", "+ lamp.more.w * lamp.more.w", "+ 0.0");
        #[cfg(fault = "a_floor_stays_dark")]
        let light_read = &planted!(
            light_read,
            "shaders/light_read.wgsl",
            "2.6 / max(straight, 0.35), floor_",
            "1.0, floor_"
        );
        let smoke_shadow =
            kit::shader(device, "smoke_shadow.wgsl", &[common, include_str!("shaders/smoke_shadow.wgsl")]);
        let bounce_read = include_str!("shaders/bounce_read.wgsl");
        let shapes = kit::shader(device, "shape.wgsl", &[common, shape]);
        let (sky_math, sky_read) =
            (include_str!("shaders/sky_math.wgsl"), include_str!("shaders/sky_read.wgsl"));
        #[cfg(fault = "clouds_shade_the_next_planet")]
        let sky_math = &planted!(
            sky_math,
            "shaders/sky_math.wgsl",
            "return has_clouds() && length",
            "return false && length"
        );
        #[cfg(fault = "clouds_have_no_shadow")]
        let sky_read = &planted!(
            sky_read,
            "shaders/sky_read.wgsl",
            "if (!has_clouds() || above_clouds(at)) { return 1.0; }",
            "return 1.0;"
        );
        let (rain_read, rain) = (include_str!("shaders/rain_read.wgsl"), include_str!("shaders/rain.wgsl"));
        #[cfg(fault = "roofs_let_the_wet_in")]
        let rain_read =
            &planted!(rain_read, "shaders/rain_read.wgsl", "return open / f32(taps);", "return 1.0;");
        #[cfg(fault = "drops_fall_through_roofs")]
        let rain = &planted!(rain, "shaders/rain.wgsl", "&& roof_at(map) > dot(middle, up)", "&& false");
        let lights = include_str!("shaders/light.wgsl");
        #[cfg(fault = "small_things_float")]
        let lights = &planted!(lights, "shaders/light.wgsl", "far > 60.0", "far > 0.0");
        #[cfg(fault = "leaves_are_boards")]
        let lights = &planted!(lights, "shaders/light.wgsl", "thin.g <= 0.0", "true");
        #[cfg(fault = "air_hangs_in_the_water")]
        let lights = &planted!(lights, "shaders/light.wgsl", "view.sea.w > 0.0 &&", "false &&");
        let rays = include_str!("shaders/rays.wgsl");
        #[cfg(fault = "mirrors_show_only_the_picture")]
        let rays = &planted!(rays, "shaders/rays.wgsl", "if (rays[0].x + rays[0].z == 0u)", "if (true)");
        #[cfg(fault = "clear_mirrors_show_round_parts")]
        let rays =
            &planted!(rays, "shaders/rays.wgsl", "const ENOUGH_ROUND = 0.5", "const ENOUGH_ROUND = 0.0");
        #[cfg(fault = "round_parts_have_the_colour_of_others")]
        let rays = &planted!(rays, "shaders/rays.wgsl", "what.y + (what.w >> 8u) * 5u", "what.y + 5u * 900u");
        let paints = [common, sky_math, sky_read, shape, lights, light_read, bounce_read];
        let paint = include_str!("shaders/paint.wgsl");
        #[cfg(fault = "points_of_light_are_oval")]
        let paint = &planted!(
            paint,
            "shaders/paint.wgsl",
            "exp2(-10.0 * r * r)",
            "exp2(-10.0 * (r * r + 3.0 * p.uv.x * p.uv.x))"
        );
        #[cfg(fault = "lamps_light_smoke_through_walls")]
        let paint = &planted!(
            paint,
            "shaders/paint.wgsl",
            "l.w * 0.35 * lamp_reaching(",
            "l.w * 0.35 + 0.0 * lamp_reaching("
        );
        #[cfg(fault = "smoke_stays_dark_in_the_sun")]
        let paint = &planted!(paint, "shaders/paint.wgsl", "0.25 * onward", "0.0 * onward");
        #[cfg(fault = "smoke_blinds")]
        let paint = &planted!(paint, "shaders/paint.wgsl", "0.4 + puff.at.w * 0.9", "0.4");
        // Marks have no room for surfaces, so their mirrors only show the picture.
        let no_rays = "fn traced(at: vec3f, n: vec3f, way: vec3f, roughness: f32, noise: f32) -> vec4f { return vec4f(0.0); }";
        let marked = [&paints[..], &[no_rays, rain_read, paint]].concat();
        let no_rays_on_water = "fn water_shows(found: vec4f, at: vec3f, n: vec3f, way: vec3f, far: f32, noise: f32) -> vec4f { return found; }";
        let quick = [&marked[..], &[no_rays_on_water]].concat();
        let plain = include_str!("shaders/rays_plain.wgsl");
        #[cfg(fault = "water_knows_only_the_picture")]
        let rays = &planted!(rays, "shaders/rays.wgsl", "if (found.a > 0.98 ||", "if (true ||");
        let for_water = match detail {
            Detail::Quick => quick.clone(),
            Detail::Full => [&paints[..], &[rays, plain, rain_read, paint]].concat(),
        };
        let looks = include_str!("shaders/rays_looks.wgsl");
        let mark_kinds = include_str!("shaders/mark_kinds.wgsl");
        let rays_marks = include_str!("shaders/rays_marks.wgsl");
        let depth_read = include_str!("shaders/depth_read.wgsl");
        let trace = include_str!("shaders/trace_mirrors.wgsl");
        #[cfg(fault = "rough_mirrors_are_blind")]
        let trace = &planted!(trace, "shaders/trace_mirrors.wgsl", "if (note.a >= 0.0)", "if (true)");
        let paints = match detail {
            Detail::Quick => [&quick[..], &[depth_read, trace]].concat(),
            Detail::Full => {
                [&paints[..], &[rays, looks, mark_kinds, rays_marks, rain_read, paint, depth_read, trace]]
                    .concat()
            }
        };
        let mark = include_str!("shaders/mark.wgsl");
        #[cfg(fault = "marks_hang_in_the_air")]
        let mark = &planted!(
            mark,
            "shaders/mark.wgsl",
            "view.forward.w / found",
            "dot(mark.at.xyz, mark.way.xyz) / dot(p.ray, mark.way.xyz)"
        );
        #[cfg(fault = "marks_are_flat")]
        let mark = &planted!(mark, "shaders/mark.wgsl", "if (small < 0.12)", "if (false)");
        let marks = kit::shader(device, "mark.wgsl", &[&marked[..], &[mark_kinds, mark]].concat());
        let specks_read = include_str!("shaders/specks_read.wgsl");
        let specks = [&paints[..], &[specks_read, include_str!("shaders/specks_paint.wgsl")]].concat();
        let specks = kit::shader(device, "specks_paint.wgsl", &specks);
        let move_specks = include_str!("shaders/specks.wgsl");
        #[cfg(fault = "sparks_fall_through_floors")]
        let move_specks = &planted!(move_specks, "shaders/specks.wgsl", "if (into < 0.0 &&", "if (false &&");
        #[cfg(fault = "specks_fly_along_with_the_eye")]
        let move_specks = &planted!(
            move_specks,
            "shaders/specks.wgsl",
            "select(specks.shift.xyz, vec3f(0.0), new_one)",
            "vec3f(0.0)"
        );
        let move_specks = [common, sky_math, sky_read, light_read, bounce_read, specks_read, move_specks];
        let move_specks = kit::shader(device, "specks.wgsl", &move_specks);
        let rains = [&paints[..], &[rain]].concat();
        let rains = kit::shader(device, "rain.wgsl", &rains);
        let sea = include_str!("shaders/sea.wgsl");
        #[cfg(fault = "the_surface_is_always_just_overhead")]
        let sea =
            &planted!(sea, "shaders/sea.wgsl", "select(max(0.0, view.sea.x", "select(min(0.0, view.sea.x");
        let paints_and_sea = [&for_water[..], &[sea]].concat();
        let streams = include_str!("shaders/stream.wgsl");
        #[cfg(fault = "one_river_runs_into_the_next")]
        let streams =
            &planted!(streams, "shaders/stream.wgsl", "if (streams[i + 1u].at.w > 0.5)", "if (false)");
        let streams = kit::shader(device, "stream.wgsl", &[&paints_and_sea[..], &[streams]].concat());
        let seas = kit::shader(device, "sea.wgsl", &paints_and_sea);
        let paints = kit::shader(device, "paint.wgsl", &paints);
        let cells = include_str!("shaders/cells.wgsl");
        #[cfg(fault = "mirrors_miss_lamps")]
        let cells = &planted!(
            cells,
            "shaders/cells.wgsl",
            "let reach = lamps[i].at.w;",
            "let reach = lamps[i].at.w * 0.2;"
        );
        let cells = kit::shader(device, "cells.wgsl", &[common, cells]);
        let bounce = include_str!("shaders/bounce.wgsl");
        #[cfg(fault = "leaves_are_as_dark_as_stone")]
        let bounce =
            &planted!(bounce, "shaders/bounce.wgsl", "if (kind == 2) { out +=", "if (false) { out +=");
        #[cfg(fault = "bounced_light_is_late")]
        let bounce = &planted!(bounce, "shaders/bounce.wgsl", "changed = rest.y;", "changed = 0.0;");
        let bounce = kit::shader(device, "bounce.wgsl", &[common, sky_math, sky_read, bounce_read, bounce]);
        let sky = kit::shader(device, "sky.wgsl", &[common, sky_math, include_str!("shaders/sky.wgsl")]);
        let air = include_str!("shaders/air.wgsl");
        #[cfg(fault = "space_is_full_of_dust")]
        let air =
            &planted!(air, "shaders/air.wgsl", "select(1.0 - view.globe_air.w, 1.0,", "select(1.0, 1.0,");
        let air = [common, sky_math, sky_read, light_read, bounce_read, air];
        let air = kit::shader(device, "air.wgsl", &air);
        let clouds_math = include_str!("shaders/clouds_math.wgsl");
        #[cfg(fault = "a_ray_without_clouds_ends_at_the_eye")]
        let clouds_math = &planted!(clouds_math, "shaders/clouds_math.wgsl", "max(begins, 1.0)", "parts.x");
        let cloud_noise =
            kit::shader(device, "cloud_noise.wgsl", &[include_str!("shaders/cloud_noise.wgsl")]);
        let cloud_maps = [common, sky_math, clouds_math, include_str!("shaders/cloud_maps.wgsl")];
        let cloud_maps = kit::shader(device, "cloud_maps.wgsl", &cloud_maps);
        let clouds = [common, sky_math, sky_read, clouds_math, include_str!("shaders/clouds.wgsl")];
        let clouds = kit::shader(device, "clouds.wgsl", &clouds);
        let look = include_str!("shaders/look.wgsl");
        let finish = include_str!("shaders/finish.wgsl");
        #[cfg(fault = "bright_parts_burn_out")]
        let finish = &planted!(finish, "shaders/finish.wgsl", "clamp(steps, -2.5, 2.0)", "0.0");
        let lens = include_str!("shaders/lens.wgsl");
        #[cfg(fault = "highlights_have_no_rim")]
        let lens = &planted!(lens, "shaders/lens.wgsl", "color.rgb + own.rgb", "color.rgb");
        #[cfg(fault = "everything_is_in_focus")]
        let lens = &planted!(lens, "shaders/lens.wgsl", "look.lens.y * (1.0", "0.0 * (1.0");
        #[cfg(fault = "what_moves_stays_sharp")]
        let lens = &planted!(lens, "shaders/lens.wgsl", "* look.lens.z;", "* 0.0;");
        let finish = kit::shader(device, "finish.wgsl", &[common, look, finish]);
        let lens = kit::shader(device, "lens.wgsl", &[common, look, lens]);
        let mirrors = include_str!("shaders/mirrors.wgsl");
        #[cfg(fault = "rough_mirrors_forget")]
        let mirrors = &planted!(mirrors, "shaders/mirrors.wgsl", "1.0 / count)", "1.0)");
        let mirrors = kit::shader(device, "mirrors.wgsl", &[common, depth_read, mirrors]);

        use wgpu::VertexFormat::{
            Float32x3, Float32x4, Snorm16x2, Snorm16x4, Uint8x4, Uint32, Uint32x2, Unorm8x4,
        };
        let at = |shader_location, offset, format| wgpu::VertexAttribute { format, offset, shader_location };
        let box_points = [at(0, 0, Float32x3), at(1, 12, Float32x3)];
        let model_points = [
            at(0, 0, Float32x3),
            at(1, 12, Snorm16x4),
            at(10, 20, Snorm16x2),
            at(2, 24, Unorm8x4),
            at(3, 28, Unorm8x4),
            at(4, 32, Uint8x4),
            at(5, 36, Unorm8x4),
        ];
        let which = [at(6, 0, Uint32x2)];
        let per_point = |array_stride, attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let per_thing = Some(wgpu::VertexBufferLayout {
            array_stride: 8,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &which,
        });
        let boxes = [per_point(24, &box_points[..]), per_thing.clone()];
        let models = [per_point(POINT_BYTES as u64, &model_points[..]), per_thing];
        let copied = [at(6, 0, Float32x4), at(7, 16, Snorm16x4), at(8, 24, Unorm8x4), at(9, 28, Uint32)];
        let per_copy = Some(wgpu::VertexBufferLayout {
            array_stride: 32,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &copied,
        });
        let copies = [per_point(POINT_BYTES as u64, &model_points[..]), per_copy];

        let nothing = Paint {
            code: &shapes,
            vertex: "",
            fragment: None,
            groups: &[],
            points: &[],
            targets: &[],
            depth: None,
            bias: Default::default(),
            both_sides: true,
        };
        // Near things have the largest depth, which keeps far things exact.
        let nearer = Some((wgpu::CompareFunction::Greater, true));
        let same = Some((wgpu::CompareFunction::Equal, false));
        let solid = |vertex, points: &[_], code, fragment, groups: &[_], targets: &[_], depth| {
            Paint { code, vertex, fragment, groups, points, targets, depth, both_sides: false, ..nothing }
                .make(gpu)
        };
        let first = |vertex, fragment, points: &[_]| {
            let targets = [(LIGHT, NO_BLEND), (PAIR, NO_BLEND)];
            solid(vertex, points, &shapes, Some(fragment), &[&on.scene, &on.materials], &targets, nearer)
        };
        let paint = |vertex, points: &[_]| {
            let groups = [&on.scene, &on.materials, &on.light];
            solid(vertex, points, &paints, Some("paint"), &groups, &[(LIGHT, NO_BLEND); 3], same)
        };
        let silhouettes = |depth| {
            let mask = |vertex, points: &[_]| {
                solid(vertex, points, &shapes, Some("silhouette"), &[&on.scene], &[(LIGHT, NO_BLEND)], depth)
            };
            [mask("box_point", &boxes), mask("model_point", &models)]
        };
        let (with_skins, without) = ([&on.scene, &on.materials], [&on.scene]);
        let shadow = |vertex, fragment: Option<&'static str>, points: &[_]| {
            let depth = Some((wgpu::CompareFunction::Less, true));
            let bias = wgpu::DepthBiasState { constant: 1, slope_scale: 1.8, clamp: 0.0 };
            Paint {
                vertex,
                fragment,
                groups: if fragment == Some("holes_in_shadow") { &with_skins } else { &without },
                points,
                depth,
                bias,
                // Only what faces away from a light is drawn, which avoids speckles. A leaf is too thin for that.
                both_sides: fragment == Some("holes_in_shadow"),
                ..nothing
            }
            .make(gpu)
        };
        let full = |fragment, own: &BindGroupLayout, target, blend| {
            let groups = [&on.scene, own];
            let targets = [(target, blend)];
            let fragment = Some(fragment);
            Paint { code: &finish, vertex: "full", fragment, groups: &groups, targets: &targets, ..nothing }
                .make(gpu)
        };
        let of_mirrors = |fragment, own: &BindGroupLayout, blend| {
            let (groups, targets) = ([&on.scene, own], [(LIGHT, blend)]);
            let fragment = Some(fragment);
            Paint { code: &mirrors, vertex: "full", fragment, groups: &groups, targets: &targets, ..nothing }
                .make(gpu)
        };
        let through_lens = |fragment, own: &BindGroupLayout, target| {
            let (groups, targets) = ([&on.scene, own], [(target, NO_BLEND)]);
            let fragment = Some(fragment);
            Paint { code: &lens, vertex: "full", fragment, groups: &groups, targets: &targets, ..nothing }
                .make(gpu)
        };
        let part = |src_factor, dst_factor| wgpu::BlendComponent {
            src_factor,
            dst_factor,
            operation: wgpu::BlendOperation::Add,
        };
        let over = part(wgpu::BlendFactor::One, wgpu::BlendFactor::OneMinusSrcAlpha);
        let more = part(wgpu::BlendFactor::One, wgpu::BlendFactor::One);
        let added = Some(wgpu::BlendState { color: more, alpha: more });
        let mixed = part(wgpu::BlendFactor::Constant, wgpu::BlendFactor::OneMinusConstant);
        let on_top = Some(wgpu::BlendState { color: over, alpha: over });
        // Everything else leaves 1 there. Less tells the smoothing of edges that this is gone in the next picture.
        let brief = Some(wgpu::BlendState {
            color: over,
            alpha: part(wgpu::BlendFactor::Zero, wgpu::BlendFactor::OneMinusSrcAlpha),
        });
        let in_front = Some(wgpu::BlendState {
            color: part(wgpu::BlendFactor::One, wgpu::BlendFactor::SrcAlpha),
            alpha: part(wgpu::BlendFactor::Zero, wgpu::BlendFactor::One),
        });
        let mixed = Some(wgpu::BlendState { color: mixed, alpha: mixed });
        let clear = |vertex, points: &[_]| {
            let groups = [&on.scene, &on.materials, &on.light];
            let seen = Some((wgpu::CompareFunction::Greater, false));
            solid(vertex, points, &paints, Some("paint_clear"), &groups, &[(LIGHT, on_top)], seen)
        };
        let compute = |code, entry, groups: &[&BindGroupLayout]| kit::compute(gpu, code, entry, groups);
        Self {
            first: [
                first("box_point", "first", &boxes),
                first("model_point", "first", &models),
                // Leaves are cut out, and that is slower for everything drawn this way.
                first("copy_point", "first_twig", &copies),
                first("model_point", "first_cut", &models),
                first("copy_point", "first_cut", &copies),
            ],
            shadow: [
                shadow("box_in_shadow", None, &boxes),
                shadow("model_in_shadow", None, &models),
                shadow("copy_in_shadow", Some("twig_in_shadow"), &copies),
                shadow("cut_in_shadow", Some("holes_in_shadow"), &models),
                shadow("cut_copy_in_shadow", Some("holes_in_shadow"), &copies),
            ],
            wipe: Paint {
                vertex: "wipe",
                groups: &[&on.scene],
                depth: Some((wgpu::CompareFunction::Always, true)),
                ..nothing
            }
            .make(gpu),
            paint: [paint("box_point", &boxes), paint("model_point", &models), paint("copy_point", &copies)],
            clear: [clear("box_point", &boxes), clear("model_point", &models)],
            silhouettes: silhouettes(same),
            clear_silhouettes: silhouettes(Some((wgpu::CompareFunction::Greater, false))),
            sky: Paint {
                code: &paints,
                vertex: "cover",
                fragment: Some("paint_sky"),
                groups: &[&on.scene, &on.materials, &on.light],
                targets: &[(LIGHT, NO_BLEND); 3],
                depth: same,
                ..nothing
            }
            .make(gpu),
            smoke_before_lamp: Paint {
                code: &smoke_shadow,
                vertex: "smoke_before_lamp",
                fragment: Some("smoke_in_shadow"),
                groups: &[&on.scene, &on.puffs],
                depth: Some((wgpu::CompareFunction::LessEqual, true)),
                both_sides: true,
                ..nothing
            }
            .make(gpu),
            smoke_shadow: Paint {
                code: &smoke_shadow,
                vertex: "smoke_point",
                fragment: Some("smoke_in_shadow"),
                groups: &[&on.scene, &on.puffs],
                depth: Some((wgpu::CompareFunction::LessEqual, true)),
                both_sides: true,
                ..nothing
            }
            .make(gpu),
            puffs: Paint {
                code: &paints,
                vertex: "puff_point",
                fragment: Some("paint_puff"),
                groups: &[&on.scene, &on.materials, &on.light, &on.puffs],
                targets: &[(LIGHT, on_top)],
                depth: Some((wgpu::CompareFunction::GreaterEqual, false)),
                ..nothing
            }
            .make(gpu),
            specks: Paint {
                code: &specks,
                vertex: "speck_point",
                fragment: Some("paint_speck"),
                groups: &[&on.scene, &on.materials, &on.light, &on.specks],
                targets: &[(LIGHT, on_top)],
                depth: Some((wgpu::CompareFunction::GreaterEqual, false)),
                both_sides: true,
                ..nothing
            }
            .make(gpu),
            make_specks: compute(&move_specks, "make_specks", &[&on.scene, &on.move_specks]),
            move_specks: compute(&move_specks, "move_specks", &[&on.scene, &on.move_specks]),
            marks: Paint {
                code: &marks,
                vertex: "mark_point",
                fragment: Some("paint_mark"),
                // Without the surfaces, because a browser allows 16 textures and no more.
                groups: &[&on.scene, &on.marks, &on.light, &on.puffs],
                targets: &[(LIGHT, on_top)],
                depth: Some((wgpu::CompareFunction::Always, false)),
                ..nothing
            }
            .make(gpu),
            rain: ["drop_point", "splash_point"].map(|vertex| {
                Paint {
                    code: &rains,
                    vertex,
                    fragment: Some("paint_drop"),
                    groups: &[&on.scene, &on.materials, &on.light],
                    targets: &[(LIGHT, brief)],
                    depth: Some((wgpu::CompareFunction::GreaterEqual, false)),
                    ..nothing
                }
                .make(gpu)
            }),
            sea_moved: Paint {
                code: &seas,
                vertex: "cover",
                fragment: Some("sea_moved"),
                // Without the surfaces, because a browser allows 16 textures and no more.
                groups: &[&on.scene, &on.sea, &on.light],
                targets: &[(PAIR, NO_BLEND)],
                ..nothing
            }
            .make(gpu),
            sea: Paint {
                code: &seas,
                vertex: "cover",
                fragment: Some("paint_sea"),
                // Without the surfaces, because a browser allows 16 textures and no more.
                groups: &[&on.scene, &on.sea, &on.light],
                targets: &[(LIGHT, NO_BLEND)],
                ..nothing
            }
            .make(gpu),
            stream: Paint {
                code: &streams,
                vertex: "stream_point",
                fragment: Some("paint_stream"),
                groups: &[&on.scene, &on.sea, &on.light, &on.puffs],
                targets: &[(LIGHT, on_top)],
                ..nothing
            }
            .make(gpu),
            find_lamps: compute(&cells, "find_lamps", &[&on.scene, &on.cells]),
            find_lamps_around: compute(&cells, "find_lamps_around", &[&on.scene, &on.cells]),
            light_faces: compute(&bounce, "light_faces", &[&on.scene, &on.bounce]),
            gather: compute(&bounce, "gather", &[&on.scene, &on.bounce]),
            forget: compute(&bounce, "forget", &[&on.scene, &on.bounce]),
            light_air: compute(&air, "light_air", &[&on.scene, &on.air]),
            add_air: compute(&air, "add_air", &[&on.scene, &on.add_air]),
            sky_steps: {
                let mut steps = on.sky_steps.iter();
                ["find_thin", "find_spread", "find_dome", "fill_far", "find_sides"].map(|entry| {
                    let own = steps.next().expect("there are as many groups as steps");
                    compute(&sky, entry, &[&on.sky_view, own])
                })
            },
            make_noise: compute(&cloud_noise, "make_noise", &[&on.make_noise]),
            cloud_maps: ["find_shadows", "find_cloud_dome"]
                .map(|entry| compute(&cloud_maps, entry, &[&on.sky_view, &on.cloud_maps])),
            find_clouds: Paint {
                code: &clouds,
                vertex: "full",
                fragment: Some("find_clouds"),
                groups: &[&on.scene, &on.find_clouds],
                targets: &[(LIGHT, NO_BLEND), (PAIR, NO_BLEND)],
                ..nothing
            }
            .make(gpu),
            add_clouds: Paint {
                code: &clouds,
                vertex: "full",
                fragment: Some("add_clouds"),
                groups: &[&on.scene, &on.add_clouds],
                targets: &[(LIGHT, in_front)],
                ..nothing
            }
            .make(gpu),
            find_shade: full("find_shade", &on.find_shade, PAIR, NO_BLEND),
            smooth_shade: full("smooth_shade", &on.smooth_shade, PAIR, NO_BLEND),
            trace_mirrors: {
                let groups = [&on.scene, &on.materials, &on.trace_light, &on.trace_mirrors];
                let targets = [(LIGHT, NO_BLEND)];
                let fragment = Some("trace_mirrors");
                Paint {
                    code: &paints,
                    vertex: "cover",
                    fragment,
                    groups: &groups,
                    targets: &targets,
                    ..nothing
                }
                .make(gpu)
            },
            smooth_mirrors: of_mirrors("smooth_mirrors", &on.smooth_mirrors, NO_BLEND),
            add_mirrors: of_mirrors("add_mirrors", &on.add_mirrors, added),
            steady: full("steady", &on.steady, LIGHT, NO_BLEND),
            glow_down: full("glow_down", &on.glow, LIGHT, NO_BLEND),
            glow_up: full("glow_up", &on.glow, LIGHT, mixed),
            get_used: compute(&finish, "get_used", &[&on.scene, &on.get_used]),
            find_levels: compute(&lens, "find_levels", &[&on.scene, &on.find_levels]),
            smooth_levels: compute(&lens, "smooth_levels", &[&on.scene, &on.smooth_levels]),
            focus: through_lens("focus", &on.focus, LIGHT),
            rim: through_lens("rim", &on.rim, LIGHT),
            halve: through_lens("halve", &on.blur, LIGHT),
            blur: through_lens("blur", &on.blur, LIGHT),
            find_fastest: through_lens("find_fastest", &on.find_fastest, PAIR),
            trace: through_lens("trace", &on.trace, LIGHT),
            develop: full("develop", &on.develop, format, NO_BLEND),
        }
    }
}

/// What makes the pictures of all surfaces.
struct Maker {
    layouts: [BindGroupLayout; 3],
    make: wgpu::ComputePipeline,
    bend: wgpu::ComputePipeline,
    halve: wgpu::ComputePipeline,
}

/// What the surfaces are kept as.
const KEPT_AS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Maker {
    fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let code = kit::shader(device, "materials.wgsl", &[include_str!("shaders/materials.wgsl")]);
        let store = Slot::StoreStack(KEPT_AS);
        let stage = ShaderStages::COMPUTE;
        let layouts = [
            layout(device, "make", stage, &[(0, store), (2, Slot::Uniform), (4, Slot::Write)]),
            layout(device, "bend", stage, &[(1, store), (2, Slot::Uniform), (4, Slot::Write)]),
            layout(device, "halve", stage, &[(0, store), (2, Slot::Uniform), (3, Slot::PictureStack)]),
        ];
        let make = kit::compute(gpu, &code, "make", &[&layouts[0]]);
        let bend = kit::compute(gpu, &code, "bend", &[&layouts[1]]);
        let halve = kit::compute(gpu, &code, "halve", &[&layouts[2]]);
        Self { layouts, make, bend, halve }
    }
}

/// Hands the materials in layers to the graphics card, as `Layered` in shape.wgsl has them.
fn write_layers(gpu: &Gpu, there: &wgpu::Buffer, materials: &layers::Materials) {
    let mut all: Vec<f32> = Vec::new();
    for (_, one) in materials.iter() {
        // Colours are written as the eye sees them.
        let look = |layer: &layers::Layer, last: f32| {
            let [r, g, b] = layer.color.to_array().map(|part| das_math::powf(part, 2.2));
            [r, g, b, last]
        };
        all.extend([one.pattern as f32, one.worn.amount, one.dirt.amount, one.top.amount]);
        all.extend(look(&one.worn, one.worn.roughness));
        all.extend(look(&one.dirt, one.dirt.roughness));
        all.extend(look(&one.top, one.top_pattern as f32));
        all.extend([one.coat, one.sheen, one.soft, one.deep]);
        all.extend([one.worn.metal, one.top.roughness, 0.0, 0.0]);
    }
    all.resize(layers::MOST * 6 * 4, 0.0);
    gpu.queue.write_buffer(there, 0, kit::bytes(&all));
}

/// Works out all surfaces. Takes a moment, once.
fn make_materials(gpu: &Gpu) -> Surfaces {
    let device = &gpu.device;
    let format = KEPT_AS;
    let pixels = if gpu.slow { 256 } else { 1024_u32 };
    let mips = pixels.ilog2() + 1;
    let count = material::COUNT;
    // Colours first, and then forms, in one stack: a shader may only read 16.
    let size = [pixels, pixels, count * 2];
    let shape = Shape { size, format, mips, volume: false, stored: true, filled: false };
    let stack = shape.make(device, "surfaces");
    let level = |forms: bool, mip| {
        stack.create_view(&wgpu::TextureViewDescriptor {
            base_mip_level: mip,
            mip_level_count: Some(1),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            base_array_layer: if forms { count } else { 0 },
            array_layer_count: Some(count),
            ..Default::default()
        })
    };
    let Maker { layouts: [for_make, for_bend, for_halve], make, bend, halve } = Maker::new(gpu);
    let heights = kit::buffer(device, "heights", u64::from(pixels * pixels) * 16, BufferUsages::STORAGE);
    let mut work = device.create_command_encoder(&Default::default());
    {
        let mut pass = work.begin_compute_pass(&Default::default());
        for which in 0..count {
            let job = kit::buffer(device, "job", 16, BufferUsages::UNIFORM);
            gpu.queue.write_buffer(&job, 0, kit::bytes(&[which, pixels, 0, 0]));
            let views = [level(false, 0), level(true, 0)];
            pass.set_pipeline(&make);
            let shared = [(2, job.as_entire_binding()), (4, heights.as_entire_binding())];
            let things = [&[(0, seen(&views[0]))], &shared[..]].concat();
            pass.set_bind_group(0, &group(device, &for_make, &things), &[]);
            pass.dispatch_workgroups(pixels.div_ceil(8), pixels.div_ceil(8), 1);
            let things = [&[(1, seen(&views[1]))], &shared[..]].concat();
            pass.set_pipeline(&bend);
            pass.set_bind_group(0, &group(device, &for_bend, &things), &[]);
            pass.dispatch_workgroups(pixels.div_ceil(8), pixels.div_ceil(8), 1);
            pass.set_pipeline(&halve);
            for mip in 1..mips {
                for forms in [false, true] {
                    let (to, from) = (level(forms, mip), level(forms, mip - 1));
                    let things = [(0, seen(&to)), (2, job.as_entire_binding()), (3, seen(&from))];
                    pass.set_bind_group(0, &group(device, &for_halve, &things), &[]);
                    let groups = (pixels >> mip).div_ceil(8).max(1);
                    pass.dispatch_workgroups(groups, groups, 1);
                }
            }
        }
    }
    gpu.queue.submit([work.finish()]);
    let again = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("surfaces"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: if gpu.slow { 1 } else { 8 },
        ..Default::default()
    });
    let size = (layers::MOST * 6 * 16) as u64;
    let layers = kit::buffer(device, "materials in layers", size, BufferUsages::UNIFORM);
    write_layers(gpu, &layers, &layers::Materials::default());
    Surfaces { stack: stack.create_view(&Default::default()), again, layers }
}

impl Fixed {
    fn new(gpu: &Gpu, on: &Layouts) -> Self {
        let device = &gpu.device;
        let make = |label, size, usage| kit::buffer(device, label, size, usage);
        let (uniform, storage) = (BufferUsages::UNIFORM, BufferUsages::STORAGE);
        let cells_count = GRID.iter().product::<i32>() as u64;
        let near_lamps = make("lamps in each cell", CELL_WORDS * 4, storage);
        let leaving = make("light that leaves", cells_count * 6 * 8, storage);
        let probes = make("light around", cells_count / 8 * 6 * 16, storage);
        let moved_volume = make("moved", 32, uniform);
        let size = GRID.map(|n| n as u32);
        let cells = Shape {
            size,
            format: wgpu::TextureFormat::Rgba8Unorm,
            mips: 1,
            volume: true,
            stored: false,
            filled: true,
        };
        let cells = cells.make(device, "cells");
        let wide = lamps::TILE * lamps::TILES;
        let sun_maps = Shape { size: [SUN_SIZE, SUN_SIZE, SKY_MAPS as u32], ..Shape::flat(1, 1, DEPTH) }
            .make(device, "sun maps");
        let air = Shape { size: AIR, volume: true, stored: true, ..Shape::flat(1, 1, LIGHT) };
        let air_lit = [air.view(device, "air"), air.view(device, "air before")];
        let air_sum = air.view(device, "air so far");
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow edge"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("smooth"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let sun_layers = (0..SKY_MAPS as u32)
            .map(|base_array_layer| {
                sun_maps.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let sun_maps = sun_maps.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let lamp_maps = Shape::flat(wide * 2, wide, DEPTH).view(device, "lamp maps");
        let cells_view = cells.create_view(&Default::default());
        let (compare_slot, smooth_slot) =
            (wgpu::BindingResource::Sampler(&compare), wgpu::BindingResource::Sampler(&smooth));
        let specks =
            kit::buffer(device, "specks", u64::from(MOST_SPECKS) * SPECK_BYTES, BufferUsages::STORAGE);
        let speck_table = kit::buffer(device, "speck table", TABLE_FLOATS as u64 * 4, BufferUsages::UNIFORM);
        let things = [(0, specks.as_entire_binding()), (1, speck_table.as_entire_binding())];
        let speck_group = group(device, &on.specks, &things);
        let air_group = |now: usize| {
            group(
                device,
                &on.air,
                &[
                    (0, near_lamps.as_entire_binding()),
                    (1, probes.as_entire_binding()),
                    (2, seen(&lamp_maps)),
                    (3, seen(&sun_maps)),
                    (4, compare_slot.clone()),
                    (5, smooth_slot.clone()),
                    (6, seen(&air_lit[1 - now])),
                    (7, seen(&air_lit[now])),
                    (9, seen(&cells_view)),
                ],
            )
        };
        let add_group =
            |now: usize| group(device, &on.add_air, &[(7, seen(&air_sum)), (8, seen(&air_lit[now]))]);
        let view = make("view", VIEW_FLOATS as u64 * 4, uniform);
        let sides = make("light from each side", 8 * 16, uniform | storage);
        let map = |label, [wide, tall]: [u32; 2]| {
            Shape { stored: true, ..Shape::flat(wide, tall, LIGHT) }.view(device, label)
        };
        let (thin, spread) = (map("thin", THIN), map("spread", SPREAD));
        // The sky and its clouds share one, because a shader may only read 16. The clouds have fewer rows.
        let size = [DOME[0], DOME[1], 2];
        let domes = Shape { size, stored: true, ..Shape::flat(1, 1, LIGHT) }.make(device, "domes");
        let [dome, cloud_dome] = [0, 1].map(|layer| {
            domes.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        });
        // A map cannot be read while it is written. The first two steps only ask for the size of their own.
        let nothing = map("nothing", [1, 1]);
        let far_air = Shape { size: FAR_AIR, volume: true, stored: true, ..Shape::flat(1, 1, LIGHT) }
            .view(device, "far air");
        let again = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("again and again"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let noise = Shape {
            size: [CLOUD_NOISE; 3],
            volume: true,
            stored: true,
            ..Shape::flat(1, 1, wgpu::TextureFormat::Rgba8Unorm)
        };
        let cloud_noise = noise.view(device, "cloud noise");
        let cloud_map = map("cloud map", CLOUD_MAP);
        let cloud_groups = [&cloud_map, &cloud_dome].map(|out| {
            let things = [
                (0, seen(&cloud_noise)),
                (1, wgpu::BindingResource::Sampler(&again)),
                (2, seen(&thin)),
                (3, seen(&spread)),
                (4, smooth_slot.clone()),
                (5, sides.as_entire_binding()),
                (6, seen(out)),
            ];
            group(device, &on.cloud_maps, &things)
        });
        let make_noise = group(device, &on.make_noise, &[(0, seen(&cloud_noise))]);
        let (thin_in, spread_in, smooth_in) =
            ((5, seen(&thin)), (6, seen(&spread)), (8, smooth_slot.clone()));
        let sky_groups = [
            group(device, &on.sky_steps[0], &[(0, seen(&thin)), (5, seen(&nothing)), smooth_in.clone()]),
            group(
                device,
                &on.sky_steps[1],
                &[(1, seen(&spread)), thin_in.clone(), (6, seen(&nothing)), smooth_in.clone()],
            ),
            group(
                device,
                &on.sky_steps[2],
                &[(2, seen(&dome)), thin_in.clone(), spread_in.clone(), smooth_in.clone()],
            ),
            group(device, &on.sky_steps[3], &[(3, seen(&far_air)), thin_in, spread_in, smooth_in.clone()]),
            group(
                device,
                &on.sky_steps[4],
                &[(4, sides.as_entire_binding()), (7, seen(&dome)), smooth_in, (9, seen(&cloud_dome))],
            ),
        ];
        let (surfaces, skins) = (make_materials(gpu), Skins::new(gpu));
        Self {
            sky_view: group(device, &on.sky_view, &[(0, view.as_entire_binding())]),
            view,
            sides,
            thin,
            spread,
            domes: domes.create_view(&Default::default()),
            far_air,
            sky_groups,
            again,
            cloud_noise,
            cloud_map,
            make_noise,
            cloud_groups,
            eye: make("eye", 16, storage),
            look: make("look", LOOK_FLOATS as u64 * 4, uniform),
            sea: make("sea", sea::FLOATS as u64 * 4, uniform),
            materials: skins.group(gpu, &on.materials, &surfaces),
            surfaces,
            specks,
            speck_table,
            speck_group,
            skins,
            cells_group: group(device, &on.cells, &[(0, near_lamps.as_entire_binding())]),
            bounce_group: group(
                device,
                &on.bounce,
                &[
                    (0, seen(&cells_view)),
                    (1, leaving.as_entire_binding()),
                    (2, probes.as_entire_binding()),
                    (3, moved_volume.as_entire_binding()),
                ],
            ),
            air_groups: [air_group(0), air_group(1)],
            add_air_groups: [add_group(0), add_group(1)],
            near_lamps,
            probes,
            moved_volume,
            rays: Rays::new(gpu),
            cells,
            lamp_maps,
            sun_maps,
            sun_layers,
            air_sum,
            compare,
            smooth,
        }
    }
}

impl Targets {
    fn new(
        device: &wgpu::Device,
        on: &Layouts,
        fixed: &Fixed,
        (width, height): (u32, u32),
        (with_sea, with_clouds): (bool, bool),
    ) -> Self {
        let flat = |label, format| Shape::flat(width, height, format).view(device, label);
        let behind = with_sea.then(|| {
            let behind = flat("behind the sea", LIGHT);
            let things = [(0, fixed.sea.as_entire_binding()), (1, seen(&behind))];
            let group = group(device, &on.sea, &things);
            (behind, group)
        });
        let half = |label| Shape::flat(width.div_ceil(2), height.div_ceil(2), PAIR).view(device, label);
        let (depth, facing, moved, light) =
            (flat("depth", DEPTH), flat("facing", LIGHT), flat("moved", PAIR), flat("light", LIGHT));
        let steady = [flat("steady", LIGHT), flat("steady before", LIGHT)];
        let shade = [half("rough shade"), half("shade")];
        let mirrors = [flat("mirrors", LIGHT), flat("parts of mirrors", LIGHT)];
        let half_mirrors =
            Shape::flat(width.div_ceil(2), height.div_ceil(2), LIGHT).view(device, "half mirrors");
        let smooth_mirrors = [flat("smooth mirrors", LIGHT), flat("smooth mirrors before", LIGHT)];
        let clouds = with_clouds.then(|| {
            let make = |label, format| {
                Shape::flat(width.div_ceil(2), height.div_ceil(2), format).view(device, label)
            };
            let light = [make("clouds", LIGHT), make("clouds before", LIGHT)];
            let far = [make("far clouds", PAIR), make("far clouds before", PAIR)];
            let find = |now: usize| {
                let (light, far) = (seen(&light[1 - now]), seen(&far[1 - now]));
                let things = [(0, seen(&fixed.cloud_noise)), (2, seen(&depth)), (3, light), (4, far)];
                group(device, &on.find_clouds, &things)
            };
            let add = |now: usize| {
                let things = [(2, seen(&depth)), (5, seen(&light[now])), (6, seen(&far[now]))];
                group(device, &on.add_clouds, &things)
            };
            CloudTargets { find: [find(0), find(1)], add: [add(0), add(1)], light, far }
        });
        let glow: Vec<_> = (0..GLOW_STEPS)
            .map(|i| Shape::flat(width >> (i + 1), height >> (i + 1), LIGHT).view(device, "glow"))
            .collect();
        let smooth = wgpu::BindingResource::Sampler(&fixed.smooth);
        let light_group = |now: usize, on: &BindGroupLayout, with_shade: bool| {
            let mut things = vec![
                (0, fixed.near_lamps.as_entire_binding()),
                (1, fixed.probes.as_entire_binding()),
                (2, seen(&fixed.lamp_maps)),
                (3, seen(&fixed.sun_maps)),
                (4, wgpu::BindingResource::Sampler(&fixed.compare)),
                (5, smooth.clone()),
                (7, seen(&fixed.air_sum)),
                (8, seen(&steady[1 - now])),
                (9, seen(&depth)),
                (10, fixed.rays.buffer.as_entire_binding()),
            ];
            if with_shade {
                things.push((6, seen(&shade[1])));
            }
            group(device, on, &things)
        };
        let move_specks = group(
            device,
            &on.move_specks,
            &[
                (0, fixed.near_lamps.as_entire_binding()),
                (1, fixed.probes.as_entire_binding()),
                (2, seen(&fixed.lamp_maps)),
                (3, seen(&fixed.sun_maps)),
                (4, wgpu::BindingResource::Sampler(&fixed.compare)),
                (5, smooth.clone()),
                (6, seen(&depth)),
                (7, fixed.specks.as_entire_binding()),
                (8, fixed.speck_table.as_entire_binding()),
            ],
        );
        let steady_group = |now: usize| {
            let (before, moved) = (seen(&steady[1 - now]), seen(&moved));
            let things = [(0, seen(&depth)), (3, seen(&light)), (4, before), (5, moved), (6, smooth.clone())];
            group(device, &on.steady, &things)
        };
        let smooth_mirrors_group = |now: usize| {
            let things = [
                (0, seen(&depth)),
                (1, seen(&facing)),
                (2, seen(&mirrors[0])),
                (3, seen(&mirrors[1])),
                (4, seen(&smooth_mirrors[1 - now])),
                (5, seen(&moved)),
                (6, smooth.clone()),
                (7, seen(&half_mirrors)),
            ];
            group(device, &on.smooth_mirrors, &things)
        };
        let trace_mirrors = group(device, &on.trace_mirrors, &[(1, seen(&mirrors[0]))]);
        let add_mirrors_group = |now: usize| {
            group(device, &on.add_mirrors, &[(2, seen(&smooth_mirrors[now])), (3, seen(&mirrors[1]))])
        };
        let from = |view| group(device, &on.glow, &[(3, seen(view)), (6, smooth.clone())]);
        let lens = [flat("through the lens", LIGHT), flat("traces", LIGHT)];
        let fastest = Shape::flat(width.div_ceil(TRACE_TILE), height.div_ceil(TRACE_TILE), PAIR)
            .view(device, "fastest");
        let block = Shape { size: LEVELS, format: LIGHT, mips: 1, volume: true, stored: true, filled: false };
        let levels = ["rough levels", "levels"].map(|label| block.view(device, label));
        let develop_group = |from: &TextureView| {
            let (look, eye) = (fixed.look.as_entire_binding(), fixed.eye.as_entire_binding());
            let things = [
                (3, seen(from)),
                (6, smooth.clone()),
                (8, look),
                (9, eye),
                (10, seen(&glow[0])),
                (11, seen(&levels[1])),
            ];
            group(device, &on.develop, &things)
        };
        let settings = || fixed.look.as_entire_binding();
        // After the shutter the original light and both mirror inputs are free for reuse.
        let rim_group = |from| group(device, &on.rim, &[(1, seen(from)), (9, seen(&mirrors[0]))]);
        let blur_group =
            |from| group(device, &on.blur, &[(1, seen(from)), (4, smooth.clone()), (5, settings())]);
        let focus_group =
            |from| group(device, &on.focus, &[(0, seen(&depth)), (1, seen(from)), (5, settings())]);
        let trace_group = |from| {
            let (moved, fastest) = (seen(&moved), seen(&fastest));
            let things = [(0, seen(&depth)), (1, seen(from)), (2, moved), (3, fastest), (5, settings())];
            group(device, &on.trace, &things)
        };
        let (eye, look) = (fixed.eye.as_entire_binding(), fixed.look.as_entire_binding());
        Self {
            light_groups: [light_group(0, &on.light, true), light_group(1, &on.light, true)],
            trace_light: [light_group(0, &on.trace_light, false), light_group(1, &on.trace_light, false)],
            move_specks,
            steady_groups: [steady_group(0), steady_group(1)],
            smooth_mirrors_groups: [smooth_mirrors_group(0), smooth_mirrors_group(1)],
            add_mirrors_groups: [add_mirrors_group(0), add_mirrors_group(1)],
            glow_groups: [from(&steady[0]), from(&steady[1])],
            rim_groups: [&steady[0], &steady[1], &lens[0], &lens[1]].map(rim_group),
            blur_groups: [&steady[0], &steady[1], &lens[0], &lens[1], &light].map(blur_group),
            smaller: std::iter::once(&half_mirrors).chain(&glow[1..]).map(blur_group).collect(),
            develop_groups: [&steady[0], &steady[1], &lens[0], &lens[1], &light, &mirrors[1]]
                .map(develop_group),
            focus_groups: [focus_group(&steady[0]), focus_group(&steady[1])],
            find_fastest: group(
                device,
                &on.find_fastest,
                &[(0, seen(&depth)), (2, seen(&moved)), (5, settings())],
            ),
            trace_groups: [trace_group(&steady[0]), trace_group(&steady[1]), trace_group(&lens[0])],
            find_levels: group(
                device,
                &on.find_levels,
                &[(1, seen(&glow[1])), (6, seen(&levels[0])), (8, fixed.eye.as_entire_binding())],
            ),
            smooth_levels: group(device, &on.smooth_levels, &[(6, seen(&levels[1])), (7, seen(&levels[0]))]),
            lens,
            fastest,
            find_shade: group(device, &on.find_shade, &[(0, seen(&depth)), (1, seen(&facing))]),
            smooth_shade: group(device, &on.smooth_shade, &[(2, seen(&shade[0]))]),
            glow_steps: glow.iter().map(from).collect(),
            get_used: group(device, &on.get_used, &[(3, seen(&glow[GLOW_STEPS - 1])), (7, eye), (8, look)]),
            marks_on: group(device, &on.marks, &[(0, seen(&facing))]),
            depth,
            facing,
            moved,
            light,
            behind,
            clouds,
            steady,
            shade,
            mirrors,
            half_mirrors,
            trace_mirrors,
            smooth_mirrors,
            glow,
        }
    }
}

fn inner(size: (u32, u32), scale: f32) -> (u32, u32) {
    let part = |n: u32| ((n as f32 * scale).round() as u32).max(16);
    (part(size.0), part(size.1))
}

fn attachment(
    view: &TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    let ops = wgpu::Operations { load, store: wgpu::StoreOp::Store };
    Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })
}

fn depth_ops(
    view: &TextureView,
    load: Option<wgpu::LoadOp<f32>>,
) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    let depth_ops = load.map(|load| wgpu::Operations { load, store: wgpu::StoreOp::Store });
    wgpu::RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops: None }
}

const CLEAR: wgpu::LoadOp<wgpu::Color> = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
/// Every pixel is painted anyway.
const ANY: wgpu::LoadOp<wgpu::Color> = CLEAR;

/// The work of one picture, found before the graphics card hears anything.
/// One map of a lamp to draw again.
struct LampRun {
    corner: [u32; 2],
    side: u32,
    /// Its number among all maps, if there is smoke near the lamp.
    smoke: Option<u32>,
    copies: Vec<CopyRun>,
    runs: Vec<Run>,
}

struct Plan {
    runs: Vec<Run>,
    /// Those of which the graphics card draws only what is not hidden, together with all copies.
    asked_runs: Vec<Run>,
    /// Whether it is asked at all in this picture.
    asks: bool,
    /// What can be seen through, the furthest first.
    clear_runs: Vec<Run>,
    silhouettes: Vec<Run>,
    clear_silhouettes: Vec<Run>,
    /// How many times to halve the picture before sampling the disc, if requested.
    blur: Option<usize>,
    lamp_runs: Vec<LampRun>,
    /// For each layer of the maps from the sun. The last one is from above, for rain.
    sun_runs: Vec<(usize, Vec<Run>)>,
    copies: Vec<CopyRun>,
    /// The same for each map of the sun.
    sun_copies: Vec<Vec<CopyRun>>,
    refill: Option<Refill>,
    puffs: u32,
    specks: SpeckPlan,
    marks: u32,
    streams: u32,
    rain: f32,
    /// What the look asks for: a lens, a shutter, and bright and dark parts brought together.
    focus: bool,
    trace: bool,
    even: bool,
    sea: bool,
    clouds: bool,
    /// The eye is under water, so that clouds are behind the sea.
    under: bool,
    /// If there is air around a world, and whether it is another one than before.
    air: Option<bool>,
}

/// The time for shaders, whose numbers are too small for a page that is open for days. Rain and foam jump once an hour.
fn clock(seconds: f64) -> f32 {
    (seconds % 3600.0) as f32
}

impl Renderer {
    /// Asks for every pipeline that a renderer needs and uses none of them. A browser can make them side by side, if
    /// somebody asks for all of them before the first is used.
    pub fn ask_for_pipelines(gpu: &Gpu, format: wgpu::TextureFormat, detail: Detail) {
        let _ = Maker::new(gpu);
        Hidden::ask_for_pipelines(gpu);
        let _ = Pipelines::new(gpu, &Layouts::new(&gpu.device), format, detail);
    }

    pub fn new(gpu: Gpu, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        Self::with_detail(gpu, format, width, height, Detail::Full)
    }

    /// Draws with the full shaders from now on. Without [`ask_for_pipelines`](Self::ask_for_pipelines) before it, this
    /// takes seconds. Does nothing if it does already.
    pub fn use_full_detail(&mut self) {
        if self.quick.is_some() {
            return;
        }
        let full = self
            .full
            .take()
            .unwrap_or_else(|| Pipelines::new(&self.gpu, &self.layouts, self.format, Detail::Full));
        self.quick = Some(std::mem::replace(&mut self.pipelines, full));
    }

    /// Back to the quick shaders it started with, for a card that cannot keep up. Does nothing if it has only one kind.
    pub fn use_quick_detail(&mut self) {
        if let Some(quick) = self.quick.take() {
            self.full = Some(std::mem::replace(&mut self.pipelines, quick));
        }
    }

    /// One that can start with the quick shaders, so that the first picture is there sooner.
    pub fn with_detail(
        gpu: Gpu,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        detail: Detail,
    ) -> Self {
        let device = &gpu.device;
        let layouts = Layouts::new(device);
        let fixed = Fixed::new(&gpu, &layouts);
        let size = (width.max(1), height.max(1));
        let (wide, tall) = inner(size, 1.0);
        let storage = BufferUsages::STORAGE;
        let items = Growing::new(device, "items", 1024 * ITEM_FLOATS as u64 * 4, storage);
        let bones = Growing::new(device, "bones", 4096, storage);
        let maps = Growing::new(device, "maps", 64 * 64, storage);
        let lights = Growing::new(device, "lights", MOST_LIGHTS as u64 * 80, storage);
        let puffs = Growing::new(device, "puffs", 256 * 64, storage);
        let marks = Growing::new(device, "marks", 256 * 80, storage);
        let streams = Growing::new(device, "streams", 128 * 48, storage);
        let (sharp, round) = (sharp_box(), rounded_box());
        let targets = Targets::new(device, &layouts, &fixed, (wide, tall), (false, false));
        Self {
            pipelines: Pipelines::new(&gpu, &layouts, format, detail),
            quick: None,
            full: None,
            hidden: Hidden::new(&gpu, &targets.depth, (wide, tall)),
            skips_hidden: true,
            targets,
            scene_group: scene_group(device, &layouts, &fixed, [&items, &bones, &maps, &lights]),
            carry: None,
            marks_group: group(device, &layouts.puffs, &[(0, marks.buffer.as_entire_binding())]),
            specks: Specks::default(),
            puff_group: group(device, &layouts.puffs, &[(0, puffs.buffer.as_entire_binding())]),
            stream_group: group(device, &layouts.puffs, &[(0, streams.buffer.as_entire_binding())]),
            which: Growing::new(device, "which", 4096 * 8, BufferUsages::VERTEX),
            copied: Growing::new(device, "copies", 1024 * 32, BufferUsages::VERTEX | storage),
            sharp: load(&gpu, kit::bytes(&sharp.0), &sharp.1, 1.0),
            round: load(&gpu, kit::bytes(&round.0), &round.1, 1.0),
            models: Vec::new(),
            made: HashMap::new(),
            versions: 0,
            unshaped: None,
            stopwatch: Stopwatch::new(&gpu),
            lamps: Lamps::default(),
            volume: Volume::new(),
            was: HashMap::default(),
            bones_before: Vec::new(),
            eye_before: None,
            seconds_before: 0.0,
            sky_turn_before: Quat::NONE,
            rain_moved: DVec3::ZERO,
            air_before: None,
            has_noise: false,
            look: None,
            triangles: 0,
            looked_from: None,
            picture: 0,
            since_cut: 0,
            shared: None,
            clock: None,
            prepared_at: 0.0,
            far_suns: [None; 4],
            scale: 1.0,
            size,
            format,
            layouts,
            fixed,
            items,
            bones,
            maps,
            lights,
            puffs,
            marks,
            streams,
            gpu,
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Hands a model to the graphics card. It stays there.
    pub fn add_mesh(&mut self, mesh: &Mesh) -> MeshId {
        self.versions += 1;
        self.models.push(load_model(&self.gpu, &Packed::from(mesh).with_levels(), self.versions));
        MeshId(self.models.len() as u32 - 1)
    }

    /// Puts a better version in the place of a model, or adds one that was ordered.
    pub fn replace_mesh(&mut self, id: MeshId, mesh: &Packed) {
        self.replace_shaped(id, mesh, crate::RayShape::of(mesh));
    }

    /// The same, when another thread has already worked out what rays hit.
    pub fn replace_shaped(&mut self, id: MeshId, mesh: &Packed, shape: crate::RayShape) {
        if let Some(number) = id.made_number() {
            self.versions += 1;
            self.made.insert(number, load_shaped(&self.gpu, mesh, shape, self.versions));
        } else if let Some(model) = self.models.get_mut(id.0 as usize) {
            // The new version tells the lamps near it that their shadows are no longer right.
            self.versions += 1;
            *model = load_shaped(&self.gpu, mesh, shape, self.versions);
        }
    }

    /// A mesh that is ready for the graphics card.
    pub fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        self.versions += 1;
        let id = MeshId(self.models.len() as u32);
        let model = match &mut self.unshaped {
            Some(unshaped) => {
                if RayShape::is_wanted(mesh) {
                    unshaped.push(Unshaped { id, version: self.versions, mesh: mesh.clone() });
                }
                load_shaped(&self.gpu, mesh, RayShape::default(), self.versions)
            }
            None => load_model(&self.gpu, mesh, self.versions),
        };
        self.models.push(model);
        id
    }

    /// From now on, [`add_packed`](Self::add_packed) leaves it to others to work out what rays hit, because that takes up
    /// to 40 ms for one model. [`take_unshaped`](Self::take_unshaped) says for which, and [`shape`](Self::shape) takes
    /// the result. Until then mirrors do not show the model.
    pub fn shape_elsewhere(&mut self) {
        self.unshaped.get_or_insert_default();
    }

    /// Those that still need [`RayShape::of`].
    pub fn take_unshaped(&mut self) -> Vec<Unshaped> {
        self.unshaped.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// What rays hit of a model that was in [`take_unshaped`](Self::take_unshaped).
    pub fn shape(&mut self, id: MeshId, version: u32, shape: RayShape) {
        // A better one may have taken its place since.
        let same = |model: &&mut Loaded| model.version == version || cfg!(fault = "late_shapes_take_over");
        if let Some(model) = self.models.get_mut(id.0 as usize).filter(same) {
            model.shape = shape;
        }
    }

    /// Mirrors show the second model in place of the first. For levels of detail that are models of their own: rays leave
    /// out whatever has too many triangles.
    pub fn mirror_as(&mut self, fine: MeshId, coarse: MeshId) {
        if let Some(model) = self.models.get_mut(fine.0 as usize) {
            model.mirrored = Some(coarse);
        }
    }

    /// Takes the materials in layers that a game has. Without this it has the engine's own.
    pub fn set_materials(&mut self, materials: &layers::Materials) {
        write_layers(&self.gpu, &self.fixed.surfaces.layers, materials);
    }

    /// Makes room for the skin of an imported model, with a second picture for its `holes` and glow or without. Returns its
    /// material.
    pub fn add_skin(&mut self, holes: bool) -> Result<SkinNumber, String> {
        let fixed = &mut self.fixed;
        let material = fixed.skins.add(&self.gpu, holes)?;
        fixed.materials = fixed.skins.group(&self.gpu, &self.layouts.materials, &fixed.surfaces);
        Ok(material)
    }

    /// One size of a skin, or of its holes and glow if the second is true, has arrived. They come from small to large, and what is there is shown.
    ///
    /// The small sizes always find room. The three finest do only while [`takes_full_skin`](Self::takes_full_skin).
    pub fn fill_skin(&mut self, material: (SkinNumber, bool), number: usize, size: &das_asset::Size) {
        let fixed = &mut self.fixed;
        if fixed.skins.fill(&self.gpu, material, number, size) {
            fixed.materials = fixed.skins.group(&self.gpu, &self.layouts.materials, &fixed.surfaces);
        }
    }

    /// Whether there is room for the finest sizes of a skin, or one that is needed less can make some.
    pub fn takes_full_skin(&self, material: (SkinNumber, bool)) -> bool {
        self.fixed.skins.takes_full(material)
    }

    /// Skins that should be finer than they are, or their holes and glow if the second is true. The most urgent come first.
    /// With each comes the finest size that is there. [`Pack::sharpen`](crate::Pack::sharpen) brings more.
    pub fn wanted_skins(&self) -> Vec<((SkinNumber, bool), usize)> {
        self.fixed.skins.wanted()
    }

    /// The file of a skin has nothing finer than what is there.
    pub fn has_all_of_skin(&mut self, material: (SkinNumber, bool)) {
        self.fixed.skins.has_all(material);
    }

    /// At most so many pictures of skins are there in full, for a card with little memory: each takes 2.8 MB. Only before the
    /// first skin.
    pub fn keep_full_skins(&mut self, pictures: u32) {
        self.fixed.skins.keep_at_most(pictures);
    }

    /// How many lamps ask for shadows, for how many there is room, and how often one has lost its place since the last call.
    /// Those without a place are dark, and the last ones before them are dim.
    pub fn count_lamps(&mut self) -> [usize; 3] {
        [self.lamps.asked, crate::lamps::MOST, std::mem::take(&mut self.lamps.lost) as usize]
    }

    pub fn count_skins(&self) -> crate::SkinCount {
        self.fixed.skins.how_many()
    }

    /// Finds out how fine each skin should be, for all that is around, also behind the eye and behind walls: whoever turns
    /// around or walks through a door should not have to wait. So it looks a moment ahead of who moves as well.
    fn need_skins(&mut self, scene: &Scene, pixels_at_one_metre: f32) {
        const EVERY: u32 = 8;
        const NEAREST: f32 = 0.3;
        self.fixed.skins.clear_up(&self.gpu);
        if let Some((_, ago)) = self.looked_from.as_mut().filter(|(_, ago)| *ago + 1 < EVERY) {
            *ago += 1;
            return;
        }
        let went = self.looked_from.map_or(0.0, |(before, _)| before.distance(scene.eye.at) as f32);
        // Whoever goes faster than this was taken somewhere.
        let ahead = if went < 5.0 { went * 5.0 } else { 0.0 };
        self.looked_from = Some((scene.eye.at, 0));
        let skins = &mut self.fixed.skins;
        skins.forget_needs();
        for body in &scene.bodies {
            let Some(mesh) = find(&self.models, &self.made, body.mesh) else { continue };
            if mesh.worn.is_empty() {
                continue;
            }
            let large = body.scale.x.max(body.scale.y).max(body.scale.z).max(1e-6);
            let far = (body.at.length() - mesh.reach * large - ahead).max(NEAREST);
            skins.need(&mesh.worn, pixels_at_one_metre * large / far);
        }
        for copies in &scene.copies {
            for (kind, far) in copies::nearest(copies, ahead, NEAREST) {
                let there = |(mesh, _): &(MeshId, f32)| find(&self.models, &self.made, *mesh);
                if let Some(mesh) = kind.levels.iter().find_map(there) {
                    skins.need(&mesh.worn, pixels_at_one_metre / far);
                }
            }
        }
    }

    fn take_meshes(&mut self, scene: &Scene) {
        for (id, mesh) in &scene.meshes {
            let Some(number) = id.made_number() else { continue };
            match mesh {
                Some(mesh) => {
                    self.versions += 1;
                    self.made.insert(number, load_model(&self.gpu, mesh, self.versions));
                }
                None => drop(self.made.remove(&number)),
            }
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let size = (width.max(1), height.max(1));
        if size != self.size {
            self.size = size;
            self.new_targets(self.has());
            // It shows more at its sides, or less.
            self.since_cut = 0;
        }
    }

    /// An id that two things in different places have at once, if there is one. It comes only once, for a message to whoever
    /// makes the game.
    pub fn shared_id(&mut self) -> Option<u64> {
        let (id, told) = self.shared.as_mut()?;
        (!std::mem::replace(told, true)).then_some(*id)
    }

    /// Works out light at a part of the full size, and stretches the result. For slower graphics cards.
    pub fn set_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.4, 1.0);
        if inner(self.size, scale) != inner(self.size, self.scale) {
            self.scale = scale;
            self.new_targets(self.has());
        }
    }

    /// Puts a look over that of every scene, to try it on a game without changing the game.
    pub fn wear(&mut self, look: Option<crate::Look>) {
        self.look = look;
    }

    fn look_of(&self, scene: &Scene) -> crate::Look {
        let mut look = scene.look;
        if let Some(worn) = &self.look {
            look.put_on(worn);
        }
        look
    }

    /// Whether to leave out what is behind something else. To see what that saves, and for tests.
    pub fn skip_hidden(&mut self, skips: bool) {
        self.skips_hidden = skips;
    }

    /// Of how many bodies and of how many copies the last picture asked whether they are hidden, and how many of them it
    /// drew.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn count_hidden(&self) -> [[u32; 2]; 2] {
        self.hidden.count(&self.gpu)
    }

    /// How many triangles the last picture was made of at most, without shadows. What was hidden still counts.
    pub fn triangles(&self) -> u64 {
        self.triangles
    }

    /// The mesh of a kind, and which part of its points.
    fn shape_of(&self, kind: Kind) -> Option<(&Loaded, das_asset::Level)> {
        let (mesh, level) = match kind {
            Kind::Sharp => (&self.sharp, 0),
            Kind::Round => (&self.round, 0),
            Kind::Model(id, level) | Kind::Fading(id, level) => {
                (find(&self.models, &self.made, id)?, usize::from(level))
            }
        };
        // A mesh can have changed since it was chosen.
        Some((mesh, *mesh.levels.get(level).or(mesh.levels.last())?))
    }

    fn triangles_of(&self, kind: Kind) -> u32 {
        self.shape_of(kind).map_or(0, |(_, level)| level.count / 3)
    }

    fn count_triangles(&self, runs: &[Run]) -> u64 {
        runs.iter().map(|run| u64::from(self.triangles_of(run.kind)) * u64::from(run.count)).sum()
    }

    /// Whether everything is so simple that nothing would be asked for.
    fn is_simple(&self, runs: &[Run], copies: &[CopyRun]) -> bool {
        copies.is_empty() && runs.iter().all(|run| self.triangles_of(run.kind) <= SIMPLE)
    }

    /// Asks the graphics card which of these things and copies are hidden.
    fn ask(
        &self,
        things: &[Thing],
        which: &[[u32; 2]],
        start: u32,
        runs: &[Run],
        copies: &[CopyRun],
    ) -> Questions {
        let mut asked = Vec::with_capacity(which.len());
        for (number, run) in runs.iter().enumerate() {
            let first = (run.first - start) as usize;
            for which in &which[first..first + run.count as usize] {
                let thing = &things[which[0] as usize];
                asked.push(Asked { at: thing.at, reach: thing.reach, which: *which, run: number as u32 });
            }
        }
        let bodies = runs.iter().map(|run| {
            let (points, first_point) =
                self.shape_of(run.kind).map_or((0, 0), |(_, level)| (level.count, level.first));
            Ordered { first: run.first - start, reach: 0.0, points, first_point }
        });
        let woods = copies.iter().map(|run| {
            let points = find(&self.models, &self.made, run.mesh).map_or(0, |mesh| mesh.count);
            Ordered { first: run.first, reach: run.reach, points, first_point: 0 }
        });
        let (bodies, woods) = (bodies.collect(), woods.collect());
        Questions { asked, bodies, woods, copies: copies.iter().map(|run| run.count).sum() }
    }

    fn count_copied(&self, runs: &[CopyRun]) -> u64 {
        let each = |run: &CopyRun| find(&self.models, &self.made, run.mesh).map_or(0, |mesh| mesh.count / 3);
        runs.iter().map(|run| u64::from(each(run)) * u64::from(run.count)).sum()
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Whether there is room for a sea and for clouds.
    fn has(&self) -> (bool, bool) {
        (self.targets.behind.is_some(), self.targets.clouds.is_some())
    }

    /// The same view goes on, in another size or with room for a sea or clouds.
    fn new_targets(&mut self, with: (bool, bool)) {
        let size = inner(self.size, self.scale);
        let new = Targets::new(&self.gpu.device, &self.layouts, &self.fixed, size, with);
        let old = std::mem::replace(&mut self.targets, new);
        self.hidden.fit(&self.gpu.device, &self.targets.depth, size);
        if cfg!(fault = "a_new_size_is_a_cut") {
            self.since_cut = 0;
            return;
        }
        let new = &self.targets;
        let mut all = Vec::new();
        for i in 0..2 {
            all.push((LIGHT, &old.steady[i], &new.steady[i]));
            all.push((LIGHT, &old.smooth_mirrors[i], &new.smooth_mirrors[i]));
            if let (Some(old), Some(new)) = (&old.clouds, &new.clouds) {
                all.extend([(LIGHT, &old.light[i], &new.light[i]), (PAIR, &old.far[i], &new.far[i])]);
            }
        }
        let carry = self.carry.get_or_insert_with(|| crate::carry::Carry::new(&self.gpu, &[LIGHT, PAIR]));
        carry.take(&self.gpu, &self.fixed.smooth, &all);
    }

    /// How many milliseconds the graphics card needed for each step of recent pictures. "everything" is all of
    /// them. Empty if it cannot tell.
    pub fn times(&self) -> BTreeMap<&'static str, Vec<f64>> {
        self.stopwatch.as_ref().map(Stopwatch::times).unwrap_or_default()
    }

    /// Forgets every picture before, so that the next one looks the same whatever came first.
    pub fn forget(&mut self) {
        (self.picture, self.since_cut, self.eye_before) = (0, 0, None);
        (self.lamps, self.volume) = (Lamps::default(), Volume::new());
        self.was.clear();
        self.bones_before.clear();
        self.fixed.rays.forget();
    }

    /// Tells it the time in seconds, so that [`Renderer::prepared_at`] can say how long its steps take. It has no clock of
    /// its own, and no picture depends on this one.
    pub fn set_clock(&mut self, clock: fn() -> f64) {
        self.clock = Some(clock);
    }

    /// When the last picture was worked out, and only had to be handed to the graphics card. 0 without a clock.
    pub fn prepared_at(&self) -> f64 {
        self.prepared_at
    }

    /// Draws into `target`, which must have the size and format this renderer was made for.
    pub fn draw(&mut self, scene: &Scene, target: &TextureView) {
        self.picture += 1;
        self.since_cut += 1;
        let eye = scene.eye;
        let teleported = self.eye_before.as_ref().is_none_or(|(before, _)| before.at.distance(eye.at) > CUT);
        let changed_view = |(before, _): &(crate::Eye, Matrix)| {
            #[cfg(fault = "a_stationary_camera_keeps_the_old_view")]
            let eye = *before;
            eye.field_of_view > 1.5 * before.field_of_view
                || before.field_of_view > 1.5 * eye.field_of_view
                || before.turn.angle_to(eye.turn) > std::f32::consts::FRAC_PI_2
        };
        if teleported || self.eye_before.as_ref().is_some_and(changed_view) {
            self.since_cut = 1;
        }
        let clouds = scene.atmosphere.is_some_and(|air| air.clouds.is_some());
        let has = self.has();
        let with = (has.0 || scene.sea.is_some(), has.1 || clouds);
        if has != with {
            self.new_targets(with);
            // Clouds have nothing from before yet.
            if has.1 != with.1 {
                self.since_cut = 1;
            }
        }
        self.take_meshes(scene);
        let plan = self.prepare(scene, teleported);
        self.prepared_at = self.clock.map_or(0.0, |clock| clock());
        self.paint(&plan, target);
    }

    /// Writes everything the graphics card has to know.
    fn prepare(&mut self, scene: &Scene, teleported: bool) -> Plan {
        let things = self.pack_things(scene);
        let lights: Vec<Light> = important(&scene.lights);
        let is_there = |mesh: MeshId| find(&self.models, &self.made, mesh).is_some();
        let woods = copies::near_lamps(&scene.copies, &lights, scene.eye.at, &is_there);
        let puffs =
            scene.puffs.iter().filter(|puff| puff.kind == crate::PuffKind::Smoke && puff.alpha > 0.02);
        let smoke: Vec<(Vec3, f32)> = puffs.map(|puff| (puff.at, puff.size)).collect();
        #[cfg(fault = "lamps_shine_through_smoke")]
        let smoke = Vec::from_iter(smoke.into_iter().take(0));
        let (places, jobs) = self.lamps.plan(&lights, &things, &woods, &smoke, scene.eye.at);
        let shape_of = |i: usize| {
            let body = scene.bodies.get(i.checked_sub(scene.items.len())?)?;
            let bones = scene.bones.get(body.bones.start as usize..body.bones.end as usize);
            let mesh = find(&self.models, &self.made, body.mesh)?;
            let coarse = mesh.mirrored.and_then(|id| find(&self.models, &self.made, id));
            Some((coarse.unwrap_or(mesh), bones.unwrap_or_default()))
        };
        let copies = &scene.copies[..];
        #[cfg(fault = "mirrors_have_no_trees")]
        let copies = &copies[..0];
        // A mirror also shows those behind the eye.
        self.fixed.rays.write_marks(&self.gpu, pack_marks(scene, true).as_chunks().0);
        self.fixed.rays.write(&self.gpu, &things, shape_of, scene.eye.at, copies, |id| {
            find(&self.models, &self.made, id)
        });
        let rough = self.rough_things(scene);
        let solid = things.iter().filter(|thing| !thing.clear).chain(&rough);
        let glass: Vec<&Thing> =
            things.iter().filter(|thing| thing.clear && scene.air.outside < 1.0).collect();
        let glass = (scene.air.outside < 1.0).then_some(&glass[..]);
        let refill = self.volume.follow(scene.eye.at, solid, &scene.copies, glass, self.picture);
        if let Some(refill) = &refill {
            self.fill_volume(refill);
        }
        let (width, height) = inner(self.size, self.scale);
        let tall = sin(scene.eye.field_of_view / 2.0) / cos(scene.eye.field_of_view / 2.0);
        let wide = tall * width as f32 / height as f32;

        self.need_skins(scene, height as f32 / (tall * 2.0));

        // Which things each step draws, in one long list.
        let mut which: Vec<[u32; 2]> = Vec::new();
        let (models, made) = (&self.models, &self.made);
        // For a shadow, how many metres its form may be off at most.
        let kinds = |shadow: Option<f32>| {
            let pixel = tall * 2.0 / height as f32;
            move |i: u32| {
                let Some(item) = scene.items.get(i as usize) else {
                    let body = &scene.bodies[i as usize - scene.items.len()];
                    let Some(mesh) = find(models, made, body.mesh) else {
                        return Kind::Model(body.mesh, 0);
                    };
                    let large = body.scale.x.max(body.scale.y).max(body.scale.z).max(1e-6);
                    let far = (body.at.length() - mesh.reach * large).max(NEAR);
                    // A shadow has softer edges than the thing itself.
                    let pixels = match shadow {
                        Some(most) => (far * pixel * 2.0).clamp(0.004, most),
                        None => far * pixel * OFF,
                    };
                    let level = mesh.level(pixels / large);
                    let fades = body.fades != 0.0 && shadow.is_none();
                    return if fades {
                        Kind::Fading(body.mesh, level)
                    } else {
                        Kind::Model(body.mesh, level)
                    };
                };
                let small = if shadow.is_some() { 0.12 } else { item.at.length() * pixel * 0.8 };
                if item.rounding <= small { Kind::Sharp } else { Kind::Round }
            }
        };
        let in_view = seen_by(&scene.eye, wide, tall);
        let knows = |mesh: MeshId| find(&self.models, &self.made, mesh).is_some();
        let mut copied = Vec::new();
        let first_copies = things.len() as u32;
        let sight = Sight {
            region: Region::view(scene.eye.turn, wide, tall),
            from: Vec3::ZERO,
            map: None,
            knows: &knows,
        };
        let copies = copies::choose(&scene.copies, first_copies, &sight, &mut copied);
        let mut sun_copies = Vec::new();
        let visible = (0..things.len() as u32).filter(|i| {
            let thing = &things[*i as usize];
            !thing.hidden && in_view(thing.at, thing.reach)
        });
        let (mut clear, solid): (Vec<u32>, Vec<u32>) = visible.partition(|i| things[*i as usize].clear);
        let mut runs = gathered(&mut which, solid.iter().copied(), 0, kinds(None));
        let count = self.count_triangles(&runs) + self.count_copied(&copies);
        self.triangles = count;
        let (mut asked_runs, mut questions) = (Vec::new(), None);
        let asks = self.skips_hidden && count > WORTH_IT && !self.is_simple(&runs, &copies);
        if asks {
            which.clear();
            // Large and simple things hide others, and what has bones or many triangles is asked for.
            let shape = kinds(None);
            let hides = |i: &u32| {
                let thing = &things[*i as usize];
                let bends = scene
                    .bodies
                    .get((*i as usize).wrapping_sub(scene.items.len()))
                    .is_some_and(|body| !body.bones.is_empty());
                let few = |kind: Kind| self.triangles_of(kind) <= SIMPLE;
                thing.is_box || !bends && thing.reach > thing.at.length() * LARGE || few(shape(*i))
            };
            let (first, rest): (Vec<u32>, Vec<u32>) = solid.iter().partition(|i| hides(i));
            runs = gathered(&mut which, first.into_iter(), 0, kinds(None));
            let start = which.len();
            asked_runs = gathered(&mut which, rest.into_iter(), 0, kinds(None));
            questions = Some(self.ask(&things, &which[start..], start as u32, &asked_runs, &copies));
        }
        let far = |i: &u32| things[*i as usize].at.length_squared();
        clear.sort_by(|a, b| far(b).total_cmp(&far(a)));
        let kind = kinds(None);
        let highlighted = |&i: &u32| {
            let i = i as usize;
            let color = match scene.items.get(i) {
                Some(item) => item.highlight,
                None => scene.bodies[i - scene.items.len()].highlight,
            };
            color != Vec3::ZERO
        };
        let silhouettes = gathered(&mut which, solid.into_iter().filter(highlighted), 0, kind);
        let glass = clear.iter().copied().filter(highlighted);
        let clear_silhouettes = in_order(&mut which, glass.map(|i| (kind(i), i)), 0);
        let clear_runs = in_order(&mut which, clear.into_iter().map(|i| (kind(i), i)), 0);
        let mut maps: Vec<Matrix> = Vec::new();
        let mut sun_runs = Vec::new();
        let (sun, above) = (scene.sky.sun.direction_or(Vec3::Y), scene.sky.up.direction_or(Vec3::Y));
        let [close, middle, wide_one] = SUN_REACHES;
        let ways =
            [(sun, close), (sun, middle), (sun, wide_one), (sun, FAR_SUN_REACH), (above, RAIN_REACHES)];
        let mut suns = ways.map(|(sun, reach)| map_matrix(scene.eye.at, sun, reach));
        let rains = scene.rain.hard + scene.rain.wet > 0.0;
        let shines = scene.sky.sun_strength > 0.0;
        let mut needed = [shines, shines, shines, shines, rains];
        for (map, kept) in self.far_suns.iter_mut().enumerate() {
            let every = SUN_EVERY[map];
            let still = kept.filter(|far| {
                let age = self.picture.wrapping_sub(far.picture);
                let turn = self.picture % every == SUN_TURNS[map] || age >= every;
                let moved = far.eye.distance(scene.eye.at) > SUN_LEAVES[map] || far.sun.dot(sun) < 0.9995;
                shines && !turn && self.since_cut > 1 && !moved
            });
            match still {
                Some(far) => (suns[map], needed[map]) = (far.seen_from(scene.eye.at), false),
                None => {
                    let (matrix, eye, picture) = (suns[map], scene.eye.at, self.picture);
                    *kept = shines.then_some(FarSun { matrix, eye, sun, picture });
                }
            }
        }
        for (layer, (matrix, (sun, reach))) in suns.iter().zip(ways).enumerate() {
            if needed[layer] {
                let near = |at: Vec3, size: f32| at.along_plane(sun).length() < reach * 1.45 + size;
                let casters = (0..things.len() as u32).filter(|i| {
                    let thing = &things[*i as usize];
                    thing.casts && near(thing.at, thing.reach)
                });
                let most = if layer == FAR_SUN { 0.6 } else { 0.03 };
                let region = Region::around(sun, reach * 1.45);
                let sight = Sight { region, from: Vec3::ZERO, map: Some(maps.len() as u32), knows: &knows };
                sun_copies.push(copies::choose(&scene.copies, first_copies, &sight, &mut copied));
                sun_runs.push((layer, gathered(&mut which, casters, maps.len() as u32, kinds(Some(most)))));
                maps.push(*matrix);
            }
        }
        let mut lamp_runs = Vec::new();
        for Job { corner, side, light, axes, wide, casters } in jobs {
            let light = &lights[light];
            let region = Region::lamp(light.at, light.reach, axes, wide);
            let sight = Sight { region, from: light.at, map: Some(maps.len() as u32), knows: &knows };
            #[cfg(not(fault = "woods_let_lamp_light_through"))]
            let copies = copies::choose(&scene.copies, first_copies, &sight, &mut copied);
            #[cfg(fault = "woods_let_lamp_light_through")]
            let copies = copies::choose(&[], first_copies, &sight, &mut copied);
            let near = |(at, size): &(Vec3, f32)| (*at - light.at).length() < light.reach + size;
            lamp_runs.push(LampRun {
                corner,
                side,
                smoke: smoke.iter().any(near).then_some(maps.len() as u32),
                copies,
                runs: gathered(&mut which, casters.into_iter(), maps.len() as u32, kinds(Some(0.03))),
            });
            maps.push(lamp_matrix(light.at, light.reach, axes, wide));
        }

        let mut packed = Vec::with_capacity(lights.len() * 20);
        for ((light, place), shows) in lights.iter().zip(&places).zip(&self.lamps.shows) {
            let (at, color, way) =
                (light.at, light.color * (light.strength * shows), light.way.direction_or(-Vec3::Y));
            let edge = if light.cone > std::f32::consts::PI { -2.0 } else { cos(light.cone) };
            packed.extend([at.x, at.y, at.z, light.reach]);
            packed.extend([color.x, color.y, color.z, place.map_or(-1.0, |held| held.slot as f32)]);
            packed.extend([way.x, way.y, way.z, edge]);
            packed.extend([
                light.air.max(0.0),
                light.lens.clamp(0.0, 1.0),
                light.size.max(0.0),
                light.even.max(0.0),
            ]);
            let aim = place.map(|held| held.aim).unwrap_or_default();
            packed.extend([aim.way.x, aim.way.y, aim.way.z, aim.wide]);
        }
        let shift = self.eye_before.map_or(Vec3::ZERO, |(before, _)| (scene.eye.at - before.at).narrow());
        // A new view discards picture history, but specks stay in the world.
        #[cfg(fault = "a_zoom_clears_live_specks")]
        let teleported = teleported || self.since_cut <= 1;
        let (table, specks) = self.specks.plan(&scene.jets, scene.seconds, shift, teleported);
        if specks.alive > 0 {
            self.gpu.queue.write_buffer(&self.fixed.speck_table, 0, kit::bytes(&table));
        }
        let puffs = pack_puffs(scene);
        let marks = pack_marks(scene, false);
        if self.marks.write(&self.gpu, &marks) {
            let buffer = self.marks.buffer.as_entire_binding();
            self.marks_group = group(&self.gpu.device, &self.layouts.puffs, &[(0, buffer)]);
        }
        let marks = (marks.len() / MARK_FLOATS) as u32;
        let passed = (scene.seconds - self.seconds_before).clamp(0.0, 0.25);
        let moved = self.rain_moved + falling(scene).wide() * passed;
        let [x, y, z] = moved.to_array().map(|part| part.rem_euclid(1024.0));
        self.rain_moved = DVec3::new(x, y, z);
        let view = self.pack_view(scene, (wide, tall), (width, height), lights.len(), &suns);
        self.gpu.queue.write_buffer(&self.fixed.view, 0, kit::bytes(&view));
        if let Some(sea) = &scene.sea {
            self.gpu.queue.write_buffer(
                &self.fixed.sea,
                0,
                kit::bytes(&sea::pack(sea, &scene.dry_holes, scene.seconds)),
            );
        }
        self.gpu.queue.write_buffer(&self.fixed.look, 0, kit::bytes(&self.pack_look(scene)));
        self.which.write(&self.gpu, &which);
        self.copied.write(&self.gpu, copied.as_flattened());
        if let Some(questions) = &questions {
            self.hidden.write(&self.gpu, questions);
        }
        let grown = [self.maps.write(&self.gpu, &maps), self.lights.write(&self.gpu, &packed)];
        if grown.contains(&true) {
            self.new_scene_group();
        }
        if self.puffs.write(&self.gpu, &puffs) {
            let buffer = self.puffs.buffer.as_entire_binding();
            self.puff_group = group(&self.gpu.device, &self.layouts.puffs, &[(0, buffer)]);
        }
        self.eye_before = Some((scene.eye, view_matrix(&scene.eye, wide, tall, (0.0, 0.0))));
        self.seconds_before = scene.seconds;
        self.sky_turn_before = scene.sky.turn;
        let streams = pack_streams(scene);
        if self.streams.write(&self.gpu, &streams) {
            let buffer = self.streams.buffer.as_entire_binding();
            self.stream_group = group(&self.gpu.device, &self.layouts.puffs, &[(0, buffer)]);
        }
        let streams = (streams.len() as u32 / 12).saturating_sub(1);
        let puffs = puffs.len() as u32 / 16;
        let air = scene.atmosphere.map(|air| Some(air.stamp(scene.sky.ground)));
        let air = air.map(|stamp| std::mem::replace(&mut self.air_before, stamp) != stamp);
        let look = self.look_of(scene);
        let blur = (look.blur > 0.0001).then(|| {
            let mut radius = look.blur.min(0.05) * height as f32;
            let mut halves = 0;
            while radius > 6.0 && halves < GLOW_STEPS {
                radius *= 0.5;
                halves += 1;
            }
            halves
        });
        #[cfg(fault = "blur_is_ignored")]
        let blur = blur.filter(|_| false);
        Plan {
            runs,
            asked_runs,
            asks,
            clear_runs,
            silhouettes,
            clear_silhouettes,
            blur,
            lamp_runs,
            sun_runs,
            copies,
            sun_copies,
            refill,
            puffs,
            specks,
            marks,
            streams,
            // Less than this is not a single drop.
            rain: if scene.rain.hard > 2e-3 { scene.rain.hard.min(1.0) } else { 0.0 },
            focus: look.soft > 0.0,
            // Right after a cut nobody knows where things were.
            trace: look.trace > 0.0 && self.since_cut > 1,
            even: look.even > 0.0,
            sea: scene.sea.is_some(),
            clouds: scene.atmosphere.is_some_and(|air| air.clouds.is_some()),
            under: scene.sea.is_some_and(|sea| sea.height < 0.0),
            air,
        }
    }

    fn new_scene_group(&mut self) {
        let buffers = [&self.items, &self.bones, &self.maps, &self.lights];
        self.scene_group = scene_group(&self.gpu.device, &self.layouts, &self.fixed, buffers);
    }

    /// Items and bodies as the shaders want them, and what they were like in the last picture.
    fn pack_things(&mut self, scene: &Scene) -> Vec<Thing> {
        let count = scene.items.len() + scene.bodies.len() + scene.copies.len();
        let mut packed: Vec<f32> = Vec::with_capacity(count * ITEM_FLOATS);
        let mut things = Vec::with_capacity(count);
        let shift = self.bones_before.len() as u32;
        let picture = self.picture;
        let eye = scene.eye.at;
        // In a new place nothing is where it was.
        let cut = self.since_cut <= 1;
        let mut shared = None;
        let mut remember = |id: u64, at: Vec3, turn: Quat, bones: f32| {
            let anchor = eye + at.wide();
            let now = Was { at, turn, bones, anchor, moved: 0, picture, back: (at, turn, bones) };
            if id == 0 {
                return (at, turn, bones, true);
            }
            // Two meshes of one body, of which one takes the place of the other, came from the same place.
            if let Some(was) = self.was.get(&id).filter(|was| was.picture == picture) {
                // Something else has the same id. Where that was says nothing about this, which would be drawn as if it had
                // flown here from there.
                if was.anchor.distance(anchor) > 0.01 && !cfg!(fault = "things_with_one_id_smear") {
                    shared = Some(id);
                    return (at, turn, bones, true);
                }
                return (was.back.0, was.back.1, was.back.2, false);
            }
            match self.was.get_mut(&id).filter(|was| was.picture + 1 == picture && !cut) {
                Some(was) => {
                    let same = was.anchor.distance(anchor) < 5e-4 && was.turn.angle_to(turn) < 5e-4;
                    let moved = if same && bones < 0.0 { was.moved } else { picture };
                    let before = (was.at, was.turn, if was.bones < 0.0 { bones } else { was.bones });
                    *was = Was { moved, back: before, ..now };
                    (before.0, before.1, before.2, moved == 0 || moved + STILL_AFTER < picture)
                }
                None => {
                    self.was.insert(id, now);
                    (at, turn, bones, bones < 0.0)
                }
            }
        };
        for item in &scene.items {
            let (before, turn_before, _, still) = remember(item.id, item.at, item.turn, -1.0);
            let (at, q, size, color) = (item.at, item.turn, item.size, item.color);
            packed.extend([at.x, at.y, at.z, item.rounding, q.x, q.y, q.z, q.w]);
            packed.extend([size.x, size.y, size.z, item.roughness, color.x, color.y, color.z, item.metal]);
            let lines = if item.clear > 0.0 { -item.clear.min(1.0) } else { item.lines };
            packed.extend([item.glow, lines, item.material as f32, -1.0]);
            let t = turn_before;
            packed.extend([before.x, before.y, before.z, -1.0, t.x, t.y, t.z, t.w]);
            let h = item.highlight;
            packed.extend([h.x, h.y, h.z, 0.0]);
            let looks = [item.glow, item.rounding, color.x, color.y, color.z].map(f32::to_bits);
            let looks = looks.into_iter().fold(1, |sum, part| stirred(sum, u64::from(part)));
            let stamp = [place_stamp(eye + at.wide()), place_stamp(size.wide()), turn_stamp(q), looks];
            things.push(Thing {
                at,
                turn: q,
                size,
                color,
                glow: item.glow,
                reach: size.length() * 0.5,
                still,
                is_box: true,
                casts: item.glow <= 0.0 && item.clear <= 0.0,
                clear: item.clear > 0.0,
                hidden: false,
                stamp: stamp.into_iter().fold(3, stirred),
            });
        }
        for body in &scene.bodies {
            let has_bones = !body.bones.is_empty();
            let first = if has_bones { (shift + body.bones.start) as f32 } else { -1.0 };
            let (before, turn_before, bones_before, still) = remember(body.id, body.at, body.turn, first);
            // The bones of the last picture come first in the list, without this picture's shift.
            let (at, q, size, tint) = (body.at, body.turn, body.scale, body.tint);
            packed.extend([at.x, at.y, at.z, 0.0, q.x, q.y, q.z, q.w]);
            packed.extend([size.x, size.y, size.z, 0.0, tint.x, tint.y, tint.z, 0.0]);
            packed.extend([body.glow, -body.clear.clamp(0.0, 1.0), body.fades.clamp(-1.0, 1.0), first]);
            let t = turn_before;
            packed.extend([before.x, before.y, before.z, bones_before, t.x, t.y, t.z, t.w]);
            let h = body.highlight;
            packed.extend([h.x, h.y, h.z, 0.0]);
            let mesh = find(&self.models, &self.made, body.mesh);
            let own = mesh.map_or(0, |mesh| u64::from(mesh.version));
            let bent = if has_bones { u64::from(picture) } else { 0 };
            let stamp = [place_stamp(eye + at.wide()), place_stamp(size.wide()), turn_stamp(q), own, bent];
            things.push(self::thing_of(body, mesh, still, stamp));
        }
        // Lists of copies only need to know where they are.
        for copies in &scene.copies {
            let (at, q) = (copies.at, copies.turn);
            let (before, t, ..) = remember(copies.id, at, q, -1.0);
            packed.extend([at.x, at.y, at.z, 0.0, q.x, q.y, q.z, q.w]);
            packed.extend([1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, -1.0]);
            packed.extend([before.x, before.y, before.z, -1.0, t.x, t.y, t.z, t.w]);
            packed.extend([0.0; 4]);
        }
        debug_assert_eq!(packed.len(), count * ITEM_FLOATS);
        // Next time, this picture's bones are the first in the list.
        for was in self.was.values_mut().filter(|was| was.picture == picture && was.bones >= 0.0) {
            was.bones -= shift as f32;
        }
        if picture.is_multiple_of(120) {
            self.was.retain(|_, was| was.picture + 2 > picture);
        }
        let bones = [&self.bones_before[..], &scene.bones[..]].concat();
        let grown = [self.items.write(&self.gpu, &packed), self.bones.write(&self.gpu, &bones)];
        self.bones_before.clone_from(&scene.bones);
        if grown.contains(&true) {
            self.new_scene_group();
        }
        if let Some(id) = shared.filter(|_| self.shared.is_none()) {
            self.shared = Some((id, false));
        }
        things
    }

    /// What light bounces off, but nobody sees. It counts only while it stands still.
    fn rough_things(&mut self, scene: &Scene) -> Vec<Thing> {
        let eye = scene.eye.at;
        let picture = self.picture;
        let mut out = Vec::with_capacity(scene.rough.len());
        for rough in &scene.rough {
            let (at, turn) = (rough.at, rough.turn);
            let anchor = eye + at.wide();
            let now = Was { at, turn, bones: -1.0, anchor, moved: 0, picture, back: (at, turn, -1.0) };
            let was = self.was.insert(rough.id, now).filter(|was| was.picture + 1 == picture);
            let same = |was: &Was| was.anchor.distance(anchor) < 5e-4 && was.turn.angle_to(turn) < 5e-4;
            let moved = match was {
                Some(was) if same(&was) => was.moved,
                Some(_) => picture,
                None => 0,
            };
            if let Some(was) = self.was.get_mut(&rough.id) {
                was.moved = moved;
            }
            let stamp = [place_stamp(anchor), place_stamp(rough.size.wide()), turn_stamp(turn)];
            out.push(Thing {
                at,
                turn,
                size: rough.size,
                color: rough.color,
                glow: 0.0,
                reach: rough.size.length() * 0.5,
                still: moved == 0 || moved + STILL_AFTER < picture,
                is_box: true,
                casts: false,
                clear: false,
                hidden: false,
                stamp: stamp.into_iter().fold(5, stirred),
            });
        }
        out
    }

    fn fill_volume(&self, refill: &Refill) {
        let size = GRID.map(|n| n as u32);
        self.gpu.queue.write_texture(
            self.fixed.cells.as_image_copy(),
            &self.volume.cells,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size[0] * 4),
                rows_per_image: Some(size[1]),
            },
            wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
        );
        // Far enough away, nothing of the old counts.
        let old = if refill.anew { [1 << 28; 3] } else { refill.start_before };
        let new = self.volume.start;
        let moved = [old[0], old[1], old[2], 0, new[0], new[1], new[2], 0];
        self.gpu.queue.write_buffer(&self.fixed.moved_volume, 0, kit::bytes(&moved));
    }

    fn pack_view(
        &self,
        scene: &Scene,
        (wide, tall): (f32, f32),
        (width, height): (u32, u32),
        lights: usize,
        suns: &[Matrix; SKY_MAPS],
    ) -> Vec<f32> {
        let (eye, sky) = (&scene.eye, &scene.sky);
        // Start the subpixel sequence with the first sample of the new view.
        let i = self.since_cut % 16 + 1;
        let jitter = ((halton(i, 2) * 2.0 - 1.0) / width as f32, (halton(i, 3) * 2.0 - 1.0) / height as f32);
        let steady = view_matrix(eye, wide, tall, (0.0, 0.0));
        let (eye_before, before) = self.eye_before.unwrap_or((*eye, steady));
        let (eye_before, before) = if self.since_cut <= 1 { (*eye, steady) } else { (eye_before, before) };
        let shift = (eye.at - eye_before.at).narrow();
        let mut out = Vec::with_capacity(VIEW_FLOATS);
        out.extend(view_matrix(eye, wide, tall, jitter));
        out.extend(steady);
        out.extend(before);
        out.extend([
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, shift.x, shift.y, shift.z, 1.0,
        ]);
        let mut four = |v: Vec3, w: f32| out.extend([v.x, v.y, v.z, w]);
        four(eye.turn.right() * wide, width as f32);
        four(eye.turn.up() * tall, height as f32);
        four(eye.turn.forward(), NEAR);
        let sun = sky.sun.direction_or(Vec3::Y);
        let shines = sky.sun_strength * sky.globe.map_or(1.0, |globe| globe.lets_by(sun));
        four(sun, shines);
        four(sky.sun_color, sky.strength);
        four(sky.up, scene.air.haze);
        four(sky.above, sky.stars);
        four(sky.horizon, scene.grass.max(0.0));
        four(sky.ground, f32::from(self.look_of(scene).shows as u8));
        four(scene.air.color, scene.air.low);
        four(Vec3::new(lights as f32, clock(scene.seconds), self.since_cut as f32), SUN_REACHES[2]);
        four(self.volume.corner(eye.at), 1.0);
        out.extend(self.volume.start.map(|n| f32::from_bits(n as u32)));
        out.push(0.0);
        suns.iter().for_each(|matrix| out.extend(matrix));
        let wind = scene.wind;
        out.extend([wind.x, wind.y, wind.z, clock(self.seconds_before)]);
        if let Some(air) = &scene.atmosphere {
            // As thick as it is, all of it, spread over its height. It ends where a thousandth is left.
            let (high, radius) = (air.high.max(1.0), air.radius.max(1.0));
            let (thinner, dust_thinner) = (7.0 / high, 21.0 / high);
            let height = air.height.max(0.05);
            // Nobody sees further than along a line that only touches the ground.
            let top = high.max(height.min(high));
            let reach = (2.0 * (top * (2.0 * radius + top)).sqrt()).min(200_000.0);
            let mut four = |v: Vec3, w: f32| out.extend([v.x, v.y, v.z, w]);
            four(air.middle, radius);
            four(air.thick * thinner, thinner);
            four(air.dust_color, air.dust * dust_thinner);
            out.extend([height, high, reach, dust_thinner]);
        } else {
            out.extend([0.0; 16]);
        }
        if let Some(sea) = &scene.sea {
            let (up, takes) = (sea.up, sea::absorbs(sea));
            let swims = if sea.height < 0.0 && sea.dry.is_none() { 1.0 } else { 0.0 };
            out.extend([sea.height, sea.radius, 1.0, swims, up.x, up.y, up.z, sea.waves * 0.62]);
            out.extend([takes.x, takes.y, takes.z, 0.0]);
        } else {
            out.extend([0.0; 12]);
        }
        let anchor = eye.at.to_array().map(|part| part.rem_euclid(1024.0) as f32);
        out.extend([anchor[0], anchor[1], anchor[2], 0.0]);
        out.extend(scene.atmosphere.as_ref().map_or([0.0; 20], pack_clouds));
        let (falls, moved) = (falling(scene), self.rain_moved.narrow());
        out.extend([scene.rain.hard.clamp(0.0, 1.0), scene.rain.wet.clamp(0.0, 1.0), 0.0, 0.0]);
        out.extend([falls.x, falls.y, falls.z, 0.0, moved.x, moved.y, moved.z, 0.0]);
        out.extend([sky.turn.x, sky.turn.y, sky.turn.z, sky.turn.w]);
        let mut globe = sky.globe.map_or([0.0; 12], |globe| {
            let (way, color, air) = (globe.way.direction_or(Vec3::Y), globe.color, globe.air);
            let wide = das_math::sin(globe.size.clamp(0.0, 1.5));
            [way.x, way.y, way.z, wide, color.x, color.y, color.z, 0.0, air.x, air.y, air.z, 0.0]
        });
        globe[11] = 1.0 - scene.air.outside.clamp(0.0, 1.0);
        out.extend(globe);
        // In the first picture after a cut there is nothing to go back to.
        let still = self.since_cut <= 1 || cfg!(fault = "a_turning_sky_smears");
        let moved = if still { Quat::NONE } else { self.sky_turn_before * sky.turn.inverse() };
        out.extend([moved.x, moved.y, moved.z, moved.w]);
        debug_assert_eq!(out.len(), VIEW_FLOATS);
        out
    }

    fn pack_look(&self, scene: &Scene) -> [f32; LOOK_FLOATS] {
        let look = self.look_of(scene);
        let flips = scene.flip_x && !cfg!(fault = "a_mirror_shows_the_usual_picture");
        let passed = (scene.seconds - self.seconds_before).clamp(0.0, 1.0) as f32;
        let passed = if self.since_cut <= 1 { 100.0 } else { passed };
        // What a camera does for the colour of the light.
        let warm = Vec3::new(1.0 + 0.28 * look.warm, 1.0, 1.0 - 0.36 * look.warm);
        let (tint, edge) = (look.tint * warm, look.edge);
        let (dark, light) = (look.dark, look.bright);
        [
            look.darkest,
            look.brightest,
            passed,
            look.adapts,
            tint.x,
            tint.y,
            tint.z,
            look.saturation,
            edge.x,
            edge.y,
            edge.z,
            look.edge_amount,
            look.glow,
            look.corners,
            look.grain,
            look.sharpness,
            dark.x,
            dark.y,
            dark.z,
            look.contrast,
            light.x,
            light.y,
            light.z,
            look.even,
            look.focus.max(NEAR),
            look.soft / 1000.0,
            look.trace,
            look.blur.clamp(0.0, 0.05),
            if flips { 1.0 } else { 0.0 },
            0.0,
            0.0,
            0.0,
        ]
    }

    fn draw_copies(&self, pass: &mut wgpu::RenderPass, runs: &[CopyRun], pipelines: [&RenderPipeline; 2]) {
        if !runs.is_empty() {
            pass.set_vertex_buffer(1, self.copied.buffer.slice(..));
        }
        for run in runs {
            let Some(mesh) = find(&self.models, &self.made, run.mesh) else { continue };
            pass.set_pipeline(pipelines[usize::from(mesh.holes)]);
            pass.set_vertex_buffer(0, mesh.points.slice(..));
            pass.set_index_buffer(mesh.order.slice(..), mesh.form);
            pass.draw_indexed(0..mesh.count, 0, run.first..run.first + run.count);
        }
    }

    fn draw_runs(&self, pass: &mut wgpu::RenderPass, runs: &[Run], pipelines: &[RenderPipeline]) {
        for run in runs {
            let Some(level) = self.get_ready(pass, run.kind, pipelines) else { continue };
            pass.set_vertex_buffer(1, self.which.buffer.slice(..));
            pass.draw_indexed(level.first..level.first + level.count, 0, run.first..run.first + run.count);
        }
    }

    /// Sets the points of a kind and how to draw it.
    fn get_ready(
        &self,
        pass: &mut wgpu::RenderPass,
        kind: Kind,
        pipelines: &[RenderPipeline],
    ) -> Option<das_asset::Level> {
        let (mesh, level) = self.shape_of(kind)?;
        let pipeline = match kind {
            Kind::Sharp | Kind::Round => 0,
            // Later passes only have one way, because what is in a hole is gone by then.
            Kind::Fading(..) if pipelines.len() > WITH_HOLES => WITH_HOLES,
            Kind::Model(..) if mesh.holes && pipelines.len() > WITH_HOLES => WITH_HOLES,
            Kind::Model(..) | Kind::Fading(..) => 1,
        };
        pass.set_pipeline(&pipelines[pipeline]);
        pass.set_vertex_buffer(0, mesh.points.slice(..));
        pass.set_index_buffer(mesh.order.slice(..), mesh.form);
        Some(level)
    }

    /// Draws what the graphics card found not to be hidden.
    fn draw_found(
        &self,
        pass: &mut wgpu::RenderPass,
        plan: &Plan,
        bodies: &[RenderPipeline],
        copies: [&RenderPipeline; 2],
    ) {
        // Every order starts at the first of its list, because not every card can start elsewhere.
        let start = plan.asked_runs.first().map_or(0, |run| run.first);
        for (number, run) in plan.asked_runs.iter().enumerate() {
            if self.get_ready(pass, run.kind, bodies).is_some() {
                pass.set_vertex_buffer(1, self.hidden.seen.buffer.slice(u64::from(run.first - start) * 8..));
                self.hidden.draw(pass, number);
            }
        }
        for (number, run) in plan.copies.iter().enumerate() {
            let Some(mesh) = find(&self.models, &self.made, run.mesh) else { continue };
            pass.set_pipeline(copies[usize::from(mesh.holes)]);
            pass.set_vertex_buffer(0, mesh.points.slice(..));
            pass.set_index_buffer(mesh.order.slice(..), mesh.form);
            let first = u64::from(run.first) * size_of::<copies::Packed>() as u64;
            pass.set_vertex_buffer(1, self.hidden.seen_copies.buffer.slice(first..));
            self.hidden.draw(pass, self.hidden.first_of_copies() + number);
        }
    }

    /// Tells the graphics card what to do.
    fn paint(&mut self, plan: &Plan, target: &TextureView) {
        let mut watch = self.stopwatch.take();
        if let Some(watch) = &mut watch {
            watch.start();
        }
        let now = (self.picture % 2) as usize;
        let mut work = self.gpu.device.create_command_encoder(&Default::default());
        let (on, fixed, targets) = (&self.pipelines, &self.fixed, &self.targets);
        macro_rules! compute {
            ($name:literal, $pass:ident => $body:block) => {{
                let mut $pass = work.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some($name),
                    timestamp_writes: watch.as_mut().and_then(|watch| watch.compute($name)),
                });
                $pass.set_bind_group(0, &self.scene_group, &[]);
                $body
            }};
        }
        macro_rules! paint {
            ($name:literal, $colors:expr, $depth:expr, $pass:ident => $body:block) => {{
                let mut $pass = work.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some($name),
                    color_attachments: $colors,
                    depth_stencil_attachment: $depth,
                    timestamp_writes: watch.as_mut().and_then(|watch| watch.paint($name)),
                    ..Default::default()
                });
                $pass.set_bind_group(0, &self.scene_group, &[]);
                $body
            }};
        }
        if plan.clouds && !std::mem::replace(&mut self.has_noise, true) {
            compute!("cloud noise", pass => {
                pass.set_bind_group(0, &fixed.make_noise, &[]);
                pass.set_pipeline(&on.make_noise);
                pass.dispatch_workgroups(CLOUD_NOISE / 4, CLOUD_NOISE / 4, CLOUD_NOISE / 4);
            });
        }
        if let Some(new_air) = plan.air {
            compute!("sky", pass => {
                pass.set_bind_group(0, &fixed.sky_view, &[]);
                let [thin, spread, dome] = [THIN, SPREAD, DOME].map(|size| [size[0].div_ceil(8), size[1].div_ceil(8)]);
                let sizes = [thin, spread, dome, [FAR_AIR[0] / 8, FAR_AIR[1] / 8], [1, 1]];
                for i in if new_air { 0 } else { 2 }..5 {
                    // The sides need to know the clouds, and those the maps before.
                    if i == 4 && plan.clouds {
                        for ((step, own), size) in on.cloud_maps.iter().zip(&fixed.cloud_groups).zip([CLOUD_MAP, CLOUD_DOME]) {
                            pass.set_pipeline(step);
                            pass.set_bind_group(1, own, &[]);
                            pass.dispatch_workgroups(size[0] / 8, size[1] / 8, 1);
                        }
                    }
                    pass.set_pipeline(&on.sky_steps[i]);
                    pass.set_bind_group(1, &fixed.sky_groups[i], &[]);
                    pass.dispatch_workgroups(sizes[i][0], sizes[i][1], 1);
                }
            });
        }
        compute!("bounced light", pass => {
            pass.set_bind_group(1, &fixed.bounce_group, &[]);
            if plan.refill.is_some() {
                pass.set_pipeline(&on.forget);
                pass.dispatch_workgroups(GRID[0] as u32 / 8, GRID[1] as u32 / 4, GRID[2] as u32 / 8);
            }
            pass.set_pipeline(&on.light_faces);
            pass.dispatch_workgroups(GRID[0] as u32 / 4, 1, GRID[2] as u32 / 4);
            pass.set_pipeline(&on.gather);
            pass.dispatch_workgroups(GRID[0] as u32 / 16, 2, GRID[2] as u32 / 16);
        });
        if !plan.lamp_runs.is_empty() || self.picture == 1 {
            let first = if self.picture == 1 { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load };
            paint!("lamp shadows", &[], Some(depth_ops(&fixed.lamp_maps, Some(first))), pass => {
                for LampRun { corner, side, smoke, copies, runs } in &plan.lamp_runs {
                    pass.set_bind_group(1, &fixed.materials, &[]);
                    let ([x, y], side) = (corner.map(|at| at as f32), *side as f32);
                    pass.set_viewport(x, y, side, side, 0.0, 1.0);
                    pass.set_pipeline(&on.wipe);
                    pass.draw(0..3, 0..1);
                    self.draw_runs(&mut pass, runs, &on.shadow);
                    self.draw_copies(&mut pass, copies, [&on.shadow[2], &on.shadow[WITH_HOLES + 1]]);
                    if let Some(map) = smoke.filter(|_| plan.puffs > 0) {
                        pass.set_bind_group(1, &self.puff_group, &[]);
                        pass.set_pipeline(&on.smoke_before_lamp);
                        pass.draw(map * 6..map * 6 + 6, 0..plan.puffs);
                    }
                }
            });
        }
        for ((number, runs), copies) in plan.sun_runs.iter().zip(&plan.sun_copies) {
            let layer = &fixed.sun_layers[*number];
            paint!("sun shadows", &[], Some(depth_ops(layer, Some(wgpu::LoadOp::Clear(1.0)))), pass => {
                pass.set_bind_group(1, &fixed.materials, &[]);
                self.draw_runs(&mut pass, runs, &on.shadow);
                self.draw_copies(&mut pass, copies, [&on.shadow[2], &on.shadow[WITH_HOLES + 1]]);
                // The far map is kept from picture to picture, and the last one is for rain.
                if plan.puffs > 0 && *number < FAR_SUN && !cfg!(fault = "smoke_throws_no_shadow") {
                    let map = *number as u32 * 6;
                    pass.set_bind_group(1, &self.puff_group, &[]);
                    pass.set_pipeline(&on.smoke_shadow);
                    pass.draw(map..map + 6, 0..plan.puffs);
                }
            });
        }
        let depth = Some(depth_ops(&targets.depth, Some(wgpu::LoadOp::Clear(0.0))));
        paint!("depth", &[attachment(&targets.facing, CLEAR), attachment(&targets.moved, CLEAR)], depth, pass => {
            pass.set_bind_group(1, &fixed.materials, &[]);
            self.draw_runs(&mut pass, &plan.runs, &on.first);
            if !plan.asks {
                self.draw_copies(&mut pass, &plan.copies, [&on.first[2], &on.first[WITH_HOLES + 1]]);
            }
        });
        if plan.asks {
            compute!("find hidden", pass => {
                let (view, items) = (&fixed.view, &self.items.buffer);
                self.hidden.find(&self.gpu.device, &mut pass, view, items, &self.copied.buffer);
            });
            let more = wgpu::LoadOp::Load;
            let depth = Some(depth_ops(&targets.depth, Some(wgpu::LoadOp::Load)));
            paint!("depth", &[attachment(&targets.facing, more), attachment(&targets.moved, more)], depth, pass => {
                pass.set_bind_group(1, &fixed.materials, &[]);
                self.draw_found(&mut pass, plan, &on.first, [&on.first[2], &on.first[WITH_HOLES + 1]]);
            });
        }
        paint!("shade", &[attachment(&targets.shade[0], ANY)], None, pass => {
            pass.set_pipeline(&on.find_shade);
            pass.set_bind_group(1, &targets.find_shade, &[]);
            pass.draw(0..3, 0..1);
        });
        paint!("smooth shade", &[attachment(&targets.shade[1], ANY)], None, pass => {
            pass.set_pipeline(&on.smooth_shade);
            pass.set_bind_group(1, &targets.smooth_shade, &[]);
            pass.draw(0..3, 0..1);
        });
        compute!("light in the air", pass => {
            pass.set_bind_group(1, &fixed.cells_group, &[]);
            pass.set_pipeline(&on.find_lamps);
            pass.dispatch_workgroups(4, 3, 6);
            pass.set_pipeline(&on.find_lamps_around);
            pass.dispatch_workgroups(6, 3, 6);
            pass.set_bind_group(1, &fixed.air_groups[now], &[]);
            pass.set_pipeline(&on.light_air);
            pass.dispatch_workgroups(AIR[0] / 8, AIR[1] / 8, AIR[2] / 4);
            pass.set_bind_group(1, &fixed.add_air_groups[now], &[]);
            pass.set_pipeline(&on.add_air);
            pass.dispatch_workgroups(AIR[0] / 8, AIR[1] / 8, 1);
        });
        let sea = targets.behind.as_ref().filter(|_| plan.sea);
        if let Some((_, group)) = sea {
            paint!("sea moved", &[attachment(&targets.moved, wgpu::LoadOp::Load)], None, pass => {
                pass.set_bind_group(1, group, &[]);
                pass.set_bind_group(2, &targets.light_groups[now], &[]);
                pass.set_pipeline(&on.sea_moved);
                pass.draw(0..3, 0..1);
            });
        }
        let first_light = sea.map_or(&targets.light, |(behind, _)| behind);
        let mirrors = &targets.mirrors;
        let painted =
            [attachment(first_light, CLEAR), attachment(&mirrors[0], CLEAR), attachment(&mirrors[1], CLEAR)];
        paint!("surfaces", &painted, Some(depth_ops(&targets.depth, None)), pass => {
            pass.set_bind_group(1, &fixed.materials, &[]);
            pass.set_bind_group(2, &targets.light_groups[now], &[]);
            self.draw_runs(&mut pass, &plan.runs, &on.paint);
            if plan.asks {
                self.draw_found(&mut pass, plan, &on.paint, [&on.paint[2]; 2]);
            } else {
                self.draw_copies(&mut pass, &plan.copies, [&on.paint[2]; 2]);
            }
            pass.set_pipeline(&on.sky);
            pass.draw(0..3, 0..1);
        });
        paint!("trace mirrors", &[attachment(&targets.half_mirrors, ANY)], None, pass => {
            pass.set_pipeline(&on.trace_mirrors);
            pass.set_bind_group(1, &fixed.materials, &[]);
            pass.set_bind_group(2, &targets.trace_light[now], &[]);
            pass.set_bind_group(3, &targets.trace_mirrors, &[]);
            pass.draw(0..3, 0..1);
        });
        paint!("smooth mirrors", &[attachment(&targets.smooth_mirrors[now], ANY)], None, pass => {
            pass.set_pipeline(&on.smooth_mirrors);
            pass.set_bind_group(1, &targets.smooth_mirrors_groups[now], &[]);
            pass.draw(0..3, 0..1);
        });
        paint!("smooth mirrors", &[attachment(first_light, wgpu::LoadOp::Load)], None, pass => {
            pass.set_pipeline(&on.add_mirrors);
            pass.set_bind_group(1, &targets.add_mirrors_groups[now], &[]);
            pass.draw(0..3, 0..1);
        });
        let clouds = targets.clouds.as_ref().filter(|_| plan.clouds);
        if let Some(clouds) = clouds {
            let colors = [attachment(&clouds.light[now], ANY), attachment(&clouds.far[now], ANY)];
            paint!("clouds", &colors, None, pass => {
                pass.set_pipeline(&on.find_clouds);
                pass.set_bind_group(1, &clouds.find[now], &[]);
                pass.draw(0..3, 0..1);
            });
        }
        macro_rules! add_clouds {
            ($to:expr) => {
                if let Some(clouds) = clouds {
                    paint!("add clouds", &[attachment($to, wgpu::LoadOp::Load)], None, pass => {
                        pass.set_pipeline(&on.add_clouds);
                        pass.set_bind_group(1, &clouds.add[now], &[]);
                        pass.draw(0..3, 0..1);
                    });
                }
            };
        }
        if plan.under {
            add_clouds!(first_light);
        }
        if let Some((_, group)) = sea {
            paint!("sea", &[attachment(&targets.light, ANY)], None, pass => {
                pass.set_bind_group(1, group, &[]);
                pass.set_bind_group(2, &targets.light_groups[now], &[]);
                pass.set_pipeline(&on.sea);
                pass.draw(0..3, 0..1);
                if plan.streams > 0 {
                    pass.set_bind_group(3, &self.stream_group, &[]);
                    pass.set_pipeline(&on.stream);
                    pass.draw(0..6, 0..plan.streams);
                }
            });
        }
        if !plan.under {
            add_clouds!(&targets.light);
        }
        if plan.specks.alive > 0 {
            compute!("move specks", pass => {
                pass.set_bind_group(1, &targets.move_specks, &[]);
                if plan.specks.new > 0 {
                    pass.set_pipeline(&on.make_specks);
                    pass.dispatch_workgroups(plan.specks.new.div_ceil(64), 1, 1);
                }
                pass.set_pipeline(&on.move_specks);
                pass.dispatch_workgroups(plan.specks.alive.div_ceil(64), 1, 1);
            });
        }
        let load = wgpu::LoadOp::Load;
        paint!("clear things", &[attachment(&targets.light, load)], Some(depth_ops(&targets.depth, None)), pass => {
            pass.set_bind_group(1, &fixed.materials, &[]);
            pass.set_bind_group(2, &targets.light_groups[now], &[]);
            if plan.marks > 0 {
                pass.set_bind_group(1, &targets.marks_on, &[]);
                pass.set_bind_group(3, &self.marks_group, &[]);
                pass.set_pipeline(&on.marks);
                pass.draw(0..6, 0..plan.marks);
                pass.set_bind_group(1, &fixed.materials, &[]);
            }
            self.draw_runs(&mut pass, &plan.clear_runs, &on.clear);
            if plan.puffs > 0 {
                pass.set_bind_group(3, &self.puff_group, &[]);
                pass.set_pipeline(&on.puffs);
                pass.draw(0..6, 0..plan.puffs);
            }
            if plan.specks.alive > 0 {
                pass.set_bind_group(3, &fixed.speck_group, &[]);
                pass.set_pipeline(&on.specks);
                pass.draw(0..6, 0..plan.specks.alive);
            }
            if plan.rain > 0.0 && !plan.under {
                for (pipeline, most) in on.rain.iter().zip([DROPS, SPLASHES]) {
                    pass.set_pipeline(pipeline);
                    pass.draw(0..6, 0..(plan.rain * most) as u32);
                }
            }
        });
        paint!("steady edges", &[attachment(&targets.steady[now], ANY)], None, pass => {
            pass.set_pipeline(&on.steady);
            pass.set_bind_group(1, &targets.steady_groups[now], &[]);
            pass.draw(0..3, 0..1);
        });
        for (i, to) in targets.glow.iter().enumerate() {
            paint!("glow", &[attachment(to, ANY)], None, pass => {
                pass.set_pipeline(&on.glow_down);
                let from = if i == 0 { &targets.glow_groups[now] } else { &targets.glow_steps[i - 1] };
                pass.set_bind_group(1, from, &[]);
                pass.draw(0..3, 0..1);
            });
        }
        compute!("brightness", pass => {
            pass.set_pipeline(&on.get_used);
            pass.set_bind_group(1, &targets.get_used, &[]);
            pass.dispatch_workgroups(1, 1, 1);
            if plan.even {
                let across = [LEVELS[0] / 4, LEVELS[1] / 3];
                pass.set_pipeline(&on.find_levels);
                pass.set_bind_group(1, &targets.find_levels, &[]);
                pass.dispatch_workgroups(across[0], across[1], 1);
                pass.set_pipeline(&on.smooth_levels);
                pass.set_bind_group(1, &targets.smooth_levels, &[]);
                pass.dispatch_workgroups(across[0], across[1], LEVELS[2] / 4);
            }
        });
        for i in (0..GLOW_STEPS - 1).rev() {
            paint!("wide glow", &[attachment(&targets.glow[i], wgpu::LoadOp::Load)], None, pass => {
                pass.set_pipeline(&on.glow_up);
                let share = 0.62;
                pass.set_blend_constant(wgpu::Color { r: share, g: share, b: share, a: share });
                pass.set_bind_group(1, &targets.glow_steps[i + 1], &[]);
                pass.draw(0..3, 0..1);
            });
        }
        // Which of the pictures that can be developed is the newest.
        let mut newest = now;
        if plan.focus {
            paint!("focus", &[attachment(&targets.lens[0], ANY)], None, pass => {
                pass.set_pipeline(&on.focus);
                pass.set_bind_group(1, &targets.focus_groups[newest], &[]);
                pass.draw(0..3, 0..1);
            });
            newest = 2;
        }
        if plan.trace {
            paint!("traces", &[attachment(&targets.fastest, ANY)], None, pass => {
                pass.set_pipeline(&on.find_fastest);
                pass.set_bind_group(1, &targets.find_fastest, &[]);
                pass.draw(0..3, 0..1);
            });
            paint!("traces", &[attachment(&targets.lens[1], ANY)], None, pass => {
                pass.set_pipeline(&on.trace);
                pass.set_bind_group(1, &targets.trace_groups[newest], &[]);
                pass.draw(0..3, 0..1);
            });
            newest = 3;
        }
        // Keep highlights out of reflections, exposure, glow and the next picture's history.
        if !plan.silhouettes.is_empty() || !plan.clear_silhouettes.is_empty() {
            let depth = Some(depth_ops(&targets.depth, None));
            paint!("silhouettes", &[attachment(&mirrors[0], CLEAR)], depth, pass => {
                self.draw_runs(&mut pass, &plan.silhouettes, &on.silhouettes);
                self.draw_runs(&mut pass, &plan.clear_silhouettes, &on.clear_silhouettes);
            });
            paint!("rim", &[attachment(&targets.light, ANY)], None, pass => {
                pass.set_pipeline(&on.rim);
                pass.set_bind_group(1, &targets.rim_groups[newest], &[]);
                pass.draw(0..3, 0..1);
            });
            newest = 4;
        }
        if let Some(halves) = plan.blur {
            let mut from = &targets.blur_groups[newest];
            // Only the final glow (level zero) is still needed.
            let smaller = std::iter::once(&targets.half_mirrors).chain(&targets.glow[1..]);
            for (to, next) in smaller.zip(&targets.smaller).take(halves) {
                paint!("blur", &[attachment(to, ANY)], None, pass => {
                    pass.set_pipeline(&on.halve);
                    pass.set_bind_group(1, from, &[]);
                    pass.draw(0..3, 0..1);
                });
                from = next;
            }
            paint!("blur", &[attachment(&mirrors[1], ANY)], None, pass => {
                pass.set_pipeline(&on.blur);
                pass.set_bind_group(1, from, &[]);
                pass.draw(0..3, 0..1);
            });
            newest = 5;
        }
        paint!("develop", &[attachment(target, ANY)], None, pass => {
            pass.set_pipeline(&on.develop);
            pass.set_bind_group(1, &targets.develop_groups[newest], &[]);
            pass.draw(0..3, 0..1);
        });
        if let Some(watch) = &watch {
            watch.end(&mut work);
        }
        self.gpu.queue.submit([work.finish()]);
        if let Some(watch) = &mut watch {
            watch.read();
        }
        self.stopwatch = watch;
    }

    /// Draws to a picture in memory. For tests and tools outside the browser. Light needs a few pictures to
    /// arrive everywhere, so this draws `settle` of them first.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn draw_picture(&mut self, scene: &Scene, settle: u32) -> Result<Picture, String> {
        self.draw_film(scene, settle, |_, _| ())
    }

    /// As [`Self::draw_picture`], but something can change between the pictures that lead up to it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn draw_film(
        &mut self,
        scene: &Scene,
        settle: u32,
        mut change: impl FnMut(u32, &mut Scene),
    ) -> Result<Picture, String> {
        self.draw_changing(scene, settle, |i, scene, _| change(i, scene))
    }

    /// As [`Self::draw_film`], and the renderer itself can change too, such as the size of its pictures.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn draw_changing(
        &mut self,
        scene: &Scene,
        settle: u32,
        mut change: impl FnMut(u32, &mut Scene, &mut Self),
    ) -> Result<Picture, String> {
        let sheet = self.sheet();
        let mut scene = scene.clone();
        self.forget();
        scene.seconds = 0.0;
        for i in 0..=settle {
            scene.seconds += 0.25;
            change(i, &mut scene, self);
            self.draw(&scene, &sheet.view);
            self.wait_for_card()?;
        }
        self.read(&sheet)
    }

    /// Something to draw on that is as large as this renderer's pictures, where there is no window.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn sheet(&self) -> Sheet {
        let (width, height) = self.size;
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("picture"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Sheet { view: texture.create_view(&Default::default()), texture }
    }

    /// What was drawn on it.
    ///
    /// # Errors
    /// If the graphics card is gone.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(&self, sheet: &Sheet) -> Result<Picture, String> {
        let pixels = self.read_pixels(&sheet.texture, 4)?;
        Ok(Picture { width: sheet.texture.width(), height: sheet.texture.height(), pixels })
    }

    /// Returns once the graphics card has done all it was given.
    ///
    /// # Errors
    /// If the graphics card is gone.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait_for_card(&self) -> Result<(), String> {
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn read_pixels(&self, target: &wgpu::Texture, bytes_per_pixel: u32) -> Result<Vec<u8>, String> {
        let row_bytes = target.width() * bytes_per_pixel;
        let row = row_bytes.next_multiple_of(256);
        let copy = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: u64::from(row * target.height()),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut work = self.gpu.device.create_command_encoder(&Default::default());
        let layout =
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        let to = wgpu::TexelCopyBufferInfo { buffer: &copy, layout };
        work.copy_texture_to_buffer(target.as_image_copy(), to, target.size());
        self.gpu.queue.submit([work.finish()]);
        copy.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|error| error.to_string())?;
        let data = copy.slice(..).get_mapped_range().map_err(|error| error.to_string())?;
        let mut pixels = Vec::with_capacity((row_bytes * target.height()) as usize);
        for line in data.chunks_exact(row as usize) {
            pixels.extend_from_slice(&line[..row_bytes as usize]);
        }
        Ok(pixels)
    }
}

fn turn_stamp(q: Quat) -> u64 {
    q.to_array().into_iter().fold(5, |sum, part| stirred(sum, (part * 4096.0).round() as i64 as u64))
}

/// For numbers that name things. There are thousands in every picture, so one stir has to do.
#[derive(Default)]
struct Mixed(u64);

impl Hasher for Mixed {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|byte| self.write_u64(u64::from(*byte)));
    }

    fn write_u64(&mut self, number: u64) {
        self.0 = stirred(self.0, number);
    }
}

fn find<'a>(models: &'a [Loaded], made: &'a HashMap<u32, Loaded>, id: MeshId) -> Option<&'a Loaded> {
    match id.made_number() {
        Some(number) => made.get(&number),
        None => models.get(id.0 as usize),
    }
}

fn thing_of(body: &Body, mesh: Option<&Loaded>, still: bool, stamp: [u64; 5]) -> Thing {
    let scale = body.scale.x.max(body.scale.y).max(body.scale.z);
    Thing {
        at: body.at,
        turn: body.turn,
        size: body.scale,
        color: body.tint,
        glow: 0.0,
        // Bones can reach a little further than the model does at rest.
        reach: mesh.map_or(0.0, |mesh| mesh.reach) * scale * if body.bones.is_empty() { 1.0 } else { 1.3 },
        still,
        is_box: false,
        casts: body.casts && body.clear <= 0.0,
        clear: body.clear > 0.0,
        hidden: body.hidden,
        stamp: stamp.into_iter().fold(3, stirred),
    }
}

/// The nearest lamps matter most.
fn important(lights: &[Light]) -> Vec<Light> {
    let mut lights: Vec<_> =
        lights.iter().filter(|light| light.reach > 0.0 && light.strength > 0.0).copied().collect();
    if lights.len() > MOST_LIGHTS {
        let far = |light: &Light| light.at.length() - light.reach;
        lights.sort_by(|a, b| far(a).total_cmp(&far(b)));
        // The last ones are nearly out, so that nobody sees one come or go.
        let edge = far(&lights[MOST_LIGHTS]);
        lights.truncate(MOST_LIGHTS);
        lights.iter_mut().for_each(|light| {
            let far = light.at.length() - light.reach;
            light.strength *= ((edge - far) / 6.0).clamp(0.0, 1.0);
        });
    }
    lights
}

fn seen_by(eye: &crate::Eye, wide: f32, tall: f32) -> impl Fn(Vec3, f32) -> bool + use<> {
    let back = eye.turn.inverse();
    let (side, top) = ((1.0 + wide * wide).sqrt(), (1.0 + tall * tall).sqrt());
    move |at, reach| {
        let at = back.turn(at);
        let deep = -at.z;
        deep > -reach && at.x.abs() - deep * wide < reach * side && at.y.abs() - deep * tall < reach * top
    }
}

/// Adds things to the long list, all of one kind together.
fn gathered(
    which: &mut Vec<[u32; 2]>,
    things: impl Iterator<Item = u32>,
    map: u32,
    kind: impl Fn(u32) -> Kind,
) -> Vec<Run> {
    let mut all: Vec<(Kind, u32)> = things.map(|i| (kind(i), i)).collect();
    all.sort_unstable();
    in_order(which, all.into_iter(), map)
}

/// Adds things to the long list, in the order in which they come.
fn in_order(which: &mut Vec<[u32; 2]>, all: impl Iterator<Item = (Kind, u32)>, map: u32) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (kind, i) in all {
        match runs.last_mut() {
            Some(run) if run.kind == kind => run.count += 1,
            _ => runs.push(Run { kind, first: which.len() as u32, count: 1 }),
        }
        which.push([i, map]);
    }
    runs
}

/// What a map sees that looks at the eye from far away along `sun`. Its grid stands still in the place, so edges do not
/// crawl.
fn map_matrix(eye: DVec3, sun: Vec3, reach: f32) -> Matrix {
    let across = sun.cross(if sun.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).direction_or(Vec3::X);
    let up = across.cross(sun);
    let step = f64::from(2.0 * reach / SUN_SIZE as f32);
    let deep = if reach > SUN_DEPTH { FAR_SUN_DEPTH } else { SUN_DEPTH };
    let slip = |axis: Vec3| {
        let along = eye.dot(axis.wide());
        (along - (along / step).floor() * step) as f32
    };
    let mut out = [0.0; 16];
    for i in 0..3 {
        let part = |v: Vec3| v.to_array()[i];
        let column = [part(across) / reach, part(up) / reach, -part(sun) / deep, 0.0];
        out[i * 4..i * 4 + 4].copy_from_slice(&column);
    }
    out[12..].copy_from_slice(&[slip(across) / reach, slip(up) / reach, 0.5, 1.0]);
    out
}

/// How fast rain falls, in metres a second. The wind carries it along.
fn falling(scene: &Scene) -> Vec3 {
    scene.sky.up.direction_or(Vec3::Y) * -8.5 + scene.wind * 0.8
}

fn pack_clouds(air: &crate::Atmosphere) -> [f32; 20] {
    let Some(clouds) = &air.clouds else { return [0.0; 20] };
    let low = clouds.low.max(1.0);
    let (high, wide) = (clouds.high.clamp(low + 1.0, air.high.max(low + 1.0)), clouds.wide.max(1.0));
    // The noise fits onto itself, and the largest part of it does so after four times.
    let at = clouds.at.to_array().map(|part| (part / f64::from(wide)).rem_euclid(4.0) as f32);
    let q = clouds.turn;
    let whole = air.radius + high;
    let (middle, reach) = if whole <= CLOUD_REACH { (air.middle, whole) } else { (Vec3::ZERO, CLOUD_REACH) };
    let mut out = [0.0; 20];
    out[..4].copy_from_slice(&[low, high, clouds.thick, wide]);
    out[4..7].copy_from_slice(&[clouds.cover.clamp(0.0, 1.0), clouds.rain.clamp(0.0, 1.0), 1.0]);
    out[8..11].copy_from_slice(&at);
    out[12..16].copy_from_slice(&q.to_array());
    out[16..].copy_from_slice(&[middle.x, middle.y, middle.z, reach]);
    out
}

fn pack_streams(scene: &Scene) -> Vec<f32> {
    let point = |point: &crate::Stream| {
        let (at, side, flow) = (point.at, point.side, point.flow);
        let starts = f32::from(u8::from(point.starts));
        [at.x, at.y, at.z, starts, side.x, side.y, side.z, point.hides, flow.x, flow.y, flow.z, point.fall]
    };
    scene.streams.iter().flat_map(point).collect()
}

/// As many as `Mark` in mark.wgsl has.
const MARK_FLOATS: usize = 20;

fn pack_marks(scene: &Scene, all_around: bool) -> Vec<f32> {
    let ahead = scene.eye.turn.forward();
    let mut out = Vec::with_capacity(scene.marks.len() * MARK_FLOATS);
    for mark in &scene.marks {
        let [wide, high] = mark.size.map(|half| half.max(1e-3));
        let deep = mark.deep.max(1e-3);
        let reach = wide.max(high) + deep;
        // Behind the eye, or smaller than about a pixel.
        if !all_around && mark.at.dot(ahead) < -reach || mark.at.length() > reach * 900.0 {
            continue;
        }
        let way = mark.way.direction_or(Vec3::Y);
        let up = scene.sky.up.direction_or(Vec3::Y);
        let usual = if way.dot(up).abs() > 0.95 { ahead } else { up };
        let own = mark.top.length() > 1e-6 && !cfg!(fault = "tracks_turn_with_the_eye");
        let top = if own { mark.top.direction_or(usual) } else { usual };
        let side = Quat::around(way, mark.turn).turn(top.cross(way).direction_or(Vec3::X));
        out.extend([mark.at.x, mark.at.y, mark.at.z, wide, way.x, way.y, way.z, high]);
        out.extend([side.x, side.y, side.z, deep, mark.color.x, mark.color.y, mark.color.z, mark.alpha]);
        out.extend([f32::from(mark.kind as u8), mark.seed, mark.glow, mark.roughness.unwrap_or(-1.0)]);
    }
    out
}

fn pack_puffs(scene: &Scene) -> Vec<f32> {
    let ahead = scene.eye.turn.forward();
    let mut puffs: Vec<_> = scene.puffs.iter().map(|puff| (puff.at.dot(ahead), puff)).collect();
    // Smoke behind the eye still throws a shadow ahead of it.
    puffs.retain(|(far, puff)| *far > -puff.size - 30.0 && *far < 150.0);
    puffs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out = Vec::with_capacity(puffs.len() * 16);
    for (_, puff) in puffs {
        let (at, color, way) = (puff.at, puff.color, puff.way);
        out.extend([at.x, at.y, at.z, puff.size, color.x, color.y, color.z, puff.alpha]);
        let kind = f32::from(puff.kind as u8);
        // Flames have a clock instead. It starts again after an hour, or its steps would get rough.
        let turn =
            if puff.kind == crate::PuffKind::Flame { (scene.seconds % 3600.0) as f32 } else { puff.turn };
        out.extend([way.x, way.y, way.z, turn, puff.glow, kind, puff.seed, puff.soft]);
    }
    out
}

fn scene_group(device: &wgpu::Device, on: &Layouts, fixed: &Fixed, buffers: [&Growing; 4]) -> BindGroup {
    let [items, bones, maps, lights] = buffers.map(|growing| growing.buffer.as_entire_binding());
    let things = [
        (0, fixed.view.as_entire_binding()),
        (1, items),
        (2, bones),
        (3, maps),
        (4, lights),
        (5, fixed.sides.as_entire_binding()),
        (6, seen(&fixed.thin)),
        (7, seen(&fixed.spread)),
        (8, seen(&fixed.domes)),
        (9, seen(&fixed.far_air)),
        (10, wgpu::BindingResource::Sampler(&fixed.smooth)),
        (11, seen(&fixed.cloud_map)),
        (13, wgpu::BindingResource::Sampler(&fixed.again)),
    ];
    group(device, &on.scene, &things)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_beam_at_the_eye_lights_a_wall_without_speckles() {
    use crate::{Eye, Item, Look, Shows, wait};

    let eye = Eye { at: DVec3::ZERO, turn: Quat::NONE, field_of_view: 1.0 };
    let mut scene = Scene::empty(eye);
    scene.sky.sun_strength = 0.0;
    scene.look = Look {
        shows: Shows::Lamps,
        adapts: 0.0,
        even: 0.0,
        glow: 0.0,
        grain: 0.0,
        corners: 0.0,
        contrast: 1.0,
        ..Look::default()
    };
    scene.items.push(Item {
        at: -Vec3::Z * 6.1,
        size: Vec3::new(20.0, 20.0, 0.2),
        roughness: 0.7,
        ..Item::default()
    });
    // With the beam exactly at the eye, dot(v, h) can round above one anywhere on the wall.
    scene.lights.push(Light {
        at: eye.at.narrow(),
        way: eye.turn.forward(),
        cone: 0.7,
        strength: 45.0,
        reach: 40.0,
        air: 0.0,
        shadows: false,
        ..Light::default()
    });
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let (gpu, adapter) = wait(Gpu::open(&instance, None)).unwrap();
    println!("drawing on {}", adapter.get_info().name);
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 320, 180);
    let picture = renderer.draw_picture(&scene, 0).unwrap();
    let light = renderer.read_pixels(renderer.targets.light.texture(), 8).unwrap();
    // Positive binary16 values sort by their bits. Below 1.0 excludes infinities, NaNs and blown highlights.
    for (i, pixel) in light.as_chunks::<8>().0.iter().enumerate() {
        for &channel in pixel[..6].as_chunks::<2>().0 {
            let bits = u16::from_le_bytes(channel);
            assert!(bits < 0x3c00, "unexpected wall light at pixel {i}: {bits:#06x}");
        }
    }

    let (w, h) = (picture.width, picture.height);
    let center = picture.pixel(w / 2, h / 2)[1];
    assert!(center > 140 && picture.pixel(0, 0)[1] < 10, "the beam should light the middle of the wall");
    let (mut peak, mut jump) = (0, 0);
    for y in 0..h {
        for x in 0..w {
            let rgb = picture.pixel(x, y);
            peak = peak.max(rgb[0]).max(rgb[1]).max(rgb[2]);
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    for (here, near) in rgb.into_iter().zip(picture.pixel(nx, ny)) {
                        jump = jump.max(here.abs_diff(near));
                    }
                }
            }
        }
    }
    println!("wall centre {center}, peak {peak}, largest step in a 3 by 3 neighbourhood {jump}");
    assert!(peak < 215, "a white speckle reached {peak}");
    assert!(jump < 16, "a speckle differs from its neighbour by {jump}");
}
