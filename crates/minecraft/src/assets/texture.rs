use std::{collections::HashMap, io::Cursor};

use anyhow::{Context, Result, bail, ensure};
use blueprint::{ATLAS_WIDTH, MAX_ATLAS_HEIGHT};
use glam::{Vec2, Vec3};

use super::GameData;

#[derive(Clone, Copy, Debug)]
pub(super) struct Sprite {
    pub origin: Vec2,
    pub size: Vec2,
    pub average: Vec3,
    pub opaque: bool,
    pub blend: bool,
}

pub(super) struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl GameData {
    pub(super) fn image(&self, name: &str) -> Result<Image> {
        let name = if self.version().data() >= 4786 {
            match name {
                "entity/banner_base" => "entity/banner/banner_base",
                "entity/shield_base_nopattern" => "entity/shield/shield_base_nopattern",
                "entity/armorstand/wood" => "entity/armorstand/armorstand",
                "entity/enchanting_table_book" => "entity/enchantment/enchanting_table_book",
                "entity/end_portal" => "entity/end_portal/end_portal",
                other => other,
            }
        } else {
            name
        };
        let file = format!("assets/minecraft/textures/{name}.png");
        let bytes = self
            .files
            .get(&file)
            .with_context(|| format!("Missing {file}"))?;
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        decoder.set_limits(png::Limits { bytes: 16 << 20 });
        let mut reader = decoder.read_info()?;
        let len = reader
            .output_buffer_size()
            .context("Unsupported PNG dimensions")?;
        ensure!(len <= 16 << 20, "Oversized PNG");
        let mut buffer = vec![0; len];
        let info = reader.next_frame(&mut buffer)?;
        let width = info.width as usize;
        let height = if name.starts_with("block/") {
            (info.height as usize).min(width)
        } else {
            info.height as usize
        };
        ensure!(
            width <= ATLAS_WIDTH && height <= MAX_ATLAS_HEIGHT,
            "Texture too large for the atlas"
        );
        let mut pixels = Vec::with_capacity(width * height * 4);
        for texel in buffer
            .chunks_exact(info.color_type.samples())
            .take(width * height)
        {
            let rgba = match texel {
                [g] => [*g, *g, *g, 255],
                [g, a] => [*g, *g, *g, *a],
                [r, g, b] => [*r, *g, *b, 255],
                [r, g, b, a] => [*r, *g, *b, *a],
                _ => bail!("Unsupported texture"),
            };
            pixels.extend(rgba);
        }
        ensure!(pixels.len() == width * height * 4, "Truncated PNG");
        Ok(Image {
            width,
            height,
            pixels,
        })
    }
}

pub(super) struct Atlas<'a> {
    pub data: &'a GameData,
    pub pixels: Vec<u8>,
    x: usize,
    y: usize,
    row: usize,
    cache: HashMap<String, Sprite>,
}

impl<'a> Atlas<'a> {
    pub fn new(data: &'a GameData) -> Self {
        Self {
            data,
            pixels: vec![255; ATLAS_WIDTH * 4],
            x: 0,
            y: 0,
            row: 0,
            cache: HashMap::new(),
        }
    }

    pub fn get(&mut self, name: &str) -> Result<Sprite> {
        if let Some(&v) = self.cache.get(name) {
            return Ok(v);
        }
        let image = self.data.image(name)?;
        let sprite = self.add(&image)?;
        self.cache.insert(name.into(), sprite);
        Ok(sprite)
    }

    pub fn add(&mut self, image: &Image) -> Result<Sprite> {
        let (w, h) = (image.width, image.height);
        if self.x + w > ATLAS_WIDTH {
            self.y += self.row;
            self.x = 0;
            self.row = 0;
        }
        ensure!(
            self.y + h <= MAX_ATLAS_HEIGHT && w <= ATLAS_WIDTH,
            "The texture atlas is full."
        );
        self.row = self.row.max(h);
        self.pixels.resize((self.y + self.row) * ATLAS_WIDTH * 4, 0);
        let mut sum = Vec3::ZERO;
        let mut count = 0;
        let mut opaque = true;
        let mut blend = false;
        for (i, p) in image.pixels.as_chunks::<4>().0.iter().enumerate() {
            let dest = ((i / w + self.y) * ATLAS_WIDTH + self.x + i % w) * 4;
            self.pixels[dest..dest + 4].copy_from_slice(p);
            if p[3] < 255 {
                opaque = false
            }
            if p[3] > 15 {
                if p[3] < 247 {
                    blend = true
                }
                sum += Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
                count += 1;
            }
        }
        let average = if count > 0 {
            sum / (255. * count as f32)
        } else {
            Vec3::ONE
        };
        let sprite = Sprite {
            origin: Vec2::new(self.x as f32, self.y as f32),
            size: Vec2::new(w as f32, h as f32),
            average,
            opaque,
            blend,
        };
        self.x += w;
        Ok(sprite)
    }
}
