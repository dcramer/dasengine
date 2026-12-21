//! The map of a giant of gas in the sky. It is made once, a few rows in each picture, so that no picture waits for it.

use crate::kit::{self, Shape, Slot, group, seen};
use das_math::Vec3;
use wgpu::{BindGroup, ComputePipeline, TextureView};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Rows of the map, made in each picture.
const ROWS: u32 = 16;
/// It is half as tall as wide, and there are smaller ones of it for a world that is far away.
const SIZES: u32 = 5;

pub struct Gas {
    /// What it was made for.
    color: Vec3,
    tall: u32,
    /// The next row to make.
    next: u32,
    pub whole: TextureView,
    make: ComputePipeline,
    halve: ComputePipeline,
    slice: wgpu::Buffer,
    /// For the largest first.
    sizes: Vec<BindGroup>,
}

impl Gas {
    /// `slow` is for a computer without a graphics card, which gets a small map.
    pub fn new(device: &wgpu::Device, view: &wgpu::BindGroupLayout, color: Vec3, slow: bool) -> Self {
        let tall = if slow { 128 } else { 2048 };
        let shape = Shape { mips: SIZES, stored: true, ..Shape::flat(tall * 2, tall, FORMAT) };
        let map = shape.make(device, "gas");
        let views: Vec<TextureView> = (0..SIZES)
            .map(|size| {
                map.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: size,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let nothing = Shape::flat(1, 1, FORMAT).view(device, "no gas");
        let slice = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gas slice"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let slots = [(0, Slot::Store(FORMAT)), (1, Slot::Picture), (2, Slot::Uniform)];
        let layout = kit::layout(device, "gas", wgpu::ShaderStages::COMPUTE, &slots);
        let sizes = views.iter().enumerate().map(|(i, out)| {
            let finer = if i == 0 { &nothing } else { &views[i - 1] };
            group(device, &layout, &[(0, seen(out)), (1, seen(finer)), (2, slice.as_entire_binding())])
        });
        let sizes = sizes.collect();
        let parts = [include_str!("shaders/common.wgsl"), include_str!("shaders/gas.wgsl")];
        let code = kit::shader(device, "gas.wgsl", &parts);
        let [make, halve] =
            ["make_gas", "halve_gas"].map(|entry| kit::compute(device, &code, entry, &[view, &layout]));
        Self { color, tall, next: 0, whole: map.create_view(&Default::default()), make, halve, slice, sizes }
    }

    /// Whether it is for a world of this colour.
    pub fn suits(&self, color: Vec3) -> bool {
        self.color.distance(color) < 0.01
    }

    pub fn is_done(&self) -> bool {
        self.next >= self.tall
    }

    /// The next few rows, and with the last of them the smaller sizes.
    pub fn go_on(&mut self, queue: &wgpu::Queue, work: &mut wgpu::CommandEncoder, view: &BindGroup) {
        if self.is_done() {
            return;
        }
        queue.write_buffer(&self.slice, 0, kit::bytes(&[f32::from_bits(self.next), 0.0, 0.0, 0.0]));
        let mut pass = work
            .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("gas"), timestamp_writes: None });
        pass.set_bind_group(0, view, &[]);
        pass.set_pipeline(&self.make);
        pass.set_bind_group(1, &self.sizes[0], &[]);
        pass.dispatch_workgroups(self.tall * 2 / 8, ROWS / 8, 1);
        self.next += ROWS;
        if self.is_done() {
            pass.set_pipeline(&self.halve);
            for (size, own) in self.sizes.iter().enumerate().skip(1) {
                let tall = (self.tall >> size).div_ceil(8);
                pass.set_bind_group(1, own, &[]);
                pass.dispatch_workgroups(tall * 2, tall, 1);
            }
        }
    }
}
