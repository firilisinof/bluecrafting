use super::*;
use futures_channel::oneshot;

pub struct Hit {
    pub key: u32,
    pub normal: [i32; 3],
}

// capture a single visible surface for the whole stroke, even if an edit will expose more blocks
pub struct PickMap {
    width: u32,
    height: u32,
    stride: usize,
    bytes: Vec<u8>,
}

impl PickMap {
    pub fn at(&self, point: [f32; 2]) -> Option<u32> {
        self.hit(point).map(|h| h.key)
    }

    pub fn hit(&self, [x, y]: [f32; 2]) -> Option<Hit> {
        if !(0. ..1.).contains(&x) || !(0. ..1.).contains(&y) {
            return None;
        }
        let offset =
            (y * self.height as f32) as usize * self.stride + (x * self.width as f32) as usize * 4;
        let raw = u32::from_le_bytes(self.bytes[offset..offset + 4].try_into().unwrap());
        // scene.wgsl reserves zero for the background. crop and decoration keys fit in 29 bits
        let key = (raw & 0x1fff_ffff).checked_sub(1)?;
        let side = (raw >> 29) as usize;
        let mut normal = [0; 3];
        *normal.get_mut(side / 2)? = if side.is_multiple_of(2) { -1 } else { 1 };
        Some(Hit { key, normal })
    }

    // sample at framebuffer resolution so fast strokes cannot jump over small visible faces
    pub fn trace(&self, a: [f32; 2], b: [f32; 2], mut paint: impl FnMut(u32)) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let steps = (dx.abs() * self.width as f32)
            .max(dy.abs() * self.height as f32)
            .ceil()
            .clamp(1., 65536.) as u32;
        let mut last = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let key = self.at([a[0] + t * dx, a[1] + t * dy]);
            if let Some(k) = key
                && key != last
            {
                paint(k);
            }
            last = key;
        }
    }
}

impl SceneGpu {
    pub fn picks(&self) -> impl Future<Output = Result<PickMap, String>> + use<> {
        self.read_ids(Origin3d::ZERO, self.ids.width(), self.ids.height())
    }

    pub fn pick(
        &self,
        [x, y]: [f32; 2],
    ) -> impl Future<Output = Result<Option<Hit>, String>> + use<> {
        let pixel = |pos: f32, limit: u32| ((pos * limit as f32) as u32).min(limit - 1);
        let copy = self.read_ids(
            Origin3d {
                x: pixel(x, self.ids.width()),
                y: pixel(y, self.ids.height()),
                z: 0,
            },
            1,
            1,
        );
        async move { Ok(copy.await?.hit([0., 0.])) }
    }

    fn read_ids(
        &self,
        origin: Origin3d,
        width: u32,
        height: u32,
    ) -> impl Future<Output = Result<PickMap, String>> + use<> {
        let stride = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let read = self.gpu.device.create_buffer(&BufferDescriptor {
            label: Some("visible block selection"),
            size: u64::from(stride) * u64::from(height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                texture: &self.ids,
                mip_level: 0,
                aspect: TextureAspect::All,
                origin,
            },
            TexelCopyBufferInfo {
                buffer: &read,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(stride),
                    ..Default::default()
                },
            },
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.gpu.queue.submit([encoder.finish()]);
        let (sender, receiver) = oneshot::channel();
        read.slice(..).map_async(MapMode::Read, move |r| {
            let _ = sender.send(r);
        });
        async move {
            let error = "Could not read the visible blocks. Try again.";
            receiver.await.map_err(|_| error)?.map_err(|_| error)?;
            let bytes = read
                .slice(..)
                .get_mapped_range()
                .map_err(|_| error)?
                .to_vec();
            read.unmap();
            Ok(PickMap {
                width,
                height,
                stride: stride as usize,
                bytes,
            })
        }
    }
}
