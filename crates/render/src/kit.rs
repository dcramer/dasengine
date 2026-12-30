//! Short ways to say the long things that a graphics card wants to hear.

use wgpu::{
    BindGroup, BindGroupLayout, BindingResource, BindingType, Buffer, BufferUsages, Device, ShaderStages,
    Texture, TextureFormat, TextureUsages, TextureView, TextureViewDimension,
};

pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;
pub const LIGHT: TextureFormat = TextureFormat::Rgba16Float;
pub const PAIR: TextureFormat = TextureFormat::Rg16Float;

/// What a shader finds behind a number.
#[derive(Clone, Copy)]
pub enum Slot {
    Uniform,
    Read,
    Write,
    Picture,
    PictureStack,
    Volume,
    Depth,
    DepthStack,
    Compare,
    Smooth,
    Store(TextureFormat),
    StoreStack(TextureFormat),
    StoreVolume(TextureFormat),
}

pub fn layout(
    device: &Device,
    label: &str,
    visibility: ShaderStages,
    slots: &[(u32, Slot)],
) -> BindGroupLayout {
    let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
    let texture = |view_dimension, depth: bool| BindingType::Texture {
        sample_type: if depth {
            wgpu::TextureSampleType::Depth
        } else {
            wgpu::TextureSampleType::Float { filterable: true }
        },
        view_dimension,
        multisampled: false,
    };
    let store = |format, view_dimension| BindingType::StorageTexture {
        access: wgpu::StorageTextureAccess::WriteOnly,
        format,
        view_dimension,
    };
    let entries: Vec<_> = slots
        .iter()
        .map(|(binding, slot)| wgpu::BindGroupLayoutEntry {
            binding: *binding,
            visibility,
            ty: match *slot {
                Slot::Uniform => buffer(wgpu::BufferBindingType::Uniform),
                Slot::Read => buffer(wgpu::BufferBindingType::Storage { read_only: true }),
                Slot::Write => buffer(wgpu::BufferBindingType::Storage { read_only: false }),
                Slot::Picture => texture(TextureViewDimension::D2, false),
                Slot::PictureStack => texture(TextureViewDimension::D2Array, false),
                Slot::Volume => texture(TextureViewDimension::D3, false),
                Slot::Depth => texture(TextureViewDimension::D2, true),
                Slot::DepthStack => texture(TextureViewDimension::D2Array, true),
                Slot::Compare => BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                Slot::Smooth => BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                Slot::Store(format) => store(format, TextureViewDimension::D2),
                Slot::StoreStack(format) => store(format, TextureViewDimension::D2Array),
                Slot::StoreVolume(format) => store(format, TextureViewDimension::D3),
            },
            count: None,
        })
        .collect();
    device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

pub fn group(device: &Device, layout: &BindGroupLayout, things: &[(u32, BindingResource)]) -> BindGroup {
    let entries: Vec<_> = things
        .iter()
        .map(|(binding, resource)| wgpu::BindGroupEntry { binding: *binding, resource: resource.clone() })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
}

pub fn seen(view: &TextureView) -> BindingResource<'_> {
    BindingResource::TextureView(view)
}

pub fn buffer(device: &Device, label: &str, size: u64, usage: BufferUsages) -> Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size.max(16).next_multiple_of(16),
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub struct Shape {
    pub size: [u32; 3],
    pub format: TextureFormat,
    pub mips: u32,
    pub volume: bool,
    /// Written by a compute shader.
    pub stored: bool,
    /// Filled from memory.
    pub filled: bool,
}

impl Shape {
    pub fn flat(width: u32, height: u32, format: TextureFormat) -> Self {
        let size = [width.max(1), height.max(1), 1];
        Self { size, format, mips: 1, volume: false, stored: false, filled: false }
    }

    pub fn make(&self, device: &Device, label: &str) -> Texture {
        let mut usage = TextureUsages::TEXTURE_BINDING;
        if self.stored {
            usage |= TextureUsages::STORAGE_BINDING;
        } else if !self.volume {
            usage |= TextureUsages::RENDER_ATTACHMENT;
        }
        if self.filled {
            usage |= TextureUsages::COPY_DST;
        }
        // Tests can inspect the light before tone mapping and conversion to bytes.
        #[cfg(test)]
        if self.format == LIGHT {
            usage |= TextureUsages::COPY_SRC;
        }
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: self.size[0],
                height: self.size[1],
                depth_or_array_layers: self.size[2],
            },
            mip_level_count: self.mips,
            sample_count: 1,
            dimension: if self.volume { wgpu::TextureDimension::D3 } else { wgpu::TextureDimension::D2 },
            format: self.format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    pub fn view(&self, device: &Device, label: &str) -> TextureView {
        self.make(device, label).create_view(&Default::default())
    }
}

pub fn shader(device: &Device, label: &str, parts: &[&str]) -> wgpu::ShaderModule {
    let code = parts.join("\n");
    // A browser says what is wrong by itself. Here we have to ask, and to wait for the answer. A finished game does not:
    // its shaders were tried before, and a mistake would still end it, only with fewer words.
    #[cfg(all(not(target_arch = "wasm32"), any(debug_assertions, test)))]
    if let Err(problem) = wgpu::naga::front::wgsl::parse_str(&code) {
        panic!("{label} is not valid: {}", problem.emit_to_string_with_path(&code, label));
    }
    #[cfg(all(not(target_arch = "wasm32"), any(debug_assertions, test)))]
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(code.into()),
    });
    #[cfg(all(not(target_arch = "wasm32"), any(debug_assertions, test)))]
    if crate::wait(scope.pop()).is_some() {
        let messages = crate::wait(module.get_compilation_info()).messages;
        let text: Vec<_> = messages.into_iter().map(|message| message.message).collect();
        panic!("{label} is not valid: {}", text.join("\n"));
    }
    module
}

