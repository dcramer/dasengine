//! What imported models wear. All of it lies in large stacks of textures, because a browser cannot switch textures in the
//! middle of drawing.
//!
//! A game can have thousands of skins, and a card has no room for all of them in full. So each has a small picture that is
//! always there, and those that are near and large get one of a fixed number of full ones. Who needs one most gets it.

use crate::{
    Gpu,
    kit::{self, Slot, group, seen},
};
use das_asset::{FIRST_SKIN, POINT_BYTES, SIZES, SKIN, Size, UV_REACH, blocks};
use das_math::Vec3;
use wgpu::{BindGroup, BindGroupLayout, BufferUsages, TextureFormat, TextureUsages};

/// So many are in one bank. A point has 192 numbers for them, of which the last few mean something else.
const BANK: usize = 188;
const BANKS: usize = 16;
/// So many can be worn at the most.
const MOST: usize = BANKS * BANK;
/// The shader counts materials from the first skin on, with gaps between the banks. See `skins_ready` in shape.wgsl.
const PLACES: usize = (BANKS - 1) * 256 + BANK;
/// Every skin that is worn is always there from this size on, which is 128 by 128. Finer ones only are where they are needed.
pub(crate) const SMALL: usize = 3;
/// At most so many pictures are there in full. All of them take 540 MB, if the card reads packed textures.
const FULL: u32 = 192;
/// How many layers a stack has at the most, if the card can. All of the small pictures then take 90 MB.
pub(crate) const LAYERS: u32 = 2048;
/// One takes the place of another only if it is this much further from what it needs, in sizes. Or two would take turns.
const RATHER: f32 = 0.5;
/// How much finer a skin gets with every picture, in sizes, so that nobody sees it change.
const CLEARS: f32 = 0.12;

/// Which material a skin is. A point has one byte for it, and that is not enough for a large game, so there are 16 banks.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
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

    /// Changes how much of a metal a point is, and its material. It is a metal in steps of a 15th, and what is left says the
    /// bank.
    pub fn write(self, metal: &mut u8, material: &mut u8) {
        let bank = (self.0 >> 8) as u8;
        *metal = *metal & 240 | if cfg!(fault = "the_second_bank_wears_the_first") { 0 } else { bank };
        *material = (self.0 & 255) as u8;
    }

    /// What [`write`](Self::write) wrote, or `None` for a material that is no skin.
    fn read(metal: u8, material: u8) -> Option<Self> {
        let is_skin = material >= FIRST_SKIN && usize::from(material - FIRST_SKIN) < BANK;
        is_skin.then(|| Self(u16::from(metal & 15) << 8 | u16::from(material)))
    }
}

/// How finely a mesh wears a skin: so many of its widths lie on one metre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Worn {
    skin: Number,
    per_metre: f32,
}

/// What a mesh wears. It looks at some of the triangles of a large one.
pub(crate) fn worn(points: &[u8], order: &[u32]) -> Vec<Worn> {
    const LOOKS: usize = 4000;
    let mut all: Vec<(Number, f32, f32)> = Vec::new();
    let points = points.as_chunks::<POINT_BYTES>().0;
    let triangles = order.as_chunks::<3>().0;
    for corners in triangles.iter().step_by(triangles.len().div_ceil(LOOKS).max(1)) {
        let [Some(a), Some(b), Some(c)] = corners.map(|i| points.get(i as usize)) else { continue };
        let Some(skin) = Number::read(a[29], a[31]) else { continue };
        let at = |p: &[u8; POINT_BYTES]| {
            Vec3::from_array([0, 4, 8].map(|i| f32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]])))
        };
        let uv = |p: &[u8; POINT_BYTES]| {
            [20, 22].map(|i| f32::from(i16::from_le_bytes([p[i], p[i + 1]])) / 32767.0 * UV_REACH)
        };
        let surface = (at(b) - at(a)).cross(at(c) - at(a)).length();
        let ([ax, ay], [bx, by], [cx, cy]) = (uv(a), uv(b), uv(c));
        let picture = ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)).abs();
        match all.iter_mut().find(|(known, ..)| *known == skin) {
            Some(own) => (own.1, own.2) = (own.1 + picture, own.2 + surface),
            None => all.push((skin, picture, surface)),
        }
    }
    let worn = |(skin, picture, surface): (Number, f32, f32)| Worn {
        skin,
        per_metre: if surface > 0.0 { (picture / surface).sqrt() } else { 0.0 },
    };
    all.into_iter().map(worn).collect()
}

