use crate::scene::{Block, Face};
use web_sys::HtmlCanvasElement;
use wgpu::{CurrentSurfaceTexture, util::DeviceExt};

pub struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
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
            .map_err(|_| "WebGPU adapter unavailable. Check hardware acceleration and reload.")?;
        let (device, queue) = adapter
            .request_device(&Default::default())
            .await
            .map_err(|_| "WebGPU device unavailable. Close other GPU-intensive tabs and reload.")?;
        device.set_device_lost_callback(move |_, reason| {
            on_loss(format!(
                "WebGPU device lost. Reload the page to retry. {reason}"
            ));
        });
        let (width, height) = (canvas.width(), canvas.height());
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
            .map_err(|_| "Cannot create a WebGPU canvas. Reload the page to retry.")?;
        let config = surface
            .get_default_config(&adapter, width, height)
            .ok_or("No supported WebGPU canvas format")?;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::include_wgsl!("face.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("voxel faces and grid cells"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<[f32; 10]>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            surface,
            device,
            queue,
            pipeline,
        })
    }

    pub fn draw(&self, faces: &[Face], selected: Option<Block>) -> Result<(), String> {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                frame
            }
            error => {
                return Err(format!(
                    "Cannot draw the WebGPU frame ({error:?}). Reload to retry."
                ));
            }
        };
        let data: Vec<_> = faces.iter().map(|face| face.instance(selected)).collect();
        let buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("projected faces"),
                contents: bytemuck::cast_slice(&data),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.095,
                            g: 0.13,
                            b: 0.18,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..4, 0..data.len() as u32);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}
