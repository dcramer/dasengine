use std::{
    collections::BTreeMap,
    mem::take,
    sync::{Arc, Mutex},
};

/// The graphics card.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Draws with the processor and not with a graphics card, as in tests.
    pub slow: bool,
}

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
                format!("no graphics card can be used. Install a driver for Vulkan, also one that draws with the processor ({error})")
            }
        })?;
        // Measures how long the card is busy, and reads packed textures. Not every card can.
        let useful = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TEXTURE_COMPRESSION_BC;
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
        Ok((Self { device, queue, slow }, adapter))
    }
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