/// How many skins there are, and how sharp.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkinCount {
    /// Skins that something on the card wears.
    pub worn: usize,
    /// Pictures that are there in full. A skin with holes or glow has two.
    pub full: usize,
    /// So many can be.
    pub room: usize,
    /// Skins that should be finer than they are.
    pub soft: usize,
}

/// One picture of a skin.
struct Picture {
    /// Its layer among the small ones, and the finest size that has arrived there.
    small: u32,
    small_there: usize,
    /// Its layer among the full ones, and the finest size that has arrived there.
    full: Option<(u32, usize)>,
    /// How fine it is shown. It comes closer to what is there with every picture.
    shown: f32,
    /// Its file has nothing finer than what is there.
    ends: bool,
}

struct Skin {
    /// The second is for holes and glow.
    pictures: Vec<Picture>,
    /// How many sizes finer than the small ones it should be, as far as anybody knows.
    needs: f32,
    /// Whether anything that wears it has been in a picture.
    was_seen: bool,
}

pub(crate) struct Skins {
    /// Colour with roughness, and slopes: small ones, and full ones.
    small: [wgpu::Texture; 2],
    full: [wgpu::Texture; 2],
    /// How many small layers are in use.
    pub count: u32,
    /// Who has each full layer: a skin, and which of its pictures.
    places: Vec<Option<(usize, usize)>>,
    /// At most so many.
    most: u32,
    skins: Vec<Skin>,
    ready_there: wgpu::Buffer,
    /// Whether the card reads packed textures itself.
    packed: bool,
}

/// What the binding of surfaces needs besides the skins.
pub(crate) struct Surfaces {
    /// Colours, and then forms.
    pub stack: wgpu::TextureView,
    pub again: wgpu::Sampler,
    /// Materials in layers. See [`das_model::layers`].
    pub layers: wgpu::Buffer,
}

pub(crate) const SLOTS: [(u32, Slot); 8] = [
    (0, Slot::PictureStack),
    (2, Slot::Smooth),
    (3, Slot::PictureStack),
    (4, Slot::PictureStack),
    (5, Slot::Uniform),
    (6, Slot::Uniform),
    (7, Slot::PictureStack),
    (8, Slot::PictureStack),
];

impl Skins {
    pub fn new(gpu: &Gpu) -> Self {
        let packed = gpu.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let ready_there = kit::buffer(&gpu.device, "ready skins", PLACES as u64 * 16, BufferUsages::UNIFORM);
        let nothing = [[-1.0, SIZES as f32, -1.0, SIZES as f32]; PLACES];
        gpu.queue.write_buffer(&ready_there, 0, kit::bytes(&nothing));
        // Something has to be there, even in a game without any. It is as small as can be.
        let [small, full] = [stacks(gpu, packed, 1, 4, 1), stacks(gpu, packed, 1, 4, 1)];
        let (places, skins) = (Vec::new(), Vec::new());
        Self { small, full, count: 0, places, most: FULL, skins, ready_there, packed }
    }

    pub fn group(&self, gpu: &Gpu, on: &BindGroupLayout, surfaces: &Surfaces) -> BindGroup {
        let view = |stack: &wgpu::Texture| {
            stack.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        };
        let (full, small) = (self.full.each_ref().map(view), self.small.each_ref().map(view));
        let things = [
            (0, seen(&surfaces.stack)),
            (2, wgpu::BindingResource::Sampler(&surfaces.again)),
            (3, seen(&full[0])),
            (4, seen(&full[1])),
            (5, self.ready_there.as_entire_binding()),
            (6, surfaces.layers.as_entire_binding()),
            (7, seen(&small[0])),
            (8, seen(&small[1])),
        ];
        group(&gpu.device, on, &things)
    }

