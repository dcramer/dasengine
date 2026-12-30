use std::{
    collections::BTreeMap,
    mem::take,
    path::PathBuf,
    sync::{Arc, Mutex},
};

/// The graphics card.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Draws with the processor and not with a graphics card, as in tests.
    pub slow: bool,
    /// Pipelines that were made before, also in earlier runs of the program.
    pipelines: Option<(wgpu::PipelineCache, PathBuf)>,
}

/// What a computer needs that has no graphics card for us.
const DRIVER: &str = if cfg!(target_os = "macos") {
    "This needs a Mac with Metal and a current macOS"
} else if cfg!(target_os = "windows") {
    "Update the driver of your graphics card, so that it can do DirectX 12 or Vulkan"
} else {
    "Install a driver for Vulkan, also one that draws with the processor"
};

impl Gpu {
    /// A graphics card with no screen, for tests and tools.
    pub async fn without_screen() -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        Self::open(&instance, None).await.map(|(gpu, _)| gpu)
    }

    pub async fn open(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'static>>,
    ) -> Result<(Self, wgpu::Adapter), String> {
        let options = wgpu::RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await.map_err(|error| {
            if cfg!(target_arch = "wasm32") {
                // Players read this, and what the library adds tells them nothing.
                "This browser gives games no graphics card (WebGPU). Use a current Chrome, turn on \
                 \"graphics acceleration\" in its settings, and update the driver of your graphics card."
                    .to_owned()
            } else {
                format!("no graphics card can be used. {DRIVER} ({error})")
            }
        })?;
        // Measures how long the card is busy, reads packed textures, and keeps pipelines. Not every card can.
        let useful = wgpu::Features::TIMESTAMP_QUERY
            | wgpu::Features::TEXTURE_COMPRESSION_BC
            | wgpu::Features::PIPELINE_CACHE;
        let required_features = adapter.features() & useful;
        // The skins of imported models lie in one stack. Almost every card has room for more than the 256 that all must have.
        let layers = adapter.limits().max_texture_array_layers.clamp(256, crate::skins::LAYERS);
        let required_limits = wgpu::Limits { max_texture_array_layers: layers, ..Default::default() };
        let wanted = wgpu::DeviceDescriptor { required_features, required_limits, ..Default::default() };
        let (device, queue) = adapter
            .request_device(&wanted)
            .await
            .map_err(|error| format!("the graphics card refused to start ({error})"))?;
        let slow = adapter.get_info().device_type == wgpu::DeviceType::Cpu;
        Ok((Self { device, queue, slow, pipelines: None }, adapter))
    }

    pub(crate) fn pipelines(&self) -> Option<&wgpu::PipelineCache> {
        self.pipelines.as_ref().map(|(known, _)| known)
    }

    /// Takes pipelines that an earlier run left in this folder, so that they need not be made again, and remembers those
    /// that are made from now on for [`save_pipelines`](Self::save_pipelines). Call it before there is a
    /// [`Renderer`](crate::Renderer). Give each version of a game a folder of its own, because nothing old is ever taken
    /// out. Returns false where the system does this by itself, as with Metal and DirectX.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn keep_pipelines(&mut self, folder: &std::path::Path) -> bool {
        let name = wgpu::util::pipeline_cache_key(&self.device.adapter_info());
        let can = self.device.features().contains(wgpu::Features::PIPELINE_CACHE);
        let Some(name) = name.filter(|_| can) else { return false };
        let file = folder.join(name + ".pipelines");
        let before = std::fs::read(&file).ok().and_then(|bytes| unsealed(&bytes).map(<[u8]>::to_vec));
        let wanted = wgpu::PipelineCacheDescriptor {
            label: Some("pipelines"),
            data: before.as_deref(),
            fallback: true,
        };
        // Safety: the seal says that these are the bytes which `get_data` gave us, and all of them. The driver looks
        // whether they are from itself, and begins with nothing if not.
        let known = unsafe { self.device.create_pipeline_cache(&wanted) };
        self.pipelines = Some((known, file));
        true
    }

    /// Writes them down for the next run. Best once everything is drawn in full, and at the end. Does nothing without
    /// [`keep_pipelines`](Self::keep_pipelines).
    ///
    /// # Errors
    /// If the file cannot be written. The game can go on, and only its next start takes longer.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_pipelines(&self) -> Result<(), String> {
        let Some((known, file)) = &self.pipelines else { return Ok(()) };
        let Some(data) = known.get_data() else { return Ok(()) };
        let write = || {
            file.parent().map_or(Ok(()), std::fs::create_dir_all)?;
            // First beside it, so that nobody ever finds half a file.
            let new = file.with_extension("new");
            std::fs::write(&new, sealed(&data))?;
            std::fs::rename(&new, file)
        };
        write().map_err(|error| {
            format!("cannot write {} ({error}). Is the folder writable, and is there room?", file.display())
        })
    }
}

/// Data for a file, with a sum before it that shows whether all of it came back.
#[cfg(not(target_arch = "wasm32"))]
fn sealed(data: &[u8]) -> Vec<u8> {
    [&sum(data).to_le_bytes(), data].concat()
}

#[cfg(not(target_arch = "wasm32"))]
fn unsealed(bytes: &[u8]) -> Option<&[u8]> {
    let (seal, data) = bytes.split_first_chunk::<8>()?;
    (*seal == sum(data).to_le_bytes() || cfg!(fault = "damaged_pipelines_are_used")).then_some(data)
}

