use super::*;
use futures_channel::oneshot;

const TILE: u32 = 64;

impl SceneGpu {
    // a separate target keeps the user's camera, layer, picks and overlays out of the picture
    pub fn thumbnail(
        &mut self,
        camera: Camera,
    ) -> impl Future<Output = Result<Vec<u8>, String>> + use<> {
        let [w, h] = blueprint::THUMBNAIL;
        let texture = |format| target(&self.gpu, format, w, h);
        let output = texture(self.gpu.config.format);
        let attachments = [
            output.create_view(&Default::default()),
            texture(TextureFormat::Depth24Plus).create_view(&Default::default()),
            texture(TextureFormat::R32Uint).create_view(&Default::default()),
        ];
        let encoder = self.encode(camera, attachments, None);
        self.read_image(encoder, &output)
    }

    // one strip per batch, using the same atlas layout, depth test and shader as the model
    pub fn icons(&self, models: &Models) -> impl Future<Output = Result<Vec<u8>, String>> + use<> {
        let submitted = self.icon_strip(models);
        async move { submitted?.await }
    }

    fn icon_strip(
        &self,
        models: &Models,
    ) -> Result<impl Future<Output = Result<Vec<u8>, String>> + use<>, String> {
        if !(1..=64).contains(&models.states.len()) || models.faces.is_empty() {
            return Err("Missing item pictures.".into());
        }
        let mut camera = Camera::new([1; 3], [TILE as f32; 2]);
        camera.yaw = -std::f32::consts::FRAC_PI_4;
        camera.zoom = 1.48;
        let [a, b, c, p] = camera.rows();
        let data = [
            a,
            b,
            c,
            p,
            [1., 1., 1., -1.],
            [TILE as f32, TILE as f32, 0., 0.],
            self.theme.ink,
            self.theme.accent,
            self.theme.contrast,
        ];
        let frame = self
            .gpu
            .device
            .create_buffer_init(&util::BufferInitDescriptor {
                label: Some("inventory camera"),
                contents: bytemuck::cast_slice(&data),
                usage: BufferUsages::UNIFORM,
            });
        let (group, _) = bind_models(&self.gpu, &self.pipeline, &frame, models, 1)?;
        let faces: Vec<_> = (0..models.faces.len() as u32).map(|i| [0, i]).collect();
        let instances = self
            .gpu
            .device
            .create_buffer_init(&util::BufferInitDescriptor {
                label: Some("item models"),
                contents: bytemuck::cast_slice(&faces),
                usage: BufferUsages::VERTEX,
            });
        let texture = |format| target(&self.gpu, format, TILE, TILE * models.states.len() as u32);
        let output = texture(self.gpu.config.format);
        let ids = texture(TextureFormat::R32Uint);
        let depth = texture(TextureFormat::Depth24Plus);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        {
            let color = |view| {
                Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })
            };
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("inventory thumbnails"),
                color_attachments: &[
                    color(&output.create_view(&Default::default())),
                    color(&ids.create_view(&Default::default())),
                ],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth.create_view(&Default::default()),
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.set_vertex_buffer(0, instances.slice(..));
            for (i, s) in models.states.iter().enumerate() {
                pass.set_viewport(
                    0.,
                    (i as u32 * TILE) as f32,
                    TILE as f32,
                    TILE as f32,
                    0.,
                    1.,
                );
                pass.draw(0..4, s.start..s.end)
            }
        }
        Ok(self.read_image(encoder, &output))
    }

    fn read_image(
        &self,
        mut encoder: CommandEncoder,
        texture: &Texture,
    ) -> impl Future<Output = Result<Vec<u8>, String>> + use<> {
        let pitch = texture.width() * 4;
        let buffer = self.gpu.device.create_buffer(&BufferDescriptor {
            label: Some("image transfer"),
            size: u64::from(pitch) * u64::from(texture.height()),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.gpu.queue.submit([encoder.finish()]);
        let bgra = matches!(
            texture.format(),
            TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
        );
        let (send, recv) = oneshot::channel();
        buffer.slice(..).map_async(MapMode::Read, move |res| {
            let _ = send.send(res);
        });
        async move {
            let error = "Could not read the image from the graphics device.";
            recv.await.map_err(|_| error)?.map_err(|_| error)?;
            let mut pixels = buffer
                .slice(..)
                .get_mapped_range()
                .map_err(|_| error)?
                .to_vec();
            buffer.unmap();
            for pixel in pixels.as_chunks_mut::<4>().0 {
                if bgra {
                    pixel.swap(0, 2)
                }
                let alpha = u16::from(pixel[3]);
                if (1..255).contains(&alpha) {
                    for channel in &mut pixel[..3] {
                        *channel = ((u16::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
                    }
                }
            }
            Ok(pixels)
        }
    }
}