    /// At most so many pictures are there in full from now on. For tests and for cards with little memory. Only before the
    /// first skin.
    pub fn keep_at_most(&mut self, pictures: u32) {
        self.most = pictures.clamp(1, LAYERS);
    }

    /// Makes room for one more, with a second picture for its `holes` and glow or without, and says which material it is.
    /// The binding has to be made again.
    pub fn add(&mut self, gpu: &Gpu, holes: bool) -> Result<Number, String> {
        let (first, count) = (self.count, self.count + 1 + u32::from(holes));
        let number = self.skins.len();
        let layers = gpu.device.limits().max_texture_array_layers.min(LAYERS);
        if number >= MOST || count > layers {
            return Err(format!(
                "{} skins in {count} pictures are too many. {MOST} fit, and {layers} pictures, of which those with holes or glow take two. Leave some out, or let models share",
                number + 1
            ));
        }
        if count > self.small[0].depth_or_array_layers() || first == 0 {
            let room = (count * 2).next_multiple_of(32).min(layers);
            let new = stacks(gpu, self.packed, room, SKIN as u32 >> SMALL, (SIZES - SMALL) as u32);
            self.small = moved(gpu, &self.small, new, first);
        }
        self.count = count;
        let picture =
            |small| Picture { small, small_there: SIZES, full: None, shown: SIZES as f32, ends: false };
        self.skins.push(Skin {
            pictures: (first..count).map(picture).collect(),
            needs: 0.0,
            was_seen: false,
        });
        self.tell(gpu, number);
        Ok(Number::new(number))
    }

    /// Tells the shader about one skin. A layer below 0 is one of the small ones.
    fn tell(&self, gpu: &Gpu, skin: usize) {
        let told = |which: usize| {
            let Some(own) = self.skins[skin].pictures.get(which) else { return [-1.0, SIZES as f32] };
            match own.full {
                Some((layer, _)) => [layer as f32, own.shown],
                None => [-1.0 - own.small as f32, own.small_there as f32],
            }
        };
        let ([a, b], [c, d]) = (told(0), told(1));
        gpu.queue.write_buffer(
            &self.ready_there,
            Number::new(skin).place() as u64 * 16,
            kit::bytes(&[[a, b, c, d]]),
        );
    }

