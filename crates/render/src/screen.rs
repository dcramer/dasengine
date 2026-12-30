//! What a window shows. Any library for windows will do: it only has to hand out its window as `wgpu` wants it.

use crate::Gpu;
use wgpu::{CurrentSurfaceTexture, PresentMode, SurfaceConfiguration, SurfaceTarget, TextureFormat};

/// A graphics card makes no larger pictures for us.
const MOST_PIXELS: u32 = 8192;

/// The inside of a window, which gets one picture after another.
pub struct Screen {
    surface: wgpu::Surface<'static>,
    settings: SurfaceConfiguration,
    /// How pictures are painted, which can differ from how the window keeps them.
    format: TextureFormat,
    /// The settings have changed, or no longer fit the window.
    stale: bool,
}

/// One picture on its way to a [`Screen`]. Draw to its `view`, and then [`show`](Self::show) it.
pub struct Frame {
    pub view: wgpu::TextureView,
    picture: wgpu::SurfaceTexture,
}

impl Screen {
    /// The best graphics card for a window, and the way into it. `width` and `height` are in real pixels. On a Mac, call
    /// this on the main thread.
    ///
    /// # Errors
    /// If no graphics card can draw in this window.
    pub async fn open(
        window: impl Into<SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<(Gpu, Self), String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window).map_err(|error| {
            format!("this window cannot be drawn in ({error}). Try another kind of window")
        })?;
        let (gpu, adapter) = Gpu::open(&instance, Some(&surface)).await?;
        let none = "the graphics card cannot draw in this window. Update its driver";
        let mut settings = surface.get_default_config(&adapter, 0, 0).ok_or(none)?;
        let flags = adapter.get_downlevel_capabilities().flags;
        let other_views = flags.contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS);
        let (kept, format) = formats(&surface.get_capabilities(&adapter).formats, other_views).ok_or(none)?;
        settings.format = kept;
        settings.view_formats = if kept == format { Vec::new() } else { vec![format] };
        settings.present_mode = PresentMode::AutoVsync;
        let mut screen = Self { surface, settings, format, stale: true };
        screen.resize(width, height);
        Ok((gpu, screen))
    }

    /// What a [`Renderer`](crate::Renderer) for this window has to be made with.
    pub fn format(&self) -> TextureFormat {
        self.format
    }

    /// In real pixels. The [`Renderer`](crate::Renderer) needs the same size.
    pub fn size(&self) -> (u32, u32) {
        (self.settings.width, self.settings.height)
    }

    /// The window has another size now, in real pixels. One that is minimised has none, and gets no pictures. Tell the
    /// [`Renderer`](crate::Renderer) too, unless a side is 0.
    pub fn resize(&mut self, width: u32, height: u32) {
        let size = (width.min(MOST_PIXELS), height.min(MOST_PIXELS));
        self.stale |= size != self.size();
        (self.settings.width, self.settings.height) = size;
    }

    /// Whether each picture waits until the screen is ready for it, as it does at first. Without that there can be more
    /// pictures than the screen shows, and what one does is seen a little sooner.
    pub fn wait_for_screen(&mut self, waits: bool) {
        let mode = if waits { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
        self.stale |= mode != self.settings.present_mode;
        self.settings.present_mode = mode;
    }

    /// The next picture to draw. `None` if the window shows none right now, because it is minimised, hidden or just
    /// changing. Then leave this one out, and ask again a little later.
    pub fn next_frame(&mut self, gpu: &Gpu) -> Option<Frame> {
        if self.settings.width == 0 || self.settings.height == 0 {
            return None;
        }
        if std::mem::take(&mut self.stale) {
            self.surface.configure(&gpu.device, &self.settings);
        }
        let picture = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(picture) => picture,
            CurrentSurfaceTexture::Suboptimal(picture) => {
                self.stale = true;
                picture
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => return None,
            CurrentSurfaceTexture::Outdated
            | CurrentSurfaceTexture::Lost
            | CurrentSurfaceTexture::Validation => {
                self.stale = true;
                return None;
            }
        };
        let format = Some(self.format);
        let view = picture.texture.create_view(&wgpu::TextureViewDescriptor { format, ..Default::default() });
        Some(Frame { view, picture })
    }
}

impl Frame {
    /// Puts it on the screen, once everything is drawn.
    pub fn show(self, gpu: &Gpu) {
        gpu.queue.present(self.picture);
    }
}

/// How a window keeps its pictures, and how they are painted, out of what it can do. The colours we make are light, and a
/// screen wants them the way eyes see. The card converts, if the format says so.
fn formats(all: &[TextureFormat], other_views: bool) -> Option<(TextureFormat, TextureFormat)> {
    if let Some(best) = all.iter().find(|format| format.remove_srgb_suffix() != **format) {
        return Some((*best, *best));
    }
    let converts = |format: &&TextureFormat| other_views && format.add_srgb_suffix() != **format;
    let kept = all.iter().find(converts).or(all.first())?;
    Some((*kept, if other_views { kept.add_srgb_suffix() } else { *kept }))
}

#[test]
fn a_window_gets_its_colours_as_eyes_see_them() {
    use TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8UnormSrgb, Rgba16Float};
    assert_eq!(formats(&[Bgra8Unorm, Bgra8UnormSrgb], true), Some((Bgra8UnormSrgb, Bgra8UnormSrgb)));
    assert_eq!(formats(&[Rgba16Float, Rgba8UnormSrgb], false), Some((Rgba8UnormSrgb, Rgba8UnormSrgb)));
    // A window that only keeps plain numbers can still be painted the right way.
    assert_eq!(formats(&[Rgba16Float, Bgra8Unorm], true), Some((Bgra8Unorm, Bgra8UnormSrgb)));
    assert_eq!(formats(&[Bgra8Unorm], false), Some((Bgra8Unorm, Bgra8Unorm)));
    assert_eq!(formats(&[], true), None);
}
