mod images;
mod picks;
pub use picks::{Hit, PickMap};

use std::collections::HashMap;
use web_sys::HtmlCanvasElement;
use wgpu::{util::DeviceExt, *};

use crate::{
    Batch, Camera, Cut, Grid, Lower, MAX_FACES, Models,
    gpu::{Gpu, Vertices},
};
use blueprint::ATLAS_WIDTH;

#[derive(Clone, Copy)]
pub struct Theme {
    pub clear: [f32; 4],
    pub ink: [f32; 4],
    pub accent: [f32; 4],
    pub contrast: [f32; 4],
}

pub struct SceneGpu {
    gpu: Gpu,
    pipeline: RenderPipeline,
    group: BindGroup,
    frame: Buffer,
    marks: Buffer,
    preview: bool,
    contour: RenderPipeline,
    lines: RenderPipeline,
    line_group: BindGroup,
    paper: RenderPipeline,
    paper_group: BindGroup,
    cut: Option<Cut>,
    depth: Texture,
    ids: Texture,
    chunks: Vec<Chunk>,
    plane: Vertices,
    outline: Vertices,
    anchors: HashMap<u32, u32>,
    pub faces: usize,
    pub theme: Theme,
    pub simplified: bool,
}

// all chunks on the cut share a single buffer, including separately sorted glass
struct Plane {
    buffer: Buffer,
    next: u64,
}

struct Chunk {
    buffer: Buffer,
    offset: u64,
    start: [u32; 3],
    count: u32,
    layers: Vec<u32>,
    slice: bool,
    blend: Vec<crate::Instance>,
    order: Option<[bool; 3]>,
}

impl Chunk {
    fn range(&self, cut: Option<Cut>) -> std::ops::Range<u32> {
        if self.slice {
            return 0..self.count;
        }
        let Some(cut) = cut else { return 0..self.count };
        if cut.lower == Lower::Hidden || cut.layer <= self.start[1] {
            return 0..0;
        }
        let end = self
            .layers
            .get((cut.layer - self.start[1]) as usize)
            .copied()
            .unwrap_or(self.count);
        if self.order.is_some_and(|o| o[1]) {
            self.count - end..self.count
        } else {
            0..end
        }
    }
}

fn attachment(gpu: &Gpu, format: TextureFormat) -> Texture {
    target(gpu, format, gpu.config.width, gpu.config.height)
}