    /// Whose full picture is needed least.
    fn least_needed(&self) -> Option<(usize, f32)> {
        let needs = |(layer, own): (usize, &Option<(usize, usize)>)| {
            own.map(|(skin, _)| (layer, self.skins[skin].needs))
        };
        self.places.iter().enumerate().filter_map(needs).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whether a finer size of this picture would find room now.
    pub fn takes_full(&self, (material, holes): (Number, bool)) -> bool {
        let Some(skin) = self.skins.get(material.before()) else { return false };
        let Some(own) = skin.pictures.get(usize::from(holes)) else { return false };
        let is_free = || self.places.len() < self.most as usize || self.places.contains(&None);
        let is_more = || self.least_needed().is_some_and(|(_, needs)| needs + RATHER < skin.needs);
        own.full.is_some() || is_free() || is_more()
    }

    /// Makes room for all of a picture. The binding has to be made again if this gives true.
    fn make_full(&mut self, gpu: &Gpu, skin: usize, which: usize) -> bool {
        let mut is_new = false;
        let layer = match self.places.iter().position(Option::is_none) {
            Some(layer) => layer,
            None if self.places.len() < self.most as usize => {
                let count = self.places.len() as u32;
                if count >= self.full[0].depth_or_array_layers() || count == 0 {
                    let room = (count * 2).max(16).min(self.most);
                    let new = stacks(gpu, self.packed, room, SKIN as u32, SIZES as u32);
                    self.full = moved(gpu, &self.full, new, count);
                    is_new = true;
                }
                self.places.push(None);
                self.places.len() - 1
            }
            None => {
                let Some((layer, _)) = self.least_needed() else { return false };
                if let Some((other, which)) = self.places[layer].take() {
                    // It stays there as a small one.
                    let left = &mut self.skins[other].pictures[which];
                    (left.full, left.ends) = (None, false);
                    if !cfg!(fault = "a_skin_that_left_shows_who_came") {
                        self.tell(gpu, other);
                    }
                }
                layer
            }
        };
        self.places[layer] = Some((skin, which));
        let own = &mut self.skins[skin];
        let was_seen = own.was_seen;
        let own = &mut own.pictures[which];
        own.full = Some((layer as u32, own.small_there));
        own.shown = if was_seen { own.small_there as f32 } else { SIZES as f32 };
        // The small sizes are there already.
        let mut work = gpu.device.create_command_encoder(&Default::default());
        for (small, full) in self.small.iter().zip(&self.full) {
            for number in own.small_there..SIZES {
                let place = |texture, mip_level, z| wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level,
                    origin: wgpu::Origin3d { x: 0, y: 0, z },
                    aspect: wgpu::TextureAspect::All,
                };
                let wide = SKIN as u32 >> number;
                work.copy_texture_to_texture(
                    place(small, (number - SMALL) as u32, own.small),
                    place(full, number as u32, layer as u32),
                    wgpu::Extent3d { width: wide, height: wide, depth_or_array_layers: 1 },
                );
            }
        }
        gpu.queue.submit([work.finish()]);
        is_new
    }

    /// One size of a skin, or of its `holes`, has arrived. They come from small to large. One that finds no room is left out.
    /// The binding has to be made again if this gives true.
    pub fn fill(&mut self, gpu: &Gpu, (material, holes): (Number, bool), number: usize, size: &Size) -> bool {
        let skin = material.before();
        let which = usize::from(holes && !cfg!(fault = "glow_is_painted_over_the_skin"));
        if self.skins.get(skin).is_none_or(|skin| skin.pictures.len() <= which) {
            return false;
        }
        let wide = SKIN as u32 >> number;
        let blocks = (wide as usize / 4).pow(2);
        if number >= SIZES || size.color.len() != blocks * 16 {
            return false;
        }
        let mut is_new = false;
        if number < SMALL && self.skins[skin].pictures[which].full.is_none() {
            if !self.takes_full((material, holes)) {
                return false;
            }
            is_new = self.make_full(gpu, skin, which);
        }
        let own = &mut self.skins[skin].pictures[which];
        if number >= SMALL {
            own.small_there = own.small_there.min(number);
            write(gpu, self.packed, &self.small, (number - SMALL, own.small), wide, size);
        }
        if let Some((layer, there)) = &mut own.full {
            *there = (*there).min(number);
            write(gpu, self.packed, &self.full, (number, *layer), wide, size);
            if !self.skins[skin].was_seen {
                self.skins[skin].pictures[which].shown = number as f32;
            }
        }
        self.tell(gpu, skin);
        is_new
    }

    /// Before a picture. What has arrived is shown a little finer than in the last one.
    pub fn clear_up(&mut self, gpu: &Gpu) {
        for skin in 0..self.skins.len() {
            let mut changes = false;
            for own in &mut self.skins[skin].pictures {
                let Some((_, there)) = own.full else { continue };
                if own.shown > there as f32 {
                    own.shown = (own.shown.min(SMALL as f32 + 1.0) - CLEARS).max(there as f32);
                    changes = true;
                }
            }
            if changes {
                self.tell(gpu, skin);
            }
        }
    }

    /// Nobody needs anything, until [`need`](Self::need) says so.
    pub fn forget_needs(&mut self) {
        self.skins.iter_mut().for_each(|skin| skin.needs = 0.0);
    }

