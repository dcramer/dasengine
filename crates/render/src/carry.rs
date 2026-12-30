//! Light, mirrors and clouds are smoothed over many pictures. When the picture gets another size, because the card is too slow
//! or has time again, this takes what they know along. Without it each change looked like a cut: everything started anew.

use crate::kit::{self, Paint, Slot, group, seen};
use wgpu::{BindGroupLayout, RenderPipeline, Sampler, TextureFormat, TextureView};

pub struct Carry {
    layout: BindGroupLayout,
    kinds: Vec<(TextureFormat, RenderPipeline)>,
}

impl Carry {
    pub fn new(gpu: &crate::Gpu, formats: &[TextureFormat]) -> Self {
        let device = &gpu.device;
        let slots = [(0, Slot::Picture), (1, Slot::Smooth)];
        let layout = kit::layout(device, "carry", wgpu::ShaderStages::FRAGMENT, &slots);
        let code = kit::shader(device, "carry.wgsl", &[include_str!("shaders/carry.wgsl")]);
        let kinds = formats.iter().map(|format| {
            let paint = Paint {
                code: &code,
                vertex: "corner",
                fragment: Some("carry"),
                groups: &[&layout],
                points: &[],
                targets: &[(*format, None)],
                depth: None,
                bias: Default::default(),
                both_sides: true,
            };
            (*format, paint.make(gpu))
        });
        let kinds = kinds.collect();
        Self { layout, kinds }
    }

    /// From each to the one after it.
    pub fn take(
        &self,
        gpu: &crate::Gpu,
        smooth: &Sampler,
        all: &[(TextureFormat, &TextureView, &TextureView)],
    ) {
        let mut work = gpu.device.create_command_encoder(&Default::default());
        for (format, from, to) in all {
            let Some((_, paints)) = self.kinds.iter().find(|(own, _)| own == format) else { continue };
            let smooth = wgpu::BindingResource::Sampler(smooth);
            let from = group(&gpu.device, &self.layout, &[(0, seen(from)), (1, smooth)]);
            let ops = wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            };
            let target =
                wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops };
            let mut pass = work.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("carry"),
                color_attachments: &[Some(target)],
                ..Default::default()
            });
            pass.set_pipeline(paints);
            pass.set_bind_group(0, &from, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([work.finish()]);
    }
}