fn target(gpu: &Gpu, format: TextureFormat, width: u32, height: u32) -> Texture {
    gpu.device.create_texture(&TextureDescriptor {
        label: Some("scene attachment"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::COPY_SRC
            | if format == TextureFormat::R32Uint {
                TextureUsages::TEXTURE_BINDING
            } else {
                TextureUsages::empty()
            },
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

#[derive(PartialEq)]
enum Pass {
    Surfaces,
    Contour,
    Lines,
    Grid,
}

fn pipeline(gpu: &Gpu, shader: &ShaderModule, pass: Pass) -> RenderPipeline {
    let overlay = matches!(pass, Pass::Lines | Pass::Contour);
    let surfaces = pass == Pass::Surfaces;
    let (label, vertex, fragment) = match pass {
        Pass::Surfaces => ("block surfaces", "surface", "paint"),
        Pass::Contour => ("selection perimeter", "cover", "perimeter"),
        Pass::Lines => ("bounds and highlights", "line", "stroke"),
        Pass::Grid => ("active layer grid", "plane", "rule"),
    };
    let color = ColorTargetState {
        format: gpu.config.format,
        blend: Some(BlendState::ALPHA_BLENDING),
        write_mask: ColorWrites::ALL,
    };
    let targets = [Some(color), Some(TextureFormat::R32Uint.into())];
    let vertices = VertexBufferLayout {
        array_stride: if overlay { 32 } else { 8 },
        step_mode: VertexStepMode::Instance,
        attributes: if overlay {
            &vertex_attr_array![0=>Float32x4,1=>Float32x4]
        } else {
            &vertex_attr_array![0=>Uint32x2]
        },
    };
    let vertex_buffers = [Some(vertices)];
    gpu.device
        .create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: None,
            vertex: VertexState {
                module: shader,
                entry_point: Some(vertex),
                buffers: if matches!(pass, Pass::Grid | Pass::Contour) {
                    &[]
                } else {
                    &vertex_buffers
                },
                compilation_options: Default::default(),
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                cull_mode: surfaces.then_some(Face::Back),
                ..Default::default()
            },
            depth_stencil: (!overlay).then_some(DepthStencilState {
                format: TextureFormat::Depth24Plus,
                depth_write_enabled: Some(surfaces),
                depth_compare: Some(if surfaces {
                    CompareFunction::Less
                } else {
                    CompareFunction::LessEqual
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            fragment: Some(FragmentState {
                module: shader,
                entry_point: Some(fragment),
                targets: if surfaces { &targets } else { &targets[..1] },
                compilation_options: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
}

fn append_box(lines: &mut Vec<[f32; 8]>, min: [f32; 3], max: [f32; 3], facing: Option<[f32; 4]>) {
    let style = if facing.is_some() { 1. } else { 0. };
    let vertex = |k: u32| {
        std::array::from_fn::<_, 3, _>(|i| if k & (1 << i) == 0 { min[i] } else { max[i] })
    };
    for k in 0..8 {
        for mask in [1, 2, 4] {
            if k & mask != 0 {
                continue;
            }
            // only outline the near faces of a pick, keeping the three rear edges off its texture
            if let Some(depth) = facing
                && !(0..3).any(|axis| {
                    let bit = 1 << axis;
                    bit != mask && (k & bit != 0) == (depth[axis] < 0.)
                })
            {
                continue;
            }
            let [x, y, z] = vertex(k);
            let [a, b, c] = vertex(k | mask);
            lines.push([x, y, z, style, a, b, c, 0.]);
        }
    }
}

fn bind_models(
    gpu: &Gpu,
    pipeline: &RenderPipeline,
    frame: &Buffer,
    resources: &Models,
) -> Result<BindGroup, String> {
    let device = &gpu.device;
    let templates = resources.faces.as_slice();
    let content = if templates.is_empty() {
        &[[[0.; 4]; 6]][..]
    } else {
        templates
    };
    if size_of_val(content) > device.limits().max_storage_buffer_binding_size as usize {
        return Err("Too many different models. Choose a smaller area.".into());
    }
    let models = device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("block model faces"),
        contents: bytemuck::cast_slice(content),
        usage: BufferUsages::STORAGE,
    });
    let size = Extent3d {
        width: ATLAS_WIDTH as u32,
        height: (resources.pixels.len() / (ATLAS_WIDTH * 4)) as u32,
        depth_or_array_layers: 1,
    };
    let atlas = device.create_texture(&TextureDescriptor {
        label: Some("local game textures"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    gpu.queue.write_texture(
        atlas.as_image_copy(),
        &resources.pixels,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(ATLAS_WIDTH as u32 * 4),
            rows_per_image: None,
        },
        size,
    );
    let texture = atlas.create_view(&Default::default());
    let entries = [
        BindGroupEntry {
            binding: 0,
            resource: frame.as_entire_binding(),
        },
        BindGroupEntry {
            binding: 1,
            resource: models.as_entire_binding(),
        },
        BindGroupEntry {
            binding: 2,
            resource: BindingResource::TextureView(&texture),
        },
    ];
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: Some("model and camera"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    Ok(group)
}

impl SceneGpu {
    pub async fn open(
        canvas: HtmlCanvasElement,
        resources: &Models,
        positions: usize,
        theme: Theme,
        loss: impl Fn(String) + Send + 'static,
    ) -> Result<Self, String> {
        let gpu = Gpu::open(canvas, loss).await?;
        let device = &gpu.device;
        let errors = device.push_error_scope(ErrorFilter::Validation);
        let shader = device.create_shader_module(include_wgsl!("scene.wgsl"));
        let contour = pipeline(&gpu, &shader, Pass::Contour);
        let lines = pipeline(&gpu, &shader, Pass::Lines);
        let paper = pipeline(&gpu, &shader, Pass::Grid);
        let pipeline = pipeline(&gpu, &shader, Pass::Surfaces);
        let frame = device.create_buffer(&BufferDescriptor {
            label: Some("camera"),
            size: 144,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let marks = device.create_buffer(&BufferDescriptor {
            label: Some("pending selection"),
            size: (positions.max(1).div_ceil(32) * 4) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = bind_models(&gpu, &pipeline, &frame, resources)?;
        let entries = [BindGroupEntry {
            binding: 0,
            resource: frame.as_entire_binding(),
        }];
        let line_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("outline camera"),
            layout: &lines.get_bind_group_layout(0),
            entries: &entries[..1],
        });
        let paper_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("grid camera"),
            layout: &paper.get_bind_group_layout(0),
            entries: &entries[..1],
        });
        let depth = attachment(&gpu, TextureFormat::Depth24Plus);
        let ids = attachment(&gpu, TextureFormat::R32Uint);
        if errors.pop().await.is_some() {
            return Err(
                "WebGPU could not prepare the 3D view. Close other apps using the GPU and retry."
                    .into(),
            );
        }
        Ok(Self {
            gpu,
            pipeline,
            group,
            frame,
            marks,
            preview: false,
            contour,
            lines,
            line_group,
            paper,
            paper_group,
            cut: None,
            depth,
            ids,
            chunks: vec![],
            plane: Vertices::default(),
            outline: Vertices::default(),
            anchors: resources.extras.iter().map(|d| (d.key, d.anchor)).collect(),
            faces: 0,
            theme,
            simplified: false,
        })
    }

    pub fn preview(&mut self, words: Option<&[u32]>) {
        self.preview = words.is_some();
        if let Some(words) = words {
            self.gpu
                .queue
                .write_buffer(&self.marks, 0, bytemuck::cast_slice(words));
        }
    }

    pub fn upload(&mut self, batch: Batch) -> Result<(), String> {
        self.add(batch, None)
    }

    pub fn refresh(
        &mut self,
        grid: &Grid,
        dirty: &std::collections::BTreeSet<[u32; 3]>,
    ) -> Result<(), String> {
        if dirty.is_empty() {
            return Ok(());
        }
        // invalidate the active cut as well. set_cut rebuilds it on the next frame
        self.cut = None;
        self.chunks
            .retain(|c| !c.slice && !dirty.contains(&c.start));
        self.faces = self.chunks.iter().map(|c| c.count as usize).sum();
        for &start in dirty {
            self.add(grid.build(start)?, None)?;
        }
        self.chunks.sort_by_key(|c| !c.blend.is_empty());
        Ok(())
    }

    pub fn set_cut(&mut self, grid: &Grid, cut: Option<Cut>) -> Result<(), String> {
        // refresh can clear the cut while keeping its buffer for the next layer
        if cut.is_none() {
            self.plane = Vertices::default();
        }
        if self.cut == cut {
            return Ok(());
        }
        let active = |c: Cut| (c.axis, c.layer, c.lower == Lower::Hidden);
        if self.cut.map(active) != cut.map(active) {
            let batches = if let Some(c) = cut {
                grid.slice(c)?
            } else {
                vec![]
            };
            self.chunks.retain(|c| !c.slice);
            let faces: usize = batches
                .iter()
                .map(|b| b.faces.len() + b.translucent.len())
                .sum();
            if faces != 0 {
                let bytes = (faces * size_of::<crate::Instance>()) as u64;
                let mut plane = Plane {
                    buffer: self.plane.reserve(&self.gpu, "active plane", bytes).clone(),
                    next: 0,
                };
                for batch in batches {
                    self.add(batch, Some(&mut plane))?;
                }
                debug_assert_eq!(plane.next, bytes);
            }
        }
        self.cut = cut;
        Ok(())
    }

    fn add(&mut self, batch: Batch, mut plane: Option<&mut Plane>) -> Result<(), String> {
        for (blend, instances, layers) in [
            (false, batch.faces, batch.layers),
            (true, batch.translucent, batch.translucent_layers),
        ] {
            if instances.is_empty() {
                continue;
            }
            let bytes = bytemuck::cast_slice(&instances);
            let (buffer, offset) = if let Some(plane) = &mut plane {
                let offset = plane.next;
                plane.next += bytes.len() as u64;
                // translucent faces are uploaded once ordered for the current camera
                if !blend {
                    self.gpu.queue.write_buffer(&plane.buffer, offset, bytes);
                }
                (plane.buffer.clone(), offset)
            } else {
                self.faces += instances.len();
                if self.faces > MAX_FACES {
                    return Err("Too much detail for one preview. Select a smaller area.".into());
                }
                let buffer = self
                    .gpu
                    .device
                    .create_buffer_init(&util::BufferInitDescriptor {
                        label: Some("exposed block faces"),
                        contents: bytes,
                        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                    });
                (buffer, 0)
            };
            self.chunks.push(Chunk {
                buffer,
                offset,
                start: batch.start,
                layers,
                slice: plane.is_some(),
                count: instances.len() as u32,
                order: None,
                blend: if blend { instances } else { Vec::new() },
            });
        }
        Ok(())
    }

    // an orthographic ray visits grid cells monotonically on each axis
    // reverse both spatial chunks and translucent cells when a sign changes
    fn sort_translucent(&mut self, extent: [u32; 3], reverse: [bool; 3]) {
        let [w, h, d] = extent;
        let volume = w * h * d;
        let sort_key = |[x, y, z]: [u32; 3]| {
            let axis = |v: u32, i: usize| if reverse[i] { !v } else { v };
            [axis(y, 1), axis(z, 2), axis(x, 0)]
        };
        let mut reorder = false;
        for chunk in &mut self.chunks {
            if chunk.blend.is_empty() || chunk.order == Some(reverse) {
                continue;
            }
            chunk.order = Some(reverse);
            reorder = true;
            chunk.blend.sort_by_key(|&[key, _]| {
                let cell = if key < volume {
                    key
                } else {
                    self.anchors.get(&key).copied().unwrap_or(key)
                };
                sort_key([cell % w, cell / w / d, cell / w % d])
            });
            self.gpu.queue.write_buffer(
                &chunk.buffer,
                chunk.offset,
                bytemuck::cast_slice(&chunk.blend),
            );
        }
        if reorder {
            self.chunks
                .sort_by_key(|c| (!c.blend.is_empty(), sort_key(c.start)));
        }
    }

    pub fn draw(
        &mut self,
        camera: Camera,
        ratio: f32,
        boundary: bool,
        picked: [Option<u32>; 2],
    ) -> Result<(), String> {
        let dimensions = camera.viewport.map(|p| (p * ratio).round() as u32);
        if self.gpu.resize(dimensions[0], dimensions[1]) {
            self.depth = attachment(&self.gpu, TextureFormat::Depth24Plus);
            self.ids = attachment(&self.gpu, TextureFormat::R32Uint);
        }
        let frame = self.gpu.frame()?;
        let output = frame.texture.create_view(&Default::default());
        let depth = self.depth.create_view(&Default::default());
        let ids = self.ids.create_view(&Default::default());
        let encoder = self.encode(camera, [output, depth, ids], Some((boundary, picked)));
        self.gpu.queue.submit([encoder.finish()]);
        self.gpu.queue.present(frame);
        Ok(())
    }

    fn encode(
        &mut self,
        camera: Camera,
        [output, depth, ids]: [TextureView; 3],
        live: Option<(bool, [Option<u32>; 2])>,
    ) -> CommandEncoder {
        let cut = live.and(self.cut);
        let (boundary, picked) = live.unwrap_or_default();
        let [a, b, c, p] = camera.rows();
        self.sort_translucent(camera.extent, [c[0] > 0., c[1] > 0., c[2] > 0.]);
        let size = camera.extent.map(|s| s as f32);
        let params = [
            a,
            b,
            c,
            p,
            [
                size[0],
                size[1],
                size[2],
                cut.map_or(-1., |c| c.layer as f32),
            ],
            [
                camera.viewport[0],
                camera.viewport[1],
                f32::from(live.is_some() && self.simplified),
                // negative for editor marks, positive for dimmed context in the viewer
                if boundary {
                    -1.
                } else {
                    f32::from(cut.is_some_and(|c| c.lower == Lower::Dimmed))
                },
            ],
            self.theme.ink,
            self.theme.accent,
            self.theme.contrast,
        ];
        self.gpu
            .queue
            .write_buffer(&self.frame, 0, bytemuck::cast_slice(&params));
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let color = |view, load| {
            Some(RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    load,
                    store: StoreOp::Store,
                },
            })
        };
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("3D build and visible block ids"),
                color_attachments: &[
                    color(
                        &output,
                        LoadOp::Clear(Color {
                            r: self.theme.clear[0] as f64,
                            g: self.theme.clear[1] as f64,
                            b: self.theme.clear[2] as f64,
                            a: self.theme.clear[3] as f64,
                        }),
                    ),
                    color(&ids, LoadOp::Clear(Color::TRANSPARENT)),
                ],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: if cut.is_some() {
                            StoreOp::Store
                        } else {
                            StoreOp::Discard
                        },
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            for chunk in [false, true].into_iter().flat_map(|blend| {
                self.chunks
                    .iter()
                    .filter(move |chunk| chunk.blend.is_empty() != blend)
            }) {
                if chunk.slice && cut.is_none() {
                    continue;
                }
                let range = chunk.range(cut);
                if range.is_empty() {
                    continue;
                }
                pass.set_vertex_buffer(0, chunk.buffer.slice(chunk.offset..));
                pass.draw(0..4, range);
            }
        }
        if boundary && self.preview {
            let group = self.gpu.device.create_bind_group(&BindGroupDescriptor {
                label: Some("visible selection"),
                layout: &self.contour.get_bind_group_layout(0),
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: self.frame.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 3,
                        resource: self.marks.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 4,
                        resource: BindingResource::TextureView(&ids),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[color(&output, LoadOp::Load)],
                ..Default::default()
            });
            pass.set_pipeline(&self.contour);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..4, 0..1);
        }
        if cut.is_some() && !boundary {
            // color only, testing the model depth while leaving every pick id untouched
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[color(&output, LoadOp::Load)],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.paper);
            pass.set_bind_group(0, &self.paper_group, &[]);
            pass.draw(0..4, 0..1);
        }
        let mut lines = Vec::new();
        if boundary {
            append_box(&mut lines, [0.; 3], size, None)
        }
        let [w, _, d] = camera.extent;
        let corner = |key: u32| [key % w, key / w / d, key / w % d].map(|p| p as f32);
        if boundary && let [Some(a), Some(b)] = picked {
            let (a, b) = (corner(a), corner(b));
            let min = std::array::from_fn(|i| a[i].min(b[i]));
            let max = std::array::from_fn(|i| a[i].max(b[i]) + 1.);
            append_box(&mut lines, min, max, Some(c));
        } else {
            for key in picked.into_iter().flatten() {
                let min = corner(key);
                append_box(&mut lines, min, min.map(|p| p + 1.), Some(c));
            }
            if let [Some(a), Some(b)] = picked
                && a != b
            {
                let [x, y, z] = corner(a).map(|p| p + 0.5);
                let [u, v, w] = corner(b).map(|p| p + 0.5);
                lines.push([x, y, z, 1., u, v, w, 0.]);
            }
        }
        if !lines.is_empty() {
            let buffer =
                self.outline
                    .replace(&self.gpu, "outline segments", bytemuck::cast_slice(&lines));
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[color(&output, LoadOp::Load)],
                ..Default::default()
            });
            pass.set_pipeline(&self.lines);
            pass.set_bind_group(0, &self.line_group, &[]);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..4, 0..lines.len() as u32);
        }
        encoder
    }
}