fn pipeline_layout(device: &Device, groups: &[&BindGroupLayout]) -> wgpu::PipelineLayout {
    let groups: Vec<_> = groups.iter().map(|group| Some(*group)).collect();
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &groups,
        immediate_size: 0,
    })
}

pub fn compute(
    gpu: &crate::Gpu,
    code: &wgpu::ShaderModule,
    entry: &str,
    groups: &[&BindGroupLayout],
) -> wgpu::ComputePipeline {
    gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout(&gpu.device, groups)),
        module: code,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: gpu.pipelines(),
    })
}

/// How triangles become pixels.
pub struct Paint<'a> {
    pub code: &'a wgpu::ShaderModule,
    pub vertex: &'a str,
    pub fragment: Option<&'a str>,
    pub groups: &'a [&'a BindGroupLayout],
    pub points: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub targets: &'a [(TextureFormat, Option<wgpu::BlendState>)],
    /// How to compare, and whether to write.
    pub depth: Option<(wgpu::CompareFunction, bool)>,
    pub bias: wgpu::DepthBiasState,
    pub both_sides: bool,
}

impl Paint<'_> {
    pub fn make(&self, gpu: &crate::Gpu) -> wgpu::RenderPipeline {
        let targets: Vec<_> = self
            .targets
            .iter()
            .map(|(format, blend)| {
                Some(wgpu::ColorTargetState {
                    format: *format,
                    blend: *blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })
            })
            .collect();
        gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.fragment.unwrap_or(self.vertex)),
            layout: Some(&pipeline_layout(&gpu.device, self.groups)),
            vertex: wgpu::VertexState {
                module: self.code,
                entry_point: Some(self.vertex),
                compilation_options: Default::default(),
                buffers: self.points,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: if self.both_sides { None } else { Some(wgpu::Face::Back) },
                ..Default::default()
            },
            depth_stencil: self.depth.map(|(compare, write)| wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil: Default::default(),
                bias: self.bias,
            }),
            multisample: Default::default(),
            fragment: self.fragment.map(|entry| wgpu::FragmentState {
                module: self.code,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: gpu.pipelines(),
        })
    }
}

/// Safety: only for types that are nothing but numbers without gaps.
pub trait Plain: Copy {}
impl Plain for f32 {}
impl Plain for u32 {}
impl Plain for u16 {}
impl Plain for i32 {}
impl<T: Plain, const N: usize> Plain for [T; N] {}

pub fn bytes<T: Plain>(list: &[T]) -> &[u8] {
    // Safety: see `Plain`. Bytes have no alignment.
    unsafe { std::slice::from_raw_parts(list.as_ptr().cast(), size_of_val(list)) }
}

/// A buffer that grows with what is written to it.
pub struct Growing {
    pub buffer: Buffer,
    label: &'static str,
}

impl Growing {
    pub fn new(device: &Device, label: &'static str, size: u64, usage: BufferUsages) -> Self {
        Self { buffer: buffer(device, label, size, usage), label }
    }

    /// Makes room for so many bytes that the graphics card writes itself.
    pub fn room(&mut self, gpu: &crate::Gpu, size: u64) {
        if size > self.buffer.size() {
            self.buffer = buffer(&gpu.device, self.label, size.next_power_of_two(), self.buffer.usage());
        }
    }

    /// Says whether it had to be made anew, so that groups that hold it must be too.
    pub fn write<T: Plain>(&mut self, gpu: &crate::Gpu, list: &[T]) -> bool {
        let data = bytes(list);
        let grows = data.len() as u64 > self.buffer.size();
        if grows {
            let size = (data.len() as u64).next_power_of_two();
            self.buffer = buffer(&gpu.device, self.label, size, self.buffer.usage());
        }
        if !data.is_empty() {
            gpu.queue.write_buffer(&self.buffer, 0, data);
        }
        grows
    }
}

/// Changes a shader for a planted fault. If the shader no longer has that text it does not build, because a fault that
/// changes nothing would say that no test notices it.
#[allow(unused_macros)] // Only faults use it.
macro_rules! planted {
    ($text:expr, $file:literal, $old:literal, $new:literal) => {{
        const {
            assert!(
                $crate::kit::holds(include_str!($file), $old),
                "this planted fault changes nothing: the shader no longer has that text"
            )
        };
        $text.replace($old, $new)
    }};
}
#[allow(unused_imports)]
pub(crate) use planted;

#[allow(dead_code)] // As above.
pub(crate) const fn holds(text: &str, part: &str) -> bool {
    let (text, part) = (text.as_bytes(), part.as_bytes());
    let mut start = 0;
    while start + part.len() <= text.len() {
        let mut same = 0;
        while same < part.len() && text[start + same] == part[same] {
            same += 1;
        }
        if same == part.len() {
            return true;
        }
        start += 1;
    }
    false
}

#[test]
fn a_part_of_a_text_is_found() {
    assert!(holds("light", "gh") && holds("light", "light") && holds("light", "ht"));
    assert!(!holds("light", "lights") && !holds("light", "gt"));
}
