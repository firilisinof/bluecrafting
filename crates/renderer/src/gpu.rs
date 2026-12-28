use web_sys::HtmlCanvasElement;
use wgpu::CurrentSurfaceTexture;

pub struct Gpu {
    surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub canvas: HtmlCanvasElement,
}

impl Gpu {
    pub async fn open(
        canvas: HtmlCanvasElement,
        on_loss: impl Fn(String) + Send + 'static,
    ) -> Result<Self, String> {
        if !wgpu::util::is_browser_webgpu_supported().await {
            return Err(
                "WebGPU unavailable. Use a browser with WebGPU and enable hardware acceleration."
                    .into(),
            );
        }
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&Default::default())
            .await
            .map_err(
                |_| "WebGPU adapter unavailable. Check hardware acceleration and try again.",
            )?;
        let (device, queue) = adapter
            .request_device(&Default::default())
            .await
            .map_err(|_| "WebGPU device unavailable. Close other apps using the GPU and retry.")?;
        device.set_device_lost_callback(move |_, _| {
            on_loss("The WebGPU device was lost. Close other apps using the GPU and retry.".into());
        });
        let (width, height) = (canvas.width(), canvas.height());
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(|_| "Cannot create a WebGPU canvas. Check hardware acceleration and retry.")?;
        let mut config = surface
            .get_default_config(&adapter, width, height)
            .ok_or("No supported WebGPU canvas format")?;
        config.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied;
        surface.configure(&device, &config);

        Ok(Self {
            surface,
            device,
            queue,
            config,
            canvas,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let w = width.clamp(1, 8192);
        let h = height.clamp(1, 8192);
        if w == self.config.width && h == self.config.height {
            return false;
        }
        self.canvas.set_width(w);
        self.canvas.set_height(h);
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        true
    }

    pub fn frame(&self) -> Result<wgpu::SurfaceTexture, String> {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                Ok(frame)
            }
            _ => Err(
                "WebGPU could not draw this frame. Close other apps using the GPU and retry."
                    .into(),
            ),
        }
    }
}

// keep frequently rewritten vertex data off the immutable scene buffers
#[derive(Default)]
pub(super) struct Vertices(Option<wgpu::Buffer>);

impl Vertices {
    pub fn reserve(&mut self, gpu: &Gpu, label: &'static str, bytes: u64) -> &wgpu::Buffer {
        let size = bytes.max(1024).next_power_of_two();
        // a single very detailed cut should not pin a large allocation on smaller layers
        if let Some(buffer) = &self.0
            && (buffer.size() < bytes || buffer.size() > (4 * size).max(4 << 20))
        {
            self.0 = None;
        }
        self.0.get_or_insert_with(|| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
    }

    pub fn replace(&mut self, gpu: &Gpu, label: &'static str, bytes: &[u8]) -> &wgpu::Buffer {
        let buffer = self.reserve(gpu, label, bytes.len() as u64);
        gpu.queue.write_buffer(buffer, 0, bytes);
        buffer
    }
}