    /// Something wears these, and one metre of it is `pixels` wide on the screen at most.
    pub fn need(&mut self, worn: &[Worn], pixels: f32) {
        for Worn { skin, per_metre } in worn {
            let Some(own) = self.skins.get_mut(skin.before()) else { continue };
            // Of the whole picture so many points would be seen. Half a size more, because parts of it are nearer or finer.
            let points = pixels / per_metre.max(1e-4);
            let needs = (points.max(1.0) / (SKIN >> SMALL) as f32).log2() + 0.5;
            own.needs = own.needs.max(needs.clamp(0.0, SMALL as f32));
            own.was_seen = true;
        }
    }

    /// Pictures that should be finer, the most urgent first, and the finest size that each has.
    pub fn wanted(&self) -> Vec<((Number, bool), usize)> {
        let mut all = Vec::new();
        for (before, skin) in self.skins.iter().enumerate().filter(|(_, skin)| skin.needs > 0.0) {
            for (which, own) in skin.pictures.iter().enumerate() {
                let there = own.full.map_or(own.small_there, |(_, there)| there);
                let short = skin.needs - (SMALL as f32 - there as f32);
                if short > 0.0 && there > 0 && !own.ends {
                    all.push((short, ((Number::new(before), which > 0), there)));
                }
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.into_iter().map(|(_, one)| one).collect()
    }

    /// Its file has nothing finer than what is there now.
    pub fn has_all(&mut self, (material, holes): (Number, bool)) {
        let own = self.skins.get_mut(material.before());
        if let Some(own) = own.and_then(|skin| skin.pictures.get_mut(usize::from(holes))) {
            own.ends = true;
        }
    }

    pub fn how_many(&self) -> SkinCount {
        SkinCount {
            worn: self.skins.len(),
            full: self.places.iter().flatten().count(),
            room: self.most as usize,
            soft: self.wanted().iter().filter(|((_, holes), _)| !holes).count(),
        }
    }
}

/// Hands one size to the card.
fn write(
    gpu: &Gpu,
    packed: bool,
    to: &[wgpu::Texture; 2],
    (mip, layer): (usize, u32),
    wide: u32,
    size: &Size,
) {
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
        let whole = if packed { None } else { Some(unpack(data, which == 1)) };
        // A row of packed blocks is as many bytes as a row of points: 16 for 4 of them.
        let bytes_per_row = wide * 4;
        let rows = if packed { wide / 4 } else { wide };
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &to[which],
                mip_level: mip as u32,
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
}

/// Copies the first layers into a larger stack, which takes the place of the old one.
fn moved(gpu: &Gpu, old: &[wgpu::Texture; 2], new: [wgpu::Texture; 2], layers: u32) -> [wgpu::Texture; 2] {
    if layers > 0 {
        let mut work = gpu.device.create_command_encoder(&Default::default());
        for (old, new) in old.iter().zip(&new) {
            for mip in 0..old.mip_level_count() {
                let at = |texture| wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: mip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                };
                let wide = old.width() >> mip;
                let size = wgpu::Extent3d { width: wide, height: wide, depth_or_array_layers: layers };
                work.copy_texture_to_texture(at(old), at(new), size);
            }
        }
        gpu.queue.submit([work.finish()]);
    }
    old.iter().for_each(wgpu::Texture::destroy);
    new
}

fn stacks(gpu: &Gpu, packed: bool, layers: u32, wide: u32, mips: u32) -> [wgpu::Texture; 2] {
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
            for metal in [0, 1, 130, 255] {
                let (mut to, mut material) = (metal, 0);
                Number::new(before).write(&mut to, &mut material);
                points.push((
                    [0, to, 0, material],
                    f32::from(metal / 16) / 15.0,
                    Number::new(before).place() + 64,
                ));
                assert_eq!(Number::new(before).before(), before);
                assert_eq!(Number::read(to, material), Some(Number::new(before)));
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