#[cfg(not(target_arch = "wasm32"))]
fn sum(data: &[u8]) -> u64 {
    data.iter()
        .fold(0xcbf2_9ce4_8422_2325, |sum, byte| (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

// Leave room for every lens pass, including the reductions for a large blur.
const MOST_STEPS: usize = 64;

type Times = Arc<Mutex<BTreeMap<&'static str, Vec<f64>>>>;

/// Times every step on the graphics card. The answer comes a few pictures later, so several are under way.
pub struct Stopwatch {
    queries: wgpu::QuerySet,
    results: wgpu::Buffer,
    /// Not waiting for an answer now.
    spare: Arc<Mutex<Vec<wgpu::Buffer>>>,
    times: Times,
    /// Milliseconds in one step of the card's clock.
    step: f64,
    names: Vec<&'static str>,
    copy: Option<wgpu::Buffer>,
}

impl Stopwatch {
    #[cfg_attr(
        target_arch = "wasm32",
        expect(
            clippy::arc_with_non_send_sync,
            reason = "the browser has one thread here, and other systems have more"
        )
    )]
    pub fn new(gpu: &Gpu) -> Option<Self> {
        if !gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |usage| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("times"),
                size: MOST_STEPS as u64 * 16,
                usage,
                mapped_at_creation: false,
            })
        };
        let read = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        Some(Self {
            queries: gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("times"),
                ty: wgpu::QueryType::Timestamp,
                count: MOST_STEPS as u32 * 2,
            }),
            results: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            spare: Arc::new(Mutex::new((0..4).map(|_| buffer(read)).collect())),
            times: Arc::default(),
            step: f64::from(gpu.queue.get_timestamp_period()) / 1e6,
            names: Vec::new(),
            copy: None,
        })
    }

    /// Before a picture. When all answers are still under way, this picture goes unmeasured.
    pub fn start(&mut self) {
        self.names.clear();
        self.copy = self.spare.lock().ok().and_then(|mut spare| spare.pop());
    }

    fn next(&mut self, name: &'static str) -> Option<(u32, u32)> {
        if self.copy.is_none() || self.names.len() >= MOST_STEPS {
            return None;
        }
        self.names.push(name);
        let at = self.names.len() as u32 * 2;
        Some((at - 2, at - 1))
    }

    pub fn paint(&mut self, name: &'static str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let (start, end) = self.next(name)?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(start),
            end_of_pass_write_index: Some(end),
        })
    }

    pub fn compute(&mut self, name: &'static str) -> Option<wgpu::ComputePassTimestampWrites<'_>> {
        let (start, end) = self.next(name)?;
        Some(wgpu::ComputePassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(start),
            end_of_pass_write_index: Some(end),
        })
    }

    pub fn end(&self, work: &mut wgpu::CommandEncoder) {
        if let Some(copy) = self.copy.as_ref().filter(|_| !self.names.is_empty()) {
            let count = self.names.len() as u32 * 2;
            work.resolve_query_set(&self.queries, 0..count, &self.results, 0);
            work.copy_buffer_to_buffer(&self.results, 0, copy, 0, u64::from(count) * 8);
        }
    }

    pub fn read(&mut self) {
        let Some(copy) = self.copy.take() else { return };
        let (spare, times, step, answer) = (self.spare.clone(), self.times.clone(), self.step, copy.clone());
        let names = take(&mut self.names);
        copy.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            if result.is_err() {
                return;
            }
            if let Ok(data) = answer.slice(..).get_mapped_range()
                && let Ok(mut times) = times.lock()
            {
                let clock = |i: usize| data[i * 8..i * 8 + 8].try_into().map_or(0, u64::from_le_bytes);
                let mut note = |name, sum: u64| {
                    let list: &mut Vec<f64> = times.entry(name).or_default();
                    list.push(sum as f64 * step);
                    let extra = list.len().saturating_sub(300); // If nobody ever asks.
                    list.drain(..extra);
                };
                // Some steps come several times in one picture, and count together.
                let mut sums: BTreeMap<&'static str, u64> = BTreeMap::new();
                for (i, name) in names.iter().enumerate() {
                    *sums.entry(name).or_default() += clock(i * 2 + 1).saturating_sub(clock(i * 2));
                }
                if !names.is_empty() {
                    sums.insert("everything", clock(names.len() * 2 - 1).saturating_sub(clock(0)));
                }
                sums.into_iter().for_each(|(name, sum)| note(name, sum));
            }
            answer.unmap();
            if let Ok(mut spare) = spare.lock() {
                spare.push(answer);
            }
        });
    }

    /// The milliseconds of each step in recent pictures. "everything" is the whole picture.
    pub fn times(&self) -> BTreeMap<&'static str, Vec<f64>> {
        self.times.lock().map(|mut times| take(&mut *times)).unwrap_or_default()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn pipelines_outlive_the_program_and_damaged_ones_are_left() {
        let folder = std::env::temp_dir().join(format!("das_render-pipelines-{}", std::process::id()));
        let start = || {
            let mut gpu = crate::wait(Gpu::without_screen()).expect("a software renderer is enough");
            gpu.keep_pipelines(&folder).then_some(gpu)
        };
        // Metal and DirectX do this by themselves.
        let Some(gpu) = start() else { return };
        let code = crate::kit::shader(&gpu.device, "test", &["@compute @workgroup_size(1) fn one() {}"]);
        crate::kit::compute(&gpu, &code, "one", &[]);
        gpu.save_pipelines().unwrap();
        let file = gpu.pipelines.as_ref().unwrap().1.clone();
        let bytes = std::fs::read(&file).unwrap();
        assert!(unsealed(&bytes).is_some_and(|data| !data.is_empty()));
        assert!(start().is_some(), "the next run takes them");
        for damaged in [&bytes[..bytes.len() - 1], &bytes[..5], &[]] {
            assert!(unsealed(damaged).is_none());
            std::fs::write(&file, damaged).unwrap();
            assert!(start().is_some(), "it starts without them");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
