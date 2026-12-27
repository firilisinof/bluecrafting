use std::collections::HashMap;

use anyhow::{Context, Result, ensure};
use blueprint::{Bounds, DECORATION_LIMIT, METADATA_LIMIT, State, Volume};

use crate::{Section, Source};

struct Builder {
    ids: HashMap<State, u16>,
    bytes: usize,
    volume: Volume,
}

impl Builder {
    fn new(bounds: Bounds) -> Self {
        let air = State {
            name: "minecraft:air".into(),
            properties: Default::default(),
        };
        Self {
            ids: HashMap::from([(air.clone(), 0)]),
            bytes: 0,
            volume: Volume {
                bounds,
                palette: vec![air],
                decorations: vec![],
                sections: vec![Vec::new(); bounds.sections().volume() as usize],
            },
        }
    }

    fn account(&mut self, data: &impl serde::Serialize) -> Result<()> {
        self.bytes += serde_json::to_vec(data)?.len() + 1;
        ensure!(
            self.bytes + 256 <= METADATA_LIMIT,
            "Too many block or decoration details. Choose a smaller crop."
        );
        Ok(())
    }

    fn intern(&mut self, state: &State) -> Result<u16> {
        if let Some(&v) = self.ids.get(state) {
            return Ok(v);
        }
        self.account(state)?;
        let v = u16::try_from(self.ids.len())
            .context("More than 65,536 different block states. Choose a smaller crop.")?;
        self.volume.palette.push(state.clone());
        self.ids.insert(state.clone(), v);
        Ok(v)
    }

    fn clip(&mut self, slot: u32, section: Option<&Section>) -> Result<Vec<u16>> {
        // a sparse section list in a decoded full chunk omits empty sections
        let Some(section) = section else {
            return Ok(vec![0]);
        };
        if section.indices.is_empty() {
            return Ok(vec![self.intern(&section.palette[0])?]);
        }
        let bounds = self.volume.bounds.section(slot);
        let mut cells = Vec::with_capacity(bounds.volume() as usize);
        let mut remap = vec![None; section.palette.len()];
        for y in bounds.min[1]..=bounds.max[1] {
            for z in bounds.min[2]..=bounds.max[2] {
                let row = ((y & 15) * 256 + (z & 15) * 16) as usize;
                for x in bounds.min[0]..=bounds.max[0] {
                    let local = section.palette_index(row + (x & 15) as usize);
                    let id = match remap[local] {
                        Some(v) => v,
                        None => {
                            let v = self.intern(&section.palette[local])?;
                            remap[local] = Some(v);
                            v
                        }
                    };
                    cells.push(id);
                }
            }
        }
        if cells.iter().all(|v| *v == cells[0]) {
            return Ok(vec![cells[0]]);
        }
        Ok(cells)
    }
}

impl Source {
    pub fn crop(
        &self,
        world: usize,
        bounds: Bounds,
        mut report: impl FnMut(u8) -> Result<()>,
    ) -> Result<Volume> {
        let bounds = bounds.validate().map_err(anyhow::Error::msg)?;
        report(0)?;
        let sections = bounds.sections();
        let [w, _, d] = sections.size();
        let mut done = 0;
        let mut builder = Builder::new(bounds);
        for z in sections.min[2]..=sections.max[2] {
            for x in sections.min[0]..=sections.max[0] {
                let chunk=self.chunk(world,x,z,true)?.with_context(||format!(
                    "Chunk {x}, {z} in r.{}.{}.mca is ungenerated. Move the outline to generated terrain.",
                    x.div_euclid(32),z.div_euclid(32)))?;
                for y in sections.min[1]..=sections.max[1] {
                    let slot = sections.offset([x, y, z]);
                    let cells = builder.clip(slot, chunk.sections.get(&y))?;
                    builder.volume.sections[slot as usize] = cells;
                }
                for d in chunk
                    .decorations
                    .into_iter()
                    .filter(|d| bounds.contains(d.anchor))
                {
                    ensure!(
                        builder.volume.decorations.len() < DECORATION_LIMIT,
                        "Too many decorations. Choose a smaller crop."
                    );
                    builder.account(&d)?;
                    builder.volume.decorations.push(d);
                }
                done += 1;
                report((done * 99 / (w * d)) as u8)?;
            }
        }
        builder.volume.validate().map_err(anyhow::Error::msg)?;
        report(100)?;
        Ok(builder.volume)
    }
}
